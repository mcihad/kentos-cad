"""The building's sections: the storeys with their heights, the natural ground, the building's height, the roof's ridge
and slope. A section carries more level marks than storeys; which of them is a floor is told by the slab under it."""

from __future__ import annotations

import re
from collections import defaultdict
from dataclasses import dataclass, replace

from .building import frame, merge
from .geometry import Box, Point, box_of, centre, distance, grown
from .project import Item, Part, Project, Shape, Value
from .rules import metres
from .sheets import Thing
from .vocabulary import fold, layer_role, number, percent, sentence, storey_key

#: A level mark: signed at the head of its words (“±0.00 = 1284.50”, “(+3.90)”, “+6.90 KOTU”), or a number alone.
_SIGNED = re.compile(r"\(?\s*([±+-]\s*\d{1,3}[.,]\d{2,3})(?!\d)")
_ALONE = re.compile(r"\(?\s*(\d{1,3}[.,]\d{2,3})\s*(?:m|mt)?\.?\s*\)?")
#: The words a storey's name is made of; a text with others beside them (“KAT HOLÜ”, “KAT YÜKSEKLİĞİ”) names none.
_STOREY = re.compile(r"\bkat\b|^\W*(\d+\W+)?(zemin|bodrum|asma)\W*$")
_OF_NAME = re.compile(r"\([^)]*\)|\d+|[^\w\s]|\b(kat|zemin|bodrum|asma|normal|tipik|cekme|cati|teras|ara|giris|ust|alt|ncu|nci|uncu|inci|birinci|ikinci|ucuncu|dorduncu|besinci)\b")
#: What a level mark may be of besides a floor: the ground outside, and what is under it.
_GROUND = re.compile(r"\b(tabii|dogal|mevcut|tesviye\w*)\b(?!.*\bkat\b)|\btretuvar|\bkaldirim|\b(yol|bahce|arazi|zemin) kotu")
_DEEP = re.compile(r"\btemel|\bradye|\bgrobeton|\bkazi\b|\bhafriyat")
#: How near its level mark a word stands, and a storey's name to the floor it is written on.
BESIDE, ON_FLOOR = 0.3, 0.35
#: No storey is lower than this from floor to floor, nor one of a house higher than that: without a slab drawn, a mark
#: between the two is a door's or a sill's.
LOWEST, HIGHEST = 2.2, 5.5
#: A mark below the ground floor that no word tells of is the ground's down to here, deeper a foundation's.
OUTSIDE = -1.5
#: A slab's thickness, and how far over its line a level's number may stand.
THIN, THICK, OVER = 0.08, 0.6, 0.6
#: The least that stands out of a wall for an eave or a projection, and more than any eave: a neighbour's roof, a tree.
STANDS_OUT, NO_EAVE = 0.05, 3.0


@dataclass(frozen=True, order=True)
class Level:
    value: float
    y: float


@dataclass
class Storey:
    name: str
    floor: Level
    top: Level

    @property
    def height(self) -> float:
        return round(self.top.value - self.floor.value, 3)


@dataclass
class Section:
    part: Part
    index: int
    things: list[Thing]
    levels: list[Level]
    ground: Level | None
    drawn: Box
    slabs: dict[Level, float]
    storeys: list[Storey]
    #: Whether it is drawn to the heights its marks tell.
    sized: bool

    @property
    def title(self) -> str:
        return sentence(self.part.title) or "Kesit"


def read_sections(project: Project, drawings: list[tuple[int, Part, list[Thing]]]) -> None:
    """The heights of the section that shows the most storeys; another one adds what that does not show, and where the
    two tell of one storey differently, both are held and it is said."""
    read = [s for index, part, things in drawings if (s := _read(part, index, things))]
    told = sorted((s for s in read if s.storeys), key=lambda s: (not s.sized, -len(s.storeys)))
    if drawings and not read:
        project.notes.append("Kesitte kot yazısı bulunamadı: her katın kotunu yazın (“±0.00”, “+3.00”).")
    elif drawings and not told:
        project.notes.append("Kesitte kat adları bulunamadı: her katın arasına adını yazın (“ZEMİN KAT”, “1. KAT”).")
    if not told:
        return
    storeys: list[Item] = []
    for section in told:
        if not section.sized:
            project.notes.append(f"{section.title}: yazılan kotlarla çizilen yükseklikler uyuşmuyor; kat yükseklikleri yazılan kotlardan alındı.")
        storeys += _add(project, section, storeys)
    for section in told:
        for s in section.storeys:
            project.floors.setdefault(storey_key(s.name), (s.floor.value, section.slabs.get(s.floor)))
    main = told[0]
    if missing := [a for a, b in zip(main.storeys, main.storeys[1:], strict=False) if b.floor.value - a.top.value > 0.5]:
        project.notes.append(f"Kesitte {sentence(missing[0].name)} ile üstündeki adı yazılı kat arasında adı yazılmamış kat var; kat adedine katılmadı.")
    _heights(project, main, storeys, min((s.ground for s in told if s.ground), default=None))
    for section in told:
        _over(project, section)


