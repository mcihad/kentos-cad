"""The shared cases of cad.sheets.permit (Ruhsat takımı, docs/adr/8037).

    python3 scripts/fixtures/sheets_permit_cases.py           # writes the file
    python3 scripts/fixtures/sheets_permit_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.sheets.permit.json. The checks, their order, codes, paths and messages are written here
by hand from the ADR and the command's contract. What the set makes is worked out here without KentOS code, from the
rules of docs/adr/8037, 8038 and 8039 §6:

- the drawing: storeys Zemin kat (±0.00) and 1. kat (+3.00), a closed rectangular wall 0.20 m thick on each; a wall's
  box is its faces' (its axis 0.10 m out each side);
- the sheets: Proje bilgileri, Vaziyet planı, each storey's plan with a drawing from the lowest up (“<storey> planı”; a
  tadilat set's three each: mevcut durum, tadilat projesi, yeni durum), the lists that are sheets of their own (Mahal
  listesi), Mimari hesap raporu when there are calculation tables beside the lists;
- the numbers: the phase's code (ÖP for Ön proje, UP otherwise) and two digits from 01, a number a sheet has skipped;
  each id “ruhsat-” and the number folded (Ö → O) in lower case;
- the paper: the smallest landscape A paper (A3 420 × 297 … A0 1189 × 841 mm) whose viewport room (230 mm less wide, 40 mm
  less high) holds the storeys' plans together at the phase's scale (1/100, Uygulama 1/50) and the site plan (the ground
  storey's drawing with the parcel) at 1/500 with a tenth to spare, else at 1/1000; every sheet on it but a list's;
- the calculation tables (docs/adr/8037 §3): Mahal listesi and Metrekare cetveli with rooms, Emsal ve TAKS with a
  zoning, each made (none is in the drawing) as one new object; their sizes are the fonts' and are not read here, a
  list sheet's paper with them (`$any`), small tables fit the set's paper;
- the künye: the particulars without a default (docs/adr/8037), less those given and the work's name when the drawing
  has a name; a value given empty clears a default.

`--check` rebuilds the file in memory and compares it with the one on disk.
"""
import copy
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True  # no __pycache__ in the tree
from affine_reference import assert_no_negative_zero  # noqa: E402  (beside this file)

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"
COMMAND = "cad.sheets.permit"
STEP = "Ruhsat takımı"
LEVELS = [{"id": "zemin", "name": "Zemin kat", "elevation": 0.0, "height": 3.0},
          {"id": "kat-1", "name": "1. kat", "elevation": 3.0, "height": 3.0}]
HALF = 0.1  # half a wall's thickness
PAPERS = [("a3", 420.0, 297.0), ("a2", 594.0, 420.0), ("a1", 841.0, 594.0), ("a0", 1189.0, 841.0)]
# The particulars without a default, by name and label, in the künye's order (docs/adr/8037).
REQUIRED = [("proje_adi", "İşin adı"), ("yapi_sahibi", "Yapı sahibi"), ("il", "İl"), ("ilce", "İlçe"),
            ("mahalle", "Mahalle"), ("ada", "Ada"), ("parsel", "Parsel"), ("tasiyici_sistem", "Taşıyıcı sistem"),
            ("mimar", "Mimar (müellif) adı soyadı"), ("sicil_no", "Mimarlar Odası sicil no"),
            ("btb_no", "Büro tescil belgesi (BTB) no"), ("buro_adres", "Büronun adresi")]
# The particulars with a default the cases clear, by name, label and their place among the künye's.
DEFAULTED = {"bina_kodu": ("Bina kodu (tek binada 00)", "buro_adres")}
style = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}


def P(x, y):
    return {"x": float(x), "y": float(y)}


def uid(i):
    return "0192f5a1-8037-7000-8000-%012x" % i


def layer(i, name, locked=False):
    return {"id": i, "name": name, "type": "layer", "visible": True, "locked": locked, "expanded": True,
            "style": style, "children": []}


def rect(x0, y0, x1, y1):
    return [P(x0, y0), P(x1, y0), P(x1, y1), P(x0, y1)]


def wall(level, w, h, phase=None):
    arch = {"level": level}
    if phase:
        arch["phase"] = phase
    return {"kind": "wall", "layerId": "mimari", "attrs": {}, "pts": rect(0, 0, w, h), "width": 2 * HALF,
            "justify": "center", "closed": True, "arch": arch}


