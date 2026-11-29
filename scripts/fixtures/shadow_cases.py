"""The shared cases of cad.arch.shadows (Gölge, docs/adr/8177 §3).

    python3 scripts/fixtures/shadow_cases.py           # writes the file
    python3 scripts/fixtures/shadow_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.arch.shadows.json. The checks, their order, codes, paths and messages are written here
by hand from the ADR; the layer's and the revision's are every create command's. What the command answers is worked
out here without KentOS code:

- the day: counted in a year of 365 days whose February's 29th is the 60th, as 1 March is (21 Haziran the 172nd);
- the sun (§3.1): NOAA's general solar position formulas, no refraction — the fractional year γ = 2π/365 (day − 1 +
  (hour − zone − 12)/24), the equation of time and the declination by their Fourier series, the true solar time
  hour·60 + eot + 4·longitude − 60·zone minutes, the hour angle from it; the direction towards the sun east, north and
  up from the latitude, the declination and the hour angle; the azimuth clockwise from true north, the elevation its
  angle over the horizon. No coordinate system and no north arrow: the plan's north is true north (said in `notes`);
- the building: one closed wall round a rectangle, 0.20 m wide, 3.00 m high from ±0.00, its outer faces a rectangle
  R (10.20 × 8.20 m). An hour's shadow (§3.2) is the wall swept down the sun's rays less the ground the building
  stands on, which is its whole outline (the room inside it too): R swept by the offset t = 3·(−x, −y)/up less R
  itself, one area of |tx|·8.20 + |ty|·10.20 m²;
- drawn: one hour, the area's hatch and its outline; several, each area's outline; and each hour's time. An hour
  whose sun is no more than 0.5° up is not drawn.

The sun's numbers and the areas come from cosines and sines: compared within 10⁻⁶.

`--check` rebuilds the file in memory and compares it with the one on disk.
"""
import json
import math
import sys
from pathlib import Path

sys.dont_write_bytecode = True  # no __pycache__ in the tree
from affine_reference import assert_no_negative_zero  # noqa: E402  (beside this file)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
COMMAND = "cad.arch.shadows"
STEP = "Gölge"
ATTR = "Gölge"
PLOT = 100
WITHIN = 1e-6
WALL_W, HEIGHT = 0.2, 3.0
AXIS_W, AXIS_H = 10.0, 8.0
OUT_W, OUT_H = AXIS_W + WALL_W, AXIS_H + WALL_W
SIVAS = (39.75, 37.02)
NORTH_NOTE = "kuzey oku yok, plan kuzeyi coğrafi kuzey sayıldı"
MONTH_DAYS = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
style = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}


def layer(i, name, visible=True, locked=False, kind="layer", children=()):
    return {"id": i, "name": name, "type": kind, "visible": visible, "locked": locked, "expanded": True, "style": style,
            "children": list(children)}


def P(x, y):
    return {"x": float(x), "y": float(y)}


def uid(i):
    return "0192f5a1-8177-7000-8000-%012x" % i


def day_of_year(day, month):
    before = sum(MONTH_DAYS[:month - 1]) + day
    return before - 1 if month >= 3 else before


def sun(lat, lon, zone, doy, hours):
    """(azimuth°, elevation°, east, north, up) by NOAA's general solar position formulas."""
    rad = math.pi / 180.0
    g = 2.0 * math.pi / 365.0 * (doy - 1.0 + (hours - zone - 12.0) / 24.0)
    eot = 229.18 * (0.000075 + 0.001868 * math.cos(g) - 0.032077 * math.sin(g) - 0.014615 * math.cos(2 * g)
                    - 0.040849 * math.sin(2 * g))
    decl = (0.006918 - 0.399912 * math.cos(g) + 0.070257 * math.sin(g) - 0.006758 * math.cos(2 * g)
            + 0.000907 * math.sin(2 * g) - 0.002697 * math.cos(3 * g) + 0.00148 * math.sin(3 * g))
    tst = hours * 60.0 + eot + 4.0 * lon - 60.0 * zone
    ha = (tst / 4.0 - 180.0) * rad
    phi = lat * rad
    east = -math.cos(decl) * math.sin(ha)
    north = math.sin(decl) * math.cos(phi) - math.cos(decl) * math.sin(phi) * math.cos(ha)
    up = math.sin(phi) * math.sin(decl) + math.cos(phi) * math.cos(decl) * math.cos(ha)
    azimuth = math.degrees(math.atan2(east, north)) % 360.0
    elevation = math.degrees(math.asin(max(-1.0, min(1.0, up))))
    return azimuth, elevation, east, north, up


