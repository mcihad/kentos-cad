"""The shared cases of cad.survey.points (docs/adr/0622 §9, 0070, 0071): Poligon hesabı, Kutupsal alım, Önden and
Geriden kestirme.

    python3 scripts/fixtures/survey_points_cases.py           # writes the file
    python3 scripts/fixtures/survey_points_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.survey.points.json, without KentOS code. The cases are built backwards from points
whose places are known: the observations are what an instrument at the known points would read of them, and the
command must give the points back (within 1e-6 m). The conventions, from the ADRs:

- A bearing is from grid north, clockwise: atan2(Δeast, Δnorth), in [0, a full turn); grad a full turn of 400, degrees
  of 360.
- Poligon hesabı: the angle at a point is clockwise from the line back (to the back point, then to the point before)
  to the line ahead; a leg's bearing is the one back plus the angle. A connected traverse ends on its end point, its
  angle there towards the fore point; a closed one comes back to its start, its last angle towards the back point.
  The points are the legs' ends, a known end not among them; named in order, P1 … where none is given. Without
  misclosure the points are where they were.
- Kutupsal alım: the readings oriented on the back point read at its reading: a point's bearing is the back's bearing
  less the back reading plus its reading. With a zenith angle z the horizontal length is the slope length times
  sin z and the height difference the slope length times cos z plus (1 − k)·h²/(2·6 371 000) plus the instrument's
  height less the target's (k the project's, 0.13); the point's height the station's plus that.
- Poligon hesabı with heights (docs/adr/4100): each leg's zenith angle is built so that S·cot z + i − t +
  (1 − k)·S²/(2·6 371 000) (S its length, i and t the instrument's and the target's heights, k the project's 0.13) is
  the height difference; closed on a known height the misclosure (sum − known difference) is taken off the legs in
  proportion to their lengths. The start's height is given, or the start point's own.
- Önden kestirme: at A the angle α runs clockwise from B to the new point, at B the angle β clockwise from the new point
  to A. Geriden kestirme: at the new point α runs clockwise from A to B, β from B to C.
- Each point is written named (its label and `Ad`), with its kind as `Tür` (Poligon noktası, Alım noktası, Kestirme
  noktası) and its height as z and `Z (m)` (three decimals); one undo step named after the window.
"""
import json
import math
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
import xyz_wire  # noqa: E402  # the objects' Zs in their points (docs/adr/9407 §5)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
FILE = OUT / "cad.survey.points.json"
POLYGON = json.loads((OUT / "cad.polygon.create.json").read_text(encoding="utf-8"))
X, Y = 487000, 4420000
WITHIN = 1e-6
TURN = {"grad": 400.0, "deg": 360.0}
K = 0.13
R = 6371000.0


def W(p):
    return {"x": X + p[0], "y": Y + p[1]}


def point(id_, name, p, layer="yapi"):
    return {"kind": "point", "id": id_, "layerId": layer, "attrs": {"Ad": name}, "label": name, "p": W(p)}


KNOWN = {"A": (0, 0), "R": (0, 100), "E": (300, 60), "F": (400, 60), "B": (200, 0), "C": (100, 200)}
ENTITIES = [point(i + 1, n, p) for i, (n, p) in enumerate(KNOWN.items())]
SETUP = {**{k: v for k, v in POLYGON["setup"].items() if k != "entities"}, "entities": ENTITIES}
IDS = [e["id"] for e in ENTITIES]
NEXT = max(IDS) + 1
UNCHANGED = {"ids": IDS, "dirty": False, "revision": "same"}


def bearing(a, b, unit="grad"):
    t = math.atan2(b[0] - a[0], b[1] - a[1]) % (2 * math.pi)
    return t * TURN[unit] / (2 * math.pi)


def turn_of(v, unit="grad"):
    return v % TURN[unit]


def dist(a, b):
    return math.hypot(b[0] - a[0], b[1] - a[1])


def named(n):
    return {"kind": "named", "name": n}


def at(p):
    return {"kind": "at", "at": W(p)}


def written(name, p, kind, z=None):
    f = {"kind": "point", "label": name, "p": W(p), "attrs": {"Ad": name, "Tür": kind}}
    if z is not None:
        f["z"] = z
        f["attrs"]["Z (m)"] = f"{z:.3f}"
    return f


