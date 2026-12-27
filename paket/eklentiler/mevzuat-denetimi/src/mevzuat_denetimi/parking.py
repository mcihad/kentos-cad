"""The parking places on the parcel and under the building: how large each one is, whom it is kept for, the garden it
stands in with what is left of it, and the way in front of it."""

from __future__ import annotations

import math
import re
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from typing import Any

from .building import Site, frame, garden_at, merge, out_of, unseen
from .floors import Floor, Room
from .geometry import Point, along, area, centre, distance, edge_to_ring, edges, inside, middle, outward, to_first
from .project import AT_LEAST, Item, Project, Shape, Value
from .sheets import Thing
from .vocabulary import fold, layer_role, opening, room_kind

#: The sides a car's place is known by, in metres.
SHORT, LONG = (1.8, 4.0), (4.0, 7.0)
#: The least place for a car (parking regulation 5/1-h-8): a garage of less than this holds none.
ONE_CAR = 2.40 * 4.90
#: How far apart two places of one row may stand.
ROW = 0.35
#: What lies between two places of the disabled is their transfer strip while no car's own place (5/1-h-8) would fit
#: there; farther apart each stands alone.
TRANSFER = 2.40

PLAIN, DISABLED, ELECTRIC = "otopark yeri", "engelli yeri", "elektrikli araç yeri"
_LABELS = {PLAIN: "Otopark yeri", DISABLED: "Engelli otopark yeri", ELECTRIC: "Elektrikli araç yeri"}
_KEPT = ((DISABLED, re.compile(r"engelli|ozurlu|tekerlekli")), (ELECTRIC, re.compile(r"sarj|elektrikli|\bev\b")))
_COUNT = re.compile(r"(?<![\d.,])(\d{1,4})\s*(?:adet\s*)?(?:arac|oto(?:park)?\b|park yeri)|\b(?:otopark|park yeri)[^\d%]{0,20}[:=]\s*(\d{1,4})\b(?![.,]\d)")
#: A table's line of what is asked, not of what is there.
_ASKED = re.compile(r"gerek|zorunlu|ihtiyac|gerekli|m2")
_NAMED = re.compile(r"otopark|garaj|park yeri")


@dataclass(eq=False)
class Place:
    ring: list[Point]
    uids: list[str]
    role: str = PLAIN
    #: False where only a car shows it: its own size is not drawn.
    sized: bool = True
    ends: list[tuple[Point, Point]] = field(default_factory=list)

    def __post_init__(self) -> None:
        sides = sorted(edges(self.ring), key=lambda e: distance(*e))
        self.ends = sides[:2]
        self.long = (distance(*sides[-1]) + distance(*sides[-2])) / 2
        # A place at a slant is as wide as its lines are apart, not as its end is long.
        self.wide = area(self.ring) / self.long
        self.at = middle(self.ring)

    def beside(self, other: Place) -> bool:
        """Whether the two stand side by side in one row."""
        between = self.between(other)
        return between is not None and abs(between) < ROW

    def between(self, other: Place) -> float | None:
        """How much of the way across a row lies between two places of it; none where they stand in no row."""
        a, b = max(edges(self.ring), key=lambda e: distance(*e))
        u = ((b[0] - a[0]) / distance(a, b), (b[1] - a[1]) / distance(a, b))
        step = (other.at[0] - self.at[0], other.at[1] - self.at[1])
        return abs(along(step, (-u[1], u[0]))) - (self.wide + other.wide) / 2 if abs(along(step, u)) < 0.5 * self.long else None