def setup(objects=None, levels=True, name="Ruhsat", arch=None, variables=None, w=10.0, h=8.0, locked=False):
    if objects is None:
        objects = [wall("zemin", w, h), wall("kat-1", w, h)]
    ents = [{"id": i + 1, **o} for i, o in enumerate(objects)]
    settings = {"srid": 0, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                "plotScale": 100, "workspace": "cad", "cadWork": "architecture"}
    if levels:
        settings["arch"] = {"levels": copy.deepcopy(LEVELS), **(arch or {})}
    if variables:
        settings["variables"] = variables
    return {"format": "kentos.document", "version": 2, "name": name, "settings": settings,
            "origin": {"x": 0, "y": 0}, "layers": [layer("mimari", "Mimari", locked)], "activeLayer": "mimari",
            "entities": ents, "uids": [uid(e["id"]) for e in ents], "styles": {"items": [], "categories": []}}


def box_of(o):
    pts = o["pts"] if "pts" in o else [q for part in o["parts"] for q in part["outer"]["pts"]]
    xs = [p["x"] for p in pts]
    ys = [p["y"] for p in pts]
    pad = HALF if o["kind"] == "wall" else 0.0
    return (min(xs) - pad, min(ys) - pad, max(xs) + pad, max(ys) + pad)


def union(boxes):
    boxes = list(boxes)
    return (min(b[0] for b in boxes), min(b[1] for b in boxes), max(b[2] for b in boxes), max(b[3] for b in boxes))


def on_paper(b, scale):
    return ((b[2] - b[0]) * 1000.0 / scale, (b[3] - b[1]) * 1000.0 / scale)


def fits(paper, sizes):
    _, w, h = paper
    return all(s[0] * 1.1 <= w - 230.0 and s[1] * 1.1 <= h - 40.0 for s in sizes)


def paper_of(plans, site, scale):
    for site_scale in (500, 1000):
        sizes = [on_paper(plans, scale), on_paper(site, site_scale)]
        for p in PAPERS:
            if fits(p, sizes):
                return p, site_scale
    return None, None


def fold(text):
    return text.translate(str.maketrans("ÇĞİÖŞÜ", "CGIOSU")).upper()


def missing(values=None, name="Ruhsat"):
    """The labels of the particulars left without a value, in the künye's order."""
    values = values or {}
    out = []
    for n, label in REQUIRED:
        if n == "proje_adi" and name.strip():
            continue
        if values.get(n, "").strip():
            continue
        out.append(label)
        for cleared, (lab, after) in DEFAULTED.items():
            if after == n and cleared in values and not values[cleared].strip():
                out.append(lab)
    return out


def the_set(s, inp, used=(), renovation=False, tables=(), lists=()):
    """What the set of `inp` on drawing `s` makes: (output without its created ids, the book's new sheets)."""
    phase = inp.get("phase", "permit")
    scale = 50 if phase == "application" else 100
    code = "ÖP" if phase == "preliminary" else "UP"
    by_level = {}
    for o in s["entities"]:
        lv = o.get("arch", {}).get("level")
        if lv:
            by_level.setdefault(lv, []).append(box_of(o))
    storeys = [l for l in sorted(s["settings"]["arch"]["levels"], key=lambda l: l["elevation"]) if l["id"] in by_level]
    boxes = {l["id"]: union(by_level[l["id"]]) for l in storeys}
    plans = union(boxes.values())
    ground = next(l for l in storeys if l["elevation"] > -1e-6)
    site = boxes[ground["id"]]
    parcel = s["settings"]["arch"].get("site", {}).get("parcel")
    if parcel:
        o = s["entities"][s["uids"].index(parcel)]
        site = union([site, box_of(o)])
    paper, site_scale = paper_of(plans, site, scale)
    titles = ["Proje bilgileri", "Vaziyet planı"]
    for l in storeys:
        if renovation:
            titles += [f"{l['name']} planı ({w})" for w in ("mevcut durum", "tadilat projesi", "yeni durum")]
        else:
            titles.append(f"{l['name']} planı")
    titles += list(lists)
    if [t for t in tables if t not in lists]:
        titles.append("Mimari hesap raporu")
    taken = {fold(n) for n in used}
    sheets, book, n = [], [], 1
    for t in titles:
        while True:
            number = f"{code}-{n:02d}"
            n += 1
            if fold(number) not in taken:
                taken.add(fold(number))
                break
        sid = "ruhsat-" + fold(number).lower()
        sheets.append({"id": sid, "number": number, "title": t})
        own = t in lists
        book.append({"drawingInfo": "$any", "height": "$any" if own else paper[2], "id": sid, "items": "$any",
                     "viewports": "$any", "name": f"{number} {t}", "width": "$any" if own else paper[1]})
    values = {v["name"]: v["text"] for v in inp.get("values", [])}
    out = {"paper": paper[0], "scale": scale, "siteScale": site_scale, "sheets": sheets}
    if tables:
        out["tables"] = [{"name": t, "made": True} for t in tables]
    gone = missing(values, s["name"])
    if gone:
        out["missing"] = gone
    return out, book


