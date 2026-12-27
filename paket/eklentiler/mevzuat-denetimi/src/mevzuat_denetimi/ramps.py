"""The ramps, a car park's and an entrance's, and what else lets a wheelchair in at the building's door."""

from __future__ import annotations

import re
from collections import Counter
from dataclasses import dataclass, field

from .building import Site, frame, garden_at, merge
from .floors import Floor, Room
from .geometry import Point, area, centre, distance, edges, grown, inside, middle, narrowest
from .project import AT_LEAST, Item, Project, Shape, Value
from .sheets import Thing
from .vocabulary import fold, layer_role, percent

CARS, PEOPLE = "otopark rampası", "giriş rampası"
_CARS = re.compile(r"otopark|garaj|\barac|tasit")
_PEOPLE = re.compile(r"engelli|ozurlu|tekerlekli|giris|yaya")
_LIFT = re.compile(r"(engelli|ozurlu) (asansor|lift|platform)|kaldirma (iletme )?platform|(mekanik|iletme|engelli) platform")
#: A ramp a car can take is wider than this, one a wheelchair can take is never as steep (zoning regulation 30/12).
CAR_WIDE, CAR_STEEP = 2.2, 10.0
#: A ramp longer than this has a landing in it (accessibility form 4.3): its slope alone does not tell how high it goes.
UNBROKEN = 9.0
#: A note about ramps, or the name of a drawing of one: none is drawn there.
_NOTE = re.compile(r"detay|kesit|olacak|gecme|en fazla|en az|yapil|uygun|yonetmelik|\bts\b")


@dataclass(eq=False)
class Ramp:
    rings: list[list[Point]]
    words: list[str]
    layer: str = ""
    wide: float | None = None
    across: tuple[Point, Point] | None = None
    uids: list[str] = field(default_factory=list)

    @property
    def slope(self) -> float | None:
        """The steepest its words tell."""
        return max((p for w in self.words if (p := percent(w)) is not None), default=None)

    @property
    def long(self) -> float | None:
        """How long a straight one is; of one that turns or is only written nobody knows."""
        sides = sorted(distance(a, b) for a, b in edges(self.rings[0]))
        if len(self.rings) != 1 or len(sides) != 4 or self.wide is None or abs(sides[-1] * self.wide - area(self.rings[0])) > 0.05 * sides[-1]:
            return None
        return max(sides[-1], self.wide)

    @property
    def role(self) -> str:
        """Whose ramp it is: by its words, else by what a car and a wheelchair can take."""
        said = fold(" ".join([*self.words, self.layer]))
        if _CARS.search(said):
            return CARS
        if _PEOPLE.search(said):
            return PEOPLE
        return CARS if (self.wide or 0) >= CAR_WIDE or (self.slope or 0) > CAR_STEEP else PEOPLE