def read_places(copy: Any, project: Project, sites: list[Site], floors: list[Floor], serial: dict[str, int]) -> None:
    """Every place drawn on the parcel and in the building as a thing of the project, and how many there are."""
    under = {floor: _inside(copy, floor) for floor in floors}
    count: Counter[str] = Counter()
    shown: dict[int, list[Shape]] = defaultdict(list)
    loose = False
    for site in sites:
        gardens = [i for i in project.of("bahçe") if i.part == site.index]
        own = [p for p in _drawn(copy, site.things) if inside(site.parcel, p.at)]
        # Under the building the floor's own plan shows them, where there is one.
        covered = [p for p in own if site.building and inside(site.building, p.at)]
        own = [p for p in own if p not in covered or not any(under.values())]
        for place in own:
            garden = None if place in covered else garden_at(place.at, site, gardens)
            serial["O"] += 1
            _write(project, serial["O"], place, site.index, "", own, [site.building, site.parcel], garden, site, gardens)
            count += Counter({place.role: 1, garden.role if garden else "": 1, "kapalı": int(place in covered)})
            here = {"ön": ("on_bahce_otopark",), "arka": ("arka_bahce_otopark",)}.get(garden.role if garden else "", ())
            shown[site.index].append(Shape("area", place.ring, of=("otopark_sayisi", *here)))
    roofed = 0.0
    for floor, places in under.items():
        times = max(1, len(floor.part.storeys))
        parks = [r for r in floor.rooms if r.kind == "otopark"]
        around = [ring for r in parks for ring in r.rings] or [floor.outline]
        for place in places:
            serial["O"] += 1
            _write(project, serial["O"], place, floor.index, floor.storey, places, around)
            count += Counter({place.role: times, "kapalı": times})
            shown[floor.index].append(Shape("area", place.ring, of=("otopark_sayisi",)))
        for room in parks:
            roofed += room.net * times
            if not any(room.has(p.at) for p in places):
                loose = True
                if room.net >= ONE_CAR:
                    count += Counter({PLAIN: times, "kapalı": times})
                    shown[floor.index] += [Shape("area", ring, of=("otopark_sayisi",)) for ring in room.rings]
    if sites or shown:
        _count(project, count, loose, roofed, dict(shown), sites[0].index if sites else None)


def _inside(copy: Any, floor: Floor) -> list[Place]:
    rooms: list[Room] = [r for r in floor.rooms if r.kind == "otopark"]
    return [p for p in _drawn(copy, floor.things) if any(r.has(p.at) for r in rooms) or not rooms and inside(floor.outline, p.at)]


# ---------------------------------------------------------------- finding them
def _drawn(copy: Any, things: list[Thing]) -> list[Place]:
    """The places on the layers named for them: rings of a car's size, the gaps of a row drawn by its lines, and the
    cars that stand in neither."""
    own = [t for t in things if layer_role(t.layer) == "parking"]
    places = [p for t in own if t.kind in ("polygon", "polyline") and (p := _of_ring(t))]

    def free(p: Place) -> bool:
        return not any(inside(q.ring, p.at) for q in places)

    places += [p for p in _of_lines([t for t in own if t.kind == "line"]) if free(p)]
    places += [p for p in _of_cars(copy, [t for t in own if t.kind == "insert"]) if free(p)]
    words = [(w, centre(t.box)) for t in things for w in t.words]
    # A terrace or a store may be drawn as large, on a layer of roads and parking.
    other = [at for w, at in words if room_kind(w) not in ("", "otopark", "rampa")]
    places = [p for p in places if not any(inside(p.ring, at) for at in other)]
    for role, pattern in _KEPT:
        for text, at in words:
            if pattern.search(fold(text)) and (near := min(places, key=lambda p: _apart(p, at), default=None)) and _apart(near, at) < 1.5:
                near.role = role
    return places


def _apart(place: Place, at: Point) -> float:
    return 0.0 if inside(place.ring, at) else distance(place.at, at) - place.wide / 2


def _of_ring(thing: Thing) -> Place | None:
    ring = thing.points[:-1] if len(thing.points) > 4 and distance(thing.points[0], thing.points[-1]) < 1e-6 else thing.points
    if len(ring) != 4:
        # Rounded corners, or points along a side: nearly a rectangle all the same.
        whole = area(frame(thing.box))
        if len(ring) < 4 or not whole or area(ring) < 0.9 * whole:
            return None
        ring = frame(thing.box)
    if len(edges(ring)) != 4 or area(ring) < SHORT[0] * LONG[0]:
        return None
    place = Place(list(ring), [thing.uid])
    return place if SHORT[0] <= place.wide <= SHORT[1] and LONG[0] <= place.long <= LONG[1] else None