def done(name, work, points, undo, extra=None, misclosure=None):
    inp = {"layerId": "yapi", "work": work, **(extra or {})}
    n = len(points)
    output = {"ids": [NEXT + i for i in range(n)], "uids": [f"$uidOf:{NEXT + i}" for i in range(n)],
              "revision": "$current"}
    if misclosure is not None:
        output.update(misclosure)
    step = {"op": "execute", "input": inp, "within": WITHIN,
            "result": {"status": "completed", "output": output, "warnings": []},
            "expect": {"ids": IDS + [NEXT + i for i in range(n)],
                       "fields": {str(NEXT + i): f for i, f in enumerate(points)}, "canUndo": True, "dirty": True}}
    back = {"op": "undo", "returns": undo, "expect": {"ids": IDS, "canUndo": False, "canRedo": True}}
    return {"name": name, "steps": [step, back]}


def refused(name, work, code, message, path, extra=None, non_finite=None):
    step = {"op": "execute", "input": {"layerId": "yapi", "work": work, **(extra or {})}}
    if non_finite:
        step["nonFinite"] = non_finite
    step["result"] = {"status": "failed", "error": {"code": code, "message": message, "path": path}}
    step["expect"] = UNCHANGED
    return {"name": name, "steps": [step]}


# ── Poligon hesabı ───────────────────────────────────────────────────────────────────────────────────────────────


def traverse_obs(start, back, path, fore=None, unit="grad"):
    """The angles and lengths of a traverse through `path` (start first, its last the end), oriented on `back` at the
    start and on `fore` at the end when given."""
    angles, lengths = [], []
    prev = back
    for i in range(len(path) - 1):
        here, ahead = path[i], path[i + 1]
        angles.append(turn_of(bearing(here, ahead, unit) - bearing(here, prev, unit), unit))
        lengths.append(dist(here, ahead))
        prev = here
    if fore is not None:
        end = path[-1]
        angles.append(turn_of(bearing(end, fore, unit) - bearing(end, path[-2], unit), unit))
    return angles, lengths


def zeniths_for(path, heights, inst, tgt, unit="grad", error=None):
    """docs/adr/4100: the zenith angles along `path` that give its heights (`error`: (leg, metres) added to one leg's
    height difference), in the unit."""
    zs = []
    for i in range(len(path) - 1):
        s = dist(path[i], path[i + 1])
        want = heights[i + 1] - heights[i] + (error[1] if error and error[0] == i else 0.0)
        cot = (want - inst[i] + tgt[i] - (1 - K) * s * s / (2 * R)) / s
        zs.append(math.atan2(1.0, cot) * TURN[unit] / (2 * math.pi))
    return zs


def adjusted_heights(path, heights, error):
    """docs/adr/4100: the heights after the misclosure (`error` on one leg) is taken off in proportion to the lengths."""
    lengths = [dist(path[i], path[i + 1]) for i in range(len(path) - 1)]
    raw = [heights[i + 1] - heights[i] + (error[1] if error[0] == i else 0.0) for i in range(len(lengths))]
    f = sum(raw) - (heights[-1] - heights[0])
    out, at = [], heights[0]
    for d, s_ in zip(raw, lengths):
        at += d - f * s_ / sum(lengths)
        out.append(at)
    return out, f


def reciprocal_for(path, heights, inst, tgt, back_inst, back_tgt, k, unit="grad"):
    """docs/adr/4500: the zenith angles both ways along `path` that give its heights when the air's refraction
    coefficient is `k` (S·cot z + i − t + (1 − k)·S²/2R the one-way difference, forward to the far end and back from
    it), in the unit; and each pair's refraction coefficient, given when both sights run between the same two points
    (i = t′, t = i′), by Baselga, García-Asenjo and Garrigues (J. Surv. Eng. 2014, eq. 11): ½·sin z + ½·sin z′ +
    (2R/s)·cos((z + z′)/2), s = S / sin z."""
    fore, back, pair = [], [], []
    for i in range(len(path) - 1):
        s_ = dist(path[i], path[i + 1])
        c = (1 - k) * s_ * s_ / (2 * R)
        rise = heights[i + 1] - heights[i]
        z = math.atan2(1.0, (rise - inst[i] + tgt[i] - c) / s_)
        zb = math.atan2(1.0, (-rise - back_inst[i] + back_tgt[i] - c) / s_)
        fore.append(z * TURN[unit] / (2 * math.pi))
        back.append(zb * TURN[unit] / (2 * math.pi))
        # The pair's k from the angles as the unit writes them, read back to radians.
        za, zr = fore[-1] * 2 * math.pi / TURN[unit], back[-1] * 2 * math.pi / TURN[unit]
        same = back_tgt[i] == inst[i] and back_inst[i] == tgt[i]
        pair.append(math.sin(za) / 2 + math.sin(zr) / 2 + 2 * R / (s_ / math.sin(za)) * math.cos((za + zr) / 2)
                    if same else None)
    return fore, back, pair


