"""Whether a project is drawn as the digital project regulation wants (EK-2, EK-3 and EK-4): the names of its layers,
blocks, rooms and file, what stands on which layer, line types, hatches and the dimensions' face. All of it is read from
the file itself; no language model is needed, only a layer whose name says nothing is asked of it."""

from __future__ import annotations

import math
import re
from collections import Counter, defaultdict
from pathlib import PurePath
from typing import Any

from .coded import MARK, Found, check, place
from .geometry import Box
from .layer_names import LONGEST, ask, better, codes, contents, fault, plain
from .project import Drawn, File, Item, Layer, Part, Project, Shape
from .rules import BROKEN, KEPT, LACKING, OUTSIDE, REVIEW, Outcome
from .sheets import Thing
from .vocabulary import FACADE, FLOOR, ROOF, SECTION, SITE, fold, layer_role, listed, sentence, storey_key

#: How many places of one kind are outlined on a picture; more would hide the plan.
MOST_SHOWN = 60


# ---------------------------------------------------------------- reading the file
def read_file(copy: Any, parts: list[tuple[Part, list[Thing]]], things: list[Thing]) -> File:
    """The file as it is, before anything is recognised in it. An external reference's layers (“zemin|DUVAR”) are the
    other file's."""
    part_of = {t.uid: n for n, (_, group) in enumerate(parts) for t in group}
    layers: dict[str, Layer] = {}
    for node in copy.layers():
        style = node.style.to_json()
        layers[node.name] = Layer(node.name, line=style.get("lineType", "continuous"), color=str(style.get("color", "")))
    out = File(name=PurePath(str(copy.path or "")).name)
    for t in things:
        layer = layers.setdefault(t.layer, Layer(t.layer))
        layer.count += 1
        layer.kinds[t.kind] = layer.kinds.get(t.kind, 0) + 1
        layer.hatches += t.kind == "hatch"
        layer.things.append(Drawn(part_of.get(t.uid, -1), t.box, t.kind, t.uid, t.data.get("lineType") or layer.line))
        if t.kind == "hatch":
            _pattern(out, t.data["pattern"])
    out.layers = [x for x in layers.values() if x.count and "|" not in x.name]
    for layer in out.layers:
        layer.better = "" if fault(layer.name) is None else better(layer)
    facts = _facts(copy)
    ids = {node.id: node.name for node in copy.layers()}
    out.blocks = [(b["name"], b["inserts"], [ids.get(n, n) for n in b.get("layers", [])]) for b in facts.get("blocks", []) if b["inserts"] and not b["name"].startswith("*") and "|" not in b["name"]]
    out.fonts = [(f["font"], f["count"]) for f in facts.get("dimensionFonts", [])]
    out.axes = sorted({ids.get(g["layer"], g["layer"]) for g in facts.get("grids", [])})
    return out


def _facts(copy: Any) -> dict[str, Any]:
    return copy.audit_facts()["project"].get("cad") or {}


def _pattern(file: File, pattern: dict[str, Any]) -> None:
    kind = pattern.get("type", "solid")
    if kind in ("solid", "gradient"):
        return
    name = pattern.get("name") or {"lines": "Çizgi tarama", "cross": "Çapraz tarama"}.get(kind, kind)
    size = pattern.get("scale") if pattern.get("name") else pattern.get("spacing")
    if size:
        sizes = file.patterns.setdefault(name, {})
        sizes[round(float(size), 4)] = sizes.get(round(float(size), 4), 0) + 1


# ---------------------------------------------------------------- shared
def _corners(box: Box) -> list[tuple[float, float]]:
    x0, y0, x1, y1 = box
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def _whole(boxes: list[Box], near: float = 0.05) -> list[Box]:
    """The boxes that touch each other as one: a door's leaf, swing and frame are one door."""
    out: list[Box] = []
    for box in sorted(boxes):
        while True:
            met = next((b for b in out if b[0] - near <= box[2] and box[0] - near <= b[2] and b[1] - near <= box[3] and box[1] - near <= b[3]), None)
            if met is None:
                break
            out.remove(met)
            box = (min(met[0], box[0]), min(met[1], box[1]), max(met[2], box[2]), max(met[3], box[3]))
        out.append(box)
    return out