def read_ramps(project: Project, sites: list[Site], floors: list[Floor], serial: dict[str, int]) -> None:
    """Every ramp the site plan and the floor plans show, and whether the entrance has a way in without a step."""
    drawings: dict[int, tuple[str, list[Thing], list[Room]]] = {s.index: ("", s.things, []) for s in sites}
    drawings |= {f.index: (f.storey, f.things, f.rooms) for f in floors}
    ways: dict[int, list[Shape]] = {}
    found = {part: _drawn(things, rooms) for part, (_, things, rooms) in drawings.items()}
    many, numbers = Counter(r.role for ramps in found.values() for r in ramps), Counter[str]()
    outside = {s.index: (s, [g for g in project.of("bahçe") if g.part == s.index]) for s in sites}
    for part, (storey, things, _) in drawings.items():
        here: list[Shape] = []
        for ramp in found[part]:
            serial["R"] += 1
            values = {}
            shapes = [Shape("area", ring) for ring in ramp.rings]
            if (slope := ramp.slope) is not None:
                values["rampa_egimi"] = Value(slope, note="yazılan eğim")
            if ramp.wide is not None:
                values["rampa_genisligi"] = Value(round(ramp.wide, 3))
                if ramp.across:
                    shapes.append(Shape("line", list(ramp.across), of=("rampa_genisligi",)))
            if (long := ramp.long) is not None:
                values["rampa_uzunlugu"] = Value(round(long, 3))
                if slope and long <= UNBROKEN:
                    values["rampa_yuksekligi"] = Value(round(long * slope, 1), note="uzunluğu × yazılan eğimi")
            role = ramp.role
            numbers[role] += 1
            label = f"{'Otopark' if role == CARS else 'Giriş'} rampası{f' {numbers[role]}' if many[role] > 1 else ''}"
            garden = garden_at(middle(ramp.rings[0]), *outside[part]) if part in outside else None
            project.items.append(Item(f"R{serial['R']}", "rampa", label, role=role, side=garden.role if garden else "", storey=storey, part=part, values=values, shapes=shapes, uids=ramp.uids))
            here += [Shape("area", ring, of=("engelli_erisimi",)) for ring in ramp.rings if role == PEOPLE]
        here += [Shape("area", frame(grown(t.box, 0.2)), of=("engelli_erisimi",)) for t in things if any(_LIFT.search(fold(w)) for w in t.words)]
        if here:
            ways[part] = here
    if ways:
        # The site plan and the ground floor show the same one twice.
        part = max(ways, key=lambda p: len(ways[p]))
        merge(project, {"engelli_erisimi": Value(len(ways[part]))}, ways[part], part)
    elif floors:
        doors = [i for i in project.of("kapı") if i.role == "bina girişi"]
        shapes = [Shape("area", s.points, of=("engelli_erisimi",)) for d in doors for s in d.shapes if d.part == doors[0].part]
        note = "çizimde girişe giden rampa, engelli asansörü ya da platform yazısı bulunamadı"
        merge(project, {"engelli_erisimi": Value(0, AT_LEAST, note)}, shapes, doors[0].part if doors else floors[0].index)


def _drawn(things: list[Thing], rooms: list[Room]) -> list[Ramp]:
    """The rooms and the rings that are ramps by their name or layer, and the ramps only a text tells of."""
    words = [(w, centre(t.box), t) for t in things for w in t.words]
    out = []
    for room in rooms:
        if room.kind == "rampa":
            wide, across = narrowest(room.rings) or (room.narrow, None)
            out.append(Ramp(room.rings, [room.name, *(w for w, at, _ in words if room.has(at))], wide=wide, across=across, uids=room.uids))
    rings = [t for t in things if t.kind in ("polygon", "polyline") and len(t.points) >= 4 and _shut(t)]
    named = [t for t in rings if "rampa" in fold(t.layer)]
    said = [(at, t) for w, at, t in words if "rampa" in fold(w) and not _NOTE.search(fold(w))]
    for at, _ in said:
        # The ring a ramp's name stands in: never a building's or a parcel's.
        around = [t for t in rings if inside(t.points, at) and layer_role(t.layer) not in ("building", "parcel", "table") and area(t.points) < 300]
        if around and (least := min(around, key=lambda t: area(t.points))) not in named:
            named.append(least)
    for t in named:
        if any(ring and inside(ring, centre(t.box)) for ramp in out for ring in ramp.rings) or area(t.points) < 1.0:
            continue
        found = narrowest([t.points])
        out.append(Ramp([t.points], [w for w, at, _ in words if inside(t.points, at)], t.layer, *(found or (None, None)), uids=[t.uid]))
    for at, t in said:
        if any(inside(ring, at) for ramp in out for ring in ramp.rings):
            continue
        near = [w for w, p, _ in words if percent(w) is not None and distance(p, at) < 1.5]
        out.append(Ramp([frame(grown(t.box, 0.2))], [*t.words, *near], t.layer, uids=[t.uid]))
    return out


def _shut(t: Thing) -> bool:
    return t.kind == "polygon" or distance(t.points[0], t.points[-1]) < 1e-3
