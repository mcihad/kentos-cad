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
    if ring and len(ring) >= 3 and any(inside(parcel.points, p) for p in ring):
        foot = area(ring)
        values["taban_alani"] = Value(round(foot, 2))
        values["taks"] = Value(round(foot / whole, 3))
        if front := _gardens(project, index, parcel, ring, things):
            values["parsel_cephesi"] = Value(round(front, 3))
    else:
        ring = None
        project.notes.append("Vaziyet planında yapının oturumu bulunamadı: yapıyı kapalı bir çizgiyle “YAPI” adlı bir katmana çizin.")
    shapes = [Shape("area", parcel.points, of=("parsel_alani", "emsal", "insaat_alani"))]
    if ring:
        shapes.append(Shape("area", list(ring), of=("taban_alani", "taks")))
    merge(project, values, shapes, index)
    return Site(index, things, parcel.points, list(ring or []))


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


def _gardens(project: Project, index: int, parcel: Thing, building: list[Point], things: list[Thing]) -> float:
    """The distance to each side of the parcel, by the garden it is; gives how long the parcel stands on its road."""
    sides = edges(parcel.points)
    normals = [outward(e, parcel.points) for e in sides]
    fronts = _fronts(sides, normals, parcel, things)
    if not fronts:
        project.notes.append("Parselin yola bakan kenarı bulunamadı: yolu “YOL” adlı bir katmana çizin ya da yol kenarına yolun adını yazın.")
    serial = 0
    for i, side in enumerate(sides):
        if i in fronts:
            role = "ön"
        elif len(fronts) == 1 and _against(normals[i], normals[next(iter(fronts))]):
            role = "arka"
        else:
            role = "yan" if fronts else "yönü belirsiz"
        reach, on_side, on_building = edge_to_ring(side, building)
        serial += 1
        way = _compass(normals[i])
        item = Item(f"B{serial}", "bahçe", f"{opening(role)} bahçe ({way})", role=role, part=index)
        item.values["cekme_mesafesi"] = Value(round(reach, 3))
        item.shapes = [Shape("line", [on_side, on_building]), Shape("edge", list(side))]
        item.uids = [parcel.uid]
        project.items.append(item)
    # A side drawn in pieces is one front.
    return max((math.fsum(distance(*sides[j]) for j in fronts if along(normals[i], normals[j]) > 0.98) for i in fronts), default=0.0)


def _fronts(sides: list[tuple[Point, Point]], normals: list[Point], parcel: Thing, things: list[Thing]) -> set[int]:
    """The sides a road runs along: its lines or its name lie beyond them."""
    marks: list[Point] = []
    for t in things:
        if layer_role(t.layer) == "road":
            if t.kind in ("line", "polyline", "polygon"):
                marks += [((a[0] + b[0]) / 2, (a[1] + b[1]) / 2) for a, b in zip(t.points, t.points[1:], strict=False)]
            else:
                marks.append(centre(t.box))
        elif any(ROAD_WORDS.search(fold(w)) for w in t.words):
            marks.append(centre(t.box))
    fronts = set()
    for p in marks:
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
            fronts.add(best)
    return fronts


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
        shapes = [replace(s, of=("asansor_sayisi",)) for i in lifts[most] for s in i.shapes]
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