def _spots(project: Project, label: str, things: list[Drawn]) -> list[Item]:
    """The objects as places of the sheet, one for each of its drawings."""
    by: dict[int, list[Drawn]] = defaultdict(list)
    for t in things:
        by[t.part].append(t)
    out = []
    for part, group in sorted(by.items()):
        where = _part_name(project, part)
        boxes = sorted(_whole([t.box for t in group]), key=_size, reverse=True)
        shapes = [Shape("area", _corners(b)) for b in boxes[:MOST_SHOWN]]
        out.append(Item("", "çizim", label, storey=where, part=part, shapes=shapes, uids=[group[0].uid]))
    return out


def _size(box: Box) -> float:
    return max(box[2] - box[0], box[3] - box[1])


def _part_name(project: Project, part: int) -> str:
    if not 0 <= part < len(project.parts):
        return ""
    p = project.parts[part]
    return sentence(p.title) if p.title else ""


def _file(project: Project) -> File:
    return project.file or File()


# ---------------------------------------------------------------- EK-4: layers
def _ask_names(agent: Any, project: Project, known: dict[str, str]) -> None:
    ask(agent, _file(project).layers, known)


@check("katman-adi", "Katman adları", ["Katman", "İçindekiler", "Kusuru", "Önerilen ad"], [0.17, 0.2, 0.27, 0.24], _ask_names)
def layer_names(project: Project) -> Found:
    out = Found()
    layers = [x for x in _file(project).layers if x.name.strip() != "0" and fold(x.name) != "defpoints"]
    for layer in layers:
        wrong = fault(layer.name)
        item = Item("", "katman", f"{layer.name} katmanı", uids=[t.uid for t in layer.things[:1]])
        if wrong is None:
            out.outcomes.append(place(KEPT, "Katman adı", item))
            continue
        said, sure = wrong
        good = layer.better or ("" if not sure else "belirlenemedi")
        out.outcomes.append(place(BROKEN if sure else REVIEW, "Katman adı", item, said, layer.better, cells=[layer.name, contents(layer), said, good]))
    bad = [o for o in out.outcomes if o.state == BROKEN]
    if not layers:
        out.outcomes.append(place(LACKING, "Katman adı", note="çizimde “0” dışında katman yok"))
    elif bad:
        out.reason = f"Nesne taşıyan {len(layers)} katmanın {len(bad)} tanesinin adı şablona uymuyor. Ad; disiplin, öge ve malzeme alanlarının orta tireyle birleşmesidir, örneğin MM-DUVA-TUGLA."
    else:
        out.reason = f"Nesne taşıyan {len(layers)} katmanın adı şablona uygun."
    return out


@check("katman-sifir", "“0” katmanında çizim")
def layer_zero(project: Project) -> Found:
    out = Found()
    for layer in _file(project).layers:
        zero, helper = layer.name.strip() == "0", fold(layer.name) == "defpoints"
        if zero or helper:
            for item in _spots(project, f"“{layer.name}” katmanındaki nesneler", layer.things):
                n = sum(1 for t in layer.things if t.part == item.part)
                note = "" if zero else "Bu yardımcı katman çıktıda görünmez"
                out.outcomes.append(place(BROKEN if zero else REVIEW, "“0” katmanı", item, f"{n} nesne", "nesne bulunmaz", note))
    count = sum(x.count for x in _file(project).layers if x.name.strip() == "0")
    if count:
        out.reason = f"“0” katmanında {count} nesne var."
    elif not out.outcomes:
        out.outcomes.append(place(KEPT, "“0” katmanı"))
        out.reason = "“0” katmanı boş."
    return out


#: The areas the floor area ratio is worked out from, each on a layer and in a colour of its own (4.12.2, 4.14.2).
_EMSAL = {"DAHIL": "emsale dahil alanlar", "HARIC": "emsalden hariç tutulan alanlar", "DIGER": "%30’a kadar yapılabilen alanlar"}