def _of_lines(lines: list[Thing]) -> list[Place]:
    """A row drawn by the lines between its places: one place in every gap of a car's width."""
    rows: dict[tuple[int, float], list[tuple[float, Point, Point, str]]] = defaultdict(list)
    for t in lines:
        a, b = t.points[0], t.points[-1]
        long = distance(a, b)
        if not LONG[0] <= long <= LONG[1]:
            continue
        way = ((b[0] - a[0]) / long, (b[1] - a[1]) / long)
        if way[0] < -1e-6 or abs(way[0]) <= 1e-6 and way[1] < 0:
            a, b, way = b, a, (-way[0], -way[1])
        rows[round(math.degrees(math.atan2(way[1], way[0]))), round(long, 1)].append((along(a, (-way[1], way[0])), a, b, t.uid))
    places = []
    for run in rows.values():
        run.sort(key=lambda r: r[0])
        for (p, a, b, u), (q, c, d, v) in zip(run, run[1:], strict=False):
            if SHORT[0] <= q - p <= SHORT[1] and distance(a, c) < 1.6 * (q - p):
                places.append(Place([a, b, d, c], [u, v]))
    return places


def _of_cars(copy: Any, blocks: list[Thing]) -> list[Place]:
    if not blocks:
        return []
    out = []
    for n in range(0, len(blocks), 1000):
        for item in copy.measure_many([t.uid for t in blocks[n : n + 1000]]).items:
            b = item.bounds
            short, long = sorted((b.max_x - b.min_x, b.max_y - b.min_y)) if b else (0.0, 0.0)
            if b and 1.4 <= short <= SHORT[1] and 3.2 <= long <= LONG[1]:
                out.append(Place(frame((b.min_x, b.min_y, b.max_x, b.max_y)), [item.uid], sized=False))
    return out


# ---------------------------------------------------------------- measuring them
def _write(project: Project, number: int, place: Place, part: int, storey: str, row: list[Place], around: list[list[Point]], garden: Item | None = None, site: Site | None = None, gardens: list[Item] | None = None) -> None:
    values: dict[str, Value] = {}
    shapes = [Shape("area", place.ring)]
    if place.sized:
        values = {"otopark_genisligi": Value(round(place.wide, 3)), "otopark_uzunlugu": Value(round(place.long, 3))}
        # Of two for the disabled side by side, one has the other's transfer strip.
        others = [g for o in row if o is not place and o.role == DISABLED and o.sized and (g := place.between(o)) is not None and -ROW < g < TRANSFER]
        if place.role == DISABLED and others:
            values["transfer_genisligi"] = Value(round(max(0.0, min(others)), 3))
    streets = [g.shapes[1].points for g in gardens or [] if g.role == "ön"]
    solid = site.building if site else []
    if place.sized and any(place.beside(o) for o in row if o is not place) and (way := _in_front(place, row, [r for r in around if len(r) > 2], streets, solid)):
        values["otopark_yolu_genisligi"] = Value(round(way[0], 3))
        shapes.append(Shape("line", [way[1], way[2]], of=("otopark_yolu_genisligi",)))
    if site and garden:
        reach, here, there = min(edge_to_ring((a, b), site.building) for a, b in edges(place.ring))
        values["otopark_yapiya_uzaklik"] = Value(round(reach, 3))
        shapes.append(Shape("line", [here, there], of=("otopark_yapiya_uzaklik",)))
        if garden.role == "yan" and place.sized:
            way_ = out_of(garden, site)
            taken = max(along(p, way_) for p in place.ring) - min(along(p, way_) for p in place.ring)
            values["otopark_yaninda_kalan"] = Value(round(max(0.0, garden.values["cekme_mesafesi"].amount - taken), 3))
    side = garden.role if garden else ""
    project.items.append(Item(f"O{number}", "otopark", f"{_LABELS[place.role]} {number}", role=place.role, side=side, storey=storey, part=part, values=values, shapes=shapes, uids=place.uids))


