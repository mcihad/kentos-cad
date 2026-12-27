"""What stands outside the floor plans: the parcel and its gardens on the site plan, the storeys' heights in the section,
the zoning values the sheet's table writes."""

from __future__ import annotations

import math
import re

from .geometry import Point, area, box_of, centre, distance, edge_to_ring, edges, inside, outward, to_ring
from .project import AT_MOST, TYPED, Item, Part, Project, Shape, Value
from .sheets import Thing
from .vocabulary import fold, layer_role, number, sentence, storey_key

ROAD_WORDS = re.compile(r"\b(sokak|sokagi|cadde|caddesi|bulvar|bulvari|yol|yolu|kaldirim|tretuvar)\b")


def _rings(things: list[Thing]) -> list[Thing]:
    return [t for t in things if t.kind == "polygon" and len(t.points) >= 3]


# ---------------------------------------------------------------- the site plan
def read_site(project: Project, part: Part, index: int, things: list[Thing], outline: list[Point] | None) -> None:
    """The parcel, the building on it and the distance to each side; ``outline`` is the plan's own walls when the plan
    is drawn on the parcel itself."""
    rings = _rings(things)
    named = [t for t in rings if layer_role(t.layer) == "parcel"]
    parcel = max(named, key=lambda t: area(t.points), default=None)
    if parcel is None:
        return
    inner = [t for t in rings if t is not parcel and all(inside(parcel.points, p) or to_ring(p, parcel.points) < 0.01 for p in t.points)]
    built = max((t for t in inner if layer_role(t.layer) == "building"), key=lambda t: area(t.points), default=None)
    ring = built.points if built else outline
    whole = area(parcel.points)
    values = {"parsel_alani": Value(round(whole, 2))}
    if ring and len(ring) >= 3 and any(inside(parcel.points, p) for p in ring):
        foot = area(ring)
        values["taban_alani"] = Value(round(foot, 2))
        values["taks"] = Value(round(foot / whole, 3))
        _gardens(project, index, parcel, ring, things)
    else:
        project.notes.append("Vaziyet planında yapının oturumu bulunamadı: yapıyı kapalı bir çizgiyle “YAPI” adlı bir katmana çizin.")
    _parking(project, index, inner)
    merge(project, values, [Shape("area", parcel.points)], index)


def merge(project: Project, values: dict[str, Value], shapes: list[Shape], part: int) -> None:
    """The project's own values, gathered on one item."""
    item = next(iter(project.of("proje")), None)
    if item is None:
        item = Item("P1", "proje", "Proje", part=part, shapes=shapes)
        project.items.insert(0, item)
    for name, value in values.items():
        item.values.setdefault(name, value)
    if not item.shapes:
        item.shapes, item.part = shapes, part


def _gardens(project: Project, index: int, parcel: Thing, building: list[Point], things: list[Thing]) -> None:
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
        item = Item(f"B{serial}", "bahçe", f"{role.capitalize()} bahçe ({way})", role=role, part=index)
        item.values["cekme_mesafesi"] = Value(round(reach, 3))
        item.shapes = [Shape("line", [on_side, on_building]), Shape("edge", list(side))]
        item.uids = [parcel.uid]
        project.items.append(item)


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


def _parking(project: Project, index: int, rings: list[Thing]) -> None:
    serial = 0
    for t in rings:
        if layer_role(t.layer) != "parking":
            continue
        box = t.box
        short, long = sorted((box[2] - box[0], box[3] - box[1]))
        if not (1.8 <= short <= 4.0 and 4.0 <= long <= 7.0):
            continue
        serial += 1
        values = {"otopark_genisligi": Value(round(short, 3)), "otopark_uzunlugu": Value(round(long, 3))}
        project.items.append(Item(f"O{serial}", "otopark", f"Otopark yeri {serial}", role="otopark", part=index, values=values, shapes=[Shape("area", t.points)], uids=[t.uid]))
    if serial:
        merge(project, {"otopark_sayisi": Value(serial)}, [], index)


# ---------------------------------------------------------------- the section
_LEVEL = re.compile(r"^[±+\-−]?\s*\d{1,3}[.,]\d{2}$")
_STOREY = re.compile(r"\bkat\b")