@check("emsal-katmani", "Emsal alanlarının katmanları", ["Alan", "Bulunan", "Beklenen"], [0.42, 0.2, 0.26])
def emsal_layers(project: Project) -> Found:
    out = Found()
    layers = _file(project).layers
    found: dict[str, Layer] = {}
    for layer in layers:
        fields = plain(layer.name).split("-")
        if len(fields) < 3 or fields[1] != "EMSL":
            continue
        if fields[2] in _EMSAL:
            found.setdefault(fields[2], layer)
        else:
            item = Item("", "katman", f"{layer.name} katmanı", uids=[t.uid for t in layer.things[:1]])
            out.outcomes.append(_emsal(BROKEN, layer.name, fields[2], "DAHIL, HARIC ya da DIGER", item))
    for kind, about in _EMSAL.items():
        name = f"MM-EMSL-{kind}"
        if kind in found:
            out.outcomes.append(place(KEPT, about.capitalize(), Item("", "katman", name)))
        elif kind != "DIGER":
            out.outcomes.append(_emsal(BROKEN, about.capitalize(), "katmanı yok", name))
        elif found:
            out.outcomes.append(_emsal(REVIEW, about.capitalize(), "katmanı yok", name, note="projede böyle bir alan yoksa bu katman gerekmez"))
    colors = Counter(x.color for x in found.values())
    for color, n in colors.items():
        if n > 1 and color:
            alike = listed([x.name for x in found.values() if x.color == color])
            out.outcomes.append(_emsal(BROKEN, alike, "aynı renk", "farklı renkler"))
    missing = [about for kind, about in _EMSAL.items() if kind not in found and kind != "DIGER"]
    if missing:
        out.reason = f"Çizimde {listed(missing)} için ayrı katman yok; emsal hesabı bu katmanlardaki taralı alanlardan izlenir."
    elif found:
        out.reason = "Emsal alanları kendi katmanlarında."
    return out


def _emsal(state: str, what: str, said: str, wanted: str, item: Item | None = None, note: str = "") -> Outcome:
    return place(state, "Emsal katmanı", item or Item("", "katman", what), said, wanted, note, cells=[what, said, wanted])


@check("tarama-katmani", "Taramaların katmanı", [MARK, "Katman", "Yer", "Tarama", "Taşınacağı katman"], [0.09, 0.16, 0.26, 0.1, 0.27])
def hatch_layers(project: Project) -> Found:
    out = Found()
    hatched = [x for x in _file(project).layers if x.hatches]
    if not hatched:
        return Found([place(OUTSIDE, "Tarama katmanı")], "Çizimde tarama yok.")
    for layer in hatched:
        fields = plain(layer.name).split("-")
        if fields[-1] == "T" and len(fields) > 1:
            out.outcomes.append(place(KEPT, "Tarama katmanı", Item("", "katman", layer.name)))
            continue
        base = layer.better.removesuffix("-T") if layer.better else plain(layer.name).replace(" ", "-")
        for item in _spots(project, f"{layer.name} katmanındaki taramalar", [t for t in layer.things if t.kind == "hatch"]):
            n = sum(1 for t in layer.things if t.kind == "hatch" and t.part == item.part)
            out.outcomes.append(place(BROKEN, "Tarama katmanı", item, f"{n} tarama", f"{base}-T", cells=["", layer.name, item.storey, str(n), f"{base}-T"]))
    bad = sum(x.hatches for x in hatched if any(o.state == BROKEN and o.item and o.item.label.startswith(f"{x.name} katman") for o in out.outcomes))
    if bad:
        out.reason = f"{bad} tarama, ait olduğu ögenin katmanında duruyor; taramalar adı “-T” ile biten ayrı katmanda olur."
    else:
        out.reason = "Taramalar adı “-T” ile biten katmanlarda."
    return out


