"""The shared cases of cad.site.set (Parsel, docs/adr/8032).

    python3 scripts/fixtures/site_set_cases.py           # writes the file
    python3 scripts/fixtures/site_set_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.site.set.json. The checks, their order, codes, paths and messages are written here by
hand from the ADR; the layer's and the revision's are every create command's. What the command reads of the parcel is
worked out here without KentOS code, from ADR 8032's rules, on a rectangular parcel and a rectangular footprint:

- the parcel: a 30 × 20 m area, its corners anticlockwise from its south-west one, so its edges run south, east, north,
  west; its area 600 m²;
- the storeys (23/1-d): the heights of the storeys at and over ±0.00 summed, over three, a remainder over 2.50 m one
  more;
- an edge's distance (PAİY 23): its own setback, else its kind's: 5 m on a road (front) or a public area, 3 m at the
  side and the back with 0.50 m for each storey past four;
- the footprint: the ground storey's room, 10 × 8 m; an edge's distance from it, its nearest point (a gap here);
- trees (23/6): one for each whole 30 m² of the parcel outside the footprint;
- the setback line: the parcel less the points nearer an edge than its distance; on a rectangle, the rectangle each
  edge moves in by its distance (its area here);
- drawn: the setback line (unless the site plan keeps one that stands), and with the marks a distance dimension for
  each edge the footprint stands apart from and ±0.00 in the footprint; no projection on one storey.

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
COMMAND = "cad.site.set"
STEP = "Parsel"
ATTR = "Vaziyet"
WITHIN = 1e-9
PARCEL = (0.0, 0.0, 30.0, 20.0)
ROOM = (5.0, 5.0, 15.0, 13.0)
style = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}


def layer(i, name, visible=True, locked=False, kind="layer", children=()):
    return {"id": i, "name": name, "type": kind, "visible": visible, "locked": locked, "expanded": True, "style": style,
            "children": list(children)}


def P(x, y):
    return {"x": float(x), "y": float(y)}


def uid(i):
    return "0192f5a1-8032-7000-8000-%012x" % i


def rect(b):
    x0, y0, x1, y1 = b
    return [P(x0, y0), P(x1, y0), P(x1, y1), P(x0, y1)]


def levels(storeys):
    return [{"id": "zemin" if i == 0 else f"k{i}", "name": "Zemin kat" if i == 0 else f"{i}. kat",
             "elevation": 3.0 * i, "height": 3.0} for i in range(storeys)]


def setup(extra=(), storeys=1, site=None, name="Parsel", parcel_closed=True):
    parcel = ({"kind": "polygon", "layerId": "parsel", "attrs": {}, "pts": rect(PARCEL)} if parcel_closed else
              {"kind": "polyline", "layerId": "parsel", "attrs": {}, "pts": rect(PARCEL)})
    room = {"kind": "space", "layerId": "mimari", "attrs": {}, "name": "Salon", "arch": {"level": "zemin"},
            "parts": [{"outer": {"pts": rect(ROOM)}}]}
    objects = [parcel, room] + list(extra)
    ents = [{"id": i + 1, **o} for i, o in enumerate(objects)]
    arch = {"levels": levels(storeys)}
    if site is not None:
        arch["site"] = site
    return {"format": "kentos.document", "version": 2, "name": name,
            "settings": {"srid": 0, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                         "plotScale": 100, "workspace": "cad", "cadWork": "architecture", "arch": arch},
            "origin": {"x": 0, "y": 0},
            "layers": [layer("parsel", "Parsel"), layer("mimari", "Mimari"), layer("vaziyet", "Vaziyet"),
                       layer("kilitli", "Kilitli", locked=True), layer("gizli", "Gizli", visible=False),
                       layer("grup", "Grup", kind="group", children=[layer("alt", "Alt")])],
            "activeLayer": "vaziyet", "entities": ents, "uids": [uid(e["id"]) for e in ents],
            "styles": {"items": [], "categories": []}}


def floors(storeys):
    total = 3.0 * storeys
    whole = math.floor(total / 3.0)
    return whole + (1 if total - 3.0 * whole > 2.5 else 0)


def read(kinds, storeys=1, setbacks=None):
    """What the command reads: (output fields without the drawn ids, the setback line's area)."""
    n = floors(storeys)
    x0, y0, x1, y1 = PARCEL
    rx0, ry0, rx1, ry1 = ROOM
    gaps = [ry0 - y0, x1 - rx1, y1 - ry1, rx0 - x0]
    edges, need = [], []
    for i in range(4):
        kind = kinds[i] if i < len(kinds) else "side"
        own = (setbacks or {}).get(i)
        if own is not None:
            required = own
        elif kind in ("front", "public"):
            required = 5.0
        else:
            required = 3.0 + 0.5 * max(0, n - 4)
        need.append(required)
        e = {"kind": kind, "required": required, "distance": gaps[i]}
        if gaps[i] + 1e-6 < required:
            e["short"] = True
        edges.append(e)
    area = (x1 - x0) * (y1 - y0)
    footprint = (rx1 - rx0) * (ry1 - ry0)
    w = (x1 - need[1]) - (x0 + need[3])
    h = (y1 - need[2]) - (y0 + need[0])
    envelope = w * h if w > 0 and h > 0 else None
    out = {"area": area, "floors": n, "footprint": footprint, "trees": math.floor((area - footprint) / 30.0),
           "edges": edges}
    return out, envelope


def edges_in(kinds, setbacks=None):
    out = []
    for i, k in enumerate(kinds):
        e = {}
        if k != "side":
            e["kind"] = k
        if setbacks and i in setbacks:
            e["setback"] = setbacks[i]
        out.append(e)
    return out


def inp(kinds=("front",), layer_id="vaziyet", setbacks=None, **extra):
    return {"parcel": uid(1), "edges": edges_in(kinds, setbacks), "layerId": layer_id, **extra}


def completed(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def failed(code, message, path):
    e = {"code": code, "message": message}
    if path is not None:
        e["path"] = path
    return {"status": "failed", "error": e}


def ids_of(s):
    return [e["id"] for e in s["entities"]]


def written(name, input_, kinds, s=None, storeys=1, setbacks=None, marks=True, envelope_kept=None, removed=(),
            warnings=()):
    s = s or setup(storeys=storeys)
    ids = ids_of(s)
    out, _ = read(kinds, storeys, setbacks)
    first = len(ids) + 1
    drawn = 0 if envelope_kept else 1
    gaps = sum(1 for e in out["edges"] if e["distance"] > 1e-6)
    if marks:
        drawn += gaps + 1  # the distance dimensions and ±0.00
    new = list(range(first, first + drawn))
    out["envelope"] = envelope_kept or "$uidOf:%d" % first
    out["created"] = ["$uidOf:%d" % i for i in new]
    if removed:
        out["removed"] = [uid(i) for i in removed]
    out["revision"] = "$current"
    case = {"name": name, "steps": [
        {"op": "execute", "input": input_, "within": WITHIN, "result": completed(out, warnings),
         "expect": {"ids": [i for i in ids if i not in removed] + new, "canUndo": True, "dirty": True,
                    "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids}}]}
    if s is not None:
        case["setup"] = s
    return case


def refused(name, input_, code, message, path, s=None, non_finite=None):
    s = s or setup()
    step = {"op": "execute", "input": input_}
    if non_finite:
        step["nonFinite"] = non_finite
    step["result"] = failed(code, message, path)
    step["expect"] = {"ids": ids_of(s), "canUndo": False, "dirty": False, "revision": "same"}
    return {"name": name, "setup": s, "steps": [step]}


CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."
INVALID_REVISION = "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın."
HIDDEN = "“Gizli” katmanı gizli; çizilen nesne görünmeyecek."
OLD = [{"kind": "polyline", "layerId": "vaziyet", "attrs": {ATTR: "Çıkma izdüşümü"}, "pts": rect((40, 0, 45, 5)),
        "closed": True}]
ENVELOPE = {"kind": "polyline", "layerId": "vaziyet", "attrs": {}, "pts": rect((3, 5, 27, 17)), "closed": True}


def cases():
    base, area = read(("front",))
    assert base["edges"][0] == {"kind": "front", "required": 5.0, "distance": 5.0} and area == 288.0, (base, area)
    assert base["trees"] == 17 and base["floors"] == 1
    five, area5 = read(("front",), storeys=5)
    assert five["floors"] == 5 and five["edges"][1]["required"] == 3.5 and area5 == 23.0 * 11.5
    old = setup(OLD, name="Eski işaretli")
    kept = setup([ENVELOPE], site={"parcel": uid(1), "envelope": uid(3)}, name="Sınırı duran")
    out = [
        written("Güney kenarı yol: sınır, dört bahçe mesafesi ve ±0,00; adım “Parsel”", inp(), ("front",)),
        written("Ölçüler kapalı: yalnız sınır", inp(marks=False), ("front",), marks=False),
        written("Kamusal alana komşu kuzey kenarı 5 m", inp(("front", "side", "public")), ("front", "side", "public")),
        written("Planın kendi mesafesi: güney 6 m, bina 5 m'de: dar", inp(setbacks={0: 6.0}), ("front",),
                setbacks={0: 6.0}),
        written("Beş katlı binada yan ve arka bahçe 3,50 m", inp(), ("front",), s=setup(storeys=5), storeys=5),
        written("Duran sınır korunur", inp(), ("front",), s=kept, envelope_kept=uid(3)),
        written("Eski vaziyet işaretleri önce kaldırılır", inp(), ("front",), s=old, removed=[3]),
        written("Gizli katmana uyarıyla", inp(layer_id="gizli"), ("front",),
                warnings=[{"code": "layer_hidden", "message": HIDDEN, "path": "layerId"}]),
        written("Grubun içindeki katmana", inp(layer_id="alt"), ("front",)),
        {"name": "Plan: parselin okunuşu, sınırın alanı, kaldırılacak eski işaretler; hiçbir şey yazılmaz", "setup": old,
         "steps": [{"op": "plan", "input": inp(), "within": WITHIN,
                    "result": completed({**base, "envelopeArea": area, "removed": [uid(3)], "revision": "$current"}),
                    "expect": {"ids": ids_of(old), "canUndo": False, "dirty": False, "revision": "same"}}]},
        {"name": "Plan: türü verilmeyen kenar yan bahçedir", "setup": setup(), "steps": [
            {"op": "plan", "input": inp(kinds=()), "within": WITHIN,
             "result": completed({**read(())[0], "envelopeArea": read(())[1], "revision": "$current"}),
             "expect": {"ids": [1, 2], "canUndo": False, "dirty": False, "revision": "same"}}]},
        refused("Kimlik geçersiz", {**inp(), "parcel": "parsel"}, "invalid_uid",
                "“parsel” geçerli bir nesne kimliği değil.", "parcel"),
        refused("Olmayan nesne", {**inp(), "parcel": uid(99)}, "entity_not_found",
                f"“{uid(99)}” kimlikli nesne çizimde yok.", "parcel"),
        refused("Açık çizgi parsel olmaz", inp(), "not_a_parcel",
                "Parsel kapalı bir çizgi ya da alan değil; parsel olacak kapalı çizgiyi ya da alanı verin.", "parcel",
                s=setup(parcel_closed=False, name="Açık çizgi")),
        refused("Mesafe sonlu değil", inp(setbacks={0: 5.0}), "not_finite",
                "Bahçe mesafesi sonlu bir sayı değil (NaN ya da sonsuz). Mesafeyi metre olarak sonlu bir sayıyla verin.",
                "edges[0].setback", non_finite={"edges[0].setback": "NaN"}),
        refused("Mesafe sıfırdan küçük", inp(setbacks={0: -1.0}), "invalid_input",
                "Bahçe mesafesi sıfırdan küçük olamaz; -1 verildi.", "edges[0].setback"),
        refused("Mesafeler yer bırakmıyor", inp(setbacks={0: 18.0}), "no_envelope",
                "Bahçe mesafeleri parselde yapılacak yer bırakmıyor: yaklaşma sınırı çizilemez. Mesafeleri ya da "
                "kenarların türlerini değiştirin.", None),
        refused("Eski işaret kilitli katmanda", inp(), "layer_locked",
                "Eski vaziyet ölçüleri kilitli “Kilitli” katmanında; yerine yenisi çizilemez. Kilidi Katmanlar "
                "panelinden açın.", None, s=setup([{**OLD[0], "layerId": "kilitli"}], name="Eski işaret kilitli")),
        refused("Beklenen sürüm sayı değil", inp(expectedRevision="on iki"), "invalid_revision", INVALID_REVISION,
                "expectedRevision"),
        refused("Olmayan katman", inp(layer_id="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "layerId"),
        refused("Grup katman değil", inp(layer_id="grup"), "not_a_layer",
                "“Grup” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.", "layerId"),
        refused("Kilitli katman", inp(layer_id="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
                "layerId"),
        {"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "setup": setup(), "steps": [
            {"op": "captureRevision", "as": "old"},
            {"op": "execute", "input": inp(), "result": "$any"},
            {"op": "execute", "input": inp(expectedRevision="$old"),
             "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT,
                                                        "path": "expectedRevision", "revision": "$current"}}}]},
    ]
    return out


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": COMMAND, "commandVersion": 1, "title": STEP,
            "note": "Written by scripts/fixtures/site_set_cases.py from docs/adr/8032; do not edit by hand.",
            "setup": setup(), "cases": cases()}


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