def clock(hours):
    m = round(hours * 60)
    return "%02d:%02d" % ((m // 60) % 24, m % 60)


def hour_of(day, month, h, zone=3.0, place=SIVAS):
    az, el, e, n, up = sun(place[0], place[1], zone, day_of_year(day, month), h)
    out = {"time": clock(h), "azimuth": az, "elevation": el, "area": 0.0}
    if el > 0.5:
        tx, ty = HEIGHT * -e / up, HEIGHT * -n / up
        out["area"] = abs(tx) * OUT_H + abs(ty) * OUT_W
        out["drawn"] = True
    return out


def objects_drawn(hours):
    """How many objects a drawing of `hours` makes: an hour's area, filled when one hour is drawn, and its time."""
    drawn = [h for h in hours if h.get("drawn")]
    per_area = 2 if len(drawn) == 1 else 1
    return len(drawn) * (per_area + 1)


LEVELS = [{"id": "zemin", "name": "Zemin kat", "elevation": 0.0, "height": 3.0}]
WALL = {"kind": "wall", "layerId": "duvar", "attrs": {},
        "pts": [P(0, 0), P(AXIS_W, 0), P(AXIS_W, AXIS_H), P(0, AXIS_H)], "closed": True, "width": WALL_W,
        "justify": "center", "height": HEIGHT, "arch": {"level": "zemin"}}
OLD = [{"kind": "polyline", "layerId": "golge", "attrs": {ATTR: "12:00"}, "pts": [P(20, 0), P(25, 0), P(25, 3)],
        "closed": True},
       {"kind": "text", "layerId": "golge", "attrs": {ATTR: "12:00"}, "p": P(25, 3), "text": "12:00", "height": 0.25,
        "rotation": 0.0, "align": "bottomLeft"}]


def setup(objects, name="Gölge"):
    ents = [{"id": i + 1, **o} for i, o in enumerate(objects)]
    return {"format": "kentos.document", "version": 2, "name": name,
            "settings": {"srid": 0, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                         "plotScale": PLOT, "workspace": "cad", "cadWork": "architecture",
                         "arch": {"levels": LEVELS}},
            "origin": {"x": 0, "y": 0},
            "layers": [layer("duvar", "Duvar"), layer("golge", "Gölge"), layer("kilitli", "Kilitli", locked=True),
                       layer("gizli", "Gizli", visible=False),
                       layer("grup", "Grup", kind="group", children=[layer("alt", "Alt")])],
            "activeLayer": "golge", "entities": ents, "uids": [uid(e["id"]) for e in ents],
            "styles": {"items": [], "categories": []}}


SETUP = setup([WALL])
IDS = [1]
UNCHANGED = {"ids": IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."
INVALID_REVISION = "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın."
HIDDEN = "“Gizli” katmanı gizli; çizilen nesne görünmeyecek."


def inp(day=21, month=6, hours=(12.0,), layer_id="golge", place=SIVAS, **extra):
    out = {"layerId": layer_id, "day": day, "month": month, "hours": list(hours)}
    if place is not None:
        out["latitude"], out["longitude"] = place
    out.update(extra)
    return out


def completed(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def failed(code, message, path, status="failed"):
    e = {"code": code, "message": message}
    if path is not None:
        e["path"] = path
    return {"status": status, "error": e}


def refused(name, input_, code, message, path, setup_=None, non_finite=None, status="failed"):
    s = setup_ or SETUP
    step = {"op": "execute", "input": input_}
    if non_finite:
        step["nonFinite"] = non_finite
    step["result"] = failed(code, message, path, status)
    step["expect"] = {"ids": [e["id"] for e in s["entities"]], "canUndo": False, "dirty": False, "revision": "same"}
    case = {"name": name, "steps": [step]}
    if setup_ is not None:
        case["setup"] = setup_
    return case


def drawn(name, input_, hours, setup_=None, warnings=(), removed=()):
    s = setup_ or SETUP
    ids = [e["id"] for e in s["entities"]]
    n = objects_drawn(hours)
    first = len(ids) + 1
    new = list(range(first, first + n))
    output = {"hours": hours, "created": ["$uidOf:%d" % i for i in new]}
    if removed:
        output["removed"] = [uid(i) for i in removed]
    output["notes"] = [NORTH_NOTE]
    output["revision"] = "$current"
    case = {"name": name, "steps": [
        {"op": "execute", "input": input_, "within": WITHIN, "result": completed(output, warnings),
         "expect": {"ids": [i for i in ids if i not in removed] + new, "canUndo": True, "dirty": True,
                    "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True}}]}
    if setup_ is not None:
        case["setup"] = setup_
    return case


def cases():
    june = [hour_of(21, 6, 12.0)]
    december = [hour_of(21, 12, 12.0)]
    march_day = [hour_of(21, 3, float(h)) for h in range(9, 16)]
    zone2 = [hour_of(21, 6, 12.0, zone=2.0)]
    early = [hour_of(21, 12, 5.0), hour_of(21, 12, 12.0)]
    assert not early[0].get("drawn") and early[1].get("drawn")
    assert all(h.get("drawn") for h in june + december + march_day + zone2)
    old = setup([WALL] + OLD, "Eski gölgeli")
    locked_old = setup([WALL] + [{**o, "layerId": "kilitli"} for o in OLD], "Eski gölge kilitli katmanda")
    no_wall = setup([], "Duvarsız")
    out = [
        drawn("21 Haziran 12:00, Sivas: iki alan, taramalı ve çerçeveli; adım “Gölge”", inp(), june),
        drawn("21 Aralık 12:00: alçak güneş, uzun gölge", inp(month=12), december),
        drawn("21 Mart 09:00–15:00: her saatin alanları çerçeveli, saati ucunda", inp(month=3, hours=range(9, 16)),
              march_day),
        drawn("Saat dilimi UTC+2", inp(zone=2.0), zone2),
        drawn("Güneşin doğmadığı saat çizilmez, alanı 0", inp(month=12, hours=(5.0, 12.0)), early),
        drawn("Gizli katmana uyarıyla", inp(layer_id="gizli"), june,
              warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]),
        drawn("Grubun içindeki katmana", inp(layer_id="alt"), june),
        drawn("Eski gölgeler önce kaldırılır", inp(), june, setup_=old, removed=[2, 3]),
    ]
    out.append({"name": "Yeniden çizilince eskisinin yerini alır", "steps": [
        {"op": "execute", "input": inp(), "result": "$any"},
        {"op": "execute", "input": inp(month=12), "within": WITHIN, "result": "$any",
         "expect": {"ids": IDS + list(range(2 + objects_drawn(june), 2 + objects_drawn(june) + objects_drawn(december)))}},
        {"op": "undo", "returns": STEP, "expect": {"ids": IDS + list(range(2, 2 + objects_drawn(june)))}},
    ]})
    out.append({"name": "Plan: saatler, nesneler, kaldırılacak eski gölgeler ve notlar; hiçbir şey yazılmaz",
                "setup": old, "steps": [
                    {"op": "plan", "input": inp(), "within": WITHIN,
                     "result": completed({"hours": june, "objects": "$any", "removed": [uid(2), uid(3)],
                                          "notes": [NORTH_NOTE], "revision": "$current"}),
                     "expect": {"ids": [1, 2, 3], "canUndo": False, "dirty": False, "revision": "same"}}]})
    out += [
        refused("Saat sonlu değil", inp(hours=(12.0,)), "not_finite",
                "Saat sonlu bir sayı değil (NaN ya da sonsuz). Saati 0–24 arasında bir sayıyla verin.", "hours[0]",
                non_finite={"hours[0]": "NaN"}),
        refused("Saat dilimi sonlu değil", inp(zone=3.0), "not_finite",
                "Saat dilimi sonlu bir sayı değil (NaN ya da sonsuz). Sonlu bir sayı verin.", "zone",
                non_finite={"zone": "Infinity"}),
        refused("Ay 13", inp(month=13), "invalid_input", "Ay 1–12 arasında olmalı; 13 verildi.", "month"),
        refused("30 Şubat", inp(day=30, month=2), "invalid_input", "2. ayda 30 günü yok.", "day"),
        refused("Saat yok", inp(hours=()), "invalid_input", "Bir ile yirmi dört arasında saat verin; 0 verildi.",
                "hours"),
        refused("Saat 25", inp(hours=(25.0,)), "invalid_input", "Saat 0–24 arasında olmalı; 25 verildi.", "hours[0]"),
        refused("Saat dilimi +15", inp(zone=15.0), "invalid_input", "Saat dilimi −12 ile +14 arasında olmalı; 15 verildi.",
                "zone"),
        refused("Enlem 91°", inp(place=(91.0, 37.0)), "invalid_input", "Enlem ±90° içinde olmalı; 91 verildi.",
                "latitude"),
        refused("Enlem var, boylam yok", inp(place=None, latitude=39.75), "invalid_input",
                "Enlemle birlikte boylamı da verin.", "longitude"),
        refused("Koordinat sistemi yok, yer verilmedi", inp(place=None), "location_missing",
                "Projenin koordinat sistemi binayı yerleştirmiyor: binanın enlemini (latitude) ve boylamını "
                "(longitude) verin.", "latitude", status="needs_input"),
        refused("Duvar yok", inp(), "no_building",
                "Çizimde duvar yok: binanın yeri bilinmiyor. Önce binanın duvarlarını çizin.", None, setup_=no_wall),
        refused("Eski gölge kilitli katmanda: hiçbir şey kaldırılmaz, çizilmez", inp(), "layer_locked",
                "Eski gölge kilitli “Kilitli” katmanında; yerine yenisi çizilemez. Kilidi Katmanlar panelinden açın.",
                None, setup_=locked_old),
        refused("Güneş ufkun altında", inp(month=12, hours=(3.0,)), "no_shadow",
                "Güneş ufkun altında ya da binanın gölgesi yok: başka bir saat ya da gün seçin.", None),
        refused("Beklenen sürüm sayı değil", inp(expectedRevision="on iki"), "invalid_revision", INVALID_REVISION,
                "expectedRevision"),
        refused("Olmayan katman", inp(layer_id="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId"),
        refused("Grup katman değil", inp(layer_id="grup"), "not_a_layer",
                "“Grup” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId"),
        refused("Kilitli katman", inp(layer_id="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
                "layerId"),
        {"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "steps": [
            {"op": "captureRevision", "as": "old"},
            {"op": "execute", "input": inp(), "result": "$any"},
            {"op": "execute", "input": inp(expectedRevision="$old"),
             "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT,
                                                        "path": "expectedRevision", "revision": "$current"}}}]},
    ]
    return out


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": COMMAND, "commandVersion": 1, "title": STEP,
            "note": "Written by scripts/fixtures/shadow_cases.py from docs/adr/8177 §3; do not edit by hand.",
            "setup": SETUP, "cases": cases()}


def main() -> int:
    doc = build()
    assert_no_negative_zero(doc, COMMAND)
    text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
    path = OUT / f"{COMMAND}.json"
    if "--check" in sys.argv[1:]:
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            print(f"{path.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)",
                  file=sys.stderr)
            return 1
        print(f"{COMMAND} durumları güncel: {len(doc['cases'])} durum.")
        return 0
    path.write_text(text, encoding="utf-8")
    print(f"yazıldı: {path.relative_to(ROOT)} ({len(doc['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