# ---------------------------------------------------------------- EK-4: blocks
@check("blok-adi", "Blok adları", ["Blok", "Yerleştirme", "Kusuru", "Örnek"], [0.24, 0.13, 0.33, 0.18])
def block_names(project: Project) -> Found:
    blocks = _file(project).blocks
    if not blocks:
        return Found([place(LACKING, "Blok adı", note="çizimde yerleştirilmiş blok yok")])
    out = Found()
    for name, inserts, _ in blocks:
        wrong = _block_fault(name)
        item = Item("", "blok", f"{name} bloğu")
        cells = [name, f"{inserts} kez", wrong, "MM-TEFR-YATAK-160"]
        out.outcomes.append(place(BROKEN if wrong else KEPT, "Blok adı", item, wrong, "MM-TEFR-YATAK-160" if wrong else "", cells=cells if wrong else []))
    bad = sum(o.state == BROKEN for o in out.outcomes)
    out.reason = f"{len(blocks)} bloğun {bad} tanesinin adı şablona uymuyor." if bad else f"{len(blocks)} bloğun adı şablona uygun."
    return out


def _block_fault(name: str) -> str:
    fields = name.split("-")
    if name != plain(name) or " " in name:
        return "büyük harf, Türkçe harfsiz ve boşluksuz olmalı (4.11)"
    if any(not re.fullmatch(r"[A-Z0-9]+", f) for f in fields):
        return "alanlar yalnız orta tireyle ayrılan harf ve rakam olmalı (4.11)"
    if fields[0] not in codes()["disciplines"]:
        return "disiplin ve öge kodu yok (Tablo 4.4)"
    if len(fields) < 2 or not re.fullmatch(r"[A-Z]{4}", fields[1]):
        return "öge kodu yok (Tablo 4.4)"
    if len(fields) > 4:
        return "dörtten çok alan var (Tablo 4.4)"
    if len(fields) >= 3 and len(fields[2]) > LONGEST:
        return f"malzeme alanı {LONGEST} karakteri geçiyor (Tablo 4.4)"
    return "ebat alanı 10 karakteri geçiyor (Tablo 4.4)" if len(fields) == 4 and len(fields[3]) > 10 else ""


#: What 4.18.2 wants as blocks, by the words of its layer.
_COUNTED = (("Kapılar", ("kapi", "door")), ("Pencereler", ("penc", "window")), ("Tefriş elemanları", ("tefr", "mobilya", "furn", "donati")))
_LOOSE = {"line", "polyline", "polygon", "arc", "circle", "ellipse", "spline"}


@check("blok-cizim", "Kapı, pencere ve tefrişin blok olması")
def drawn_as_blocks(project: Project) -> Found:
    out = Found()
    for what, words in _COUNTED:
        layers = [x for x in _file(project).layers if any(w in fold(x.name) for w in words)]
        loose = [t for x in layers for t in x.things if t.kind in _LOOSE]
        blocks = sum(1 for x in layers for t in x.things if t.kind in ("insert", "opening"))
        if not loose and not blocks:
            continue
        if not loose:
            out.outcomes.append(place(KEPT, what, Item("", "blok", what)))
            continue
        for item in _spots(project, what, loose):
            state, note = (REVIEW, "aynı katmanda blok da var") if blocks else (BROKEN, "")
            out.outcomes.append(place(state, what, item, f"{len(_whole([t.box for t in loose if t.part == item.part]))} yerde çizgi", "blok", note))
    bad = list(dict.fromkeys(o.condition.title for o in out.outcomes if o.state == BROKEN))
    if bad:
        out.reason = f"{listed([bad[0], *(b.lower() for b in bad[1:])])} blok değil, ayrı ayrı çizgilerle çizilmiş."
    elif not out.outcomes:
        out.outcomes.append(place(LACKING, "Blok", note="kapı, pencere ya da tefriş katmanı bulunamadı"))
    elif all(o.state == KEPT for o in out.outcomes):
        out.reason = "Kapı, pencere ve tefriş elemanları blok olarak yerleştirilmiş."
    return out


# ---------------------------------------------------------------- EK-4: writing, hatches, lines
#: Faces that are the allowed ones under another name: KentOS writes Arimo into the file as Arial.
_SAME_FACE = {"arimo": "Arial", "liberation serif": "Times New Roman", "tinos": "Times New Roman", "carlito": "Calibri"}


