#!/usr/bin/env python3
"""The shared cases of `cad.zoning.symbols.bind` (Sembolleri bağla, docs/adr/9378), without KentOS code.

    python3 scripts/fixtures/zoning_bind_cases.py           # writes fixtures/commands/v1/cad.zoning.symbols.bind.json
    python3 scripts/fixtures/zoning_bind_cases.py --check   # writes nothing; compares

The drawing is cad.zoning.check's (zoning_check_cases.py `setup`) with zoning signs that hold their values themselves (an
NCZ plan's, read so). By hand from the ADR: each sign in a decision area is bound to it (`symbolOf`, the area on top
when two hold it); the sign's Nizam, KatAdedi, OnCekme, YanCekme, ArkaCekme, TAKS, KAKS and Hmax go into the area's
empty fields (`replace`: over its own), a value the area has otherwise kept and warned of; then the sign takes the
area's attributes; a sign in no area stays as it is, warned of and named.

docs/adr/9383: a road width's sign binds to the nearest road axis of the profile's Yollar within half the road's width
(at least the 18 mm sign on paper: 18 m at 1:1000) and gives it its Genislik; a function name's sign gives its area its
Kullanim, a name of the profile's list (`Konut alanı`, any case, Turkish I's alike) as its code; a plan note's sign its
PlanNotlari.

docs/adr/9384, `build`: a function name's sign in no decision area makes one first: the smallest closed area of another
layer around it (an area, or a closed polyline of straight edges), its ring copied to the decision layer, nothing else
of it; one area once however many function names stand in it; then every sign in it binds to it, its use as its code.
"""

import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.symbols.bind.json"
X0, Y0 = zc.X0, zc.Y0
KAT = "mpyy.uip.yapi-duzeni.kat-adedi"
TAKS = "mpyy.uip.yapi-duzeni.taban-alani-kat-sayisi-taks"
# ADR 9384: the least TAKS and KAKS an NCZ plan's construction says come with its signs.
FIELDS = ["Nizam", "KatAdedi", "OnCekme", "YanCekme", "ArkaCekme", "TAKS", "KAKS", "Hmax", "EnAzTAKS", "EnAzKAKS"]
CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."
INVALID_REVISION = "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın."

# Objects 1–3: a plan and two decision areas; 4–6: signs holding their values (K1's, K2's, and one outside both).
K1_OWN = dict(Plan="P1", Nizam="A", TAKS="0.30")
OBJECTS = [
    zc.plan("P1", (0, 0, 200, 100)),
    zc.karar("K1", (0, 0, 100, 100), "konut", **K1_OWN),
    zc.karar("K2", (100, 0, 200, 100), "ticaret", Plan="P1"),
]
SIGNS = [
    ("isaret", (30, 40), {"@symbol": KAT, "Nizam": "A", "KatAdedi": "3", "OnCekme": "5", "YanCekme": "3"}),
    ("isaret", (150, 40), {"@symbol": TAKS, "TAKS": "0.40", "KAKS": "1.60"}),
    ("isaret", (300, 40), {"@symbol": TAKS, "TAKS": "0.50"}),
]


def base(extra_k1=None):
    objects = list(OBJECTS)
    if extra_k1:
        objects[1] = zc.karar("K1", (0, 0, 100, 100), "konut", **{**K1_OWN, **extra_k1})
    doc = zc.setup(objects)
    doc["layers"].append(zc.node("isaret", "İmar sembolleri"))
    doc["layers"].append({**zc.node("kilitli", "Kilitli"), "locked": True})
    for i, (layer, at, attrs) in enumerate(SIGNS, start=len(objects) + 1):
        doc["entities"].append({"kind": "point", "id": i, "layerId": layer,
                                "attrs": {k: v for k, v in attrs.items() if not k.startswith("@")},
                                "symbol": attrs["@symbol"], "p": {"x": X0 + at[0], "y": Y0 + at[1]}})
        doc["uids"].append(zc.uid(i))
    return doc


