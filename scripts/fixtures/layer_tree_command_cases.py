"""Writes the shared cases of the layer tree's three commands (docs/adr/0248 §1–§3, 0311 §1–§3):

- fixtures/commands/v1/cad.layers.edit.json   (`cad.layers.edit` v1: add, style, move, remove, duplicate, merge, fields, purge,
  geometry)
- fixtures/commands/v1/cad.layers.set.json    (`cad.layers.set` v1: rename, visible, locked, active, isolate, unisolate,
  showAll, plot, frozen, thawAll)
- fixtures/commands/v1/cad.layers.states.json (`cad.layers.states` v1: save, update, rename, remove, apply, export, import)

The expectations are built here from the contract's rules (crates/shared/commands/src/cad_layer_tree.rs: the checks and
their order, the codes, paths and words, the steps' names) and from the ADRs' meaning of each change (docs/adr/0072 a
layer removed with its objects, 0076 a layer added, 0177 a copy, a merge, the purge and the states, 0199 the fields,
0020 the tree's own changes), with the tree, the objects and the states modelled below as plain JSON, without KentOS
code. The purge's rule is written again here from docs/adr/0177 §5, the states' from §4. The desktop (crates/native/application/tests/all/fixtures.rs) and Python
(python/tests/test_command_cases.py) run them; the web will on its return.

    python3 scripts/fixtures/layer_tree_command_cases.py           # writes the files
    python3 scripts/fixtures/layer_tree_command_cases.py --check   # compares them with the ones on disk
"""
import copy
import importlib.util
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1"


