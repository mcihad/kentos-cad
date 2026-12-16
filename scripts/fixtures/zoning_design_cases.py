#!/usr/bin/env python3
"""The shared cases of `cad.zoning.design.set` (Planın ayarları), docs/adr/9255 §25, without KentOS code.

    python3 scripts/fixtures/zoning_design_cases.py           # writes the file
    python3 scripts/fixtures/zoning_design_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.design.set.json. The plan is zoning_roads_cases.py's 200 × 100 m boundary with
two crossing vehicle roads and their four blocks (or one road and two). What the ADR says, by hand:

- The ready corner rules (İstanbul BB, transport department, 07.06.2012), an edge facing a road narrower than the step
  set back by the step's size, else by the last measure: Tarihî 20 m → 3 / 5, Yerleşik 15 m → 3 / 5, Gelişme 20 m →
  5 / 7 (the default), Konut dışı çalışma 12 on every road.
- A new rule cuts every block's corner at the crossing again: the four blocks change, each keeping its object.
- changedBlocks counts the new blocks whose outline is not an old one's.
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

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.design.set.json"
STEP = "Planın ayarları"
P, H, W = zr.P, zr.H, zr.W
ring, block, road_entity = zr.block_ring, zr.block, zr.road_entity
PRESETS = {"tarihi": ([(20.0, 3.0)], 5.0), "yerlesik": ([(15.0, 3.0)], 5.0), "gelisme": ([(20.0, 5.0)], 7.0),
           "calisma": ([], 12.0)}


def rule(steps, beyond):
    out = {"shape": "cut"}
    if steps:
        out["steps"] = [{"below": b, "size": s} for b, s in steps]
    out["beyond"] = beyond
    return out


def size_of(steps, beyond):
    return lambda width: next((s for b, s in steps if width < b), beyond)


def crossing(size, v=10.0, h=10.0, x=100.0, y=50.0):
    """The four blocks two crossing roads leave, their corners cut by `size(width)` of the road each edge faces."""
    hv, hh = v / 2, h / 2
    cv, ch = size(v), size(h)
    return [
        ring(0, 0, x - hv, y - hh, {"ur": (cv, ch)}),
        ring(0, y + hh, x - hv, H, {"lr": (ch, cv)}),
        ring(x + hv, 0, W, y - hh, {"ul": (ch, cv)}),
        ring(x + hv, y + hh, W, H, {"ll": (cv, ch)}),
    ]


def design(corners=None, **more):
    d = copy.deepcopy(zr.DESIGN)
    if corners is not None:
        d["corners"] = corners
    d.update(more)
    return d


def crossed(v=10.0, h=10.0, extra_design=None):
    """Two crossing roads, `v` and `h` wide, and the blocks the default rule leaves (the first decided)."""
    rings = crossing(size_of(*PRESETS["gelisme"]), v, h)
    ents = [zr.boundary(1), road_entity(2, [(100, 0), (100, H)], v), road_entity(3, [(0, 50), (W, 50)], h)]
    ents += [block(4 + i, r, {"KararKimlik": "K1", "Kullanim": "konut"} if i == 0 else None) for i, r in enumerate(rings)]
    s_ = zr.setup(ents)
    if extra_design:
        s_["settings"]["zoningPlan"]["design"].update(extra_design)
    return s_


def one_road():
    left, right = zr.sides(10.0)
    return zr.setup([zr.boundary(1), road_entity(2, [(100, 0), (100, H)], 10.0), block(3, left), block(4, right)])


def d_in(**values):
    return dict(values)


def done(d, blocks, changed, preset=None):
    out = {"design": d}
    if preset:
        out["preset"] = preset
    out.update({"blocks": blocks, "changedBlocks": changed, "revision": "$current"})
    return out


def changed_case(name, s_, step_input, d, rings, preset, v=10.0, h=10.0):
    """The rule changed: the four blocks keep their objects, their corners cut again."""
    ids = [e["id"] for e in s_["entities"]]
    attrs = [{"KararKimlik": "K1", "Kullanim": "konut"}, None, None, None]
    entities = {str(4 + i): block(4 + i, r, attrs[i]) for i, r in enumerate(rings)}
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(done(d, 4, 4, preset)),
         "expect": {"ids": ids, "entities": entities, "canUndo": True, "dirty": True, "revision": "changed"},
         "within": 1e-6},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True,
                                                   "entities": {str(e["id"]): e for e in s_["entities"]}},
         "within": 1e-6}]}


def settings_case(name, s_, step_input, d, blocks, preset="gelisme"):
    """Only an assumption changed: the blocks stay, one undo step."""
    ids = [e["id"] for e in s_["entities"]]
    return {"name": name, "setup": s_, "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(done(d, blocks, 0, preset)),
         "expect": {"ids": ids, "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": ids, "canUndo": False, "canRedo": True}}]}


def refused(name, step_input, code, message, path, s_, non_finite=None):
    return zr.refused(name, step_input, code, message, path, [e["id"] for e in s_["entities"]], non_finite, s_)


def bad(words, path):
    return ("invalid_plan_design", f"Planın ayarı geçerli değil: {words}.", path)


def cases():
    s_ = crossed()
    out = []
    for code, label in [("tarihi", "Tarihî alan: 20 m'den dar yolda 3 m"), ("yerlesik", "Yerleşik alan: 15 m'den dar yolda 3 m"),
                        ("calisma", "Konut dışı çalışma alanı: her yolda 12 m")]:
        steps, beyond = PRESETS[code]
        out.append(changed_case(f"Hazır kural, {label}: dört ada yeniden kırılır, nesneleri kalır", s_, d_in(preset=code),
                                design(rule(steps, beyond)), crossing(size_of(steps, beyond)), code))
    wide = crossed(16.0, 16.0)
    steps, beyond = PRESETS["yerlesik"]
    # 16 m is narrower than gelişme's 20 (5 m) and wider than yerleşik's 15 (5 m): the corners stay as they are.
    assert size_of(steps, beyond)(16.0) == size_of(*PRESETS["gelisme"])(16.0)
    out.append(settings_case("Yerleşik alanda 16 m'lik yollar: köşe yine 5 m, adalar değişmez", wide,
                             d_in(preset="yerlesik"), design(rule(steps, beyond)), 4, "yerlesik"))
    custom = rule([(12.0, 4.0), (30.0, 6.0)], 9.0)
    out.append(changed_case("Verilen kural: 12 m'den dar yolda 4 m; hazır kurallardan biri değil", s_,
                            d_in(corners=custom), design(custom), crossing(size_of([(12.0, 4.0), (30.0, 6.0)], 9.0)),
                            None))
    ids = [e["id"] for e in s_["entities"]]
    out.append({"name": "Gelişme alanı zaten planın kuralı: hiçbir şey yazılmaz", "setup": s_, "steps": [
        {"op": "execute", "input": d_in(preset="gelisme"),
         "result": zr.completed(done(design(), 4, 0, "gelisme")), "expect": zr.unchanged(ids)}]})
    out.append(settings_case("Kişi başına inşaat alanı 40 m²: adalar değişmez", s_, d_in(personArea=40),
                             design(personArea=40.0), 4))
    out.append(settings_case("İlçe nüfusu 150.000", s_, d_in(districtPopulation=150000),
                             design(districtPopulation=150000), 4))
    peopled = crossed(extra_design={"districtPopulation": 150000})
    out.append(settings_case("İlçe nüfusu 0: kalkar, planın kendi nüfusu sütunu seçer", peopled, d_in(districtPopulation=0),
                             design(), 4))
    out.append(settings_case("Kurallı ve varsayımlı tek adım: kişi başına alan ve nüfus birlikte", s_,
                             d_in(personArea=30, districtPopulation=80000),
                             design(personArea=30.0, districtPopulation=80000), 4))
    s1 = one_road()
    steps, beyond = PRESETS["calisma"]
    out.append({"name": "Köşesiz planda kural değişir, ada değişmez", "setup": s1, "steps": [
        {"op": "execute", "input": d_in(preset="calisma"),
         "result": zr.completed(done(design(rule(steps, beyond)), 2, 0, "calisma")),
         "expect": {"ids": [1, 2, 3, 4], "canUndo": True, "dirty": True, "revision": "changed"}},
        {"op": "undo", "returns": STEP, "expect": {"ids": [1, 2, 3, 4], "canUndo": False}}]})
    steps, beyond = PRESETS["tarihi"]
    out.append({"name": "Plan: yeni kuralla adalar ve değişen sayı; hiçbir şey yazılmaz", "setup": s_, "steps": [
        {"op": "plan", "input": d_in(preset="tarihi"),
         "result": zr.completed(done(design(rule(steps, beyond)), 4, 4, "tarihi")), "expect": zr.unchanged(ids)}]})
    bare = zr.setup([zr.boundary(1)], design=False)
    out += [
        refused("Değer yok", d_in(), "invalid_input",
                "Planın değişecek ayarı verilmedi; köşe kuralı, kişi başına alan ya da ilçe nüfusundan en az birini verin.",
                None, s_),
        refused("Hazır kural ve verilen kural birlikte", d_in(preset="tarihi", corners=custom), "invalid_input",
                "Köşe kuralı ya hazır kuraldan (preset) ya da verilen kuraldan (corners) gelir; ikisi birden verilmez.",
                "corners", s_),
        refused("Kişi başına alan sonlu değil", d_in(personArea=35), "not_finite",
                zr.not_finite_text("Kişi başına inşaat alanı", "Metrekare olarak sonlu bir sayı verin."), "personArea", s_,
                {"personArea": "NaN"}),
        refused("Kişi başına alan 3 m²", d_in(personArea=3), *bad("kişi başına inşaat alanı 5 ile 500 m² arasında olmalı",
                                                                   "personArea"), s_),
        refused("Basamaklar genişliğe göre sıralı değil", d_in(corners=rule([(20.0, 5.0), (12.0, 3.0)], 7.0)),
                *bad("yol genişliği 0 ile 200 m arasında ve öncekinden büyük olmalı", "corners.steps[1].below"), s_),
        refused("Köşe ölçüsü 150 m", d_in(corners=rule([], 150.0)),
                *bad("köşe ölçüsü 0 ile 100 m arasında olmalı", "corners.beyond"), s_),
        refused("On bir basamak", d_in(corners=rule([(float(i + 1), 1.0) for i in range(11)], 2.0)),
                *bad("köşe kuralında en çok 10 basamak olur", "corners.steps"), s_),
        refused("Planı olmayan proje", d_in(preset="tarihi"), "no_zoning_plan",
                "Projede yollarından çizilen imar planı yok; önce Yol ile planın ilk yolunu çizin.", None, bare),
        refused("Beklenen sürüm sayı değil", d_in(personArea=40, expectedRevision="on iki"), "invalid_revision",
                zr.INVALID_REVISION, "expectedRevision", s_),
    ]
    out.append({"name": "Sürüm çatışması: hiçbir şey yazılmaz", "setup": s_, "steps": [
        {"op": "captureRevision", "as": "old"},
        {"op": "execute", "input": d_in(personArea=40), "result": "$any"},
        {"op": "execute", "input": d_in(personArea=45, expectedRevision="$old"),
         "result": {"status": "conflict", "error": {"code": "revision_conflict", "message": zr.CONFLICT,
                                                    "path": "expectedRevision", "revision": "$current"}}}]})
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.design.set",
            "commandVersion": 1, "title": "Planın ayarları",
            "note": "Written by scripts/fixtures/zoning_design_cases.py from docs/adr/9255 §25; do not edit by hand.",
            "setup": crossed(), "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning design cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