def heights_cases():
    """docs/adr/4100: Poligon hesabı with heights by trigonometric heighting."""
    A, Rp, E, F = KNOWN["A"], KNOWN["R"], KNOWN["E"], KNOWN["F"]
    p1, p2 = (90, 40), (190, 70)
    path = [A, p1, p2, E]
    ang, ln = traverse_obs(A, Rp, path, fore=F)
    hs, inst, tgt = [100.0, 101.2, 102.9, 103.5], [1.55, 1.48, 1.6], [1.7, 1.3, 1.65]
    zs = zeniths_for(path, hs, inst, tgt)
    connected = {"kind": "traverse", "shape": "connected", "start": named("A"), "back": named("R"), "end": named("E"),
                 "fore": named("F"), "angles": ang, "distances": ln, "names": ["P101", "P102"],
                 "heights": {"start": 100.0, "end": 103.5, "zeniths": zs, "instruments": inst, "targets": tgt}}
    q1, q2, q3 = (80, -60), (160, 10), (90, 90)
    cpath = [A, q1, q2, q3, A]
    cang, cln = traverse_obs(A, Rp, cpath, fore=Rp)
    chs, cinst, ctgt = [50.0, 51.0, 49.5, 50.8, 50.0], [1.5, 1.5, 1.5, 1.5], [1.6, 1.4, 1.5, 1.7]
    czs = zeniths_for(cpath, chs, cinst, ctgt, error=(1, 0.012))
    cadj, cf = adjusted_heights(cpath, chs, (1, 0.012))
    closed = {"kind": "traverse", "shape": "closed", "start": named("A"), "back": named("R"), "angles": cang,
              "distances": cln, "names": ["K1", "K2", "K3"],
              "heights": {"start": 50.0, "zeniths": czs, "instruments": cinst, "targets": ctgt}}
    zero = {"angleMisclosure": 0, "linearMisclosure": 0}
    own = dict(SETUP, entities=[dict(e, z=100.0) if e["attrs"]["Ad"] == "A" else e for e in ENTITIES])
    from_point = done("Poligon hesabı kotlarla: başlangıç kotu A noktasının kendisinden",
                      {**connected, "heights": {k: v for k, v in connected["heights"].items() if k != "start"}},
                      [written("P101", p1, "Poligon noktası", 101.2), written("P102", p2, "Poligon noktası", 102.9)],
                      "Poligon hesabı", misclosure=dict(zero, heightMisclosure=0))
    from_point["setup"] = own
    return [
        done("Poligon hesabı kotlarla: bağlı, iki uç kotu verilmiş", connected,
             [written("P101", p1, "Poligon noktası", 101.2), written("P102", p2, "Poligon noktası", 102.9)],
             "Poligon hesabı", misclosure=dict(zero, heightMisclosure=0)),
        done("Poligon hesabı kotlarla: kapalı, 12 mm kot kapanması kenarlara dağıtılır", closed,
             [written("K1", q1, "Poligon noktası", cadj[0]), written("K2", q2, "Poligon noktası", cadj[1]),
              written("K3", q3, "Poligon noktası", cadj[2])], "Poligon hesabı",
             misclosure=dict(zero, heightMisclosure=cf)),
        from_point,
        refused("Poligon hesabı kotlarla: başlangıç kotu yok",
                {**connected, "heights": {k: v for k, v in connected["heights"].items() if k != "start"}},
                "survey_refused", "Başlangıç noktasının kotu yok: kotunu verin (heights.start) ya da kotu olan bir "
                "çizim noktasından başlayın.", "work.heights.start"),
        refused("Poligon hesabı kotlarla: başucu açısı sayısı uymuyor",
                {**connected, "heights": dict(connected["heights"], zeniths=zs[:2])}, "survey_refused",
                "3 kenarlı bu poligonda 3 başucu açısı olmalı, 2 verildi.", "work"),
        refused("Poligon hesabı kotlarla: başucu açısı sonlu değil", connected, "not_finite",
                "Başucu açısı sonlu bir sayı değil (NaN ya da sonsuz). Sonlu bir sayı verin.",
                "work.heights.zeniths[0]", non_finite={"work.heights.zeniths[0]": "NaN"}),
    ] + reciprocal_cases(connected, path, hs, inst, tgt, p1, p2)