def _load(name):
    """Another independent reference of this folder, read as a module (its rules, not KentOS code)."""
    spec = importlib.util.spec_from_file_location(name, Path(__file__).with_name(f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


FIELDS = _load("layer_field_cases")

STYLE = {"color": "fg", "lineType": "continuous", "lineWeight": 0.25}
BLUE = {"color": "#0090FF", "lineType": "continuous", "lineWeight": 0.35}
DEFAULT = {"color": "fg", "lineType": "continuous", "lineWeight": 0.18}
# A layer added without a style: the ink's colour, the drawing's default weight (docs/adr/9507 §14).
NEW = {"color": "ink", "lineType": "continuous", "lineWeight": 0.25, "lineWeightDefault": True}
ADA = {"name": "Ada", "kind": "text"}
X, Y = 500000, 4400000

INVALID_REVISION = "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da komutun planından alın."
CONFLICT = "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden hazırlayın."


def node(id_, name, type_="layer", children=None, style=STYLE, visible=True, locked=False, expanded=True, **extra):
    return {"id": id_, "name": name, "type": type_, "visible": visible, "locked": locked, "expanded": expanded,
            "style": dict(style), "children": children or [], **copy.deepcopy(extra)}


def rect(x, y, w, h):
    return [{"x": x, "y": y}, {"x": x + w, "y": y}, {"x": x + w, "y": y + h}, {"x": x, "y": y + h}]


AGAC = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2101"
LAMBA = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d2102"
BLOCKS = [
    {"id": AGAC, "name": "Ağaç", "base": {"x": 0, "y": 0}, "entities": [{"kind": "circle", "id": 1, "layerId": "0", "attrs": {}, "c": {"x": 0, "y": 0}, "r": 1.5}]},
    {"id": LAMBA, "name": "Lamba", "base": {"x": 0, "y": 0}, "entities": [{"kind": "circle", "id": 1, "layerId": "0", "attrs": {}, "c": {"x": 0, "y": 0}, "r": 0.25}]},
]


def blocks_without_ids(ids):
    out = []
    for b in BLOCKS:
        if b["id"] in ids:
            d = copy.deepcopy(b)
            d.pop("id")
            out.append(d)
    return out


def removed_from_blocks(t):
    """Removing a layer takes the objects block definitions hold on it too (docs/adr/9507 §13), in the same undo step."""
    pieces = [{"kind": "circle", "id": 1, "layerId": "0", "attrs": {}, "c": {"x": 0, "y": 0}, "r": 0.25},
              {"kind": "line", "id": 2, "layerId": "bos", "attrs": {}, "a": {"x": 0, "y": 0}, "b": {"x": 1, "y": 0}}]
    lamba = {"id": LAMBA, "name": "Lamba", "base": {"x": 0, "y": 0}, "entities": pieces}
    mixed = [BLOCKS[0], lamba]
    before = [{k: v for k, v in b.items() if k != "id"} for b in mixed]
    after = [before[0], {**before[1], "entities": pieces[:1]}]
    merged = [before[0], {**before[1], "entities": [pieces[0], {**pieces[1], "layerId": "yol"}]}]
    return [{"name": "Birleştir: blok tanımlarının kaynak katmandaki nesneleri hedef katmana geçer",
             "setup": {**setup(t), "blocks": mixed},
             "steps": [step("execute", {"operation": "merge", "layer": "yol", "layers": ["bos"]}, edited("yol", removed_=["bos"]),
                            {"ids": IDS, "layers": removed(t, "bos"), "blocks": merged, "canUndo": True}),
                       step("undo", returns="Katmanları birleştir", expect={"layers": t, "blocks": before})]},
            {"name": "Sil: blok tanımlarının o katmandaki nesneleri de gider; tanım kalır, geri alma onları da getirir",
             "setup": {**setup(t), "blocks": mixed},
             "steps": [step("execute", {"operation": "remove", "layer": "bos"}, edited("bos"),
                            {"ids": IDS, "layers": removed(t, "bos"), "blocks": after, "canUndo": True}),
                       step("undo", returns="Katman sil", expect={"ids": IDS, "layers": t, "blocks": before, "canUndo": False}),
                       step("redo", returns="Katman sil", expect={"layers": removed(t, "bos"), "blocks": after})]}]


# ── Names, `0` and Defpoints (docs/adr/9507 §14) ─────────────────────────────

CHARACTERS = "< > / \\ \" : ; ? * | = ` '"


def fixed_tree():
    return edit_layers() + [node("0", "0"), node("olcu-noktasi", "DefPoints"), node("cerceve", "Çerçeve", "group", [node("pafta", "Pafta")])]


def refused_character(c):
    return f"Katmanın adında “{c}” olamaz: DXF ve DWG {CHARACTERS} karakterlerini kabul etmez. Adı onlarsız yazın."


def name_taken(name):
    return f"“{name}” adlı bir katman zaten var; büyük ve küçük harf ayrı ad yapmaz. Başka bir ad yazın."


def fixed_name(name):
    return f"“{name}” katmanının adı değişmez: DWG ve DXF onu bu adla tanır."


def name_cases(operation, given, t):
    """The names a layer cannot have, for the operation that gives one (`given`: its other fields)."""
    asked = lambda name: {"operation": operation, **given, "name": name}
    long = "a" * 256
    return [
        refused(f"Ad ({operation}): dosyaların kabul etmediği karakter", asked("Duvar/Dış"), "invalid_layer_name", refused_character("/"), "name", t),
        refused(f"Ad ({operation}): ilk yasak karakter söylenir", asked("a|b*c"), "invalid_layer_name", refused_character("|"), "name", t),
        refused(f"Ad ({operation}): iki satır", asked("Duvar\nDış"), "invalid_layer_name", "Katmanın adı tek satırdır; satır sonu ve sekme olmadan yazın.", "name", t),
        refused(f"Ad ({operation}): 256 harf", asked(long), "invalid_layer_name", "Katmanın adı en çok 255 harf olur; bu 256. Kısa bir ad yazın.", "name", t),
        refused(f"Ad ({operation}): başka katmanın adı", asked("Yol"), "invalid_layer_name", name_taken("Yol"), "name", t),
        refused(f"Ad ({operation}): başka katmanın adı, harf büyüklüğü ayrı", asked(" YOL "), "invalid_layer_name", name_taken("Yol"), "name", t),
    ]


def fixed_removals():
    t = fixed_tree()
    held = [node("0-grubu", "Dosya", "group", [node("0", "0")])] + edit_layers()
    zero, points = "“0” her çizimde bulunur", "ölçülerin tanım noktaları onun üstündedir"
    refuse = lambda name, layer, message, tree: {
        "name": name, "setup": setup(tree),
        "steps": [step("execute", {"operation": "remove", "layer": layer}, failed("layer_refused", message, "layer"), unchanged(tree))]}
    return [
        refuse("Sil: 0 katmanı silinmez", "0", f"“0” katmanı silinemez: {zero}.", t),
        refuse("Sil: Defpoints silinmez, harf büyüklüğüne bakılmaz", "olcu-noktasi", f"“DefPoints” katmanı silinemez: {points}.", t),
        refuse("Sil: 0'ı içeren grup silinmez", "0-grubu", f"“Dosya” grubu “0” katmanını içeriyor; silinemez: {zero}.", held),
    ]


def fixed_flags():
    t = fixed_tree()
    asked = lambda name, input_, code, message, path: {
        "name": name, "setup": setup(t), "steps": [step("execute", input_, failed(code, message, path), unchanged(t))]}
    return [
        asked("Yeniden adlandır: 0'ın adı değişmez", {"operation": "rename", "layer": "0", "name": "Sıfır"}, "invalid_layer_name", fixed_name("0"), "name"),
        asked("Yeniden adlandır: Defpoints'in adı değişmez", {"operation": "rename", "layer": "olcu-noktasi", "name": "Noktalar"}, "invalid_layer_name",
              fixed_name("DefPoints"), "name"),
        asked("Yeniden adlandır: 0 adı alınmaz", {"operation": "rename", "layer": "yol", "name": "0"}, "invalid_layer_name", name_taken("0"), "name"),
        asked("Yazdır: Defpoints yazdırılmaz", {"operation": "plot", "layer": "olcu-noktasi", "value": True}, "layer_refused",
              "“DefPoints” katmanı hiç yazdırılmaz: ölçülerin tanım noktaları onun üstündedir. Yazdırılacak nesneleri başka bir katmana taşıyın.", "layer"),
        {"name": "Yeniden adlandır: kendi adının harfleri değişir; grubun adı bir katmanınkiyle aynı olabilir", "setup": setup(t),
         "steps": [step("execute", {"operation": "rename", "layer": "yol", "name": "YOL"}, set_result(), edit_flags(changed(t, "yol", name="YOL"))),
                   step("execute", {"operation": "rename", "layer": "cerceve", "name": "YOL"}, set_result(),
                        {"layers": changed(changed(t, "yol", name="YOL"), "cerceve", name="YOL")})]},
    ]


def edit_layers():
    return [
        node("kadastro", "Kadastro", "group", [node("parsel", "Parsel", style=BLUE, fields=[ADA]), node("bina", "Bina", locked=True)]),
        node("yol", "Yol"),
        node("bos", "Boş"),
        node("arsiv", "Arşiv", "group", [node("eski", "Eski")], expanded=False),
        node("koruma", "Koruma alanı", "group", [node("sit", "Sit alanı")], locked=True),
        node("gizli", "Gizli", visible=False),
    ]


ENTITIES = [
    {"kind": "polygon", "id": 1, "layerId": "parsel", "color": "#E5484D", "attrs": {"Ada": "101", "Nitelik": "Arsa"}, "pts": rect(X, Y, 40, 30)},
    {"kind": "polygon", "id": 2, "layerId": "parsel", "attrs": {"Ada": "102"}, "pts": rect(X + 40, Y, 20, 20)},
    {"kind": "polygon", "id": 3, "layerId": "bina", "attrs": {}, "pts": rect(X + 5, Y + 5, 10, 10)},
    {"kind": "line", "id": 4, "layerId": "yol", "attrs": {}, "a": {"x": X - 10, "y": Y + 40}, "b": {"x": X + 120, "y": Y + 40}},
    {"kind": "insert", "id": 5, "layerId": "yol", "attrs": {"NO": "A-1"}, "block": AGAC, "p": {"x": X + 50, "y": Y + 45}, "scale": 1, "rotation": 0},
    {"kind": "point", "id": 6, "layerId": "gizli", "attrs": {}, "p": {"x": X + 10, "y": Y + 60}},
]
IDS = [e["id"] for e in ENTITIES]


def setup(layers, entities=ENTITIES, active="parsel", **settings):
    return {
        "format": "kentos.document",
        "version": 1,
        "name": "Katman ağacı",
        "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad", "plotScale": 1000,
                     "workspace": "cad", "drawingFont": "barlow", **copy.deepcopy(settings)},
        "origin": {"x": X, "y": Y},
        "layers": copy.deepcopy(layers),
        "activeLayer": active,
        "entities": copy.deepcopy(entities),
        "styles": {"items": [], "categories": []},
        "blocks": copy.deepcopy(BLOCKS),
    }


# ── The tree as plain JSON ───────────────────────────────────────────────────

def walk(nodes, parent=None):
    """Every node in the tree's order (a group before what it holds), with its group."""
    for n in nodes:
        yield n, parent
        yield from walk(n["children"], n)


def get(nodes, id_):
    return next((n for n, _ in walk(nodes) if n["id"] == id_), None)


def parent_of(nodes, id_):
    return next((p for n, p in walk(nodes) if n["id"] == id_), None)


def list_of(nodes, group):
    return nodes if group is None else get(nodes, group)["children"]


def place_of(nodes, id_):
    p = parent_of(nodes, id_)
    lst = list_of(nodes, p["id"] if p else None)
    return (p["id"] if p else None, [n["id"] for n in lst].index(id_))


def leaves(n):
    if n["type"] == "layer":
        return [n["id"]]
    return [i for c in n["children"] for i in leaves(c)]


def locked(nodes, id_):
    """Locked by itself or a group above it."""
    n, chain = get(nodes, id_), []
    while n is not None:
        chain.append(n)
        n = parent_of(nodes, n["id"])
    return any(x["locked"] for x in chain)


def changed(nodes, id_, **fields):
    out = copy.deepcopy(nodes)
    get(out, id_).update(copy.deepcopy(fields))
    return out


def removed(nodes, id_):
    out = copy.deepcopy(nodes)
    p = parent_of(out, id_)
    lst = list_of(out, p["id"] if p else None)
    lst[:] = [n for n in lst if n["id"] != id_]
    return out


def inserted(nodes, n, group, index=None):
    out = copy.deepcopy(nodes)
    lst = list_of(out, group)
    lst.insert(len(lst) if index is None else min(index, len(lst)), copy.deepcopy(n))
    return out


def container(nodes, parent):
    """The group a node added beside or into `parent` goes into (docs/adr/0076): `parent` when a group, its group
    when a layer, the top when none."""
    if parent is None:
        return None
    n = get(nodes, parent)
    if n["type"] == "group":
        return n["id"]
    p = parent_of(nodes, parent)
    return p["id"] if p else None


def names(nodes):
    return {n["name"] for n, _ in walk(nodes)}


def unique(nodes, base):
    """`base`, else `base 2`, `base 3` … (one of its kind among every node's name)."""
    if base not in names(nodes):
        return base
    i = 2
    while f"{base} {i}" in names(nodes):
        i += 1
    return f"{base} {i}"


def moved(nodes, id_, group, index=None):
    """A node with everything under it out of its place, into `group` at `index` among what is left there."""
    n = copy.deepcopy(get(nodes, id_))
    return inserted(removed(nodes, id_), n, group, index)


# ── The objects ──────────────────────────────────────────────────────────────

def on(entities, layer):
    return [e for e in entities if e["layerId"] == layer]


def by_id(entities):
    return {str(e["id"]): e for e in entities}


# ── Steps ────────────────────────────────────────────────────────────────────

def step(op, input_=None, result=None, expect=None, **extra):
    s = {"op": op}
    if input_ is not None:
        s["input"] = input_
    if result is not None:
        s["result"] = result
    s.update(extra)
    if expect is not None:
        s["expect"] = expect
    return s


def completed(output, warnings=()):
    return {"status": "completed", "output": output, "warnings": list(warnings)}


def failed(code, message, path=None):
    error = {"code": code, "message": message}
    if path is not None:
        error["path"] = path
    return {"status": "failed", "error": error}


VALID = {"status": "completed", "output": None, "warnings": []}


def unchanged(layers, ids=IDS):
    return {"ids": ids, "canUndo": False, "canRedo": False, "dirty": False, "revision": "same", "layers": layers}


def refused(name, input_, code, message, path, layers, ids=IDS):
    return {"name": name, "steps": [step("execute", input_, failed(code, message, path), unchanged(layers, ids))]}


def conflict_case(name, first, second, after):
    """A write, then one prepared against the revision before it: nothing written, `conflict`."""
    return {
        "name": name,
        "steps": [
            step("captureRevision", **{"as": "once"}),
            first,
            step("execute", {**second, "expectedRevision": "$once"},
                 {"status": "conflict", "error": {"code": "revision_conflict", "message": CONFLICT, "path": "expectedRevision", "revision": "$current"}},
                 {"revision": "same", **after}),
        ],
    }


def not_found(id_):
    return f"“{id_}” kimlikli katman ya da grup çizimde yok. Var olan bir düğümün kimliğini verin."


# ── cad.layers.edit ──────────────────────────────────────────────────────────

def edited(layer=None, changed_=True, objects=0, removed_=(), blocks=(), kept=0):
    """`cad.layers.edit`'s answer; `layer` is `$layer` for a node the command adds."""
    out = {"changed": changed_, "objects": objects, "removed": list(removed_), "blocks": list(blocks), "kept": kept, "revision": "$current"}
    if layer is not None:
        out["layer"] = layer
    return completed(out)


def purge_rule(nodes, entities, blocks, active, asked_layers, asked_groups, asked_blocks):
    """docs/adr/0177 §5 over the asked ones alone: what goes, in the
    order it goes (layers in the tree's order, groups deepest first, definitions in rounds), and how many asked stay."""
    can = set()
    for n, _ in walk(nodes):
        if locked(nodes, n["id"]):
            continue
        if n["type"] == "layer" and n["id"] != active:
            can.add(("layers", n["id"]))
        if n["type"] == "group":
            can.add(("groups", n["id"]))
    for b in blocks:
        can.add(("blocks", b["id"]))
    asked = {("layers", i) for i in asked_layers} | {("groups", i) for i in asked_groups} | {("blocks", i) for i in asked_blocks}
    going = asked & can
    while True:
        used = set()
        for e in entities:
            used.add(("layers", e["layerId"]))
            if e["kind"] == "insert":
                used.add(("blocks", e["block"]))
        for b in blocks:
            if ("blocks", b["id"]) not in going:
                for e in b["entities"]:
                    used.add(("layers", e["layerId"]))
                    if e["kind"] == "insert":
                        used.add(("blocks", e["block"]))
        for n, p in walk(nodes):
            kind = "layers" if n["type"] == "layer" else "groups"
            if (kind, n["id"]) not in going and p is not None:
                used.add(("groups", p["id"]))
        before = len(going)
        going -= used
        if len(going) == before:
            break
    gone_layers = [n["id"] for n, _ in walk(nodes) if n["type"] == "layer" and ("layers", n["id"]) in going]

    def deepest(ns, out):
        for n in ns:
            deepest(n["children"], out)
            if n["type"] == "group" and ("groups", n["id"]) in going:
                out.append(n["id"])
        return out

    gone_groups = deepest(nodes, [])
    left = [b for b in blocks if ("blocks", b["id"]) in going]
    gone_blocks = []
    while left:
        inside = {e["block"] for b in left for e in b["entities"] if e["kind"] == "insert"}
        now = [b["id"] for b in left if b["id"] not in inside]
        if not now:
            break
        gone_blocks += now
        left = [b for b in left if b["id"] not in now]
    return gone_layers, gone_groups, gone_blocks, len(asked) - len(going)


def found_all(nodes, entities, blocks, active):
    """What the purge takes when nothing is named: every unlocked layer and group and every definition."""
    layers = [n["id"] for n, _ in walk(nodes) if n["type"] == "layer" and not locked(nodes, n["id"])]
    groups = [n["id"] for n, _ in walk(nodes) if n["type"] == "group" and not locked(nodes, n["id"])]
    gl, gg, gb, _ = purge_rule(nodes, entities, blocks, active, layers, groups, [b["id"] for b in BLOCKS])
    return gl, gg, gb


def edit_cases():
    t = edit_layers()
    out = []
    E = by_id(ENTITIES)

    # add
    new = node("$layer", "Yeni katman", style=NEW)
    after = inserted(t, new, None)
    out.append({"name": "Ekle: adı verilmeyen katman “Yeni katman”, en üstte en sona, varsayılan stille; adımı “Katman ekle”",
                "steps": [step("execute", {"operation": "add"}, edited("$layer"),
                               {"ids": IDS, "layers": after, "canUndo": True, "dirty": True, "revision": "changed", "activeLayer": "parsel"}),
                          step("undo", returns="Katman ekle", expect={"layers": t, "canRedo": True}),
                          step("redo", returns="Katman ekle", expect={"layers": after})]})
    taken = inserted(t, node("yeni", "Yeni katman"), None)
    out.append({"name": "Ekle: “Yeni katman” varsa “Yeni katman 2”",
                "setup": setup(taken),
                "steps": [step("execute", {"operation": "add"}, edited("$layer"),
                               {"layers": inserted(taken, node("$layer", unique(taken, "Yeni katman"), style=NEW), None)})]})
    group = node("$layer", "Mimari", "group", style=DEFAULT)
    out.append({"name": "Ekle: grup; adımı “Grup ekle”; grup etkin katman olmaz",
                "steps": [step("execute", {"operation": "add", "kind": "group", "name": "  Mimari ", "activate": True}, edited("$layer"),
                               {"layers": inserted(t, group, None), "activeLayer": "parsel"}),
                          step("undo", returns="Grup ekle", expect={"layers": t})]})
    duvar = node("$layer", "Duvar", style={"color": "#FF0000", "lineType": "dashed", "lineWeight": 0.5})
    into = container(t, "bina")
    out.append({"name": "Ekle: bir katmanın yanına (grubuna) ilk sıraya, stiliyle, etkin; geri alma etkin katmanı geri verir",
                "steps": [step("execute", {"operation": "add", "name": "Duvar", "parent": "bina", "index": 0, "color": "#FF0000", "lineType": "dashed",
                                           "lineWeight": 0.5, "activate": True}, edited("$layer"),
                               {"layers": inserted(t, duvar, into, 0), "activeLayer": "$layer"}),
                          step("undo", returns="Katman ekle", expect={"layers": t, "activeLayer": "parsel"})]})
    opened = changed(t, "arsiv", expanded=True)
    hidden_new = node("$layer", "Taslak", style=NEW, visible=False, locked=True)
    out.append({"name": "Ekle: kapalı gruba giren düğüm grubu açar; geri almada grup açık kalır (görünüm); gizli ve kilitli verilebilir",
                "steps": [step("execute", {"operation": "add", "name": "Taslak", "parent": "eski", "visible": False, "locked": True}, edited("$layer"),
                               {"layers": inserted(opened, hidden_new, "arsiv")}),
                          step("undo", returns="Katman ekle", expect={"layers": opened})]})
    out.append({"name": "Plan: eklenecek katmanın kimliği; yazmaz",
                "steps": [step("plan", {"operation": "add", "name": "Duvar"}, edited("$layer"), unchanged(t))]})
    out.append(refused("Ekle: boş ad", {"operation": "add", "name": "  "}, "empty_name", "Katmanın adı boş olamaz; bir ad yazın ya da adı vermeyin.", "name", t))
    out += name_cases("add", {}, t) + name_cases("duplicate", {"layer": "parsel"}, t)
    out.append(refused("Ekle: çizimde olmayan üst düğüm", {"operation": "add", "parent": "yok"}, "layer_not_found", not_found("yok"), "parent", t))
    out.append(refused("Ekle: renk değil", {"operation": "add", "color": "kırmızı"}, "invalid_color",
                       "“kırmızı” bir katman rengi değil; #rrggbb, aci:1–aci:255 ya da fg, fg-dim, ink, paper yazın.", "color", t))
    out.append(refused("Ekle: kalınlık 100 mm'den büyük", {"operation": "add", "lineWeight": 150}, "invalid_line_weight",
                       "Çizgi kalınlığı 0 ile 100 mm arasında bir sayı olmalı (0 en ince çizgidir). Bir kalınlık ya da “Katmana göre” seçin.", "lineWeight", t))

    # style
    for given, label, why in (
        ({"color": "#00AA00"}, "Katman rengi", "yalnız renk"),
        ({"lineType": "dashdot"}, "Çizgi tipi", "yalnız çizgi tipi"),
        ({"lineWeight": 0.7}, "Çizgi kalınlığı", "yalnız kalınlık"),
        ({"color": "ink", "lineWeight": 0.7}, "Katman stili", "birden çok"),
        # A number of the colour index stays a number, the default weight is not 0.25 mm of its own, and a layer may be
        # transparent (docs/adr/9507 §5–§7).
        ({"color": "aci:30"}, "Katman rengi", "renk numarası"),
        ({"transparency": 0.5}, "Katman saydamlığı", "yalnız saydamlık"),
        ({"lineWeightDefault": True}, "Çizgi kalınlığı", "varsayılan kalınlık"),
        ({"lineWeightDefault": True, "lineWeight": 0.7}, "Çizgi kalınlığı", "varsayılan kalınlık verilen kalınlığın yerine geçer"),
    ):
        style = {**BLUE, **given}
        if given.get("lineWeightDefault"):
            style["lineWeight"] = 0.25
        after = changed(t, "parsel", style=style)
        out.append({"name": f"Stil: {why}; adımı “{label}”",
                    "steps": [step("execute", {"operation": "style", "layer": "parsel", **given}, edited("parsel"),
                                   {"layers": after, "canUndo": True, "ids": IDS}),
                              step("undo", returns=label, expect={"layers": t})]})
    dressed = changed(t, "parsel", style={**BLUE, "lineWeight": 0.25, "lineWeightDefault": True, "transparency": 0.5})
    out.append({"name": "Stil: verilen kalınlık varsayılanı, 0 saydamlık saydamlığı kaldırır", "setup": setup(dressed, ENTITIES, "parsel"),
                "steps": [step("execute", {"operation": "style", "layer": "parsel", "lineWeight": 0.25, "transparency": 0}, edited("parsel"),
                               {"layers": changed(t, "parsel", style={**BLUE, "lineWeight": 0.25}), "canUndo": True}),
                          step("undo", returns="Katman stili", expect={"layers": dressed})]})
    out.append(refused("Stil: saydamlık 0,9'dan çok", {"operation": "style", "layer": "parsel", "transparency": 0.95}, "invalid_transparency",
                       "Saydamlık 0 ile 0,9 arasında olmalı (%0–90). Bir saydamlık yazın; 0 saydam yapmaz.", "transparency", t))
    out.append(refused("Stil: renk numarası 255'ten büyük", {"operation": "style", "layer": "parsel", "color": "aci:256"}, "invalid_color",
                       "“aci:256” bir katman rengi değil; #rrggbb, aci:1–aci:255 ya da fg, fg-dim, ink, paper yazın.", "color", t))
    out.append({"name": "Stil: kilitli katman ve grup da alır (görünüştür)",
                "steps": [step("execute", {"operation": "style", "layer": "bina", "color": "fg-dim"}, edited("bina"),
                               {"layers": changed(t, "bina", style={**STYLE, "color": "fg-dim"})}),
                          step("execute", {"operation": "style", "layer": "koruma", "lineType": "dotted"}, edited("koruma"),
                               {"layers": changed(changed(t, "bina", style={**STYLE, "color": "fg-dim"}), "koruma", style={**STYLE, "lineType": "dotted"})})]})
    out.append({"name": "Stil: aynı değerler bir şey yazmaz",
                "steps": [step("execute", {"operation": "style", "layer": "parsel", "color": "#0090FF"}, edited("parsel", False), unchanged(t))]})
    # A project line type with a pattern (docs/adr/0313 §1): its nearest built-in written as the line type.
    nk = {"name": "NK", "elements": [{"length": 5.0}, {"length": -1.0}, {"length": 0.0}, {"length": -1.0}], "unit": "paper"}
    patterned = setup(t, ENTITIES, "parsel", lineTypes=[nk])
    out.append({"name": "Stil: desen; çizgi tipi desenin en yakın yerleşik tipi; adımı “Çizgi tipi”", "setup": patterned,
                "steps": [step("execute", {"operation": "style", "layer": "parsel", "linePattern": "nk"}, edited("parsel"),
                               {"layers": changed(t, "parsel", style={**BLUE, "lineType": "dashdot", "linePattern": "nk"}), "canUndo": True}),
                          step("undo", returns="Çizgi tipi", expect={"layers": t})]})
    with_pattern = changed(t, "parsel", style={**BLUE, "lineType": "dashdot", "linePattern": "NK"})
    out.append({"name": "Stil: yerleşik tip tek başına deseni kaldırır",
                "setup": setup(with_pattern, ENTITIES, "parsel", lineTypes=[nk]),
                "steps": [step("execute", {"operation": "style", "layer": "parsel", "lineType": "dashed"}, edited("parsel"),
                               {"layers": changed(t, "parsel", style={**BLUE, "lineType": "dashed"})})]})
    out.append({"name": "Stil: desen null deseni kaldırır, çizgi tipi kalır",
                "setup": setup(with_pattern, ENTITIES, "parsel", lineTypes=[nk]),
                "steps": [step("execute", {"operation": "style", "layer": "parsel", "linePattern": None}, edited("parsel"),
                               {"layers": changed(t, "parsel", style={**BLUE, "lineType": "dashdot"})})]})
    out.append({**refused("Stil: desen projede yok", {"operation": "style", "layer": "parsel", "linePattern": "YOK"}, "line_type_not_found",
                          "“YOK” adlı çizgi tipi projede yok. Çizgi tipleri penceresinden yükleyin ya da var olan bir adı verin.",
                          "linePattern", t), "setup": patterned})
    out.append(refused("Stil: katmansız", {"operation": "style", "color": "ink"}, "no_layer", "İşlemin katmanını ya da grubunu kimliğiyle verin (layer).", "layer", t))
    out.append({"name": "Stil: değişecek bir şey yok",
                "steps": [step("execute", {"operation": "style", "layer": "parsel"},
                               failed("nothing_to_set", "Değişecek bir şey yok: color, lineType, lineWeight ya da transparency verin."), unchanged(t))]})

    # move
    after = moved(t, "yol", "kadastro", 0)
    out.append({"name": "Taşı: katman bir grubun başına; adımı “Katmanı taşı”; nesneler katmanında kalır",
                "steps": [step("execute", {"operation": "move", "layer": "yol", "parent": "kadastro", "index": 0}, edited("yol"),
                               {"layers": after, "ids": IDS, "entities": {"4": E["4"]}, "canUndo": True}),
                          step("undo", returns="Katmanı taşı", expect={"layers": t}),
                          step("redo", returns="Katmanı taşı", expect={"layers": after})]})
    after = moved(t, "kadastro", None)
    out.append({"name": "Taşı: grup altındakilerle en alta (parent ve index yok); etkin katman değişmez",
                "steps": [step("execute", {"operation": "move", "layer": "kadastro"}, edited("kadastro"), {"layers": after, "activeLayer": "parsel"}),
                          step("undo", returns="Katmanı taşı", expect={"layers": t})]})
    after = moved(t, "bos", None, 0)
    out.append({"name": "Taşı: aynı grupta yukarı",
                "steps": [step("execute", {"operation": "move", "layer": "bos", "index": 0}, edited("bos"), {"layers": after}),
                          step("undo", returns="Katmanı taşı", expect={"layers": t})]})
    _, here = place_of(t, "yol")
    out.append({"name": "Taşı: aynı yere bir şey yazmaz",
                "steps": [step("execute", {"operation": "move", "layer": "yol", "index": here}, edited("yol", False), unchanged(t))]})
    out.append(refused("Taşı: üst düğüm katman", {"operation": "move", "layer": "yol", "parent": "parsel"}, "not_a_group",
                       "“Parsel” bir katman; düğüm yalnız bir grubun içine taşınır. Bir grubun kimliğini verin ya da parent'ı vermeyin (en üst).", "parent", t))
    out.append(refused("Taşı: kendi içine", {"operation": "move", "layer": "kadastro", "parent": "kadastro"}, "move_into_itself",
                       "“Kadastro” kendi içine ya da altındaki bir gruba taşınamaz.", "parent", t))
    out.append(refused("Taşı: kilitli katman", {"operation": "move", "layer": "bina", "parent": "arsiv"}, "layer_locked",
                       "“Bina” katmanı kilitli; taşınamaz. Kilidini Katmanlar panelinden açın.", "layer", t))
    out.append(refused("Taşı: kilitli gruba", {"operation": "move", "layer": "yol", "parent": "koruma"}, "layer_locked",
                       "“Koruma alanı” grubu kilitli; içine düğüm taşınamaz. Kilidini Katmanlar panelinden açın.", "parent", t))
    out.append(refused("Taşı: çizimde olmayan düğüm", {"operation": "move", "layer": "yok"}, "layer_not_found", not_found("yok"), "layer", t))

    # remove
    gone = [e for e in ENTITIES if e["layerId"] != "yol"]
    out.append({"name": "Sil: katman üzerindeki nesnelerle; adımı “Katman sil”; geri alma ikisini birden geri getirir",
                "steps": [step("execute", {"operation": "remove", "layer": "yol"}, edited("yol", objects=2),
                               {"ids": [e["id"] for e in gone], "layers": removed(t, "yol"), "canUndo": True}),
                          step("undo", returns="Katman sil", expect={"ids": IDS, "layers": t, "entities": {"4": E["4"], "5": E["5"]}})]})
    out.extend(removed_from_blocks(t))
    out.extend(fixed_removals())
    out.append({"name": "Sil: boş grup altındakilerle",
                "steps": [step("execute", {"operation": "remove", "layer": "arsiv"}, edited("arsiv"), {"ids": IDS, "layers": removed(t, "arsiv")})]})
    out.append(refused("Sil: etkin katman", {"operation": "remove", "layer": "parsel"}, "layer_refused",
                       "“Parsel” etkin katman; silinemez. Önce başka bir katmanı etkinleştirin.", "layer", t))
    out.append(refused("Sil: etkin katmanı içeren grup", {"operation": "remove", "layer": "kadastro"}, "layer_refused",
                       "“Kadastro” grubu etkin katmanı (“Parsel”) içeriyor; silinemez. Önce grubun dışındaki bir katmanı etkinleştirin.", "layer", t))
    out.append(refused("Sil: kilitli grup", {"operation": "remove", "layer": "koruma"}, "layer_refused",
                       "“Koruma alanı” grubu kilitli; silinemez. Kilidi Katmanlar panelinden açın.", "layer", t))

    # duplicate
    source = get(t, "parsel")
    copy_node = node("$layer", unique(t, "Parsel kopyası"), style=source["style"], fields=source["fields"])
    after = inserted(t, copy_node, container(t, "parsel"))
    copies = [dict(e, id=7 + i, layerId="$layer:1") for i, e in enumerate(on(ENTITIES, "parsel"))]
    out.append({"name": "Kopyasını oluştur: aynı gruba “Parsel kopyası”, stili, alanları ve nesnelerin kopyalarıyla; adımı “Katmanı kopyala”",
                "steps": [step("execute", {"operation": "duplicate", "layer": "parsel"}, edited("$layer", objects=2),
                               {"ids": IDS + [7, 8], "entities": by_id(copies), "uids": {"7": "new", "8": "new"}, "layers": after, "canUndo": True}),
                          step("undo", returns="Katmanı kopyala", expect={"ids": IDS, "layers": t})]})
    gizli = get(t, "gizli")
    after = inserted(t, node("$layer", "Gizli 2024", style=gizli["style"], visible=False), None)
    out.append({"name": "Kopyasını oluştur: verilen adla; görünürlüğü kaynağınki",
                "steps": [step("execute", {"operation": "duplicate", "layer": "gizli", "name": "Gizli 2024"},
                               {**edited("$layer", objects=1), "warnings": [{"code": "layer_hidden", "message": "“Gizli 2024” katmanı gizli; çizilen nesne görünmeyecek.",
                                                                              "path": "layerId"}]},
                               {"ids": IDS + [7], "entities": {"7": dict(E["6"], id=7, layerId="$layer:1")}, "layers": after})]})
    # Everything of the object's own goes with the copy (docs/adr/9507 §4): its look, its attributes, its symbol.
    own = {"color": "#30A46C", "lineWeight": 0.5, "lineType": "dashed", "lineTypeScale": 2.5, "transparency": 0.4, "order": 3}
    styled = [dict(e, **own) if e["id"] == 4 else e for e in ENTITIES]
    after = inserted(t, node("$layer", unique(t, "Yol kopyası"), style=get(t, "yol")["style"]), container(t, "yol"))
    copies = [dict(e, id=7 + i, layerId="$layer:1") for i, e in enumerate(on(styled, "yol"))]
    out.append({"name": "Kopyasını oluştur: nesnenin kendi çizgi tipi, ölçeği, saydamlığı ve sırası da kopyalanır",
                "setup": setup(t, styled),
                "steps": [step("execute", {"operation": "duplicate", "layer": "yol"}, edited("$layer", objects=2),
                               {"ids": IDS + [7, 8], "entities": by_id(copies), "layers": after, "canUndo": True}),
                          step("undo", returns="Katmanı kopyala", expect={"ids": IDS, "layers": t})]})
    out.append(refused("Kopyasını oluştur: kilitli katman", {"operation": "duplicate", "layer": "bina"}, "layer_locked",
                       "“Bina” katmanı kilitli; kopyası oluşturulmaz. Kilidini Katmanlar panelinden açın.", "layer", t))
    out.append(refused("Kopyasını oluştur: grup", {"operation": "duplicate", "layer": "kadastro"}, "not_a_layer",
                       "“Kadastro” bir katman grubu; bu işlem yalnız katmanın olur. Grubun bir katmanını verin.", "layer", t))

    # merge
    merged_entities = {str(e["id"]): dict(e, layerId="yol") for e in on(ENTITIES, "parsel")}
    after = removed(t, "parsel")
    out.append({"name": "Birleştir: etkin katman kaynaksa hedef etkin olur (adımın dışında); nesneler hedefe, kaynak silinir; adımı “Katmanları birleştir”",
                "steps": [step("execute", {"operation": "merge", "layer": "yol", "layers": ["parsel", "yol", "parsel"]},
                               edited("yol", objects=2, removed_=["parsel"]),
                               {"ids": IDS, "entities": merged_entities, "layers": after, "activeLayer": "yol", "canUndo": True}),
                          step("undo", returns="Katmanları birleştir", expect={"ids": IDS, "layers": t, "entities": {"1": E["1"], "2": E["2"]}, "activeLayer": "yol"})]})
    out.append({"name": "Birleştir: boş katmanlar da; nesnesiz",
                "steps": [step("execute", {"operation": "merge", "layer": "yol", "layers": ["bos", "eski"]}, edited("yol", removed_=["bos", "eski"]),
                               {"ids": IDS, "layers": removed(removed(t, "bos"), "eski")})]})
    out.append(refused("Birleştir: kaynak yok (yalnız hedef)", {"operation": "merge", "layer": "yol", "layers": ["yol"]}, "no_layers",
                       "Hedefe birleşecek katmanları kimlikleriyle verin (layers); hedefin kendisi sayılmaz.", "layers", t))
    out.append(refused("Birleştir: hedef kilitli", {"operation": "merge", "layer": "bina", "layers": ["bos"]}, "layer_locked",
                       "“Bina” katmanı kilitli; birleştirilemez. Kilidini Katmanlar panelinden açın.", "layer", t))
    out.append(refused("Birleştir: kaynak grup", {"operation": "merge", "layer": "yol", "layers": ["bos", "arsiv"]}, "not_a_layer",
                       "“Arşiv” bir katman grubu; bu işlem yalnız katmanın olur. Grubun bir katmanını verin.", "layers[1]", t))
    out.append(refused("Birleştir: kaynak kilitli (grubundan)", {"operation": "merge", "layer": "yol", "layers": ["sit"]}, "layer_locked",
                       "“Sit alanı” katmanı kilitli; birleştirilemez. Kilidini Katmanlar panelinden açın.", "layers[0]", t))

    # fields
    nitelik = {"name": "Nitelik", "kind": "text"}
    after = changed(t, "parsel", fields=[ADA, nitelik])
    out.append({"name": "Alanlar: katmanın alanları; adımı “Alanlar”",
                "steps": [step("execute", {"operation": "fields", "layer": "parsel", "fields": [ADA, nitelik]}, edited("parsel"), {"layers": after, "canUndo": True}),
                          step("undo", returns="Alanlar", expect={"layers": t})]})
    ada_no = {"name": "Ada no", "kind": "text"}
    renamed = {str(e["id"]): dict(e, attrs={("Ada no" if k == "Ada" else k): v for k, v in e["attrs"].items()}) for e in on(ENTITIES, "parsel")}
    out.append({"name": "Alanlar: yeniden adlandırma nesnelerin anahtarlarını da değiştirir, değerler kalır",
                "steps": [step("execute", {"operation": "fields", "layer": "parsel", "fields": [ada_no], "renames": [{"from": "Ada", "to": "Ada no"}]},
                               edited("parsel"), {"layers": changed(t, "parsel", fields=[ada_no]), "entities": renamed}),
                          step("undo", returns="Alanlar", expect={"layers": t, "entities": {"1": E["1"], "2": E["2"]}})]})
    no_fields = copy.deepcopy(t)
    get(no_fields, "parsel").pop("fields")
    out.append({"name": "Alanlar: fields verilmezse alanlar kalkar; değerler öznitelik olarak kalır",
                "steps": [step("execute", {"operation": "fields", "layer": "parsel"}, edited("parsel"), {"layers": no_fields, "ids": IDS, "entities": {"1": E["1"]}})]})
    out.append({"name": "Alanlar: aynı alanlar bir şey yazmaz",
                "steps": [step("execute", {"operation": "fields", "layer": "parsel", "fields": [ADA]}, edited("parsel", False), unchanged(t))]})
    twice = [ADA, {"name": "ada", "kind": "integer"}]
    out.append(refused("Alanlar: aynı adlı iki alan", {"operation": "fields", "layer": "parsel", "fields": twice}, "invalid_fields",
                       FIELDS.fields_problem(twice), "fields", t))
    out.append(refused("Alanlar: grup", {"operation": "fields", "layer": "kadastro", "fields": [ADA]}, "not_a_layer",
                       "“Kadastro” bir katman grubu; bu işlem yalnız katmanın olur. Grubun bir katmanını verin.", "layer", t))
    out.append(refused("Alanlar: yeniden adlandırma bir nesnede aynı adlı iki öznitelik yapar",
                       {"operation": "fields", "layer": "parsel", "fields": [nitelik], "renames": [{"from": "Ada", "to": "Nitelik"}]}, "layer_refused",
                       "Yeniden adlandırma bir nesnede “Nitelik” adlı iki öznitelik yapıyor; alana başka bir ad verin.", "renames", t))

    # purge
    gl, gg, gb = found_all(t, ENTITIES, BLOCKS, "parsel")
    after = t
    for i in gl + gg:
        if get(after, i) is not None:
            after = removed(after, i)
    out.append({"name": "Temizle: boş katmanlar, boş kalan grup ve kullanılmayan blok; kilitli katman kalır; adımı “Kullanılmayanları temizle”",
                "steps": [step("execute", {"operation": "purge"}, edited(None, removed_=gl + gg, blocks=gb),
                               {"ids": IDS, "layers": after, "blocks": blocks_without_ids({b["id"] for b in BLOCKS} - set(gb)), "canUndo": True}),
                          step("undo", returns="Kullanılmayanları temizle", expect={"layers": t, "blocks": blocks_without_ids({AGAC, LAMBA})})]})
    gl, gg, gb, kept = purge_rule(t, ENTITIES, BLOCKS, "parsel", ["sit", "bos"], [], [])
    out.append({"name": "Temizle: yalnız adı verilenler; kilitli katman kalır ve sayılır; blocks boş: blok silinmez",
                "steps": [step("execute", {"operation": "purge", "layers": ["sit", "bos"], "blocks": []}, edited(None, removed_=gl + gg, blocks=gb, kept=kept),
                               {"layers": removed(t, "bos"), "blocks": blocks_without_ids({AGAC, LAMBA})})]})
    gl, gg, gb, kept = purge_rule(t, ENTITIES, BLOCKS, "parsel", [], ["arsiv"], [AGAC])
    out.append({"name": "Temizle: içindeki katman istenmeyen grup ve kullanılan blok kalır; bir şey yazılmaz",
                "steps": [step("execute", {"operation": "purge", "layers": ["arsiv"], "blocks": [AGAC]}, edited(None, False, removed_=gl + gg, blocks=gb, kept=kept),
                               unchanged(t))]})
    out.append(refused("Temizle: çizimde olmayan blok", {"operation": "purge", "blocks": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6dffff"]}, "unknown_block",
                       "“0192f5a0-7c3e-7d4a-9b1e-4c2f8a6dffff” kimlikli blok tanımı çizimde yok.", "blocks[0]", t))

    # geometry: a layer's type (docs/adr/0622 §5)
    LAYER_TYPE = "Katman türü"
    point_layer = changed(t, "bos", geometry="point")
    out.append({"name": "Katman türü: boş katman nokta katmanı olur; adımı “Katman türü”; geri alınır",
                "steps": [step("execute", {"operation": "geometry", "layer": "bos", "geometry": "point"}, edited("bos"),
                               {"layers": point_layer, "ids": IDS, "canUndo": True, "dirty": True, "revision": "changed"}),
                          step("undo", returns=LAYER_TYPE, expect={"layers": t, "canRedo": True}),
                          step("redo", returns=LAYER_TYPE, expect={"layers": point_layer})]})
    area_layer = changed(t, "parsel", geometry="area")
    out.append({"name": "Katman türü: alanları olan katman alan katmanı olur",
                "steps": [step("execute", {"operation": "geometry", "layer": "parsel", "geometry": "area"}, edited("parsel"),
                               {"layers": area_layer, "ids": IDS, "canUndo": True})]})
    out.append({"name": "Katman türü: mixed türü kaldırır; aynı tür bir şey yazmaz",
                "setup": setup(area_layer),
                "steps": [step("execute", {"operation": "geometry", "layer": "parsel", "geometry": "area"}, edited("parsel", False), unchanged(area_layer)),
                          step("execute", {"operation": "geometry", "layer": "parsel", "geometry": "mixed"}, edited("parsel"),
                               {"layers": t, "canUndo": True}),
                          step("undo", returns=LAYER_TYPE, expect={"layers": area_layer})]})
    out.append({"name": "Katman türü: kilitli katman da alır (nesneleri değişmez)",
                "steps": [step("execute", {"operation": "geometry", "layer": "bina", "geometry": "area"}, edited("bina"),
                               {"layers": changed(t, "bina", geometry="area")})]})
    out.append(refused("Katman türü: alanları olan katman çizgi katmanı olamaz", {"operation": "geometry", "layer": "parsel", "geometry": "line"},
                       "layer_geometry_mismatch",
                       "“Parsel” katmanında 2 alan var; çizgi katmanı olamaz. Bu nesneleri önce türlerine uyan bir katmana taşıyın ya da katmanı Karışık bırakın.",
                       "geometry", t))
    out.append(refused("Katman türü: türleri sayılır (çizgi ve blok olan katman alan olamaz)", {"operation": "geometry", "layer": "yol", "geometry": "area"},
                       "layer_geometry_mismatch",
                       "“Yol” katmanında 1 çizgi, 1 blok var; alan katmanı olamaz. Bu nesneleri önce türlerine uyan bir katmana taşıyın ya da katmanı Karışık bırakın.",
                       "geometry", t))
    out.append(refused("Katman türü: grup", {"operation": "geometry", "layer": "kadastro", "geometry": "area"}, "not_a_layer",
                       "“Kadastro” bir katman grubu; bu işlem yalnız katmanın olur. Grubun bir katmanını verin.", "layer", t))
    out.append(refused("Katman türü: tür verilmedi", {"operation": "geometry", "layer": "bos"}, "nothing_to_set",
                       "Katmanın türünü verin (geometry): point, line, area, annotation ya da mixed.", None, t))
    out.append(refused("Katman türü: katman verilmedi", {"operation": "geometry", "geometry": "point"}, "no_layer",
                       "İşlemin katmanını ya da grubunu kimliğiyle verin (layer).", "layer", t))
    typed_new = node("$layer", "Ağaçlar", style=NEW, geometry="point")
    out.append({"name": "Ekle: türüyle (nokta katmanı)",
                "steps": [step("execute", {"operation": "add", "name": "Ağaçlar", "geometry": "point"}, edited("$layer"),
                               {"layers": inserted(t, typed_new, None)}),
                          step("undo", returns="Katman ekle", expect={"layers": t})]})
    out.append({"name": "Ekle: grubun türü olmaz; mixed türsüz katmandır",
                "steps": [step("execute", {"operation": "add", "kind": "group", "name": "Altyapı", "geometry": "line"}, edited("$layer"),
                               {"layers": inserted(t, node("$layer", "Altyapı", "group", style=DEFAULT), None)})]})

    # validate, revision
    out.append({"name": "Doğrula: yazmaz", "steps": [step("validate", {"operation": "remove", "layer": "yol"}, VALID, unchanged(t))]})
    gl, gg, gb = found_all(t, ENTITIES, BLOCKS, "parsel")
    out.append({"name": "Plan: temizlenecekler; yazmaz", "steps": [step("plan", {"operation": "purge"}, edited(None, removed_=gl + gg, blocks=gb), unchanged(t))]})
    out.append(refused("geçersiz beklenen sürüm", {"operation": "remove", "layer": "yol", "expectedRevision": "on iki"}, "invalid_revision", INVALID_REVISION,
                       "expectedRevision", t))
    out.append(refused("girdinin kuralları sürümden önce", {"operation": "merge", "layer": "yol", "expectedRevision": "on iki"}, "no_layers",
                       "Hedefe birleşecek katmanları kimlikleriyle verin (layers); hedefin kendisi sayılmaz.", "layers", t))
    out.append(conflict_case("sürüm çakışması: hiçbir şey yazılmaz",
                             step("execute", {"operation": "remove", "layer": "bos"}, edited("bos"), {"revision": "changed"}),
                             {"operation": "remove", "layer": "yol"}, {"layers": removed(t, "bos"), "ids": IDS}))
    return out


# ── cad.layers.set ───────────────────────────────────────────────────────────

def set_result(changed_=True, active="parsel"):
    return completed({"changed": changed_, "active": active, "revision": "$current"})


def edit_flags(layers):
    """A change of the layers' flags: dirty, a new revision, one undo step (docs/adr/9507 §11)."""
    return {"layers": layers, "ids": IDS, "dirty": True, "revision": "changed", "canUndo": True}


def isolate(nodes, ids):
    """These nodes, the groups above them and everything under them shown; the rest hidden."""
    out = copy.deepcopy(nodes)
    keep = set()
    for i in ids:
        n = get(out, i)
        stack = [n]
        while stack:
            x = stack.pop()
            keep.add(x["id"])
            stack.extend(x["children"])
        p = parent_of(out, i)
        while p is not None:
            keep.add(p["id"])
            p = parent_of(out, p["id"])
    for n, _ in walk(out):
        n["visible"] = n["id"] in keep
    return out


def set_cases():
    t = edit_layers()
    out = []
    out.append({"name": "Yeniden adlandır: ad kırpılır; bir geri alma adımıdır (ADR 9507 §11)",
                "steps": [step("execute", {"operation": "rename", "layer": "parsel", "name": "  Parsel 2 "}, set_result(), edit_flags(changed(t, "parsel", name="Parsel 2"))),
                          step("undo", returns="Katmanı yeniden adlandır", expect={"layers": t, "canRedo": True}),
                          step("redo", returns="Katmanı yeniden adlandır", expect={"layers": changed(t, "parsel", name="Parsel 2")})]})
    out.append({"name": "Yeniden adlandır: aynı ad bir şey değiştirmez",
                "steps": [step("execute", {"operation": "rename", "layer": "parsel", "name": "Parsel"}, set_result(False), unchanged(t))]})
    out.append({"name": "Gizle: grup; altındakiler grubuyla gizlenir",
                "steps": [step("execute", {"operation": "visible", "layer": "kadastro", "value": False}, set_result(), edit_flags(changed(t, "kadastro", visible=False)))]})
    out.append({"name": "Göster: gizli katman",
                "steps": [step("execute", {"operation": "visible", "layer": "gizli", "value": True}, set_result(), edit_flags(changed(t, "gizli", visible=True)))]})
    out.append({"name": "Göster: zaten görünen bir şey değiştirmez",
                "steps": [step("execute", {"operation": "visible", "layer": "yol", "value": True}, set_result(False), unchanged(t))]})
    out.append({"name": "Kilitle: katman",
                "steps": [step("execute", {"operation": "locked", "layer": "yol", "value": True}, set_result(), edit_flags(changed(t, "yol", locked=True)))]})
    out.append({"name": "Kilidi aç: kilitli katman ve grup",
                "steps": [step("execute", {"operation": "locked", "layer": "bina", "value": False}, set_result(), edit_flags(changed(t, "bina", locked=False))),
                          step("execute", {"operation": "locked", "layer": "koruma", "value": False}, set_result(),
                               edit_flags(changed(changed(t, "bina", locked=False), "koruma", locked=False)))]})
    out.append({"name": "Kilitle: zaten kilitli bir şey değiştirmez",
                "steps": [step("execute", {"operation": "locked", "layer": "bina", "value": True}, set_result(False), unchanged(t))]})
    # Yazdır (docs/adr/0260 §4): only false is kept; true takes the field away.
    out.append({"name": "Yazdırma: katman yazdırılmaz; bir geri alma adımıdır (ADR 0260 §4, 9507 §11)",
                "steps": [step("execute", {"operation": "plot", "layer": "yol", "value": False}, set_result(), edit_flags(changed(t, "yol", plot=False))),
                          step("undo", returns="Katmanın yazdırılması", expect={"layers": t})]})
    out.append({"name": "Yazdırma: grup altındakileriyle yazdırılmaz; yeniden açılınca alan kalkar",
                "steps": [step("execute", {"operation": "plot", "layer": "kadastro", "value": False}, set_result(), edit_flags(changed(t, "kadastro", plot=False))),
                          step("execute", {"operation": "plot", "layer": "kadastro", "value": True}, set_result(), edit_flags(t))]})
    out.append({"name": "Yazdırma: zaten yazdırılan bir şey değiştirmez",
                "steps": [step("execute", {"operation": "plot", "layer": "yol", "value": True}, set_result(False), unchanged(t))]})
    out.append(refused("Yazdırma: değersiz", {"operation": "plot", "layer": "parsel"}, "no_value",
                       "Açık mı kapalı mı olduğunu value ile verin (true ya da false).", "value", t))
    out.append(refused("Yazdırma: katmansız", {"operation": "plot", "value": False}, "no_layer", "Katmanı ya da grubu kimliğiyle verin (layer).", "layer", t))
    # Frozen in new viewports, and the description (docs/adr/9507 §7): kept by the node, each one undo step.
    out.append({"name": "Yeni görünüm pencerelerinde dondur: yalnız true yazılır (ADR 9507 §7)",
                "steps": [step("execute", {"operation": "viewportFrozen", "layer": "yol", "value": True}, set_result(),
                               edit_flags(changed(t, "yol", viewportFrozen=True))),
                          step("execute", {"operation": "viewportFrozen", "layer": "yol", "value": False}, set_result(), edit_flags(t)),
                          step("undo", returns="Yeni görünüm pencerelerinde dondur", expect={"layers": changed(t, "yol", viewportFrozen=True)})]})
    out.append(refused("Yeni görünüm pencerelerinde dondur: değersiz", {"operation": "viewportFrozen", "layer": "yol"}, "no_value",
                       "Açık mı kapalı mı olduğunu value ile verin (true ya da false).", "value", t))
    told = changed(t, "yol", description="İmar yolu, 12 m")
    out.append({"name": "Açıklama: kırpılır; boş açıklama kaldırır (ADR 9507 §7)",
                "steps": [step("execute", {"operation": "describe", "layer": "yol", "description": "  İmar yolu, 12 m "}, set_result(), edit_flags(told)),
                          step("execute", {"operation": "describe", "layer": "yol", "description": "İmar yolu, 12 m"}, set_result(False), {"layers": told, "revision": "same"}),
                          step("execute", {"operation": "describe", "layer": "yol", "description": " "}, set_result(), edit_flags(t)),
                          step("undo", returns="Katman açıklaması", expect={"layers": told})]})
    out.append(refused("Açıklama: 255 harften uzun", {"operation": "describe", "layer": "yol", "description": "a" * 256}, "invalid_description",
                       "Açıklama yazılamadı: katmanın açıklaması en çok 255 harf olur; bu 256.", "description", t))
    out.append(refused("Açıklama: iki satır", {"operation": "describe", "layer": "yol", "description": "bir\niki"}, "invalid_description",
                       "Açıklama yazılamadı: katmanın açıklaması tek satırdır.", "description", t))
    out.append({"name": "Etkin katman: dosyada saklanır ama düzenleme değildir (sürüm aynı)",
                "steps": [step("execute", {"operation": "active", "layer": "yol"}, set_result(True, "yol"),
                               {"layers": t, "activeLayer": "yol", "revision": "same", "dirty": False, "canUndo": False})]})
    out.append({"name": "Etkin katman: zaten etkin",
                "steps": [step("execute", {"operation": "active", "layer": "parsel"}, set_result(False), {**unchanged(t), "activeLayer": "parsel"})]})
    iso = isolate(t, ["parsel"])
    out.append({"name": "Yalıt: katman, üstündeki grup görünür; gerisi gizlenir",
                "steps": [step("execute", {"operation": "isolate", "layers": ["parsel"]}, set_result(), edit_flags(iso))]})
    iso2 = isolate(t, ["arsiv", "gizli"])
    out.append({"name": "Yalıt: grup altındakilerle, birden çok düğüm",
                "steps": [step("execute", {"operation": "isolate", "layers": ["arsiv", "gizli"]}, set_result(), edit_flags(iso2))]})
    all_shown = copy.deepcopy(t)
    for n, _ in walk(all_shown):
        n["visible"] = True
    out.append({"name": "Hepsini göster",
                "steps": [step("execute", {"operation": "showAll"}, set_result(), edit_flags(all_shown)),
                          step("execute", {"operation": "showAll"}, set_result(False), {"layers": all_shown, "revision": "same"})]})
    # Dondur (docs/adr/0311 §1): only true is kept; a group's covers what it holds; the active layer never.
    out.append({"name": "Dondur: katman; bir geri alma adımıdır (ADR 0311 §1, 9507 §11)",
                "steps": [step("execute", {"operation": "frozen", "layer": "yol", "value": True}, set_result(), edit_flags(changed(t, "yol", frozen=True))),
                          step("undo", returns="Katmanı dondur", expect={"layers": t})]})
    out.append({"name": "Dondur ve çöz: grup; çözülünce alan kalkar",
                "steps": [step("execute", {"operation": "frozen", "layer": "arsiv", "value": True}, set_result(), edit_flags(changed(t, "arsiv", frozen=True))),
                          step("execute", {"operation": "frozen", "layer": "arsiv", "value": False}, set_result(), edit_flags(t))]})
    out.append({"name": "Çöz: zaten çözülmüş bir şey değiştirmez",
                "steps": [step("execute", {"operation": "frozen", "layer": "yol", "value": False}, set_result(False), unchanged(t))]})
    out.append(refused("Dondur: etkin katman", {"operation": "frozen", "layer": "parsel", "value": True}, "active_frozen",
                       "“Parsel” etkin katman; etkin katman dondurulamaz. Önce başka bir katmanı etkin yapın.", "layer", t))
    out.append(refused("Dondur: etkin katmanı içeren grup", {"operation": "frozen", "layer": "kadastro", "value": True}, "active_frozen",
                       "“Kadastro” grubu etkin katmanı içeriyor; etkin katman dondurulamaz. Önce başka bir katmanı etkin yapın.", "layer", t))
    out.append(refused("Dondur: değersiz", {"operation": "frozen", "layer": "yol"}, "no_value",
                       "Açık mı kapalı mı olduğunu value ile verin (true ya da false).", "value", t))
    frozen_yol = changed(t, "yol", frozen=True)
    out.append({"name": "Etkin katman: dondurulmuş katman olmaz",
                "setup": setup(frozen_yol),
                "steps": [step("execute", {"operation": "active", "layer": "yol"},
                               failed("layer_frozen", "“Yol” dondurulmuş; etkin katman olamaz. Önce katmanı ya da grubunu çözün.", "layer"),
                               unchanged(frozen_yol))]})
    two_frozen = changed(changed(t, "yol", frozen=True), "arsiv", frozen=True)
    out.append({"name": "Bütün katmanları çöz",
                "setup": setup(two_frozen),
                "steps": [step("execute", {"operation": "thawAll"}, set_result(), edit_flags(t)),
                          step("execute", {"operation": "thawAll"}, set_result(False), {"layers": t, "revision": "same"})]})
    shown_frozen = copy.deepcopy(changed(t, "yol", frozen=True))
    for n, _ in walk(shown_frozen):
        n["visible"] = True
    out.append({"name": "Hepsini göster: dondurulmuş katman dondurulmuş kalır",
                "setup": setup(changed(t, "yol", frozen=True)),
                "steps": [step("execute", {"operation": "showAll"}, set_result(), edit_flags(shown_frozen))]})
    # Yalıtımı kaldır (docs/adr/0311 §2): what isolate hid, still hidden, shown again; the memory is the session's.
    iso = isolate(t, ["parsel"])
    hand = changed(iso, "bos", visible=True)
    back = copy.deepcopy(hand)
    for n, _ in walk(back):
        if get(t, n["id"])["visible"]:
            n["visible"] = True
    out.append({"name": "Yalıtımı kaldır: yalıt'ın gizledikleri yeniden görünür; elle gösterilen olduğu gibi kalır",
                "steps": [step("execute", {"operation": "isolate", "layers": ["parsel"]}, set_result(), edit_flags(iso)),
                          step("execute", {"operation": "visible", "layer": "bos", "value": True}, set_result(), edit_flags(hand)),
                          step("execute", {"operation": "unisolate"}, set_result(), edit_flags(back)),
                          step("execute", {"operation": "unisolate"}, set_result(False), {"layers": back, "revision": "same"})]})
    out.append({"name": "Yalıtımı kaldır: yalıt'ın gizlediği yoksa bir şey değiştirmez",
                "steps": [step("execute", {"operation": "unisolate"}, set_result(False), unchanged(t))]})
    iso2 = isolate(iso, ["yol"])
    out.append({"name": "Yalıtımı kaldır: iki yalıtımın gizlediklerinin hepsi geri gelir",
                "steps": [step("execute", {"operation": "isolate", "layers": ["parsel"]}, set_result(), edit_flags(iso)),
                          step("execute", {"operation": "isolate", "layers": ["yol"]}, set_result(), edit_flags(isolate(t, ["yol"]))),
                          step("plan", {"operation": "unisolate"}, set_result(), {"layers": isolate(t, ["yol"]), "revision": "same"}),
                          step("execute", {"operation": "unisolate"}, set_result(), edit_flags(t))]})
    # Önceki katman durumu (docs/adr/9507 §11): the layers' last change taken back as a new step, one further each time.
    hid = changed(t, "yol", visible=False)
    both = changed(hid, "bos", locked=True)
    prev = "Önceki katman durumu"
    out.append({"name": "Önceki: son katman değişikliği geri gelir; yinelenince bir öncekine gider, kalmayınca bir şey değiştirmez",
                "steps": [step("execute", {"operation": "visible", "layer": "yol", "value": False}, set_result(), edit_flags(hid)),
                          step("execute", {"operation": "locked", "layer": "bos", "value": True}, set_result(), edit_flags(both)),
                          step("plan", {"operation": "previous"}, set_result(), {"layers": both, "revision": "same"}),
                          step("execute", {"operation": "previous"}, set_result(), edit_flags(hid)),
                          step("execute", {"operation": "previous"}, set_result(), edit_flags(t)),
                          step("execute", {"operation": "previous"}, set_result(False), {"layers": t, "revision": "same"}),
                          step("undo", returns=prev, expect={"layers": hid}),
                          step("undo", returns=prev, expect={"layers": both}),
                          step("undo", returns="Katmanı kilitle", expect={"layers": hid}),
                          step("undo", returns="Katmanı kapat", expect={"layers": t})]})
    named = changed(t, "yol", name="Cadde")
    out.append({"name": "Önceki: ad ve etkin katman katman durumu değildir; yerinde kalır",
                "steps": [step("execute", {"operation": "frozen", "layer": "yol", "value": True}, set_result(), edit_flags(changed(t, "yol", frozen=True))),
                          step("execute", {"operation": "rename", "layer": "yol", "name": "Cadde"}, set_result(), edit_flags(changed(named, "yol", frozen=True))),
                          step("execute", {"operation": "previous"}, set_result(), edit_flags(named))]})
    out.append({"name": "Önceki: değişiklik yoksa bir şey değiştirmez",
                "steps": [step("execute", {"operation": "previous"}, set_result(False), unchanged(t)),
                          step("plan", {"operation": "previous"}, set_result(False), unchanged(t))]})
    out.append({"name": "Yalıt: bir geri alma adımıdır",
                "steps": [step("execute", {"operation": "isolate", "layers": ["parsel"]}, set_result(), edit_flags(iso)),
                          step("undo", returns="Katmanı yalıt", expect={"layers": t})]})
    out.append({"name": "Plan: yazmaz", "steps": [step("plan", {"operation": "locked", "layer": "yol", "value": True}, set_result(), unchanged(t))]})
    out.append({"name": "Doğrula: yazmaz", "steps": [step("validate", {"operation": "showAll"}, VALID, unchanged(t))]})
    out.append(refused("katmansız", {"operation": "rename", "name": "A"}, "no_layer", "Katmanı ya da grubu kimliğiyle verin (layer).", "layer", t))
    out.append(refused("Yalıt: düğümsüz", {"operation": "isolate", "layers": []}, "no_layers",
                       "Görünecek katmanları ya da grupları kimlikleriyle verin (layers).", "layers", t))
    out += name_cases("rename", {"layer": "parsel"}, t) + fixed_flags()
    out.append(refused("Yeniden adlandır: boş ad", {"operation": "rename", "layer": "parsel", "name": " "}, "empty_name", "Katmanın adı boş olamaz; bir ad yazın.", "name", t))
    out.append(refused("Gizle: değersiz", {"operation": "visible", "layer": "parsel"}, "no_value",
                       "Açık mı kapalı mı olduğunu value ile verin (true ya da false).", "value", t))
    out.append(refused("çizimde olmayan düğüm", {"operation": "locked", "layer": "yok", "value": True}, "layer_not_found", not_found("yok"), "layer", t))
    out.append(refused("Yalıt: çizimde olmayan düğüm", {"operation": "isolate", "layers": ["parsel", "yok"]}, "layer_not_found", not_found("yok"), "layers[1]", t))
    out.append(refused("Etkin katman: grup", {"operation": "active", "layer": "kadastro"}, "not_a_layer",
                       "“Kadastro” bir katman grubu; etkin katman yalnız bir katman olur. Grubun bir katmanını verin.", "layer", t))
    out.append(refused("geçersiz beklenen sürüm", {"operation": "showAll", "expectedRevision": "on iki"}, "invalid_revision", INVALID_REVISION, "expectedRevision", t))
    out.append(conflict_case("sürüm çakışması: hiçbir şey yazılmaz",
                             step("execute", {"operation": "locked", "layer": "yol", "value": True}, set_result(), {"revision": "changed"}),
                             {"operation": "showAll"}, {"layers": changed(t, "yol", locked=True)}))
    return out


# ── cad.layers.states ────────────────────────────────────────────────────────

def capture(nodes, id_, name, locks, styles):
    """docs/adr/0177 §4: every node in the tree's order with its own visibility; with locks its own lock, with styles a
    layer's style; since docs/adr/0311 §3 its own freeze and printing always."""
    out = []
    for n, _ in walk(nodes):
        e = {"node": n["id"], "visible": n["visible"]}
        if locks:
            e["locked"] = n["locked"]
        if styles and n["type"] == "layer":
            e["style"] = copy.deepcopy(n["style"])
        e["frozen"] = n.get("frozen") is True
        e["plot"] = n.get("plot") is not False
        out.append(e)
    return {"id": id_, "name": name, "nodes": out}


def holds(nodes, id_, active):
    """Whether the node is the active layer or a group above it."""
    return active in leaves(get(nodes, id_))


def apply_state(nodes, state, active="parsel"):
    """What applying a state does: the nodes it names that the tree has take its visibility and its lock (when kept),
    the layers its style (when kept), their freeze and printing (when kept; a freeze holding the active layer passed
    over, docs/adr/0311 §3); the counts of each and of the nodes the tree lacks."""
    out = copy.deepcopy(nodes)
    vis = lock = sty = frz = plt = missing = 0
    for e in state["nodes"]:
        n = get(out, e["node"])
        if n is None:
            missing += 1
            continue
        if n["visible"] != e["visible"]:
            n["visible"] = e["visible"]
            vis += 1
        if "locked" in e and n["locked"] != e["locked"]:
            n["locked"] = e["locked"]
            lock += 1
        if "style" in e and n["type"] == "layer" and n["style"] != e["style"]:
            n["style"] = copy.deepcopy(e["style"])
            sty += 1
        if "frozen" in e and (n.get("frozen") is True) != e["frozen"] and not (e["frozen"] and holds(nodes, n["id"], active)):
            if e["frozen"]:
                n["frozen"] = True
            else:
                n.pop("frozen", None)
            frz += 1
        if "plot" in e and (n.get("plot") is not False) != e["plot"]:
            if e["plot"]:
                n.pop("plot", None)
            else:
                n["plot"] = False
            plt += 1
    return out, vis, lock, sty, frz, plt, missing


def states_layers():
    return [
        node("kadastro", "Kadastro", "group", [node("parsel", "Parsel", style=BLUE), node("bina", "Bina", locked=True)]),
        node("yol", "Yol", visible=False),
        node("gizli", "Gizli"),
    ]


def pafta(nodes):
    """The project's state “Pafta”: the parcels red, the road shown, the hidden layer hidden, the building unlocked,
    and a node the tree no longer has."""
    s = capture(nodes, "durum-1", "Pafta", True, True)
    for e in s["nodes"]:
        if e["node"] == "parsel":
            e["style"] = {**BLUE, "color": "#E5484D"}
        if e["node"] == "yol":
            e["visible"] = True
        if e["node"] == "gizli":
            e["visible"] = False
        if e["node"] == "bina":
            e["locked"] = False
    s["nodes"].append({"node": "silinmis", "visible": True})
    return s


def states_done(state, changed_=True, visible=0, locked_=0, styles=0, missing=0, frozen=0, plot=0, **extra):
    out = {"state": state, "changed": changed_, "visible": visible, "locked": locked_, "styles": styles, "frozen": frozen,
           "plot": plot, "missing": missing}
    out.update(extra)
    out["revision"] = "$current"
    return completed(out)


def path_of(nodes, id_):
    """A node's names from the top, joined by “ / ” (the tree's path)."""
    parts, n = [], get(nodes, id_)
    while n is not None:
        parts.insert(0, n["name"])
        n = parent_of(nodes, n["id"])
    return " / ".join(parts)


def exported(nodes, states):
    """docs/adr/0311 §3: each node with its path when the tree has it."""
    out = copy.deepcopy(states)
    for s in out:
        for e in s["nodes"]:
            if get(nodes, e["node"]) is not None:
                e["path"] = path_of(nodes, e["node"])
    return {"format": "kentos.layer-states", "version": 1, "states": out}


def fold(text):
    """Lower case as Turkish writes it (I ı, İ i)."""
    return "".join("ı" if c == "I" else "i" if c == "İ" else c.lower() for c in text)


def imported_nodes(nodes, state):
    """A file's state's nodes as this drawing keeps them: by id, else by path (folded, the first in the tree's
    order), else with its id; without an id nor a path found, left out; paths dropped; a node twice, the first."""
    ids = {n["id"] for n, _ in walk(nodes)}
    by_path = {}
    for n, _ in walk(nodes):
        by_path.setdefault(fold(path_of(nodes, n["id"])), n["id"])
    out = []
    for e in state["nodes"]:
        if e["node"] in ids:
            node_ = e["node"]
        elif "path" in e and fold(e["path"]) in by_path:
            node_ = by_path[fold(e["path"])]
        elif not e["node"]:
            continue
        else:
            node_ = e["node"]
        if any(m["node"] == node_ for m in out):
            continue
        d = {k: v for k, v in e.items() if k != "path"}
        d["node"] = node_
        out.append(d)
    return out


def states_cases():
    t = states_layers()
    p = pafta(t)
    out = []
    flags = {"ids": IDS, "dirty": True, "revision": "changed", "canUndo": False}
    new = capture(t, "durum-2", "Çalışma", False, True)
    out.append({"name": "Kaydet: ağacın görünürlüğü ve stilleri; kimliği ilk boş durum-n; proje ayarıdır, geri alma adımı değildir",
                "steps": [step("execute", {"operation": "save", "name": " Çalışma "}, states_done("durum-2"), {**flags, "settings": {"layerStates": [p, new]}})]})
    new = capture(t, "durum-2", "Durum 1", True, False)
    out.append({"name": "Kaydet: adsız “Durum 1”, kilitlerle, stilsiz",
                "steps": [step("execute", {"operation": "save", "locks": True, "styles": False}, states_done("durum-2"), {**flags, "settings": {"layerStates": [p, new]}})]})
    out.append({"name": "Güncelle: ağacın şimdiki hâliyle, sakladıklarıyla",
                "steps": [step("execute", {"operation": "update", "state": "durum-1"}, states_done("durum-1"),
                               {**flags, "settings": {"layerStates": [capture(t, "durum-1", "Pafta", True, True)]}})]})
    out.append({"name": "Güncelle: kilitler bırakılır",
                "steps": [step("execute", {"operation": "update", "state": "durum-1", "locks": False}, states_done("durum-1"),
                               {**flags, "settings": {"layerStates": [capture(t, "durum-1", "Pafta", False, True)]}})]})
    out.append({"name": "Yeniden adlandır",
                "steps": [step("execute", {"operation": "rename", "state": "durum-1", "name": "Pafta 1:1000"}, states_done("durum-1"),
                               {**flags, "settings": {"layerStates": [dict(p, name="Pafta 1:1000")]}})]})
    out.append({"name": "Yeniden adlandır: aynı ad bir şey değiştirmez",
                "steps": [step("execute", {"operation": "rename", "state": "durum-1", "name": "Pafta"}, states_done("durum-1", False),
                               {**unchanged(t), "settings": {"layerStates": [p]}})]})
    # An empty list is not written: the setting reads as absent (null).
    out.append({"name": "Sil", "steps": [step("execute", {"operation": "remove", "state": "durum-1"}, states_done("durum-1"), {**flags, "settings": {"layerStates": None}})]})
    applied, vis, lock, sty, frz, plt, missing = apply_state(t, p)
    out.append({"name": "Uygula: görünürlük ve kilit ağacın kendi değişikliği, stiller tek adımda “Katman durumu: Pafta”; olmayan düğüm sayılır",
                "steps": [step("execute", {"operation": "apply", "state": "durum-1"}, states_done("durum-1", True, vis, lock, sty, missing, frz, plt),
                               {"layers": applied, "canUndo": True, "dirty": True}),
                          step("undo", returns="Katman durumu: Pafta", expect={"layers": t})]})
    out.append({"name": "Uygula: ağaç zaten durumda",
                "steps": [step("execute", {"operation": "apply", "state": "durum-1"}, states_done("durum-1", True, vis, lock, sty, missing, frz, plt), {"layers": applied}),
                          step("execute", {"operation": "apply", "state": "durum-1"}, states_done("durum-1", False, 0, 0, 0, missing), {"layers": applied, "revision": "same"})]})
    out.append({"name": "Plan: uygulamanın sayıları; yazmaz",
                "steps": [step("plan", {"operation": "apply", "state": "durum-1"}, states_done("durum-1", True, vis, lock, sty, missing, frz, plt), unchanged(t))]})
    # Freeze and printing (docs/adr/0311 §3): a state keeps them; the active layer is never frozen.
    cold = copy.deepcopy(p)
    for e in cold["nodes"]:
        if e["node"] in ("yol", "parsel", "gizli"):
            e["frozen"] = True
        if e["node"] == "bina":
            e["plot"] = False
    cold["id"], cold["name"] = "durum-2", "Soğuk"
    applied2, vis2, lock2, sty2, frz2, plt2, missing2 = apply_state(t, cold)
    out.append({"name": "Uygula: dondurma ve yazdırma saklanır; etkin katman dondurulmaz (ADR 0311 §3)",
                "setup": setup(t, layerStates=[p, cold]),
                "steps": [step("execute", {"operation": "apply", "state": "durum-2"},
                               states_done("durum-2", True, vis2, lock2, sty2, missing2, frz2, plt2), {"layers": applied2, "dirty": True})]})
    old_state = copy.deepcopy(p)
    for e in old_state["nodes"]:
        e.pop("frozen", None)
        e.pop("plot", None)
    frozen_tree = changed(changed(t, "yol", frozen=True), "bina", plot=False)
    applied3, vis3, lock3, sty3, frz3, plt3, missing3 = apply_state(frozen_tree, old_state)
    out.append({"name": "Uygula: dondurmayı saklamayan eski durum dondurmaya ve yazdırmaya dokunmaz",
                "setup": setup(frozen_tree, layerStates=[old_state]),
                "steps": [step("execute", {"operation": "apply", "state": "durum-1"},
                               states_done("durum-1", True, vis3, lock3, sty3, missing3, frz3, plt3), {"layers": applied3})]})
    # Export and import (docs/adr/0311 §3).
    out.append({"name": "Dışa aktar: bütün durumlar, düğümler yollarıyla; çizim değişmez",
                "steps": [step("execute", {"operation": "export"}, states_done("", False, file=exported(t, [p])), unchanged(t))]})
    out.append({"name": "Dışa aktar: seçilen durum",
                "setup": setup(t, layerStates=[p, cold]),
                "steps": [step("execute", {"operation": "export", "states": ["durum-2"]}, states_done("", False, file=exported(t, [cold])),
                               {"layers": t, "revision": "same", "dirty": False})]})
    out.append(refused("Dışa aktar: projede olmayan durum", {"operation": "export", "states": ["durum-1", "durum-7"]}, "state_not_found",
                       "“durum-7” kimlikli katman durumu projede yok.", "states[1]", t))
    # Another drawing's file: its ids differ, its paths find the nodes.
    foreign = {"id": "durum-1", "name": "Ofis", "nodes": [
        {"node": "x-1", "path": "KADASTRO / parsel", "visible": False, "frozen": False, "plot": True},
        {"node": "x-2", "path": "Yol", "visible": True, "frozen": True, "plot": False},
        {"node": "", "path": "Yok olan", "visible": True},
        {"node": "x-9", "visible": True},
    ]}
    file_ = {"format": "kentos.layer-states", "version": 1, "states": [foreign, dict(copy.deepcopy(p), name="Pafta ")]}
    added = {"id": "durum-2", "name": "Ofis", "nodes": imported_nodes(t, foreign)}
    out.append({"name": "İçe aktar: düğümler kimlikleriyle ya da yollarıyla (büyük küçük harf katlanır); aynı adlı durum atlanır",
                "steps": [step("execute", {"operation": "import", "file": file_},
                               states_done("", True, added=1, skipped=1), {**flags, "settings": {"layerStates": [p, added]}})]})
    replaced_state = {"id": "durum-1", "name": "Pafta", "nodes": imported_nodes(t, dict(copy.deepcopy(p), name="Pafta"))}
    out.append({"name": "İçe aktar: replace aynı adlının üzerine yazar, kimliği kalır",
                "setup": setup(t, layerStates=[cold]),
                "steps": [step("execute", {"operation": "import", "replace": True,
                                           "file": {"format": "kentos.layer-states", "version": 1, "states": [dict(copy.deepcopy(p), name="Soğuk", id="durum-9")]}},
                               states_done("", True, replaced=1),
                               {**flags, "settings": {"layerStates": [{"id": "durum-2", "name": "Soğuk", "nodes": imported_nodes(t, p)}]}})]})
    out.append(refused("İçe aktar: dosyasız", {"operation": "import"}, "no_file",
                       "İçe aktarılacak katman durumlarının dosyasını verin (file).", "file", t))
    out.append(refused("İçe aktar: başka biçim", {"operation": "import", "file": {"format": "kentos.document", "version": 1, "states": []}}, "invalid_states",
                       "Katman durumları dosyası okunamadı: dosya kentos.layer-states sürüm 1 değil (“kentos.document” sürüm 1).", "file", t))
    out.append(refused("İçe aktar: aynı adlı iki durum", {"operation": "import", "file": {"format": "kentos.layer-states", "version": 1,
                                                                                         "states": [foreign, dict(foreign, id="durum-5")]}},
                       "invalid_states", "Katman durumları dosyası okunamadı: “Ofis” adlı durum dosyada iki kez var.", "file", t))
    out.append({"name": "Doğrula: yazmaz", "steps": [step("validate", {"operation": "remove", "state": "durum-1"}, VALID, unchanged(t))]})
    out.append(refused("durumsuz", {"operation": "apply"}, "no_state", "Katman durumunu kimliğiyle verin (state).", "state", t))
    out.append(refused("Yeniden adlandır: adsız", {"operation": "rename", "state": "durum-1"}, "empty_name", "Durumun adını yazın.", "name", t))
    out.append(refused("Kaydet: boş ad", {"operation": "save", "name": "  "}, "empty_name", "Durumun adını yazın.", "name", t))
    out.append(refused("Kaydet: aynı adlı durum", {"operation": "save", "name": "Pafta "}, "duplicate_name",
                       "“Pafta” adında bir katman durumu var; başka bir ad yazın ya da o durumu seçip Güncelle'ye basın.", "name", t))
    out.append(refused("projede olmayan durum", {"operation": "remove", "state": "durum-9"}, "state_not_found", "“durum-9” kimlikli katman durumu projede yok.", "state", t))
    out.append(refused("geçersiz beklenen sürüm", {"operation": "apply", "state": "durum-1", "expectedRevision": "on iki"}, "invalid_revision", INVALID_REVISION,
                       "expectedRevision", t))
    out.append(conflict_case("sürüm çakışması: hiçbir şey yazılmaz",
                             step("execute", {"operation": "save", "name": "B"}, states_done("durum-2"), {"revision": "changed"}),
                             {"operation": "remove", "state": "durum-1"}, {"settings": {"layerStates": [p, capture(t, "durum-2", "B", False, True)]}}))
    # A second state named as the next free name; the name rule passes spaces at the ends over.
    two = [p, dict(capture(t, "durum-2", "Durum 1", False, False))]
    out.append({"name": "Kaydet: “Durum 1” varsa “Durum 2”; kimliği durum-3",
                "setup": setup(t, layerStates=two),
                "steps": [step("execute", {"operation": "save"}, states_done("durum-3"),
                               {**flags, "settings": {"layerStates": two + [capture(t, "durum-3", "Durum 2", False, True)]}})]})
    out.append({"name": "Yeniden adlandır: başka bir durumun adı",
                "setup": setup(t, layerStates=two),
                "steps": [step("execute", {"operation": "rename", "state": "durum-2", "name": "Pafta"},
                               failed("duplicate_name", "“Pafta” adında bir katman durumu var; başka bir ad yazın ya da o durumu seçip Güncelle'ye basın.", "name"),
                               {**unchanged(t), "settings": {"layerStates": two}})]})
    return out


def build(command, title, cases, note, setup_doc):
    return {
        "format": "kentos.command-cases",
        "version": 1,
        "command": command,
        "commandVersion": 1,
        "title": title,
        "note": note,
        "setup": setup_doc,
        "cases": cases,
    }


def files():
    note = "Written by scripts/fixtures/layer_tree_command_cases.py from the contract's rules and docs/adr/0248; do not edit by hand."
    return {
        OUT / "cad.layers.edit.json": build("cad.layers.edit", "Katman düzenle", edit_cases(), note, setup(edit_layers())),
        OUT / "cad.layers.set.json": build("cad.layers.set", "Katman ağacı", set_cases(), note, setup(edit_layers())),
        OUT / "cad.layers.states.json": build("cad.layers.states", "Katman durumları", states_cases(), note,
                                              setup(states_layers(), layerStates=[pafta(states_layers())])),
    }


def main() -> int:
    bad = 0
    for path, doc in files().items():
        text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
        if "--check" in sys.argv[1:]:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(f"{path.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)", file=sys.stderr)
                bad += 1
            else:
                print(f"{path.name} güncel: {len(doc['cases'])} durum.")
        else:
            path.write_text(text, encoding="utf-8")
            print(f"yazıldı: {path.relative_to(ROOT)} ({len(doc['cases'])} durum)")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
