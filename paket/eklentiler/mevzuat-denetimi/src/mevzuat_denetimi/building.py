"""What stands outside the floor plans: the parcel and its gardens on the site plan, the zoning values the sheet's table
writes, and the sizes worked out of several drawings together."""

from __future__ import annotations

import math
import re
from collections.abc import Sequence
from dataclasses import dataclass, field, replace

from .geometry import Box, Point, along, area, centre, distance, edge_to_ring, edges, inside, outward, to_ring
from .project import AT_MOST, TYPED, Item, Part, Project, Shape, Value
from .sheets import Thing
from .vocabulary import fold, layer_role, listed, number, opening, storey_key, within

ROAD_WORDS = re.compile(r"\b(sokak|sokagi|cadde|caddesi|bulvar|bulvari|yol|yolu|kaldirim|tretuvar)\b")
#: A road's width beside its name: “LALE CADDESİ (10.00 m)”, “7 metrelik yol”.
_WIDE = re.compile(r"\b(\d{1,2}(?:[.,]\d+)?)\s*(?:m|mt|metre\w*)\b")
#: How near to a neighbour's side a building stands against it.
AGAINST = 0.10
#: How far back a piece of the parcel's front may stand and still be on its road.
STEP = 2.0
#: The names of a control booth, and what is too large to be one.
_BOOTH = re.compile(r"\b(?:kontrol|guvenlik|bekci|nobetci)\b.*\bkulube|\bnizamiye\b")
BOOTH = 60.0


def rings_of(things: list[Thing]) -> list[Thing]:
    return [t for t in things if t.kind == "polygon" and len(t.points) >= 3]


# ---------------------------------------------------------------- the site plan
@dataclass
class Site:
    """The parcel as it is drawn, for what stands on it besides the building."""

    index: int
    things: list[Thing]
    parcel: list[Point]
    building: list[Point] = field(default_factory=list)


def read_site(project: Project, part: Part, index: int, things: list[Thing], outline: list[Point] | None) -> Site | None:
    """The parcel, the building on it and the distance to each side; ``outline`` is the plan's own walls when the plan
    is drawn on the parcel itself."""
    rings = rings_of(things)
    named = [t for t in rings if layer_role(t.layer) == "parcel"]
    parcel = max(named, key=lambda t: area(t.points), default=None)
    if parcel is None:
        return None
    inner = [t for t in rings if t is not parcel and all(inside(parcel.points, p) or to_ring(p, parcel.points) < 0.01 for p in t.points)]
    built = max((t for t in inner if layer_role(t.layer) == "building"), key=lambda t: area(t.points), default=None)
    ring = built.points if built else outline
    whole = area(parcel.points)
    values = {"parsel_alani": Value(round(whole, 2))}
    shapes = [Shape("area", parcel.points, of=("parsel_alani", "emsal", "insaat_alani"))]
    if ring and len(ring) >= 3 and any(inside(parcel.points, p) for p in ring):
        foot = area(ring)
        values["taban_alani"] = Value(round(foot, 2))
        values["taks"] = Value(round(foot / whole, 3))
        shapes.append(Shape("area", list(ring), of=("taban_alani", "taks")))
        own, shown = _gardens(project, index, parcel, ring, things)
        shapes.append(Shape("around", parcel.points, of=("parsel_cephesi", "parsel_derinligi")))
        values |= own
        shapes += shown
    else:
        ring = None
        project.notes.append("Vaziyet planında yapının oturumu bulunamadı: yapıyı kapalı bir çizgiyle “YAPI” adlı bir katmana çizin.")
    values |= _booths(project, index, rings, things, list(ring or []))
    merge(project, values, shapes, index)
    return Site(index, things, parcel.points, list(ring or []))