def _add(project: Project, section: Section, known: list[Item]) -> list[Item]:
    """Writes the section's storeys, but the ones another section told alike; returns those nobody told before."""
    new = []
    before = {storey_key(k.storey): k for k in known}
    for s in section.storeys:
        values = {"kat_yuksekligi": Value(s.height)}
        if slab := section.slabs.get(s.top):
            values["ic_yukseklik"] = Value(round(s.height - slab, 3), note=f"üst döşeme {slab * 100:.0f} cm çizilmiş")
        old = before.get(storey_key(s.name))
        label = sentence(s.name)
        if old is not None:
            said = old.values["kat_yuksekligi"].amount
            if abs(said - s.height) < 0.005:
                old.values |= {name: value for name, value in values.items() if name not in old.values}
                continue
            project.notes.append(f"{label} {section.title} çiziminde {metres(s.height, 'm')}, öbür kesitte {metres(said, 'm')} yüksekliğinde: ikisi birbirini tutmuyor.")
            label = f"{label} ({section.title})"
        shapes = [Shape("area", frame((section.drawn[0], s.floor.y, section.drawn[2], s.top.y))), Shape("line", [(section.drawn[2], s.floor.y), (section.drawn[2], s.top.y)])]
        item = Item(f"Z{len(project.of('kat')) + 1}", "kat", label, role=_storey_role(s.name), storey=_plan_name(s.name), part=section.index, values=values, shapes=shapes)
        project.items.append(item)
        new += [item] if old is None else []
    return new


def _heights(project: Project, main: Section, storeys: list[Item], ground: Level | None) -> None:
    """How many storeys there are and how high the building is, shown on the section that tells the most."""
    first, last = main.storeys[0], main.storeys[-1]
    used = {s.floor.value for s in main.storeys}
    # Over a basement's floor it is the ground's however deep it lies.
    deepest = first.floor.value if first.floor.value < 0 else OUTSIDE
    outside = ground or max((v for v in main.levels if deepest <= v.value < 0 and v.value not in used), default=None)
    zero = next((v.y for v in main.levels if v.value == 0), first.floor.y)
    base, top = outside or Level(0.0, zero), last.top
    project.ground = outside.value if outside else None
    above = [k for k in storeys if k.role != "bodrum kat"]
    values = {
        "kat_adedi": Value(len(above)),
        "toplam_kat": Value(len(storeys)),
        "bahce_kat_adedi": counted(sum(k.values["kat_yuksekligi"].amount for k in above)),
        "bina_yuksekligi": Value(round(top.value - base.value, 3), note=f"{_mark(base.value)} kotundan {_mark(top.value)} kotuna"),
        "yapi_yuksekligi": Value(round(sum(k.values["kat_yuksekligi"].amount for k in storeys), 3), note=f"{len(storeys)} katın yüksekliklerinin toplamı"),
    }
    side, foot = main.drawn[2], first.floor.y
    shapes = [
        Shape("area", frame((main.drawn[0], foot, side, top.y)), of=("kat_adedi", "toplam_kat", "bahce_kat_adedi")),
        Shape("line", [(side, zero + base.value if main.sized else base.y), (side, top.y)], of=("bina_yuksekligi",)),
        Shape("line", [(side, foot), (side, top.y)], of=("yapi_yuksekligi",)),
    ]
    entered = next((s.floor for s in main.storeys if storey_key(s.name) == "z"), None)
    if entered and (outside or entered.value):
        # Without the ground's own mark it is told from the level the building's heights begin at.
        values["su_basman_yuksekligi"] = Value(round(entered.value - base.value, 3), note=f"{_mark(base.value)} kotundan zemin kat döşemesine")
        shapes.append(Shape("line", [(side, zero + base.value if main.sized else base.y), (side, entered.y)], of=("su_basman_yuksekligi",)))
    merge(project, values, shapes, main.index)