def measured(ks):
    """docs/adr/4900: the pairs' k together: the mean, the count and with two or more the standard deviation (n − 1)
    and the mean's (s/√n), each pair the same weight."""
    ks = [k for k in ks if k is not None]
    n = len(ks)
    mean = sum(ks) / n
    out = {"mean": mean, "pairs": n}
    if n > 1:
        sd = math.sqrt(sum((k - mean) ** 2 for k in ks) / (n - 1))
        out.update(sd=sd, sigma=sd / math.sqrt(n))
    return out


def reciprocal_cases(connected, path, hs, inst, tgt, p1, p2):
    """docs/adr/4500: the connected traverse's legs sighted back too, the air's k 0.2 (the project's 0.13): a leg
    sighted back takes the mean of its two one-way differences, k falling out, so the heights are the path's; one way,
    the project's k would miss them. Sighted between the same two points (the far end's instrument at the forward
    target's height, the station's target at the forward instrument's), each pair's refraction coefficient is said."""
    fore, back, pair = reciprocal_for(path, hs, inst, tgt, tgt, inst, 0.2)
    sights = [{"zenith": z, "instrument": i, "target": t} for z, i, t in zip(back, tgt, inst)]
    every = {**connected, "heights": dict(connected["heights"], zeniths=fore, back=sights)}
    # The middle leg one way with the project's k (its angle the one that k gives); the last sighted back to a target
    # 0.2 m higher at its station (not one chord: no pair's k, the mean still right).
    one_way = zeniths_for(path, hs, inst, tgt)
    higher = [inst[0], inst[1], inst[2] + 0.2]
    _, back_h, pair_h = reciprocal_for(path, hs, inst, tgt, tgt, higher, 0.2)
    mixed = {**connected, "heights": dict(connected["heights"], zeniths=[fore[0], one_way[1], fore[2]],
                                          back=[sights[0], None, dict(sights[2], zenith=back_h[2], target=higher[2])])}
    zero = {"angleMisclosure": 0, "linearMisclosure": 0, "heightMisclosure": 0}
    points = [written("P101", p1, "Poligon noktası", 101.2), written("P102", p2, "Poligon noktası", 102.9)]
    assert all(abs(k - 0.2) < 2e-3 for k in pair) and pair_h[2] is None, (pair, pair_h)
    return [
        done("Poligon hesabı karşılıklı başucu açılarıyla: havanın k'sı 0,2, kotlar yine yolun kotları", every, points,
             "Poligon hesabı", misclosure=dict(zero, refractions=pair, refraction=measured(pair))),
        done("Poligon hesabı karşılıklı başucu açılarıyla: ortadaki kenar tek yönlü, sonuncunun işareti başka "
             "yükseklikte (k yok)", mixed, points, "Poligon hesabı",
             misclosure=dict(zero, refractions=[pair[0], None, None], refraction=measured([pair[0]]))),
        refused("Poligon hesabı karşılıklı: geri nişan sayısı uymuyor",
                {**every, "heights": dict(every["heights"], back=sights[:2])}, "survey_refused",
                "3 kenarlı bu poligonda geri nişanlar 3 kenar için olmalı, 2 verildi.", "work"),
        refused("Poligon hesabı karşılıklı: geri başucu açısı 0 ile 200 grad arasında değil",
                {**every, "heights": dict(every["heights"], back=[dict(sights[0], zenith=200.0)] + sights[1:])},
                "survey_refused",
                "1. kenarın geri başucu açısı 0 ile 200 grad arasında olmalı (yatay nişan 100 grad).", "work"),
        refused("Poligon hesabı karşılıklı: geri başucu açısı sonlu değil", every, "not_finite",
                "Geri başucu açısı sonlu bir sayı değil (NaN ya da sonsuz). Sonlu bir sayı verin.",
                "work.heights.back[0].zenith", non_finite={"work.heights.back[0].zenith": "NaN"}),
    ]