@check("olcu-yazisi", "Ölçü yazısı", ["Ölçüler", "Yazı tipi", "Kullanılabilecekler"], [0.18, 0.22, 0.48])
def dimension_faces(project: Project) -> Found:
    fonts = _file(project).fonts
    if not fonts:
        return Found([place(LACKING, "Ölçü yazısı", note="çizimde ölçü yok")])
    allowed = {fold(f) for f in codes()["fonts"]} | set(_SAME_FACE)
    out = Found()
    for font, n in fonts:
        good = re.sub(r"\.(shx|ttf|otf)$", "", fold(font)) in allowed
        wanted = listed(codes()["fonts"]).replace(" ve ", " ya da ")
        out.outcomes.append(place(KEPT if good else BROKEN, "Ölçü yazısı", Item("", "yazı", f"{n} ölçü"), font, wanted, cells=[f"{n} ölçü", font, wanted]))
    bad = [o.said for o in out.outcomes if o.state == BROKEN] or [_SAME_FACE.get(fold(f), f) for f, _ in fonts]
    out.reason = f"Ölçüler {listed(list(dict.fromkeys(bad)))} yazı tipiyle yazılmış."
    return out


@check("tarama-olcegi", "Tarama ölçekleri")
def hatch_scales(project: Project) -> Found:
    patterns = _file(project).patterns
    if not patterns:
        return Found([place(OUTSIDE, "Tarama ölçeği")], "Çizimde desenli tarama yok.")
    out = Found()
    for name, sizes in sorted(patterns.items()):
        told = " / ".join(f"{s:g}".replace(".", ",") for s in sorted(sizes))
        out.outcomes.append(place(BROKEN if len(sizes) > 1 else KEPT, "Tarama ölçeği", Item("", "tarama", name), f"{told} ölçekte", "tek ölçek"))
    bad = sum(o.state == BROKEN for o in out.outcomes)
    out.reason = f"{bad} tarama deseni birden çok ölçekte kullanılmış; aynı desen her yerde aynı ölçekte olur." if bad else "Her tarama deseni tek ölçekte kullanılmış."
    return out


_LINES = {"continuous": "sürekli", "dashed": "kesikli", "dashdot": "noktalı kesikli", "dotted": "noktalı"}
_STROKES = {"line", "polyline", "xline", "ray"}


def _line_types(project: Project, title: str, things: list[Drawn], missing: str) -> Found:
    if not things:
        return Found([place(LACKING, title, note=missing)])
    wrong = [t for t in things if t.line != "dashdot"]
    out = Found()
    if len(wrong) < len(things):
        out.outcomes.append(place(KEPT, title, Item("", "çizgi", title)))
    for item in _spots(project, title, wrong):
        kinds = list(dict.fromkeys(_LINES.get(t.line, t.line) for t in wrong if t.part == item.part))
        out.outcomes.append(place(BROKEN, title, item, listed(kinds), "noktalı kesikli"))
    out.reason = f"{title}, noktalı kesikli çizgi tipiyle çizilmemiş." if wrong else f"{title}, noktalı kesikli çizgi tipiyle çizilmiş."
    return out


@check("kesit-cizgisi", "Kesit hattı")
def section_lines(project: Project) -> Found:
    floors = {n for n, p in enumerate(project.parts) if p.kind == FLOOR}
    if not floors:
        return Found([place(LACKING, "Kesit hattı", note="kat planı bulunamadı")])
    things = [t for x in _file(project).layers if layer_role(x.name) == "section" for t in x.things if t.kind in _STROKES and t.part in floors]
    return _line_types(project, "Kesit hattı", things, "kat planlarında kesit hattı bulunamadı; adında “KESİT” geçen bir katmanda gösterin")


@check("aks-cizgisi", "Aks çizgileri")
def axis_lines(project: Project) -> Found:
    file = _file(project)
    layers = [x for x in file.layers if x.name in file.axes or re.search(r"\baks|eksen|\bgrid|\baxis", fold(x.name).replace("-", " ").replace("_", " "))]
    things = [t for x in layers for t in x.things if t.kind in _STROKES or t.kind == "grid"]
    return _line_types(project, "Aks çizgisi", things, "aks çizgisi bulunamadı; adında “AKS” geçen bir katmanda gösterin")