def read_section(project: Project, part: Part, index: int, things: list[Thing]) -> None:
    """The storeys' heights from the level marks and the names between them."""
    levels: list[tuple[float, float]] = []
    names: list[tuple[str, Point]] = []
    ground = None
    for t in things:
        for w in t.words:
            at = centre(t.box)
            text = w.strip().replace("−", "-")
            if _LEVEL.match(text):
                value = number(text)
                if value is not None:
                    levels.append((value, at[1]))
            elif _STOREY.search(fold(w)) and "plan" not in fold(w):
                names.append((w, at))
    levels = sorted(set(levels))
    if len(levels) < 3:
        return
    # The marks' own numbers tell the heights; where they stand tells whether the section is drawn to size.
    if max(abs((b[1] - a[1]) - (b[0] - a[0])) for a, b in zip(levels, levels[1:], strict=False)) > 0.3:
        project.notes.append(f"{part.title or 'Kesit'}: yazılan kotlarla çizilen yükseklikler uyuşmuyor; kat yükseklikleri yazılan kotlardan alındı.")
    box = part.box
    drawn = box_of(p for t in things if t.kind in ("polygon", "polyline") and layer_role(t.layer) == "section" for p in t.points) or box
    top = None
    serial = 0
    for (low, y0), (high, y1) in zip(levels, levels[1:], strict=False):
        name = next((n for n, p in names if min(y0, y1) < p[1] < max(y0, y1)), None)
        if name is None:
            if top is None and low < 0 <= high:
                ground = low
            continue
        serial += 1
        top = high
        values = {"kat_yuksekligi": Value(round(high - low, 3))}
        slab = _slab(things, high, y1, drawn)
        if slab:
            values["ic_yukseklik"] = Value(round(high - low - slab, 3), note=f"üst döşeme {slab * 100:.0f} cm çizilmiş")
        ring = [(drawn[0], y0), (drawn[2], y0), (drawn[2], y1), (drawn[0], y1)]
        storey = sentence(name)
        project.items.append(Item(f"Z{serial}", "kat", storey, role=_storey_role(name), storey=_plan_name(name), part=index, values=values, shapes=[Shape("area", ring), Shape("line", [(drawn[2], y0), (drawn[2], y1)])]))
    if top is None:
        project.notes.append("Kesitte kat adları bulunamadı: her katın arasına adını yazın (“ZEMİN KAT”, “1. KAT”).")
        return
    above = [k for k in project.of("kat") if storey_key(k.storey)[0] != "b"]
    base = ground if ground is not None else 0.0
    every = project.of("kat")
    values = {
        "kat_adedi": Value(len(above)),
        "toplam_kat": Value(len(every)),
        "bahce_kat_adedi": counted(sum(k.values["kat_yuksekligi"].amount for k in above)),
        "bina_yuksekligi": Value(round(top - base, 3), note=f"{base:+.2f} kotundan {top:+.2f} kotuna"),
        "yapi_yuksekligi": Value(round(sum(k.values["kat_yuksekligi"].amount for k in every), 3), note=f"{len(every)} katın yüksekliklerinin toplamı"),
    }
    if levels[-1][0] > top:
        values["mahya_yuksekligi"] = Value(round(levels[-1][0] - top, 3))
    merge(project, values, [], index)
    sides = project.of("proje")[0]
    if not sides.shapes:
        sides.shapes = [Shape("area", [(drawn[0], drawn[1]), (drawn[2], drawn[1]), (drawn[2], drawn[3]), (drawn[0], drawn[3])])]


def counted(height: float) -> Value:
    """The storeys the gardens are worked out by: the storeys' heights together over three, a rest above 2.50 m one
    more (PAİY 23/1-d). A basement that stands above the ground on one side is not in it."""
    whole, rest = divmod(round(height, 3), 3)
    return Value(int(whole) + (rest > 2.501), note=f"katların toplam yüksekliği {height:.2f} m ÷ 3".replace(".", ","))


def _slab(things: list[Thing], level: float, y: float, drawn: tuple[float, float, float, float]) -> float | None:
    """The thickness of the slab drawn under a level: a wide, flat ring whose top is there."""
    for t in _rings(things):
        wide, high = t.box[2] - t.box[0], t.box[3] - t.box[1]
        if wide > 0.5 * (drawn[2] - drawn[0]) and 0.05 < high < 0.6 and abs(t.box[3] - y) < 0.05:
            return round(high, 3)
    return None


def _storey_role(name: str) -> str:
    key = storey_key(name)
    return "bodrum kat" if key.startswith("b") else {"z": "zemin kat", "a": "asma kat"}.get(key, "normal kat")


def _plan_name(name: str) -> str:
    key = storey_key(name)
    if key == "z":
        return "Zemin kat"
    if key == "a":
        return "Asma kat"
    if key.startswith("b"):
        return f"{key[1:]}. bodrum kat" if key != "b1" else "Bodrum kat"
    return f"{key}. kat" if key.isdigit() else sentence(name)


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
    """The values that follow from the others: the floor area ratio, the flats, the lifts of one storey. Without a
    site plan the parcel's area is the written one, the building's place the ground floor's outline."""
    item = next(iter(project.of("proje")), None)
    if item is None:
        merge(project, {}, [], 0)
        item = project.of("proje")[0]
    plans = [p for p in project.parts if p.storeys]
    if "kat_adedi" not in item.values and plans:
        above = [s for p in plans for s in p.storeys if not storey_key(s).startswith("b")]
        item.values["kat_adedi"] = Value(len(above), note="kat planlarının başlıklarından")
        item.values["toplam_kat"] = Value(sum(len(p.storeys) for p in plans), note="kat planlarının başlıklarından")
    lifts = [sum(1 for i in project.of("asansör") if i.part == n) for n, p in enumerate(project.parts) if p.storeys]
    if lifts:
        item.values["asansor_sayisi"] = Value(max(lifts))
    if "parsel_alani" not in item.values and (whole := written(project, "Parsel alanı")):
        item.values["parsel_alani"] = Value(whole, note=TYPED)
        if "taban_alani" not in item.values and ground:
            item.values["taban_alani"] = Value(round(area(ground), 2), note="zemin kat planının dış hattından")
        if built := item.values.get("taban_alani"):
            item.values["taks"] = Value(round(built.amount / whole, 3), note=built.note)
    parcel, foot, storeys = (item.values.get(n) for n in ("parsel_alani", "taban_alani", "kat_adedi"))
    total = written(project, "Toplam inşaat alanı")
    if total:
        item.values["insaat_alani"] = Value(total, note="çizimdeki tablodan")
    if parcel and total:
        item.values["emsal"] = Value(round(total / parcel.amount, 3), AT_MOST, "yazılan toplam inşaat alanından; emsal dışı alanlar düşülmedi")
    elif parcel and foot and storeys:
        item.values["emsal"] = Value(round(foot.amount * storeys.amount / parcel.amount, 3), AT_MOST, "taban alanı × kat adedi; emsal dışı alanlar düşülmedi")