def ids_of(s):
    return [e["id"] for e in s["entities"]]


def made(name, inp, s=None, tables=(), lists=(), renovation=False):
    s = s or setup()
    ids = ids_of(s)
    out, book = the_set(s, inp, renovation=renovation, tables=tables, lists=lists)
    new = list(range(len(ids) + 1, len(ids) + 1 + len(tables)))
    if new:
        out["created"] = ["$uidOf:%d" % i for i in new]
    out["revision"] = "$current"
    out = {k: out[k] for k in ("paper", "scale", "siteScale", "sheets", "tables", "created", "missing", "revision")
           if k in out}
    return {"name": name, "setup": s, "steps": [
        {"op": "execute", "input": inp, "result": {"status": "completed", "output": out, "warnings": []},
         "expect": {"ids": ids + new, "sheets": book, "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "sheets": []}}]}


def planned(name, inp, s=None, tables=(), lists=()):
    s = s or setup()
    out, _ = the_set(s, inp, tables=tables, lists=lists)
    out["revision"] = "$current"
    out = {k: out[k] for k in ("paper", "scale", "siteScale", "sheets", "tables", "missing", "revision") if k in out}
    return {"name": name, "setup": s, "steps": [
        {"op": "plan", "input": inp, "result": {"status": "completed", "output": out, "warnings": []},
         "expect": {"ids": ids_of(s), "sheets": [], "canUndo": False, "dirty": False, "revision": "same"}}]}


def refused(name, inp, code, message, path, s=None):
    s = s or setup()
    e = {"code": code, "message": message}
    if path is not None:
        e["path"] = path
    return {"name": name, "setup": s, "steps": [
        {"op": "execute", "input": inp, "result": {"status": "failed", "error": e},
         "expect": {"ids": ids_of(s), "sheets": [], "canUndo": False, "dirty": False, "revision": "same"}}]}


CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."
INVALID_REVISION = "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın."
ROOM = {"kind": "space", "layerId": "mimari", "attrs": {}, "name": "Salon", "arch": {"level": "zemin"},
        "parts": [{"outer": {"pts": rect(HALF, HALF, 10 - HALF, 8 - HALF)}}]}
PARCEL_LARGE = {"kind": "polygon", "layerId": "mimari", "attrs": {}, "pts": rect(-100, -100, 100, 50)}
PARCEL_HUGE = {"kind": "polygon", "layerId": "mimari", "attrs": {}, "pts": rect(-200, -150, 250, 150)}


def second_run():
    """The set made twice: the second's numbers go on from the first's last."""
    s = setup()
    first, book1 = the_set(s, {})
    second, book2 = the_set(s, {}, used=[x["number"] for x in first["sheets"]])
    second["revision"] = "$current"
    second = {k: second[k] for k in ("paper", "scale", "siteScale", "sheets", "missing", "revision")}
    return {"name": "İkinci takımın numaraları birincininkilerden sonra (UP-05 …)", "setup": s, "steps": [
        {"op": "execute", "input": {}, "result": "$any"},
        {"op": "execute", "input": {}, "result": {"status": "completed", "output": second, "warnings": []},
         "expect": {"ids": ids_of(s), "sheets": book1 + book2}}]}


def cases():
    base, _ = the_set(setup(), {})
    assert base["paper"] == "a3" and base["siteScale"] == 500 and len(base["sheets"]) == 4, base
    big = setup([wall("zemin", 10, 8), wall("kat-1", 10, 8), PARCEL_HUGE], arch={"site": {"parcel": uid(3)}})
    assert the_set(big, {})[0]["siteScale"] == 1000
    user = [{"name": "musteri", "label": "Müşteri", "kind": "text", "value": "—"}]
    inner = {k: v for k, v in wall("zemin", 4, 8, phase="new").items() if k != "closed"}
    tadilat = setup([wall("zemin", 10, 8), {**inner, "pts": [P(4, 0), P(4, 8)]}, wall("kat-1", 10, 8)])
    return [
        made("İki katlı yapının ruhsat takımı: dört pafta A3'te, adım “Ruhsat takımı”", {}),
        made("Künyenin verilen bilgileri eksiklerden düşer", {"values": [{"name": "ada", "text": "112"},
                                                                         {"name": "parsel", "text": "7"}]}),
        made("Boş verilen bilgi öntanımlısını siler: bina kodu eksik", {"values": [{"name": "bina_kodu",
                                                                                   "text": ""}]}),
        made("Adsız çizimde işin adı eksik", {}, s=setup(name="")),
        made("Çizimin kendi değişkeni yazılır", {"values": [{"name": "musteri", "text": "Deniz Yapı"}]},
             s=setup(variables=user)),
        made("Ön proje: ÖP-01 …, kimlikler ruhsat-op-01 …", {"phase": "preliminary"}),
        made("Uygulama: planlar 1/50, A2", {"phase": "application"}),
        made("30 m'lik yapının planları 1/100'de A2'ye", {}, s=setup(w=30.0)),
        made("Parselle vaziyet planı 1/500'de A1'e", {},
             s=setup([wall("zemin", 10, 8), wall("kat-1", 10, 8), PARCEL_LARGE], arch={"site": {"parcel": uid(3)}})),
        made("A0'a 1/500'de sığmayan parselin vaziyet planı 1/1000'de", {}, s=big),
        made("Mahalli çizimde Mahal listesi kendi paftasında, Metrekare cetveli hesap raporunda", {},
             s=setup([wall("zemin", 10, 8), wall("kat-1", 10, 8), ROOM]),
             tables=("Mahal listesi", "Metrekare cetveli"), lists=("Mahal listesi",)),
        made("İmar durumuyla Emsal ve TAKS tablosu ve hesap raporu", {},
             s=setup(arch={"zoning": {"parcelArea": 600.0, "far": 1.5, "coverage": 0.4}}),
             tables=("Emsal ve TAKS",)),
        made("Tadilat takımı: her katın üç planı", {"renovation": True}, s=tadilat, renovation=True),
        second_run(),
        planned("Plan: kâğıt, ölçekler, paftalar ve eksik künye; hiçbir şey yazılmaz", {}),
        planned("Plan: kurulacak hesap tabloları", {}, s=setup([wall("zemin", 10, 8), wall("kat-1", 10, 8), ROOM]),
                tables=("Mahal listesi", "Metrekare cetveli"), lists=("Mahal listesi",)),
        refused("Beklenen sürüm sayı değil", {"expectedRevision": "on iki"}, "invalid_revision", INVALID_REVISION,
                "expectedRevision"),
        {"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "setup": setup(), "steps": [
            {"op": "captureRevision", "as": "old"},
            {"op": "execute", "input": {}, "result": "$any"},
            {"op": "execute", "input": {"expectedRevision": "$old"},
             "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT,
                                                        "path": "expectedRevision", "revision": "$current"}}}]},
        refused("Künyede ve çizimde olmayan değişken", {"values": [{"name": "yok_boyle", "text": "x"}]},
                "invalid_input", "“yok_boyle” künyenin bir bilgisi ya da çizimin bir değişkeni değil; künyenin "
                "bilgilerinden birinin adını verin (proje_adi, ada, parsel …).", "values[0].name"),
        refused("Tadilatı olmayan çizimde tadilat takımı", {"renovation": True}, "invalid_input",
                "Çizimde tadilat yok: duran bir duvar ve kaldırılan ya da eklenen bir duvar, kapı ya da pencere "
                "gerekir. Takımı tadilatsız kurun.", "renovation"),
        refused("Bina programında olmayan bina", {"building": "b-yok"}, "building_not_found",
                "Bina programında “b-yok” kimlikli bina yok. Var olan bir binanın kimliğini verin.", "building"),
        refused("Projede kat yok", {}, "level_not_found",
                "Projede kat yok; ruhsat takımı için Mimari ayarları'nda kat ekleyin.", None,
                s=setup(levels=False)),
        refused("Katlarda çizim yok", {}, "permit_set_empty",
                "Katlarda çizim yok; ruhsat takımının planları boş kalırdı.", None,
                s=setup([{"kind": "line", "layerId": "mimari", "attrs": {}, "a": P(0, 0), "b": P(5, 0)}])),
        refused("Tablolar kilitli etkin katmana yazılamaz: hiçbir şey yazılmaz", {}, "permit_tables_failed",
                "Ruhsat takımının hesap tabloları yazılamadı; hiçbir şey yazılmadı: “Mimari” katmanı kilitli. Kilidi "
                "Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.", None,
                s=setup([wall("zemin", 10, 8), wall("kat-1", 10, 8), ROOM], locked=True)),
        refused("100 m'lik yapının planları A0'a sığmaz", {}, "permit_set_too_large",
                "Planlar 1/100 ölçekte A0 kâğıda sığmıyor; takımı uygulama ölçeğinde parça parça kurun.", "phase",
                s=setup(w=100.0)),
    ]


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": COMMAND, "commandVersion": 1, "title": STEP,
            "note": "Written by scripts/fixtures/sheets_permit_cases.py from docs/adr/8037; do not edit by hand.",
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