def _in_front(place: Place, row: list[Place], around: list[list[Point]], streets: list[list[Point]], solid: list[Point]) -> tuple[float, Point, Point] | None:
    """The way a car of a row has before it, at the end where there is more of it: to the building (``solid``), the
    parcel's side or the place opposite, and where that is measured. None for a place that opens to the street."""
    others = [o.ring for o in row if o is not place]
    best = None

    def on_street(p: Point) -> bool:
        return any(edge_to_ring((s[0], s[1]), [p] * 3)[0] < 0.05 for s in streets)

    if any(on_street(((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)) for a, b in place.ends):
        return None
    for end in place.ends:
        out = outward(end, place.ring)
        least = None
        for share in (0.2, 0.5, 0.8):
            at = (end[0][0] + share * (end[1][0] - end[0][0]) + 1e-3 * out[0], end[0][1] + share * (end[1][1] - end[0][1]) + 1e-3 * out[1])
            free = 0.0 if solid and inside(solid, at) else to_first(at, out, [*around, *others]) + 1e-3
            if least is None or free < least[0]:
                least = (free, at, (at[0] + free * out[0], at[1] + free * out[1]))
        if least is None or math.isinf(least[0]):
            continue
        if on_street(least[2]):
            return None
        if best is None or least[0] > best[0]:
            best = least
    return best


# ---------------------------------------------------------------- how many
def _count(project: Project, count: Counter[str], loose: bool, roofed: float, shown: dict[int, list[Shape]], site: int | None) -> None:
    """How many places there are. Where the drawing leaves room for more of them, the number is only the least."""
    found = sum(count[role] for role in (PLAIN, DISABLED, ELECTRIC))
    said: Counter[str] = Counter()
    for w, _, _ in project.texts:
        plain = fold(w)
        if not _ASKED.search(plain) and (m := _COUNT.search(plain)):
            # “AÇIK OTOPARK (4 ARAÇ)” tells of the open ones alone.
            of = next((k for k, word in (("açık", "acik"), ("kapalı", "kapali")) if word in plain), "")
            said[of] = max(said[of], int(m[1] or m[2]))
    total = Value(found)
    if why := unseen(project) or ("" if site is not None else "vaziyet planı bulunamadı"):
        total = Value(found, AT_LEAST, why)
    elif loose:
        total = Value(found, AT_LEAST, "otopark mahallinde yerler çizilmemiş")
    if not found and said:
        total = Value(max(said[""], said["açık"] + said["kapalı"]), note="yazılan sayı; yerleri çizilmemiş")
    elif not found and any(_NAMED.search(fold(w)) for w, _, _ in project.texts):
        total = Value(0, AT_LEAST, "otopark yazılı, yerleri kapalı çizgiyle çizilmemiş")
    elif found and not total.bound:
        for of, n in said.items():
            drawn = {"açık": found - count["kapalı"], "kapalı": count["kapalı"]}.get(of, found)
            if n != drawn:
                project.notes.append(f"{opening(f'{of} otopark'.strip())} yeri çizimde {n} yazılı, çizilen {drawn}: ikisi birbirini tutmuyor.")
    values = {"otopark_sayisi": total}
    none = not total.amount and not total.bound
    if found or none:
        values |= {"engelli_otopark": Value(count[DISABLED]), "sarjli_otopark": Value(count[ELECTRIC])}
    if site is not None and (found or none):
        values |= {"on_bahce_otopark": Value(count["ön"]), "arka_bahce_otopark": Value(count["arka"])}
    if count["kapalı"] or roofed:
        values |= {"kapali_otopark_sayisi": Value(count["kapalı"], AT_LEAST if loose else ""), "kapali_otopark_alani": Value(round(roofed, 2))}
    # One picture shows them: the site plan, else the first storey they stand on.
    where = min(shown) if shown and site not in shown else site
    assert where is not None
    merge(project, values, shown.get(where, []), where)