def traverse_cases():
    A, Rp, E, F = KNOWN["A"], KNOWN["R"], KNOWN["E"], KNOWN["F"]
    p1, p2 = (90, 40), (190, 70)
    ang, ln = traverse_obs(A, Rp, [A, p1, p2, E], fore=F)
    connected = {"kind": "traverse", "shape": "connected", "start": named("A"), "back": named("R"), "end": named("E"),
                 "fore": named("F"), "angles": ang, "distances": ln, "names": ["P101", "P102"]}
    q1, q2, q3 = (80, -60), (160, 10), (90, 90)
    cang, cln = traverse_obs(A, Rp, [A, q1, q2, q3, A], fore=Rp)
    closed = {"kind": "traverse", "shape": "closed", "start": named("A"), "back": named("R"), "angles": cang,
              "distances": cln, "names": ["K1", "K2", "K3"]}
    o1, o2 = (-50, 40), (-120, 30)
    oang, oln = traverse_obs(A, Rp, [A, o1, o2])
    opened = {"kind": "traverse", "shape": "open", "start": named("A"), "back": named("R"), "angles": oang,
              "distances": oln}
    dang, dln = traverse_obs(A, Rp, [A, p1, p2, E], fore=F, unit="deg")
    deg = {**connected, "angles": dang, "distances": dln}
    unoriented = {k: v for k, v in connected.items() if k != "fore"}
    unoriented["angles"] = ang[:-1]
    zero = {"angleMisclosure": 0, "linearMisclosure": 0}
    return [
        done("Poligon hesabı: bağlı, iki uçta yöneltilmiş", connected,
             [written("P101", p1, "Poligon noktası"), written("P102", p2, "Poligon noktası")], "Poligon hesabı",
             misclosure=zero),
        done("Poligon hesabı: kapalı, başlangıca dönüyor", closed,
             [written("K1", q1, "Poligon noktası"), written("K2", q2, "Poligon noktası"),
              written("K3", q3, "Poligon noktası")], "Poligon hesabı", misclosure=zero),
        done("Poligon hesabı: açık, adsız noktalar P1, P2", opened,
             [written("P1", o1, "Poligon noktası"), written("P2", o2, "Poligon noktası")], "Poligon hesabı"),
        done("Poligon hesabı: derecede", deg,
             [written("P101", p1, "Poligon noktası"), written("P102", p2, "Poligon noktası")], "Poligon hesabı",
             extra={"unit": "deg"}, misclosure=zero),
        done("Poligon hesabı: bitişte yöneltmesiz", unoriented,
             [written("P101", p1, "Poligon noktası"), written("P102", p2, "Poligon noktası")], "Poligon hesabı",
             misclosure={"linearMisclosure": 0}),
        done("Poligon hesabı: bilinen noktalar koordinatla", {**connected, "start": at(A), "back": at(Rp),
                                                              "end": at(E), "fore": at(F)},
             [written("P101", p1, "Poligon noktası"), written("P102", p2, "Poligon noktası")], "Poligon hesabı",
             misclosure=zero),
        refused("Poligon hesabı: olmayan nokta", {**connected, "start": named("Z9")}, "point_not_found",
                "“Z9” adlı nokta çizimde yok. Adını denetleyin ya da koordinatlarını verin.", "work.start.name"),
        refused("Poligon hesabı: bağlı poligonun bitişi yok", {k: v for k, v in connected.items() if k != "end"},
                "survey_refused", "Bağlı poligonun bitiş noktasını verin.", "work.end"),
        refused("Poligon hesabı: açı sayısı uymuyor", {**connected, "angles": ang[:2]}, "survey_refused",
                "3 kenarlı bu poligonda 4 kırılma açısı olmalı, 2 verildi.", "work"),
        refused("Poligon hesabı: kenar sıfır", {**opened, "distances": [oln[0], 0]}, "survey_refused",
                "2. kenarın uzunluğu sıfırdan büyük olmalı.", "work"),
        refused("Poligon hesabı: başlangıç ve bakılan aynı", {**opened, "back": named("a")}, "survey_refused",
                "Başlangıç noktası ile başlangıçta bakılan nokta aynı yerde; doğrultu tanımsız.", "work"),
        refused("Poligon hesabı: açı sonlu değil", connected, "not_finite",
                "Açı sonlu bir sayı değil (NaN ya da sonsuz). Sonlu bir sayı verin.", "work.angles[1]",
                non_finite={"work.angles[1]": "NaN"}),
        refused("Poligon hesabı: kilitli katmana yazılmaz", connected, "layer_locked",
                "“Kilitli katman” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı "
                "etkinleştirin.", "layerId", extra={"layerId": "kilitli"}),
    ]