def _eaves(project: Project, section: Section) -> None:
    """How far the roof stands out of the walls of the last storey, or of a projection that storey has, at each end of
    the section (PAİY 42)."""
    last = section.storeys[-1]
    if not section.sized:
        return
    third = 0.3 * (last.top.y - last.floor.y)
    walls = _reach(section, last.floor.y + third, last.top.y - third)
    # Rafters come down over the wall beside the slab they stand on.
    roof = _reach(section, last.top.y - 2 * (section.slabs.get(last.top) or THIN), section.levels[-1].y + 0.5)
    # What passes the wall at the ground floor is a terrace, no projection (PAİY 41/3).
    floor = None if storey_key(last.name) in ("z", "b1") else _reach(section, last.floor.y - (section.slabs.get(last.floor) or THIN), last.floor.y)
    if walls is None or roof is None:
        return
    for sign, side in ((-1, "sol"), (1, "sağ")):
        end = 0 if sign < 0 else 1
        wall, out = walls[end], floor[end] if floor and STANDS_OUT < sign * (floor[end] - walls[end]) < NO_EAVE else walls[end]
        width = sign * (roof[end] - out)
        if not STANDS_OUT < width < NO_EAVE:
            continue
        role = "cepheden" if out == wall else "çıkmadan"
        line = Shape("line", [(out, last.top.y), (roof[end], last.top.y)])
        project.items.append(Item(f"E{len(project.of('saçak')) + 1}", "saçak", f"{section.title}, {side} saçak", role=role, part=section.index, values={"sacak_genisligi": Value(round(width, 3))}, shapes=[line]))


def _reach(section: Section, low: float, high: float) -> tuple[float, float] | None:
    """How far to the left and to the right what the section cuts stands between two heights."""
    xs: list[float] = []
    for t in section.things:
        if t.kind not in ("line", "polyline", "polygon") or not _is_cut(t):
            continue
        ends = [*t.points, t.points[0]] if t.kind == "polygon" else t.points
        for (ax, ay), (bx, by) in zip(ends, ends[1:], strict=False):
            if max(ay, by) < low or min(ay, by) > high:
                continue
            for y in (max(low, min(ay, by)), min(high, max(ay, by))):
                xs.append(ax if ay == by else ax + (bx - ax) * (y - ay) / (by - ay))
                if ay == by:
                    xs.append(bx)
    return (min(xs), max(xs)) if xs else None


def _is_cut(t: Thing) -> bool:
    """Whether a thing is of the building the section cuts, not of the ground, a dimension or what is seen behind it."""
    return layer_role(t.layer) == "section" or any(w in fold(t.layer) for w in ("cati", "sacak"))


def _over(project: Project, section: Section) -> None:
    """The roof over the last floor: its ridge, its slope and its eaves."""
    _eaves(project, section)
    top, highest = section.storeys[-1].top, section.levels[-1]
    if highest.value > top.value:
        middle = (section.drawn[0] + section.drawn[2]) / 2
        merge(project, {"mahya_yuksekligi": Value(round(highest.value - top.value, 3))}, [Shape("line", [(middle, top.y), (middle, highest.y)], of=("mahya_yuksekligi",))], section.index)
    if slope := _roof(section.things, top.y, section.sized):
        merge(project, {"cati_egimi": slope[0]}, [slope[1]], section.index)


# ---------------------------------------------------------------- one section
def _read(part: Part, index: int, things: list[Thing]) -> Section | None:
    levels, ground = levels_of(things)
    if len(levels) < 2:
        return None
    # The marks' own numbers tell the heights; where they stand tells whether the section is drawn to size.
    sized = max(abs((b.y - a.y) - (b.value - a.value)) for a, b in zip(levels, levels[1:], strict=False)) <= 0.3
    drawn = box_of(p for t in things if t.kind in ("polygon", "polyline") and layer_role(t.layer) == "section" for p in t.points) or part.box
    tops = slabs_of(things, drawn)
    by = _over_line(levels, list(tops))
    levels = [replace(v, y=v.y + by) for v in levels]
    ground = replace(ground, y=ground.y + by) if ground else None
    slabs = {v: tops[near] for v in levels if tops and abs(v.y - (near := min(tops, key=lambda top: abs(v.y - top)))) < 0.05}
    names = [(w, centre(t.box)[1]) for t in things for w in t.words if is_storey(w)]
    return Section(part, index, things, levels, ground, drawn, slabs, storeys_between(levels, names, set(slabs)), sized)