# ---------------------------------------------------------------- EK-3: rooms
_ROOM_NUMBER = re.compile(r"([A-Z0-9]{3})_([A-Z0-9]{3})_([0-9]{3})")


def _numbered(project: Project) -> tuple[list[Item], list[Item]]:
    """The rooms with a number and without one; a shaft or a passage of a hand's width has none."""
    rooms = [i for i in project.of("mahal") if "mahal_alani" in i.values and i.values["mahal_alani"].amount > 0.5]
    return [r for r in rooms if r.words.get("mahal_no")], [r for r in rooms if not r.words.get("mahal_no")]


def _together(project: Project, rooms: list[Item], what: str) -> list[Item]:
    """The rooms of each plan as one place: a plan without numbers is one finding, not forty."""
    by: dict[int, list[Item]] = defaultdict(list)
    for r in rooms:
        by[r.part].append(r)
    return [Item("", "mahal", f"{len(group)} {what}", storey=group[0].storey, part=part, shapes=[s for r in group for s in r.shapes if s.kind == "area"], uids=group[0].uids[:1]) for part, group in sorted(by.items())]


@check("mahal-no", "Mahal numarası ve adı")
def rooms_named(project: Project) -> Found:
    have, lack = _numbered(project)
    if not have and not lack:
        return Found([place(LACKING, "Mahal numarası", note="mahal bulunamadı")])
    out = Found([place(KEPT, "Mahal numarası", r) for r in have])
    out.outcomes += [place(BROKEN, "Mahal numarası", i, "numarası yok", "K00_D01_001 düzeninde") for i in _together(project, lack, "mahal")]
    nameless = [r for r in [*have, *lack] if r.role == "adsız"]
    out.outcomes += [place(REVIEW, "Mahal adı", i, "adı okunamadı", "Tablo 3.2’deki ad", "adı tanınmadı ya da yazılmamış") for i in _together(project, nameless, "adsız mahal")]
    if lack:
        out.reason = f"{len(have) + len(lack)} mahallin {len(lack)} tanesinin numarası yok."
    return out


def _storey_code(storey: str) -> str:
    """EK-2 Table 2.14: “Zemin kat” is K00, “2. kat” K02, “1. bodrum kat” B01."""
    key = storey_key(storey)
    if key == "z":
        return "K00"
    if key.startswith("b") and key[1:].isdigit():
        return f"B{int(key[1:]):02d}"
    return f"K{int(key):02d}" if key.isdigit() else ""


@check("mahal-no-duzen", "Mahal numarasının düzeni")
def room_numbers(project: Project) -> Found:
    have, _ = _numbered(project)
    if not have:
        return Found([place(LACKING, "Mahal numarası", note="numaralı mahal yok (madde 3.1)")])
    out = Found()
    for room in have:
        number = room.words["mahal_no"]
        found = _ROOM_NUMBER.fullmatch(number)
        storeys = project.parts[room.part].storeys if 0 <= room.part < len(project.parts) else []
        wanted = [c for c in (_storey_code(s) for s in storeys) if c]
        if not found:
            first = f"{wanted[0] if wanted else 'K00'}_D01_001"
            out.outcomes.append(place(BROKEN, "Mahal numarası", room, number, f"{first} düzeninde"))
        elif wanted and found[1] not in wanted:
            out.outcomes.append(place(BROKEN, "Mahal numarasının kat alanı", room, found[1], listed(wanted).replace(" ve ", " ya da ")))
        else:
            out.outcomes.append(place(KEPT, "Mahal numarası", room))
    bad = sum(o.state == BROKEN for o in out.outcomes)
    if bad:
        out.reason = f"Numaralı {len(have)} mahallin {bad} tanesinde numara, üçer karakterli kat, bölüm ve sıra alanlarından oluşmuyor ya da katı göstermiyor."
    return out