# ── Kutupsal alım ────────────────────────────────────────────────────────────────────────────────────────────────


def polar_cases():
    A, Rp = KNOWN["A"], KNOWN["R"]
    t1, t2, t3 = (40, 30), (-25, 60), (70, -45)
    back_reading = 50.0

    def reading(t):
        return turn_of(bearing(A, t) - bearing(A, Rp) + back_reading)

    shots = [{"name": n, "reading": reading(t), "distance": dist(A, t)} for n, t in (("T1", t1), ("T2", t2), ("T3", t3))]
    work = {"kind": "polar", "station": named("A"), "back": named("R"), "backReading": back_reading, "shots": shots}
    # A shot with a zenith angle: slope length s and z chosen, the point where its horizontal length puts it.
    z_g, slope = 98.0, 60.0
    z = math.radians(z_g * 0.9)
    horizontal = slope * math.sin(z)
    u = math.atan2(t1[0] - A[0], t1[1] - A[1])
    tz = (A[0] + horizontal * math.sin(u), A[1] + horizontal * math.cos(u))
    station_z, i_h, t_h = 100.0, 1.5, 1.8
    dz = slope * math.cos(z) + (1 - K) * horizontal ** 2 / (2 * R) + i_h - t_h
    zwork = {"kind": "polar", "station": named("A"), "back": named("R"), "backReading": back_reading,
             "stationZ": station_z, "instrumentHeight": i_h,
             "shots": [{"name": "H1", "reading": reading(t1), "distance": slope, "zenith": z_g, "targetHeight": t_h}]}
    return [
        done("Kutupsal alım: üç nokta, bakılan noktada 50g okuma", work,
             [written("T1", t1, "Alım noktası"), written("T2", t2, "Alım noktası"), written("T3", t3, "Alım noktası")],
             "Kutupsal alım"),
        done("Kutupsal alım: başucu açısıyla eğik uzunluk ve kot", zwork,
             [written("H1", tz, "Alım noktası", z=station_z + dz)], "Kutupsal alım"),
        refused("Kutupsal alım: alım yok", {**work, "shots": []}, "survey_refused", "En az bir alım verin.",
                "work.shots"),
        refused("Kutupsal alım: uzunluk sıfır", {**work, "shots": [{"name": "T1", "reading": 10, "distance": 0}]},
                "survey_refused", "1. noktanın uzunluğu sıfırdan büyük olmalı.", "work"),
        refused("Kutupsal alım: olmayan bakılan nokta", {**work, "back": named("Yok")}, "point_not_found",
                "“Yok” adlı nokta çizimde yok. Adını denetleyin ya da koordinatlarını verin.", "work.back.name"),
    ]


# ── Kestirmeler ──────────────────────────────────────────────────────────────────────────────────────────────────


def intersection_cases():
    A, B, C = KNOWN["A"], KNOWN["B"], KNOWN["C"]
    P = (110, -70)  # right of A → B
    alpha = turn_of(bearing(A, P) - bearing(A, B))
    beta = turn_of(bearing(B, A) - bearing(B, P))
    Q = (60, 80)
    ra = turn_of(bearing(Q, B) - bearing(Q, A))
    rb = turn_of(bearing(Q, C) - bearing(Q, B))
    return [
        done("Önden kestirme: A ve B'den", {"kind": "forward", "a": named("A"), "b": named("B"), "alpha": alpha,
                                             "beta": beta, "name": "Ö1"},
             [written("Ö1", P, "Kestirme noktası")], "Önden kestirme"),
        done("Geriden kestirme: üç bilinen noktadan", {"kind": "resection", "a": named("A"), "b": named("B"),
                                                         "c": named("C"), "alpha": ra, "beta": rb, "name": "G1"},
             [written("G1", Q, "Kestirme noktası")], "Geriden kestirme"),
        refused("Önden kestirme: açılar üçgen kurmuyor", {"kind": "forward", "a": named("A"), "b": named("B"),
                                                          "alpha": 150, "beta": 100, "name": "Ö2"}, "survey_refused",
                "Açılar üçgen kurmuyor: ikisi de sıfırdan büyük, toplamları yarım turdan küçük olmalı.", "work"),
        refused("Geriden kestirme: noktalar aynı doğrultuda", {"kind": "resection", "a": named("A"), "b": named("B"),
                                                               "c": named("C"), "alpha": 0, "beta": rb, "name": "G2"},
                "survey_refused", "Açılar sıfır ya da yarım tur olamaz: noktalar aynı doğrultuda görünüyor.", "work"),
    ]