def _booths(project: Project, index: int, rings: list[Thing], things: list[Thing], building: list[Point]) -> dict[str, Value]:
    """The control booths that stand in the gardens, by the name in them; gives how many."""
    named = [centre(t.box) for t in things if any(_BOOTH.search(fold(w)) for w in t.words)]
    found = 0
    for at in named:
        ring = min((t for t in rings if inside(t.points, at) and area(t.points) < BOOTH), key=lambda t: area(t.points), default=None)
        if ring is None or ring.points == building:
            continue
        found += 1
        item = Item(f"Y{found}", "kulübe", "Kontrol kulübesi", role="kulübe", part=index, values={"kulube_alani": Value(round(area(ring.points), 2))}, shapes=[Shape("area", ring.points, of=("kulube_alani",))], uids=[ring.uid])
        if building:
            reach, a, b = min((edge_to_ring(side, building) for side in edges(ring.points)), key=lambda r: r[0])
            item.values["kulube_yapiya_uzaklik"] = Value(round(reach, 3))
            item.shapes.append(Shape("line", [a, b], of=("kulube_yapiya_uzaklik",)))
        project.items.append(item)
    return {"kulube_sayisi": Value(found)}


def garden_at(at: Point, site: Site, gardens: list[Item]) -> Item | None:
    """The garden a thing stands in: before the building's front, behind its back, else beside it."""
    for role in ("ön", "arka", "yan", "yönü belirsiz"):
        for g in gardens:
            way = out_of(g, site)
            if g.role == role and site.building and along(at, way) > max(along(p, way) for p in site.building):
                return g
    return None


def out_of(garden: Item, site: Site) -> Point:
    """The way out of the parcel over a garden's side."""
    a, b = garden.shapes[1].points
    return outward((a, b), site.parcel)


#: The part of what is worked out rather than drawn in one place.
NOWHERE = -1


def merge(project: Project, values: dict[str, Value], shapes: Sequence[Shape] = (), part: int = NOWHERE) -> None:
    """Adds values of the project itself, those of one drawing on one item; what is known already stays."""
    known = project.sizes()
    fresh = {name: value for name, value in values.items() if name not in known}
    if not fresh:
        return
    own = project.of("proje")
    item = next((i for i in own if i.part == part), None)
    if item is None:
        item = Item(f"P{len(own) + 1}", "proje", "Proje", part=part)
        project.items.insert(len(own), item)
    item.values |= fresh
    item.shapes += shapes


def frame(box: Box) -> list[Point]:
    """A box as a ring."""
    return [(box[0], box[1]), (box[2], box[1]), (box[2], box[3]), (box[0], box[3])]


def _gardens(project: Project, index: int, parcel: Thing, building: list[Point], things: list[Thing]) -> tuple[dict[str, Value], list[Shape]]:
    """The distance to each side of the parcel, by the garden it is; gives the parcel's sizes by its own front, and what
    shows them."""
    sides = edges(parcel.points)
    normals = [outward(e, parcel.points) for e in sides]
    fronts = _fronts(sides, normals, parcel, things)
    if not fronts:
        project.notes.append("Parselin yola bakan kenarı bulunamadı: yolu “YOL” adlı bir katmana çizin ya da yol kenarına yolun adını yazın.")
    # A side drawn in pieces is one side: the roads' own, each with its pieces.
    roads: list[list[int]] = []
    for i in fronts:
        same = next((r for r in roads if along(normals[i], normals[r[0]]) > 0.98), None)
        same.append(i) if same else roads.append([i])
    serial = 0
    left: dict[int, float] = {}
    for i, side in enumerate(sides):
        if i in fronts:
            role = "ön"
        elif len(roads) == 1 and _against(normals[i], normals[roads[0][0]]):
            role = "arka"
        else:
            role = "yan" if fronts else "yönü belirsiz"
        reach, on_side, on_building = edge_to_ring(side, building)
        left[i] = reach
        serial += 1
        way = _compass(normals[i])
        item = Item(f"B{serial}", "bahçe", f"{opening(role)} bahçe ({way})", role=role, part=index)
        item.values["cekme_mesafesi"] = Value(round(reach, 3))
        item.shapes = [Shape("line", [on_side, on_building]), Shape("edge", list(side))]
        item.uids = [parcel.uid]
        project.items.append(item)
    return _by_front(project, sides, normals, roads, fronts, left) if roads else ({}, [])


