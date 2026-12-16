#!/usr/bin/env python3
"""The shared cases of `cad.zoning.areas.assign` (Kullanım and Yapılaşma koşulu), docs/adr/9255 §12, without KentOS
code.

    python3 scripts/fixtures/zoning_areas_cases.py           # writes the file
    python3 scripts/fixtures/zoning_areas_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.areas.assign.json. The plan is zoning_roads_cases.py's: a 200 × 100 m boundary
at a large coordinate, one vehicle road 10 m wide down its middle, its two blocks; beside it a square decision area of
the profile's decision layer that is no part of a plan (a plan drawn before its roads). What the ADR says, by hand:

- A use is a code of the profile's list (catalog/v1/profiles/imar-plani.json, `plan-kullanim`), written in `Kullanim`;
  the object takes the use's area symbol at the plan's level (the boundary's `Seviye`): the project's kept choice for
  the level and use, else the table catalog/v1/profiles/imar-plani-semboller.json; none: no symbol and a warning.
  A use taken away (null) takes the symbol too.
- The conditions are written in Nizam, KatAdedi, Hmax, TAKS, KAKS, OnCekme, YanCekme and ArkaCekme as numbers write
  them (at most three decimals, no trailing zero; a setback may be 0); absent leaves a field, null takes it away. The step is “Kullanım” when a use is given, else
  “Yapılaşma koşulu”.
- With a sign layer a block given a condition takes the sign of each kind the conditions call for (Yerleşim for the
  order, storeys or front and side setbacks, TAKS/KAKS for either, Yençok for the height) when none of that kind is bound to it: a point on that
  layer saying the block's new values, bound to it, at its inner point (a square's centre) moved north by its kind's
  offset in the signs' 18 mm circle (18 m at 1/1000): Yerleşim 0.6, TAKS/KAKS −0.6, Yençok −2.2.
- A project whose use list lacks the use takes the profile's uses it lacks, in the profile's order.
"""

import copy
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402
import zoning_roads_cases as zr  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.areas.assign.json"
PROFILE = json.loads((ROOT / "catalog/v1/profiles/imar-plani.json").read_text("utf-8"))
SYMBOLS = json.loads((ROOT / "catalog/v1/profiles/imar-plani-semboller.json").read_text("utf-8"))
USES = next(d for d in PROFILE["domains"] if d["id"] == "plan-kullanim")["values"]
P = zr.P
H = zr.H
CIRCLE = 18.0  # the signs' circle, mm; at 1/1000 metres
OFFSETS = {"settlement": 0.6, "taksKaks": -0.6, "height": -2.2}
SIGN_SYMBOLS = {"settlement": "mpyy.uip.yapi-duzeni.kat-adedi", "taksKaks": "mpyy.uip.yapi-duzeni.taks-kaks",
                "height": "mpyy.uip.yapi-duzeni.bina-yuksekligi"}
STEP_USE = "Kullanım"
STEP_CONDITIONS = "Yapılaşma koşulu"


def symbol(level, code):
    lv = next(x for x in SYMBOLS["levels"] if x["level"] == level)
    return next((u["symbol"] for u in lv["uses"] if u["code"] == code), None)


# ── The drawing ───────────────────────────────────────────────────────────────────────────────────────────────


def layers():
    return zr.layers() + [zc.node("isaret", "İmar işaretleri")]


LEFT, RIGHT = zr.sides(10.0)
RIGHT_ATTRS = {"KararKimlik": "K2", "Kullanim": "konut", "Nizam": "A", "KatAdedi": "3", "TAKS": "0.3", "KAKS": "0.9"}


def square(eid, x0, y0, size, layer, attrs=None, part=None):
    e = {"kind": "polygon", "id": eid, "layerId": layer, "attrs": attrs or {},
         "pts": [P(x0, y0), P(x0 + size, y0), P(x0 + size, y0 + size), P(x0, y0 + size)]}
    if part:
        e["planPart"] = part
    return e


def objects(level="uip"):
    boundary = zr.boundary(1)
    boundary["attrs"]["Seviye"] = level
    return [
        boundary,
        zr.road_entity(2, [(100, 0), (100, H)], 10.0),
        zr.block(3, LEFT, {"KararKimlik": "K1"}),
        zr.block(4, RIGHT, dict(RIGHT_ATTRS)),
        square(5, 300, 0, 100, "karar", {"KararKimlik": "K3"}),
        square(6, 300, 200, 40, "serbest"),
        square(7, 500, 0, 60, "kilitli", part="area"),
    ]