def is_storey(text: str) -> bool:
    plain = fold(text)
    return bool(_STOREY.search(plain)) and not _OF_NAME.sub(" ", plain).strip()


def levels_of(things: list[Thing]) -> tuple[list[Level], Level | None]:
    """The levels a storey may begin or end at, the lowest first, and the natural ground's where a word names it."""
    signed: dict[float, Level] = {}
    alone: dict[float, Level] = {}
    words: list[tuple[str, Point]] = []
    outside: list[Level] = []
    for t in things:
        for w in t.words:
            at, text, plain = centre(t.box), w.strip().replace("−", "-"), fold(w)
            other = bool(_GROUND.search(plain) or _DEEP.search(plain))
            found = _SIGNED.search(text) if other else _SIGNED.match(text)
            value = number(found[1].replace(" ", "")) if found else None
            if value is not None and not other:
                signed.setdefault(value, Level(value, at[1]))
            elif value is not None:
                outside += [Level(value, at[1])] if _GROUND.search(plain) else []
            elif other:
                words.append((plain, at))
            elif (bare := _ALONE.fullmatch(text)) and (value := number(bare[1])) is not None:
                alone.setdefault(value, Level(value, at[1]))
    # Where the marks are signed, a number without a sign is a dimension's.
    marks = signed if len(signed) > 1 else alone | signed
    for plain, at in words:
        near = min(marks.values(), key=lambda v: abs(v.y - at[1]), default=None)
        if near is None or abs(near.y - at[1]) > BESIDE:
            continue
        if _GROUND.search(plain):
            outside.append(near)
        # The ground may lie as high as the ground floor: that mark is the floor's as well.
        if near.value < 0:
            del marks[near.value]
    return sorted(marks.values()), min(outside, default=None)


def slabs_of(things: list[Thing], drawn: Box) -> dict[float, float]:
    """The floors' slabs as they are drawn, the height of the top and the thickness: a flat ring over half the
    section's width, else two level lines as long, one under the other."""
    half = 0.5 * (drawn[2] - drawn[0])
    out: dict[float, float] = {}
    runs: dict[float, list[tuple[float, float]]] = defaultdict(list)
    for t in things:
        wide, high = t.box[2] - t.box[0], t.box[3] - t.box[1]
        if t.kind == "polygon" and wide > half and 0.05 < high < THICK:
            out[t.box[3]] = round(high, 3)
        elif t.kind in ("line", "polyline", "polygon"):
            ends = [*t.points, t.points[0]] if t.kind == "polygon" else t.points
            for a, b in zip(ends, ends[1:], strict=False):
                if abs(a[1] - b[1]) < 0.005 and a[0] != b[0]:
                    runs[round(a[1], 2)].append((min(a[0], b[0]), max(a[0], b[0])))
    long = [y for y, run in runs.items() if _covered(run) > half]
    for top in long:
        under = [y for y in long if THIN <= top - y <= THICK]
        if under and all(abs(top - known) > 0.02 for known in out):
            out[top] = round(top - max(under), 3)
    return out


def _covered(run: list[tuple[float, float]]) -> float:
    """The length the pieces of a line cover together."""
    total, reach = 0.0, float("-inf")
    for a, b in sorted(run):
        total += max(0.0, b - max(a, reach))
        reach = max(reach, b)
    return total


def _over_line(levels: list[Level], tops: list[float]) -> float:
    """How far under its number a level's line is: the numbers of a drawing all stand alike over their lines, so it is
    what brings the most of them to a slab's top."""
    best, meets = 0.0, 1
    for by in sorted({round(top - v.y, 3) for v in levels for top in tops if abs(top - v.y) <= OVER}, key=abs):
        here = sum(any(abs(v.y + by - top) < 0.03 for top in tops) for v in levels)
        if here > meets:
            best, meets = by, here
    return best