@check("mahal-sira", "Mahal numaralarının sırası")
def room_order(project: Project) -> Found:
    groups: dict[tuple[int, str, str], list[tuple[int, Item]]] = defaultdict(list)
    for room in _numbered(project)[0]:
        if found := _ROOM_NUMBER.fullmatch(room.words["mahal_no"]):
            groups[room.part, found[1], found[2]].append((int(found[3]), room))
    if not groups:
        return Found([place(LACKING, "Sıra numarası", note="K00_D01_001 düzeninde numaralı mahal yok")])
    out = Found()
    for (_, storey, section), rooms in sorted(groups.items()):
        rooms.sort(key=lambda r: r[0])
        numbers = [n for n, _ in rooms]
        item = _together(project, [r for _, r in rooms], f"mahal ({storey}_{section})")[0]
        twice = sorted({n for n in numbers if numbers.count(n) > 1})
        if twice:
            out.outcomes.append(place(BROKEN, "Sıra numarası", item, f"{listed([f'{n:03d}' for n in twice])} birden çok mahalde", "her mahalde başka"))
        elif numbers != list(range(1, len(numbers) + 1)):
            out.outcomes.append(place(BROKEN, "Sıra numarası", item, f"{numbers[0]:03d} – {numbers[-1]:03d}, boşluklu", "001’den boşluksuz"))
        elif len(rooms) >= 3 and not _clockwise([r for _, r in rooms]):
            out.outcomes.append(place(REVIEW, "Sıra numarası", item, "saat yönünde artmıyor", "saat yönünde", "yön, mahallerin ortalarına göre bulundu"))
        else:
            out.outcomes.append(place(KEPT, "Sıra numarası", item))
    bad = sum(o.state == BROKEN for o in out.outcomes)
    if bad:
        out.reason = f"{len(groups)} kat ve bölümün {bad} tanesinde sıra numarası 001’den başlayıp boşluksuz artmıyor."
    return out


def _clockwise(rooms: list[Item]) -> bool:
    """Whether the rooms, in their numbers' order, go round their common middle by the clock, wherever they begin."""
    spots = []
    for r in rooms:
        ring = r.shapes[0].points
        spots.append((sum(x for x, _ in ring) / len(ring), sum(y for _, y in ring) / len(ring)))
    cx, cy = sum(x for x, _ in spots) / len(spots), sum(y for _, y in spots) / len(spots)
    turned = [math.atan2(x - cx, y - cy) % (2 * math.pi) for x, y in spots]
    return sum(b < a for a, b in zip(turned, [*turned[1:], turned[0]], strict=True)) == 1


@check("mahal-adi", "Mahal adlarının yazımı")
def room_names(project: Project) -> Found:
    rooms = [r for r in project.of("mahal") if r.role != "adsız" and "mahal_alani" in r.values]
    if not rooms:
        return Found([place(LACKING, "Mahal adı", note="adı okunan mahal yok")])
    table = codes()["rooms"]
    exact = {_low(n) for n in table.values()} | {_low(c) for c in table}
    alike = {fold(n): n for n in table.values()}
    out = Found()
    for room in rooms:
        name = re.sub(r"\s*[-–]?\s*\d+$", "", room.words.get("ad", room.label)).strip()
        right = alike.get(fold(name))
        if right and _low(name) not in exact:
            out.outcomes.append(place(REVIEW, "Mahal adı", room, name, right))
        else:
            out.outcomes.append(place(KEPT, "Mahal adı", room))
    if all(o.state == KEPT for o in out.outcomes):
        listed_ones = sum(_low(re.sub(r"\s*[-–]?\s*\d+$", "", r.words.get("ad", r.label)).strip()) in exact for r in rooms)
        out.reason = f"{len(rooms)} mahal adından {listed_ones} tanesi Tablo 3.2’dekiyle aynı; ötekiler projeye özgü ad."
    return out


def _low(text: str) -> str:
    return " ".join(text.replace("İ", "i").replace("I", "ı").lower().split())