BASE = base()
IDS = [e["id"] for e in BASE["entities"]]
UNCHANGED = {"ids": IDS, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same"}
K1, K2 = zc.uid(2), zc.uid(3)
S1, S2, S3 = zc.uid(4), zc.uid(5), zc.uid(6)


def entity(doc, n):
    return next(e for e in doc["entities"] if e["id"] == n)


def bound(doc, sign_n, area_n, replace=False, kept=None):
    """The area and the sign as binding writes them; the warnings for the area's values kept."""
    area = json.loads(json.dumps(entity(doc, area_n)))
    sign = json.loads(json.dumps(entity(doc, sign_n)))
    warnings = []
    filled = 0
    for f in FIELDS:
        value = sign["attrs"].get(f, "").strip()
        if not value:
            continue
        own = area["attrs"].get(f, "").strip()
        if own == value:
            continue
        if not own or replace:
            area["attrs"][f] = value
            filled += 1
        elif kept is not None:
            warnings.append((f, value, own))
    sign["attrs"] = dict(area["attrs"])
    sign["symbolOf"] = zc.uid(area_n)
    return area, sign, warnings, filled


def completed(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def failed(code, message, path):
    error = {"code": code, "message": message}
    if path is not None:
        error["path"] = path
    return {"status": "failed", "error": error}


def unbound_warning(i):
    return {"code": "sign_unbound",
            "message": f"{i}. imar sembolü hiçbir karar alanının içinde değil; bağlanmadı, değerleri kendisinde kaldı.",
            "path": f"uids[{i - 1}]"}


def kept_warning(i, f, value, own):
    return {"code": "sign_value_kept",
            "message": f"{i}. imar sembolünün {f} değeri “{value}”, karar alanınınki “{own}”: alanınki korundu (üstüne yazmak için replace).",
            "path": f"uids[{i - 1}]"}


def cases():
    out = []
    # Every unbound sign: K1's and K2's bound, the third named.
    a1, s1, _, f1 = bound(BASE, 4, 2)
    a2, s2, _, f2 = bound(BASE, 5, 3)
    out.append({"name": "Bütün bağsız işaretler: alanlarına bağlanır, değerleri alanın boş alanlarına; dışarıdaki adıyla",
                "steps": [
                    {"op": "execute", "input": {},
                     "result": completed({"taken": 3, "bound": 2, "unbound": [S3], "filled": f1 + f2, "revision": "$current"},
                                         [unbound_warning(3)]),
                     "expect": {"ids": IDS, "entities": {"2": a1, "3": a2, "4": s1, "5": s2}, "canUndo": True,
                                "dirty": True, "revision": "changed"}},
                    {"op": "undo", "returns": "Sembolleri bağla",
                     "expect": {"entities": {"2": entity(BASE, 2), "4": entity(BASE, 4)}}}]})
    # A sign given by its id.
    out.append({"name": "Verilen işaret", "steps": [
        {"op": "execute", "input": {"uids": [S2]},
         "result": completed({"taken": 1, "bound": 1, "filled": f2, "revision": "$current"}),
         "expect": {"entities": {"3": a2, "5": s2}}}]})
    # The area's own value kept, then written over with replace.
    doc = base({"KatAdedi": "4"})
    ak, sk, kept, fk = bound(doc, 4, 2, kept=True)
    out.append({"name": "Alanın kendi değeri korunur, uyarıyla", "setup": doc, "steps": [
        {"op": "execute", "input": {"uids": [S1]},
         "result": completed({"taken": 1, "bound": 1, "filled": fk, "revision": "$current"},
                             [kept_warning(1, f, v, o) for f, v, o in kept]),
         "expect": {"entities": {"2": ak, "4": sk}}}]})
    ar, sr, _, fr = bound(doc, 4, 2, replace=True)
    out.append({"name": "replace: işaretin değeri alanınkinin üstüne", "setup": doc, "steps": [
        {"op": "execute", "input": {"uids": [S1], "replace": True},
         "result": completed({"taken": 1, "bound": 1, "filled": fr, "revision": "$current"}),
         "expect": {"entities": {"2": ar, "4": sr}}}]})
    out.append({"name": "Yalnız dışarıdaki işaret: hiçbir şey yazılmaz, adı söylenir", "steps": [
        {"op": "execute", "input": {"uids": [S3]},
         "result": completed({"taken": 1, "bound": 0, "unbound": [S3], "revision": "$current"}, [unbound_warning(1)]),
         "expect": UNCHANGED}]})
    out.append({"name": "Plan: sayılar ve bağsızlar; hiçbir şey yazılmaz", "steps": [
        {"op": "plan", "input": {},
         "result": completed({"taken": 3, "bound": 2, "unbound": [S3], "filled": f1 + f2, "revision": "$current"},
                             [unbound_warning(3)]),
         "expect": UNCHANGED}]})
    out.append({"name": "İkinci kez: bağlanacak işaret yok", "steps": [
        {"op": "execute", "input": {"uids": [S1, S2]}, "result": "$any"},
        {"op": "execute", "input": {"uids": [S3]}, "result": "$any"},
        {"op": "execute", "input": {},
         "result": completed({"taken": 1, "bound": 0, "unbound": [S3], "revision": "$current"}, [unbound_warning(1)])}]})
    refusals = [
        ("Aynı işaret iki kez", {"uids": [S1, S1]}, "invalid_input", f"“{S1}” sembolü iki kez verildi.", "uids[1]"),
        ("Kimlik UUID değil", {"uids": ["S1"]}, "invalid_uid",
         "“S1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir.", "uids[0]"),
        ("Olmayan nesne", {"uids": [zc.uid(99)]}, "entity_not_found", f"“{zc.uid(99)}” kimlikli nesne çizimde yok.",
         "uids[0]"),
        ("Karar alanı işaret değil", {"uids": [K1]}, "not_a_zoning_sign",
         "Nesne imar sembolü değil: yalnız MPYY yapı düzeni ve yoğunluk işaretli noktalar bağlanır.", "uids[0]"),
        ("Beklenen sürüm sayı değil", {"expectedRevision": "on iki"}, "invalid_revision", INVALID_REVISION,
         "expectedRevision"),
    ]
    for name, input_, code, message, path in refusals:
        out.append({"name": name, "steps": [{"op": "execute", "input": input_, "result": failed(code, message, path),
                                             "expect": UNCHANGED}]})
    # Every sign bound already: nothing to bind.
    done = base()
    for e in done["entities"][3:5]:
        e["symbolOf"] = K1 if e["id"] == 4 else K2
    done["entities"] = done["entities"][:5]
    done["uids"] = done["uids"][:5]
    out.append({"name": "Bütün işaretler bağlı: bağlanacak işaret yok", "setup": done, "steps": [
        {"op": "execute", "input": {}, "result": failed(
            "invalid_input",
            "Bağlanacak imar sembolü yok: çizimdeki imar sembolleri zaten bir karar alanına bağlı ya da hiç yok.", "uids"),
         "expect": {"ids": [1, 2, 3, 4, 5], "canUndo": False, "dirty": False, "revision": "same"}}]})
    # The decision area on a locked layer.
    locked = base()
    for n in locked["layers"][1]["children"]:
        if n["id"] == "karar":
            n["locked"] = True
    out.append({"name": "Karar katmanı kilitli", "setup": locked, "steps": [
        {"op": "execute", "input": {"uids": [S1]}, "result": failed(
            "layer_locked",
            "“Karar alanları” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
            "uids"), "expect": UNCHANGED}]})
    # A sign bound already, given again: bound once more, nothing to fill.
    again = base()
    a1b, s1b, _, _ = bound(again, 4, 2)
    again["entities"][1] = a1b
    again["entities"][3] = s1b
    out.append({"name": "Bağlı işaret yeniden verilirse yine bağlanır, doldurulacak yok", "setup": again, "steps": [
        {"op": "execute", "input": {"uids": [S1]},
         "result": completed({"taken": 1, "bound": 1, "revision": "$current"}),
         "expect": {"ids": IDS, "canUndo": False, "dirty": False, "revision": "same"}}]})
    # A sign whose value is empty writes nothing of it.
    blank = base()
    blank["entities"][4]["attrs"] = {"TAKS": " ", "KAKS": "1.60"}
    ab, sb, _, fb = bound(blank, 5, 3)
    out.append({"name": "Boş değer yazılmaz", "setup": blank, "steps": [
        {"op": "execute", "input": {"uids": [S2]},
         "result": completed({"taken": 1, "bound": 1, "filled": fb, "revision": "$current"}),
         "expect": {"entities": {"3": ab, "5": sb}}}]})
    # Two signs in one area: both bound, the second's values after the first's.
    two = base()
    two["entities"][4]["p"] = {"x": X0 + 60, "y": Y0 + 40}
    a12, s12, _, f12 = bound(two, 4, 2)
    two_after = json.loads(json.dumps(two))
    two_after["entities"][1] = a12
    a22, s22, kept22, f22 = bound(two_after, 5, 2, kept=True)
    s12["attrs"] = dict(a22["attrs"])
    out.append({"name": "Bir alanda iki işaret: ikisi de bağlanır, değerleri sırayla", "setup": two, "steps": [
        {"op": "execute", "input": {"uids": [S1, S2]},
         "result": completed({"taken": 2, "bound": 2, "filled": f12 + f22, "revision": "$current"},
                             [kept_warning(2, f, v, o) for f, v, o in kept22]),
         "expect": {"entities": {"2": a22, "4": s12, "5": s22}}}]})
    # The sign on a locked layer.
    locked_sign = base()
    locked_sign["entities"][3]["layerId"] = "kilitli"
    out.append({"name": "İşaretin katmanı kilitli", "setup": locked_sign, "steps": [
        {"op": "execute", "input": {"uids": [S1]}, "result": failed(
            "layer_locked",
            "“Kilitli” katmanı kilitli. Kilidi Katmanlar panelinden açın ya da başka bir katmanı etkinleştirin.",
            "uids"), "expect": UNCHANGED}]})
    out.append({"name": "Plan: verilen işaret; hiçbir şey yazılmaz", "steps": [
        {"op": "plan", "input": {"uids": [S1]},
         "result": completed({"taken": 1, "bound": 1, "filled": f1, "revision": "$current"}),
         "expect": UNCHANGED}]})
    no_layer = zc.setup([zc.plan("P1", (0, 0, 200, 100))], classes=("plan-siniri",))
    out.append({"name": "Karar alanları katmanı yok", "setup": no_layer, "steps": [
        {"op": "execute", "input": {}, "result": failed(
            "layer_not_found",
            "“İmar planı › Karar alanları” katmanı yok; imar-plani profilini uygulayın (cad.profiles.apply).", None),
         "expect": {"ids": [1], "canUndo": False, "dirty": False, "revision": "same"}}]})
    out.append({"name": "Beklenen sürüm geçmişte kaldıysa conflict, hiçbir şey yazılmaz", "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": {"uids": [S1]}, "result": "$any"},
        {"op": "execute", "input": {"uids": [S2], "expectedRevision": "$old"},
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    out += new_kinds()
    out += built_cases()
    return out


ROAD_SIGN = "genel.nokta.imar.yol-genisligi"
NAME_SIGN = "genel.nokta.imar.fonksiyon-adi"
NOTE_SIGN = "genel.nokta.imar.plan-notu"
USES = next(d for d in zc.PROFILE["domains"] if d["id"] == "plan-kullanim")["values"]


def fold(text):
    return text.strip().replace("İ", "i").replace("I", "i").replace("ı", "i").lower()


def use_code(value):
    """A use's name as the profile's code; another word as it is."""
    return next((v["code"] for v in USES if fold(v["code"]) == fold(value) or fold(v["label"]) == fold(value)),
                value.strip())


def new_kinds():
    """docs/adr/9383: road widths, function names and plan notes holding their values, bound."""
    objects = [zc.plan("P1", (0, 0, 200, 100)), zc.karar("K1", (0, 0, 100, 100), "konut", Plan="P1"),
               zc.karar("K2", (100, 0, 200, 100), "", Plan="P1"), zc.road("Y1", [(0, -10), (200, -10)])]
    doc = zc.setup(objects, classes=zc.ROADS)
    doc["layers"].append(zc.node("isaret", "İmar sembolleri"))
    signs = [((50, -2), {"@symbol": ROAD_SIGN, "Genislik": "15"}),
             ((50, -60), {"@symbol": ROAD_SIGN, "Genislik": "20"}),
             ((150, 50), {"@symbol": NAME_SIGN, "Kullanim": "KONUT ALANI"}),
             ((20, 20), {"@symbol": NOTE_SIGN, "PlanNotlari": "1;3"})]
    for i, (at, attrs) in enumerate(signs, start=len(objects) + 1):
        doc["entities"].append({"kind": "point", "id": i, "layerId": "isaret",
                                "attrs": {k: v for k, v in attrs.items() if not k.startswith("@")},
                                "symbol": attrs["@symbol"], "p": {"x": X0 + at[0], "y": Y0 + at[1]}})
        doc["uids"].append(zc.uid(i))
    ids = [e["id"] for e in doc["entities"]]
    road = json.loads(json.dumps(entity(doc, 4)))
    road["attrs"]["Genislik"] = "15"
    k2 = json.loads(json.dumps(entity(doc, 3)))
    k2["attrs"]["Kullanim"] = use_code("KONUT ALANI")
    k1 = json.loads(json.dumps(entity(doc, 2)))
    k1["attrs"]["PlanNotlari"] = "1;3"
    bound_sign = lambda n, target: {**entity(doc, n), "attrs": dict(target["attrs"]),  # noqa: E731
                                     "symbolOf": zc.uid(target["id"])}
    far = {"code": "sign_unbound",
           "message": "2. yol genişliği hiçbir yol aksının yanında değil; bağlanmadı, değeri kendisinde kaldı.",
           "path": "uids[1]"}
    return [{"name": "Yol genişliği en yakın yol aksına, genişliği ona; uzaktaki bağlanmaz; fonksiyon adı listedeki "
                     "koduyla, plan notları alanına", "setup": doc, "steps": [
        {"op": "execute", "input": {"uids": [zc.uid(5), zc.uid(6), zc.uid(7), zc.uid(8)]},
         "result": completed({"taken": 4, "bound": 3, "unbound": [zc.uid(6)], "filled": 3, "revision": "$current"},
                             [far]),
         "expect": {"ids": ids, "entities": {"2": k1, "3": k2, "4": road, "5": bound_sign(5, road),
                                             "7": bound_sign(7, k2), "8": bound_sign(8, k1)},
                    "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": "Sembolleri bağla", "expect": {"entities": {"4": entity(doc, 4)}}}]}]


def built_cases():
    """ADR 9384: decision areas made of the function areas the function names stand in."""
    objects = [zc.plan("P1", (0, 0, 400, 200)), zc.karar("K1", (300, 0, 400, 100), "ticaret", Plan="P1")]
    doc = zc.setup(objects)
    doc["layers"].append(zc.node("fonk", "Fonksiyon alanları"))
    doc["layers"].append(zc.node("isaret", "İmar sembolleri"))
    own = len(doc["entities"])

    def add(entity):
        n = len(doc["entities"]) + 1
        doc["entities"].append({**entity, "id": n})
        doc["uids"].append(zc.uid(n))
        return n

    ring = lambda r: zc.rect_pts(r)  # noqa: E731
    big = add({"kind": "polygon", "layerId": "fonk", "attrs": {}, "pts": ring((0, 0, 250, 200))})
    small = add({"kind": "polygon", "layerId": "fonk", "attrs": {"Not": "çizilmiş"}, "pts": ring((0, 0, 100, 100))})
    loop = add({"kind": "polyline", "layerId": "fonk", "attrs": {}, "closed": True,
                "pts": ring((120, 120, 180, 180))})
    sign = lambda at, attrs: add({"kind": "point", "layerId": "isaret",  # noqa: E731
                                  "attrs": {k: v for k, v in attrs.items() if not k.startswith("@")},
                                  "symbol": attrs["@symbol"], "p": {"x": X0 + at[0], "y": Y0 + at[1]}})
    name1 = sign((50, 50), {"@symbol": NAME_SIGN, "Kullanim": "Konut alanı"})
    name2 = sign((60, 60), {"@symbol": NAME_SIGN, "Kullanim": "KONUT ALANI"})
    kat = sign((40, 40), {"@symbol": KAT, "Nizam": "A", "KatAdedi": "3"})
    loop_name = sign((150, 150), {"@symbol": NAME_SIGN, "Kullanim": "park"})
    lone = sign((380, 180), {"@symbol": NAME_SIGN, "Kullanim": "Sanayi alanı"})
    ids = [e["id"] for e in doc["entities"]]
    nxt = len(ids) + 1
    del own, big

    def made(n, source_rect, attrs):
        return {"kind": "polygon", "id": n, "layerId": "karar", "attrs": attrs, "pts": ring(source_rect)}

    a1 = made(nxt, (0, 0, 100, 100), {"Kullanim": "konut", "Nizam": "A", "KatAdedi": "3"})
    a2 = made(nxt + 1, (120, 120, 180, 180), {"Kullanim": "park"})

    def bound_to(n, area):
        e = json.loads(json.dumps(entity(doc, n)))
        e["attrs"] = dict(area["attrs"])
        e["symbolOf"] = f"$uidOf:{area['id']}"
        return e

    unbound_lone = {"code": "sign_unbound",
                    "message": "5. imar sembolü hiçbir karar alanının içinde değil; bağlanmadı, değerleri kendisinde kaldı.",
                    "path": "uids[4]"}
    uids = [zc.uid(n) for n in (name1, name2, kat, loop_name, lone)]
    out = [
        {"name": "Fonksiyon adı kapalı alanından karar alanı kurar: en küçüğü, bir kez; içindeki işaretler ona bağlanır; "
                 "kapalı çoklu çizgi de alan; kapalı alanda olmayan bağsız", "setup": doc, "steps": [
            {"op": "execute", "input": {"uids": uids, "build": True},
             "result": completed({"taken": 5, "bound": 4, "unbound": [zc.uid(lone)], "filled": 4, "built": 2,
                                  "revision": "$current"}, [unbound_lone]),
             "expect": {"ids": ids + [nxt, nxt + 1],
                        "entities": {str(nxt): a1, str(nxt + 1): a2, str(name1): bound_to(name1, a1),
                                     str(name2): bound_to(name2, a1), str(kat): bound_to(kat, a1),
                                     str(loop_name): bound_to(loop_name, a2)},
                        "canUndo": True, "dirty": True, "revision": "changed"}},
            {"op": "undo", "returns": "Sembolleri bağla",
             "expect": {"ids": ids, "entities": {str(name1): entity(doc, name1)}}}]},
        {"name": "build verilmezse alan kurulmaz, kapalı alandaki adlar bağsız", "setup": doc, "steps": [
            {"op": "execute", "input": {"uids": [zc.uid(name1)]},
             "result": completed({"taken": 1, "bound": 0, "unbound": [zc.uid(name1)], "revision": "$current"},
                                 [{"code": "sign_unbound",
                                   "message": "1. imar sembolü hiçbir karar alanının içinde değil; bağlanmadı, değerleri "
                                              "kendisinde kaldı.", "path": "uids[0]"}]),
             "expect": {"ids": ids, "canUndo": False, "dirty": False, "revision": "same"}}]},
        {"name": "Plan: kurulacak alan sayısı; hiçbir şey yazılmaz", "setup": doc, "steps": [
            {"op": "plan", "input": {"uids": uids, "build": True},
             "result": completed({"taken": 5, "bound": 4, "unbound": [zc.uid(lone)], "filled": 4, "built": 2,
                                  "revision": "$current"}, [unbound_lone]),
             "expect": {"ids": ids, "canUndo": False, "dirty": False, "revision": "same"}}]},
    ]
    del small
    return out


def build():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.symbols.bind", "commandVersion": 1,
            "title": "Sembolleri bağla",
            "note": "Written by scripts/fixtures/zoning_bind_cases.py from docs/adr/9378; do not edit by hand.",
            "setup": BASE, "cases": cases()}


def main() -> int:
    doc = build()
    text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)", file=sys.stderr)
            return 1
        print(f"cad.zoning.symbols.bind durumları güncel: {len(doc['cases'])} durum.")
        return 0
    OUT.write_text(text, encoding="utf-8")
    print(f"yazıldı: {OUT.relative_to(ROOT)} ({len(doc['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