IDS = [1, 2, 3, 4, 5, 6, 7]


def setup(objs=None, settings=None):
    s = zr.setup(copy.deepcopy(objs if objs is not None else objects()), layer_tree=layers())
    s["settings"].update(settings or {})
    return s


BASE = setup()


def a_in(uids, **values):
    out = {"uids": [zc.uid(u) for u in uids]}
    for k, v in values.items():
        out["use" if k == "use_" else k] = v
    return out


def changed(obj, attrs=None, drop=(), sym="keep"):
    """The object as it becomes: `attrs` written, `drop` taken away, its symbol `sym` (none: taken away)."""
    o = copy.deepcopy(obj)
    o["attrs"] = {k: v for k, v in {**o["attrs"], **(attrs or {})}.items() if k not in drop}
    if sym != "keep":
        if sym is None:
            o.pop("symbol", None)
        else:
            o["symbol"] = sym
    return o


def sign(eid, kind, area, attrs, layer="isaret"):
    """A sign of `kind` at the square `area`'s centre moved by its offset."""
    xs = [p["x"] for p in area["pts"]]
    ys = [p["y"] for p in area["pts"]]
    cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
    return {"kind": "point", "id": eid, "layerId": layer, "attrs": dict(attrs), "symbol": SIGN_SYMBOLS[kind],
            "symbolOf": zc.uid(area["id"]), "p": {"x": zr.plain(cx), "y": zr.plain(cy + OFFSETS[kind] * CIRCLE)}}


def done_case(name, step_input, changes, step, base_objs=None, settings=None, warnings=(), signs=(),
              more_expect=None):
    """A case that writes: `changes` the objects as they become (in the output's order), `signs` the new ones."""
    objs = base_objs if base_objs is not None else objects()
    base_ids = [o["id"] for o in objs]
    entities = {str(e["id"]): e for e in changes}
    for s in signs:
        entities[str(s["id"])] = s
    out = {"uids": [zc.uid(e["id"]) for e in changes], "symbols": [e.get("symbol") for e in changes],
           "signs": [f"$uidOf:{s['id']}" for s in signs], "revision": "$current"}
    expect = {"ids": sorted(set(base_ids) | {s["id"] for s in signs}), "entities": entities, "canUndo": True,
              "dirty": True, "revision": "changed"}
    expect.update(more_expect or {})
    return {"name": name, "setup": setup(objs, settings), "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(out, warnings), "expect": expect,
         "within": 1e-6},
        {"op": "undo", "returns": step, "expect": {"ids": base_ids, "canUndo": False, "canRedo": True}}]}


def refused(name, step_input, code, message, path, non_finite=None, setup_=None):
    case = zr.refused(name, step_input, code, message, path, IDS, non_finite)
    case["setup"] = setup_ if setup_ is not None else BASE
    return case


# ── The cases ─────────────────────────────────────────────────────────────────────────────────────────────────