def _by_front(project: Project, sides: list[tuple[Point, Point]], normals: list[Point], roads: list[list[int]], widths: dict[int, float], left: dict[int, float]) -> tuple[dict[str, Value], list[Shape]]:
    """What is measured from the parcel's front: how long it is, how deep the parcel lies behind it, how many
    neighbours stand beside it with a garden between. Of several sides on a road the front is the wider road's; at a
    corner, and where the roads are alike, the shorter side (PAİY 4/1-kkk, lll)."""
    corner = any(_across(normals[a[0]], normals[b[0]]) for a in roads for b in roads)
    project.flags["kose"] = corner
    long = [math.fsum(distance(*sides[i]) for i in road) for road in roads]
    wide = [max(widths[i] for i in road) for road in roads]
    own, note = long.index(min(long)), ""
    if corner:
        note = "köşe başı parselde dar kenar"
    elif len(roads) > 1 and all(wide) and max(wide) > min(wide):
        own, note = wide.index(max(wide)), "geniş yol üzerindeki kenar"
    elif len(roads) > 1:
        note = "iki yola cepheli parselde dar kenar" + ("" if all(wide) else "; yolların genişliği yazılı değil")
    way = normals[roads[own][0]]
    line = max(along(p, way) for i in roads[own] for p in sides[i])
    corners = {p for side in sides for p in side}
    rear = {p for i, side in enumerate(sides) if _against(normals[i], way) for p in side} or {min(corners, key=lambda p: along(p, way))}
    beside = [[i for i, n in enumerate(normals) if _across(n, way) and (n[0] * way[1] > n[1] * way[0]) is right] for right in (False, True)]
    gardens = [[left[i] for i in run if i not in widths] for run in beside]
    # As deep as the middle of the rear corners lies behind the front's line.
    back = (math.fsum(p[0] for p in rear) / len(rear), math.fsum(p[1] for p in rear) / len(rear))
    deep = line - along(back, way)
    ends = [p for i in roads[own] for p in sides[i]]
    shown = [
        Shape("line", [min(ends, key=lambda p: way[0] * p[1] - way[1] * p[0]), max(ends, key=lambda p: way[0] * p[1] - way[1] * p[0])], of=("parsel_cephesi",)),
        Shape("line", [back, (back[0] + way[0] * deep, back[1] + way[1] * deep)], of=("parsel_derinligi",)),
    ]
    return {
        "parsel_cephesi": Value(round(long[own], 3), note=note),
        "parsel_derinligi": Value(round(deep, 3), note="arka köşelerden ön cephe hattına inen diklerin ortalaması"),
        "yol_sayisi": Value(len(roads)),
        "yan_bahce_sayisi": Value(sum(bool(found) and min(found) > AGAINST for found in gardens)),
        "yan_yol_sayisi": Value(sum(any(i in widths for i in run) for run in beside)),
    }, shown


def _across(a: Point, b: Point) -> bool:
    """Whether two sides stand at an angle: neither the same way nor opposite."""
    return abs(along(a, b)) < 0.7


def _fronts(sides: list[tuple[Point, Point]], normals: list[Point], parcel: Thing, things: list[Thing]) -> dict[int, float]:
    """The sides a road runs along, its lines or its name lying beyond them, with the width its name writes (0 where it
    writes none)."""
    marks: list[tuple[Point, float]] = []
    for t in things:
        of_road = layer_role(t.layer) == "road"
        if of_road and t.kind in ("line", "polyline", "polygon"):
            marks += [(((a[0] + b[0]) / 2, (a[1] + b[1]) / 2), 0.0) for a, b in zip(t.points, t.points[1:], strict=False)]
        elif named := [w for w in map(fold, t.words) if of_road or ROAD_WORDS.search(w)]:
            marks.append((centre(t.box), max((number(m[1]) or 0.0 for w in named if (m := _WIDE.search(w))), default=0.0)))
        elif of_road:
            marks.append((centre(t.box), 0.0))
    fronts: dict[int, float] = {}
    for p, width in marks:
        if inside(parcel.points, p):
            continue
        best, reach = None, math.inf
        for i, (a, b) in enumerate(sides):
            beyond = (p[0] - a[0]) * normals[i][0] + (p[1] - a[1]) * normals[i][1]
            length = distance(a, b)
            along = ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / length
            if beyond > 0 and -0.1 * length <= along <= 1.1 * length and beyond < reach:
                best, reach = i, beyond
        if best is not None and reach < 25:
            fronts[best] = max(width, fronts.get(best, 0.0))
    return fronts | _pieces(sides, normals, fronts)