def general_cases():
    A = KNOWN["A"]
    fw = {"kind": "forward", "a": named("A"), "b": named("B"), "alpha": 50, "beta": 50, "name": "Ö5"}
    hidden = done("Gizli katmana uyarıyla", {**fw, "name": "Ö6"}, [], "Önden kestirme")
    hidden["steps"][0]["input"]["layerId"] = "gizli"
    hidden["steps"][0]["result"]["output"] = "$any"
    hidden["steps"][0]["result"]["warnings"] = [
        {"code": "layer_hidden", "message": "“Gizli katman” katmanı gizli; çizilen nesne görünmeyecek.", "path": "layerId"}]
    hidden["steps"][0]["expect"] = {"dirty": True}
    return [
        hidden,
        refused("Olmayan katman", fw, "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId",
                extra={"layerId": "yok"}),
        refused("Katman değil grup", fw, "not_a_layer",
                "“Pafta” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId",
                extra={"layerId": "pafta"}),
        refused("Sürüm yazısı geçersiz", fw, "invalid_revision",
                "Beklenen sürüm “012” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden "
                "ya da komutun planından alın.", "expectedRevision", extra={"expectedRevision": "012"}),
        {"name": "Sürüm değiştiyse hiçbir şey yazılmaz", "steps": [
            {"op": "captureRevision", "as": "base"},
            {"op": "execute", "input": {"layerId": "yapi", "work": fw},
             "result": {"status": "completed", "output": "$any", "warnings": []}},
            {"op": "execute", "input": {"layerId": "yapi", "work": {**fw, "name": "Ö7"}, "expectedRevision": "$base"},
             "result": {"status": "conflict", "error": {
                 "code": "revision_conflict",
                 "message": "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin "
                            "şimdiki hâline göre yeniden hazırlayın.",
                 "path": "expectedRevision", "revision": "$current"}},
             "expect": {"revision": "same"}}]},
        refused("Bilinen nokta sonlu değil", {"kind": "forward", "a": at(A), "b": named("B"), "alpha": 50, "beta": 50,
                                              "name": "Ö3"}, "not_finite",
                "Bilinen noktanın doğu (Y) değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir "
                "sayıyla verin.", "work.a.at.x", non_finite={"work.a.at.x": "NaN"}),
        {"name": "Plan: yazılmaz", "steps": [
            {"op": "plan", "input": {"layerId": "yapi", "work": {"kind": "forward", "a": named("A"), "b": named("B"),
                                                                  "alpha": 50, "beta": 50, "name": "Ö4"}},
             "result": {"status": "completed", "output": "$any", "warnings": []}, "expect": UNCHANGED}]},
    ]


def build():
    cases = traverse_cases() + heights_cases() + polar_cases() + intersection_cases() + general_cases()
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.survey.points", "commandVersion": 1,
            "title": "Ölçme hesabı",
            "note": "Written by scripts/fixtures/survey_points_cases.py from the windows' conventions (docs/adr/0622 §9, "
                    "0070, 0071); do not edit by hand.",
            "setup": SETUP, "cases": cases}


def main():
    text = json.dumps(xyz_wire.wire(build()), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv:
        if not FILE.exists() or FILE.read_text(encoding="utf-8") != text:
            print("cad.survey.points durumları güncel değil; betiği --check'siz çalıştırın.")
            sys.exit(1)
        print(f"cad.survey.points durumları güncel: {len(build()['cases'])} durum.")
        return
    FILE.write_text(text, encoding="utf-8")
    print(f"yazıldı: {FILE.relative_to(ROOT)} ({len(build()['cases'])} durum)")


if __name__ == "__main__":
    main()