def cases():
    out = []
    o = {e["id"]: e for e in objects()}
    sym_gelisme = symbol("uip", "gelisme-konut")
    out.append(done_case("Bir adaya kullanım: Gelişme konut alanı, MPYY sembolüyle; adım “Kullanım”",
                         a_in([3], use_="gelisme-konut"),
                         [changed(o[3], {"Kullanim": "gelisme-konut"}, sym=sym_gelisme)], STEP_USE))
    out.append(done_case("İki adaya birden park, tek adım; öbür değerleri kalır",
                         a_in([3, 4], use_="park"),
                         [changed(o[3], {"Kullanim": "park"}, sym=symbol("uip", "park")),
                          changed(o[4], {"Kullanim": "park"}, sym=symbol("uip", "park"))], STEP_USE))
    painted = objects()
    painted[3] = changed(painted[3], sym=symbol("uip", "ticaret"), attrs={"Kullanim": "ticaret"})
    p4 = {e["id"]: e for e in painted}[4]
    out.append(done_case("Kullanımı kaldır: Kullanim ve sembol gider", a_in([4], use_=None),
                         [changed(p4, drop=("Kullanim",), sym=None)], STEP_USE, base_objs=painted))
    out.append(done_case("Kademede sembolü olmayan kullanım: ada sembolsüz kalır, uyarıyla",
                         a_in([4], use_="konut"), [changed(p4, {"Kullanim": "konut"}, sym=None)], STEP_USE,
                         base_objs=painted,
                         warnings=[zr.warning("use_without_symbol",
                                              "Kullanımın planın kademesinde (uip) MPYY alan sembolü yok; ada sembolsüz kaldı. Sembolünü Sembolü karardan ver'de seçebilirsiniz.",
                                              "use")]))
    nip = objects("nip")
    n = {e["id"]: e for e in nip}
    out.append(done_case("Nazım planda kullanım nazım planın sembolünü alır", a_in([3], use_="sanayi"),
                         [changed(n[3], {"Kullanim": "sanayi"}, sym=symbol("nip", "sanayi"))], STEP_USE,
                         base_objs=nip))
    kept = "mpyy.uip.acik-yesil.rekreasyon-alani"
    out.append(done_case("Projede saklanan sembol seçimi tablodan önce gelir", a_in([3], use_="park"),
                         [changed(o[3], {"Kullanim": "park"}, sym=kept)], STEP_USE,
                         settings={"zoningPlan": {**BASE["settings"]["zoningPlan"],
                                                  "symbols": [{"level": "uip", "use": "park", "symbol": kept}]}}))
    out.append(done_case("Yolsuz çizilmiş karar alanı da kullanım alır", a_in([5], use_="ilkokul"),
                         [changed(o[5], {"Kullanim": "ilkokul"}, sym=symbol("uip", "ilkokul"))], STEP_USE))
    out.append(done_case("Yapılaşma koşulu: nizam, kat, Hmax, TAKS, KAKS; adım “Yapılaşma koşulu”",
                         a_in([3], order="A", floors=4, height=12.5, taks=0.3, kaks=1.2),
                         [changed(o[3], {"Nizam": "A", "KatAdedi": "4", "Hmax": "12.5", "TAKS": "0.3",
                                         "KAKS": "1.2"})], STEP_CONDITIONS))
    out.append(done_case("null alanı kaldırır, verilmeyene dokunulmaz", a_in([4], taks=None, kaks=None),
                         [changed(o[4], drop=("TAKS", "KAKS"))], STEP_CONDITIONS))
    out.append(done_case("Sayılar üç ondalığa kadar, sondaki sıfırsız yazılır", a_in([3], taks=0.35, kaks=2.0),
                         [changed(o[3], {"TAKS": "0.35", "KAKS": "2"})], STEP_CONDITIONS))
    out.append(done_case("Çekmeler: ön 5, yan 0 (bitişik), arka 3",
                         a_in([3], front=5, side=0, rear=3),
                         [changed(o[3], {"OnCekme": "5", "YanCekme": "0", "ArkaCekme": "3"})], STEP_CONDITIONS))
    out.append(done_case("Kullanım ve koşul birlikte: tek adım “Kullanım”",
                         a_in([3, 4], use_="ticaret-konut", order="B", floors=5),
                         [changed(o[3], {"Kullanim": "ticaret-konut", "Nizam": "B", "KatAdedi": "5"},
                                  sym=symbol("uip", "ticaret-konut")),
                          changed(o[4], {"Kullanim": "ticaret-konut", "Nizam": "B", "KatAdedi": "5"},
                                  sym=symbol("uip", "ticaret-konut"))], STEP_USE))
    values = {"Nizam": "B", "KatAdedi": "5", "Hmax": "15.5", "TAKS": "0.4", "KAKS": "2"}
    five = changed(o[5], values)
    out.append(done_case("İşaretler: koşulu verilen alana Yerleşim, TAKS/KAKS ve Yençok, iç noktasında",
                         a_in([5], order="B", floors=5, height=15.5, taks=0.4, kaks=2.0, signLayerId="isaret"),
                         [five], STEP_CONDITIONS,
                         signs=[sign(8, "settlement", five, five["attrs"]), sign(9, "taksKaks", five, five["attrs"]),
                                sign(10, "height", five, five["attrs"])]))
    out.append(done_case("Yalnız TAKS verilince yalnız TAKS/KAKS işareti", a_in([5], taks=0.25, signLayerId="isaret"),
                         [changed(o[5], {"TAKS": "0.25"})], STEP_CONDITIONS,
                         signs=[sign(8, "taksKaks", o[5], {**o[5]["attrs"], "TAKS": "0.25"})]))
    signed = objects() + [sign(8, "settlement", o[5], o[5]["attrs"])]
    s = {e["id"]: e for e in signed}
    after = changed(s[5], {"KatAdedi": "6"})
    out.append(done_case("Bağlı işaret varsa ikincisi konmaz; var olan yeni değeri gösterir",
                         a_in([5], floors=6, signLayerId="isaret"), [after], STEP_CONDITIONS, base_objs=signed,
                         more_expect={"entities": {"5": after, "8": {**s[8], "attrs": dict(after["attrs"])}}}))
    old_list = copy.deepcopy(next(d for d in PROFILE["domains"] if d["id"] == "plan-kullanim"))
    old_list["values"] = [v for v in old_list["values"] if v["code"] in
                          ("konut", "ticaret", "ticaret-konut", "sanayi", "egitim", "saglik", "dini", "sosyal",
                           "kultur", "spor", "resmi", "teknik", "otopark", "park", "yesil", "meydan", "yol")]
    old_list["values"] = [dict(v, label="Ticaret + konut alanı") if v["code"] == "ticaret-konut" else v
                          for v in old_list["values"]]
    have = {v["code"] for v in old_list["values"]}
    grown = copy.deepcopy(old_list)
    grown["values"] += [v for v in USES if v["code"] not in have]
    out.append(done_case("Projenin eski kullanım listesine eksik kullanımlar aynı adımda eklenir",
                         a_in([3], use_="ilkokul"),
                         [changed(o[3], {"Kullanim": "ilkokul"}, sym=symbol("uip", "ilkokul"))], STEP_USE,
                         settings={"domains": [old_list]}, more_expect={"settings": {"domains": [grown]}}))
    out.append(done_case("Kilitli katmandaki atlanır, uyarıyla; öbürü kullanım alır", a_in([7, 3], use_="park"),
                         [changed(o[3], {"Kullanim": "park"}, sym=symbol("uip", "park"))], STEP_USE,
                         warnings=[zr.warning("layer_locked",
                                              "1 nesne kilitli katmanda olduğu için atlandı. Değiştirmek için katmanın kilidini Katmanlar panelinden açın.",
                                              "uids")]))
    out.append(done_case("Gizli işaret katmanı: işaret konur, uyarıyla", a_in([5], taks=0.3, signLayerId="gizli"),
                         [changed(o[5], {"TAKS": "0.3"})], STEP_CONDITIONS,
                         signs=[sign(8, "taksKaks", o[5], {**o[5]["attrs"], "TAKS": "0.3"}, layer="gizli")],
                         warnings=[zr.warning("layer_hidden", "“Gizli” katmanı gizli; çizilen nesne görünmeyecek.",
                                              "signLayerId")]))
    out.append({"name": "Zaten bu değerlerdeki ada değişmez: çıktı boş, adım yok", "setup": BASE, "steps": [
        {"op": "execute", "input": a_in([4], order="A", floors=3),
         "result": zr.completed({"uids": [], "symbols": [], "signs": [], "revision": "$current"}),
         "expect": zr.unchanged(IDS)}]})
    out.append({"name": "Plan: değişecek adalar ve sembolleri; hiçbir şey yazılmaz", "setup": BASE, "steps": [
        {"op": "plan", "input": a_in([3, 4], use_="cami"),
         "result": zr.completed({"uids": [zc.uid(3), zc.uid(4)], "symbols": [symbol("uip", "cami")] * 2,
                                 "signs": [], "revision": "$current"}),
         "expect": zr.unchanged(IDS)}]})
    out += [
        refused("Ada yok", a_in([], use_="park"), "no_entities",
                "Kullanım ya da koşul verilecek ada yok. En az bir nesnenin kalıcı kimliğini verin.", "uids"),
        refused("Kimlik UUID değil", {"uids": ["K1"], "use": "park"}, "invalid_uid",
                "“K1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın.",
                "uids[0]"),
        refused("Olmayan nesne", a_in([99], use_="park"), "entity_not_found",
                f"“{zc.uid(99)}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin.",
                "uids[0]"),
        refused("Hiçbir değer verilmedi", a_in([3]), "nothing_to_set",
                "Ne kullanım ne yapılaşma koşulu verildi; use, order, floors, height, taks, kaks, front, side ya da rear'dan birini verin.",
                "uids"),
        refused("Listede olmayan kullanım", a_in([3], use_="konut-alani"), "unknown_use",
                "“konut-alani” imar planı profilinin kullanım listesinde yok; listedeki kodlardan birini verin (gelisme-konut, ticaret, ilkokul, park …).",
                "use"),
        refused("Listede olmayan nizam", a_in([3], order="X"), "invalid_input",
                "“X” bir yapı nizamı değil; A (ayrık), I (ikiz), B (bitişik) ya da BL (blok) verin.", "order"),
        refused("Kat adedi 0", a_in([3], floors=0), "invalid_input",
                "Kat adedi 1 ile 200 arasında bir tam sayı olmalı; verilen 0.", "floors"),
        refused("Kat adedi 201", a_in([3], floors=201), "invalid_input",
                "Kat adedi 1 ile 200 arasında bir tam sayı olmalı; verilen 201.", "floors"),
        refused("TAKS 1'den büyük", a_in([3], taks=1.5), "invalid_input",
                "TAKS 0'dan büyük, en çok 1 olmalı; verilen 1.5.", "taks"),
        refused("KAKS 0", a_in([3], kaks=0), "invalid_input",
                "KAKS (emsal) 0'dan büyük, en çok 50 olmalı; verilen 0.", "kaks"),
        refused("Hmax 1000 m'den büyük", a_in([3], height=1200), "invalid_input",
                "Bina yüksekliği (Hmax, metre) 0'dan büyük, en çok 1000 olmalı; verilen 1200.", "height"),
        refused("Ön çekme eksi", a_in([3], front=-1), "invalid_input",
                "Ön çekme 0 ile 100 m arasında olmalı; verilen -1.", "front"),
        refused("Arka çekme 100 m'den büyük", a_in([3], rear=101), "invalid_input",
                "Arka çekme 0 ile 100 m arasında olmalı; verilen 101.", "rear"),
        refused("Yan çekme sonlu değil", a_in([3], side=3), "not_finite",
                zr.not_finite_text("Yan çekme", "Metre olarak sonlu bir sayı verin."), "side", {"side": "Infinity"}),
        refused("Hmax sonlu değil", a_in([3], height=10), "not_finite",
                zr.not_finite_text("Bina yüksekliği (Hmax, metre)", "Sonlu bir sayı verin."), "height",
                {"height": "NaN"}),
        refused("Beklenen sürüm sayı değil", a_in([3], use_="park", expectedRevision="on iki"), "invalid_revision",
                zr.INVALID_REVISION, "expectedRevision"),
        refused("İşaret katmanı yok", a_in([3], taks=0.3, signLayerId="yok"), "layer_not_found",
                "“yok” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin.", "signLayerId"),
        refused("İşaret katmanı bir grup", a_in([3], taks=0.3, signLayerId="imar"), "not_a_layer",
                "“İmar planı” bir katman grubu; nesne yalnız katmana eklenir. Grubun içinden bir katman seçin.",
                "signLayerId"),
        refused("İşaret katmanı kilitli", a_in([3], taks=0.3, signLayerId="kilitli"), "layer_locked",
                "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
                "signLayerId"),
        refused("Hepsi kilitli katmanda", a_in([7], use_="park"), "layer_locked",
                "“Kilitli” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın.",
                "uids[0]"),
        refused("Serbest katmandaki alan karar alanı değil", a_in([3, 6], use_="park"), "not_a_decision",
                "Nesne imar planının bir adası, elle alanı ya da karar alanı değil; kullanım ve koşul adaya verilir.",
                "uids[1]"),
        refused("Yol karar alanı değil", a_in([2], use_="park"), "not_a_decision",
                "Nesne imar planının bir adası, elle alanı ya da karar alanı değil; kullanım ve koşul adaya verilir.",
                "uids[0]"),
    ]
    out.append({"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "setup": BASE, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": a_in([3], use_="park"), "result": "$any"},
        {"op": "execute", "input": a_in([4], use_="park", expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.areas.assign", "commandVersion": 1,
            "title": "Kullanım ve yapılaşma koşulu",
            "note": "Written by scripts/fixtures/zoning_areas_cases.py from docs/adr/9255 §12; do not edit by hand.",
            "setup": BASE, "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning areas cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