def _pieces(sides: list[tuple[Point, Point]], normals: list[Point], fronts: dict[int, float]) -> dict[int, float]:
    """The other pieces of a side drawn in several, or with a slight bend or step in it: a road's line stands for one
    mark and so meets one of them alone."""
    more: dict[int, float] = {}
    grown = True
    while grown:
        grown = False
        for i, width in fronts.items():
            line = along(sides[i][0], normals[i])
            for j, side in enumerate(sides):
                if j in fronts or j in more or along(normals[i], normals[j]) < 0.98:
                    continue
                joined = any({*sides[k]} & {*side} for k in (*fronts, *more))
                if joined or all(abs(along(p, normals[i]) - line) < STEP for p in side):
                    more[j], grown = width, True
    return more


def _against(a: Point, b: Point) -> bool:
    return a[0] * b[0] + a[1] * b[1] < -0.7


def _compass(n: Point) -> str:
    names = ("doğu", "kuzeydoğu", "kuzey", "kuzeybatı", "batı", "güneybatı", "güney", "güneydoğu")
    return names[round(math.atan2(n[1], n[0]) / (math.pi / 4)) % 8]


# ---------------------------------------------------------------- the table and the notes
#: The zoning values a sheet writes, by the words that name them.
FACTS: tuple[tuple[str, tuple[str, ...]], ...] = (
    ("Ada / parsel", ("ada / parsel", "ada/parsel", "ada parsel")),
    ("Yapı nizamı", ("yapi nizami", "nizam")),
    ("Kullanım", ("kullanim", "kullanis", "fonksiyon", "yapi sinifi", "yapinin amaci")),
    ("Kat adedi", ("kat adedi", "kat sayisi", "kat adeti")),
    ("Yağmurlama sistemi", ("yagmurlama sistemi", "sprinkler sistemi", "yagmurlama")),
    ("TAKS", ("taks",)),
    ("KAKS", ("kaks", "emsal")),
    ("Yençok", ("yencok", "hmax", "h max", "bina yuksekligi", "maks. yukseklik")),
    ("Ön bahçe", ("on bahce", "on cekme")),
    ("Yan bahçe", ("yan bahce", "yan cekme")),
    ("Arka bahçe", ("arka bahce", "arka cekme")),
    ("Parsel alanı", ("parsel alani", "arsa alani")),
    ("Taban alanı", ("taban alani", "oturum alani")),
    ("Toplam inşaat alanı", ("toplam insaat alani", "insaat alani", "toplam alan")),
    ("Bağımsız bölüm sayısı", ("bagimsiz bolum sayisi", "daire sayisi", "bagimsiz bolum adedi")),
)


def read_facts(project: Project, things: list[Thing]) -> None:
    """The values the sheet's table writes: the name and the value in one text (“TAKS: 0.40”) or side by side."""
    texts = [(w, centre(t.box), t.height) for t in things for w in t.words]
    for text, _, _ in texts:
        if found := re.search(r"ada\W*(\d+)\W+parsel\W*(\d+)", fold(text)):
            project.facts.setdefault("Ada / parsel", f"{found[1]} / {found[2]}")
    for name, words in FACTS:
        if name in project.facts:
            continue
        for text, at, high in texts:
            plain = fold(text)
            # “PARSEL ALANI” is not “PARSEL”: after the name comes its value or nothing.
            found = next((m for w in words if (m := re.match(rf"{re.escape(w)}(?=$|\s*[:=(]|\s*[\d%])", plain))), None)
            if found is None:
                continue
            rest = re.sub(r"^\s*\([^)]*\)", "", text[found.end() :]).strip(" :=")
            if rest:
                project.facts[name] = rest
                break
            right = [(p[0] - at[0], w) for w, p, h in texts if p[0] > at[0] and abs(p[1] - at[1]) < 0.6 * max(high, h) and w != text]
            if right and min(right)[0] < 60 * max(high, 0.1):
                project.facts[name] = min(right)[1]
                break