# ---------------------------------------------------------------- EK-2 and article 8: the file
@check("dosya-adi", "Dosya adı", ["Dosya", "Kusuru", "Örnek"], [0.34, 0.28, 0.26])
def file_name(project: Project) -> Found:
    name = _file(project).name
    if not name:
        return Found([place(LACKING, "Dosya adı", note="çizim henüz kaydedilmemiş")])
    wrong = _file_fault(name)
    item = Item("", "dosya", name)
    if not wrong:
        return Found([place(KEPT, "Dosya adı", item)], "Dosya adı şablona uygun.")
    sample = _file_sample(project)
    return Found([place(BROKEN, "Dosya adı", item, wrong, sample, cells=[name, wrong, sample])], "Dosyanın adı, alt tireyle ayrılan dokuz alandan oluşmuyor: proje kodu, bina kodu, disiplin, öge, dosya türü, dosya tipi, kat ya da konum, sıra no ve revizyon no.")


def _file_fault(name: str) -> str:
    tables = codes()
    template = tables["file"]["fields"]
    fields = re.sub(r"\.[A-Za-z0-9]+$", "", name).split("_")
    if len(fields) != len(template):
        return f"alt tireyle ayrılan {len(template)} alan olmalı, {len(fields)} alan var"
    known = {"Disiplin": (tables["disciplines"], "2.2"), "Dosya Türü": (tables["file"]["kinds"], "2.12"), "Dosya Tipi": (tables["file"]["types"], "2.13")}
    for field, (title, length, kind) in zip(fields, template, strict=True):
        letters = {"Alfabetik": r"[A-Z]+", "Sayısal": r"[0-9]+"}.get(kind, r"[A-Z0-9]+")
        if len(field) != length or not re.fullmatch(letters, field):
            return f"{title} “{field}”: {length} karakter, {kind.lower()} ve büyük harf olmalı"
        if title in known and field not in known[title][0]:
            return f"{title} “{field}” Tablo {known[title][1]}’de yok"
    return ""


def _file_sample(project: Project) -> str:
    """A name of the right form for this drawing: what is known of it filled in, the rest as an example."""
    floor = next((s for p in project.parts if p.kind == FLOOR for s in p.storeys), "")
    return f"ABC123_00_MM_XXXX_PL_MMC_{_storey_code(floor) or 'K00'}_01_000"


#: A drawing's kind and type in the file's name (Tables 2.12 and 2.13).
_NAMED = {SITE: "PL_VAZ", FLOOR: "PL_MMC", SECTION: "KS_MMC", FACADE: "GR_MMC", ROOF: "PL_CAT"}


@check("tek-cizim", "Her çizimin ayrı dosyada olması", ["Dosyadaki çizim", "Alacağı dosya adı"], [0.42, 0.46])
def one_drawing(project: Project) -> Found:
    named = {SITE: "vaziyet planı", FLOOR: "kat planı", SECTION: "kesit", FACADE: "görünüş", ROOF: "çatı planı"}
    drawings = [(n, p) for n, p in enumerate(project.parts) if p.kind in named]
    if not drawings:
        return Found([place(LACKING, "Tek çizim", note="çizimler başlıklarından tanınamadı")])
    if len(drawings) == 1:
        return Found([place(KEPT, "Tek çizim")], "Dosyada tek çizim var.")
    counts = Counter(named[p.kind] for _, p in drawings)
    told = listed([f"{n} {what}" for what, n in counts.items()])
    out = Found(reason=f"Bu dosyada yan yana {told} var; her çizim ayrı dosyada olmalı. Örnek adlarda ABC123, idarenin vereceği proje kodunun yeridir.")
    names: Counter[str] = Counter()
    for _, p in drawings:
        storey = next((c for s in p.storeys if (c := _storey_code(s))), "") or "NNN"
        name = f"ABC123_00_MM_XXXX_{_NAMED[p.kind]}_{storey}"
        names[name] += 1
        title = sentence(p.title) or named[p.kind].capitalize()
        out.outcomes.append(place(BROKEN, "Tek çizim", Item("", "dosya", title), cells=[title, f"{name}_{names[name]:02d}_000"]))
    return out