def storeys_between(levels: list[Level], names: list[tuple[str, float]], slabs: set[Level]) -> list[Storey]:
    """Each named storey with its floor and the floor over it. Of several marks between two names the storey's own is
    the one a slab stands at."""
    slots: dict[int, str] = {}
    for name, y in names:
        near = min(levels, key=lambda v: abs(v.y - y))
        # Written on a floor's line, a name is that floor's.
        at = near.y + 1e-6 if abs(near.y - y) < ON_FLOOR else y
        below = sum(v.y <= at for v in levels)
        if 0 < below < len(levels):
            slots.setdefault(below, name)
    if not slots:
        return []
    out: list[Storey] = []
    order = sorted(slots)
    for n, slot in enumerate(order):
        under = levels[order[n - 1] if n else 0 : slot]
        over = levels[slot : order[n + 1] if n + 1 < len(order) else len(levels)]
        floor = max((v for v in under if v in slabs), default=under[-1])
        top = min((v for v in over if v in slabs), default=None)
        if top is None:
            tall = [v for v in over if v.value - floor.value >= LOWEST]
            # The next name's floor, unless a storey without a name lies between.
            top = over[-1] if n + 1 < len(order) and over[-1].value - floor.value <= HIGHEST else min(tall, default=over[0])
        out.append(Storey(slots[slot], floor, top))
    return _named(out, [v for v in levels if v in slabs])


def _named(storeys: list[Storey], floors: list[Level]) -> list[Storey]:
    """The storeys with the ones between them nobody wrote a name in, where the names' own numbers tell theirs."""
    out: list[Storey] = []
    for a, b in zip(storeys, [*storeys[1:], None], strict=True):
        out.append(a)
        if b is None:
            break
        between = [v for v in floors if a.top.value <= v.value <= b.floor.value]
        first, last = (0 if storey_key(s.name) == "z" else int(k) if (k := storey_key(s.name)).isdigit() else None for s in (a, b))
        if first is not None and last is not None and len(between) > 1 and len(between) - 1 == last - first - 1:
            out += [Storey(f"{first + i}. KAT", low, high) for i, (low, high) in enumerate(zip(between, between[1:], strict=False), start=1)]
    return out


def _mark(value: float) -> str:
    return "±0.00" if not value else f"{value:+.2f}"


def counted(height: float) -> Value:
    """The storeys the gardens are worked out by: the storeys' heights together over three, a rest above 2.50 m one
    more (PAİY 23/1-d). A basement that stands above the ground on one side is not in it."""
    whole, rest = divmod(round(height, 3), 3)
    return Value(int(whole) + (rest > 2.501), note=f"katların toplam yüksekliği {height:.2f} m ÷ 3".replace(".", ","))


#: What a slope in the section may be of, besides the roof.
_NO_ROOF = ("rampa", "yol", "otopark", "arazi", "zemin", "basamak")


def _roof(things: list[Thing], eaves: float, sized: bool) -> tuple[Value, Shape] | None:
    """The roof's slope and what shows it: as the section writes it, else of the longest slanted edge drawn above the
    last slab."""
    written: list[tuple[float, Box]] = []
    for t in things:
        for w in t.words:
            plain, slope = fold(w), percent(w)
            if slope and "egim" in plain and not any(o in plain for o in _NO_ROOF) and ("cati" in plain or centre(t.box)[1] > eaves):
                written.append((slope, t.box))
    if written:
        slope, box = max(written, key=lambda w: w[0])
        return Value(slope, note="kesitte yazılan eğim"), Shape("area", frame(grown(box, 0.3)), of=("cati_egimi",))
    longest, slope = [], 0.0
    for t in things if sized else ():
        if t.kind not in ("line", "polyline", "polygon") or t.box[3] < eaves:
            continue
        ends = [*t.points, t.points[0]] if t.kind == "polygon" else t.points
        for a, b in zip(ends, ends[1:], strict=False):
            wide, high = abs(b[0] - a[0]), abs(b[1] - a[1])
            if min(a[1], b[1]) > eaves - 0.05 and wide > 1.0 and high > 0.02 * wide and (not longest or distance(a, b) > distance(*longest)):
                longest, slope = [a, b], 100 * high / wide
    return (Value(round(slope, 1), note="kesitte çizilen çatı yüzeyinden"), Shape("line", longest, of=("cati_egimi",))) if longest else None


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