def _plain_number(text: str) -> str:
    """“1.234,56” as “1234.56”; anything else as it is."""
    return text.replace(".", "").replace(",", ".") if re.match(r"\d{1,3}(\.\d{3})+,\d", text) else text


def written(project: Project, name: str) -> float | None:
    """The value of a fact as a number: “1.234,56 m²” is 1234.56."""
    return number(_plain_number(project.facts[name])) if name in project.facts else None


def add_totals(project: Project, ground: list[Point] | None = None) -> None:
    """The values that follow from the others: the floor area ratio, the storeys, the lifts of one storey. Without a
    site plan the parcel's area is the written one, the building's place the ground floor's outline."""
    plans = [(n, p) for n, p in enumerate(project.parts) if p.storeys]
    if plans:
        above = sum(not storey_key(s).startswith("b") for _, p in plans for s in p.storeys)
        note = "kat planlarının başlıklarından"
        merge(project, {"kat_adedi": Value(above, note=note), "toplam_kat": Value(sum(len(p.storeys) for _, p in plans), note=note)})
        lifts = {n: [i for i in project.of("asansör") if i.part == n] for n, _ in plans}
        most = max(lifts, key=lambda n: len(lifts[n]))
        shapes = [replace(s, of=("asansor_sayisi",)) for i in lifts[most] for s in i.shapes if not s.of or "asansor_alani" in s.of]
        merge(project, {"asansor_sayisi": Value(len(lifts[most]))}, shapes, most if shapes else NOWHERE)
    known = project.sizes()
    if "parsel_alani" not in known and (whole := written(project, "Parsel alanı")):
        values = {"parsel_alani": Value(whole, note=TYPED)}
        foot = known.get("taban_alani") or (Value(round(area(ground), 2), note="zemin kat planının dış hattından") if ground else None)
        if foot:
            values |= {"taban_alani": foot, "taks": Value(round(foot.amount / whole, 3), note=foot.note)}
        merge(project, values)
        known = project.sizes()
    parcel, foot, storeys = (known.get(n) for n in ("parsel_alani", "taban_alani", "kat_adedi"))
    # What is worked out over the parcel is shown on it.
    site = next((i.part for i in project.of("proje") if "parsel_alani" in i.values), NOWHERE)
    total = written(project, "Toplam inşaat alanı")
    if total:
        merge(project, {"insaat_alani": Value(total, note="çizimdeki tablodan")}, part=site)
    if parcel and total:
        merge(project, {"emsal": Value(round(total / parcel.amount, 3), AT_MOST, "yazılan toplam inşaat alanından; emsal dışı alanlar düşülmedi")}, part=site)
    elif parcel and foot and storeys:
        merge(project, {"emsal": Value(round(foot.amount * storeys.amount / parcel.amount, 3), AT_MOST, "taban alanı × kat adedi; emsal dışı alanlar düşülmedi")}, part=site)


def unseen(project: Project) -> str:
    """Why the building may hold more than its plans show; empty when every storey of the section has its plan."""
    drawn = {storey_key(k.storey): k.storey for k in project.of("kat")}
    if not drawn:
        return "kesit bulunamadı; bodrum kat olup olmadığı bilinmiyor"
    planned = {storey_key(s) for p in project.parts for s in p.storeys}
    left = [name for key, name in drawn.items() if key not in planned]
    return f"{listed([within(n) for n in left])} planı dosyada yok" if left else ""
