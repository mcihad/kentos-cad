"""What lets a person in a wheelchair go about the building: the storeys no lift stops at, the way from the building's
door to the lift, and the washrooms kept for them. The ramps are read by their own module."""

from __future__ import annotations

import math

from .building import NOWHERE, merge, unseen
from .escape import way_beyond
from .floors import Floor, Room
from .geometry import Point, crossed, distance
from .homes import elevation, is_ground, place_on
from .project import AT_LEAST, Project, Shape, Value
from .sheets import Thing
from .vocabulary import layer_role, listed, storey_key, within

#: The rooms of a basement a lift has to come down to though no flat is in it (zoning regulation 34/8): what the
#: building's people share, and what belongs to their flats.
_SHARED = {"sığınak", "ortak alan", "depo", "otopark", "bekçi odası", "pasaj"}
#: How near a shaft without a name lies to the lift of another storey, and how little it differs in size, to be the
#: same one: metres, and a share of the area.
_SAME = (0.6, 0.25)
#: A step's line is no shorter than a flight is wide, and no longer than a hall.
_STEP = (0.6, 4.0)


def count_access(project: Project, floors: list[Floor]) -> None:
    """The washrooms for the disabled, and the storeys a building with a lift leaves without one."""
    if not floors:
        return
    found = [(r, f, max(1, len(f.part.storeys))) for f in floors for r in f.rooms if r.accessible]
    why = _unshown(project)
    shapes = [Shape("area", ring, of=("engelli_tuvaleti_sayisi",)) for r, f, _ in found if f is found[0][1] for ring in r.rings]
    merge(project, {"engelli_tuvaleti_sayisi": _at_least(sum(n for _, _, n in found), why)}, shapes, found[0][1].index if found else NOWHERE)
    shafts = [(r, f) for f in floors for r in f.rooms if r.kind == "asansör"]
    if not shafts:
        return
    missed: dict[str, list[Floor]] = {"asansorsuz_kat_sayisi": [], "asansorsuz_bodrum_sayisi": []}
    for floor in floors:
        if _from_within(floor) or any(_is_shaft(room, floor, shafts) for room in floor.rooms):
            continue
        if elevation(floor) >= 0 or floor.homes:
            missed["asansorsuz_kat_sayisi"].append(floor)
        elif any(r.kinds & _SHARED for r in floor.rooms):
            missed["asansorsuz_bodrum_sayisi"].append(floor)
    for name, left in missed.items():
        value = _at_least(sum(max(1, len(f.part.storeys)) for f in left), why)
        if left:
            value.note = f"planında asansör yok: {listed([within(f.storey) for f in left])}"
        shapes = [Shape("area", left[0].outline, of=(name,))] if left and len(left[0].outline) > 2 else []
        merge(project, {name: value}, shapes, left[0].index if left else NOWHERE)


def _at_least(many: int, why: str) -> Value:
    """How many there are; of none, no more is known than ``why`` lets be."""
    return Value(many) if many or not why else Value(0, AT_LEAST, why)


def _from_within(floor: Floor) -> bool:
    """Whether the storey is reached from inside the homes under it alone: a shop's mezzanine, the rooms of an attic."""
    mezzanine = bool(floor.part.storeys) and storey_key(floor.part.storeys[0]) == "a"
    return mezzanine or bool(floor.homes) and all(h.of is not None for h in floor.homes)


def _is_shaft(room: Room, floor: Floor, shafts: list[tuple[Room, Floor]]) -> bool:
    """Whether it is a lift by its name, or nameless where another storey has one."""
    if room.kind == "asansör":
        return True
    here = place_on(floor, room.rings)
    return not room.name and any(distance(here, place_on(f, r.rings)) < _SAME[0] and abs(room.net - r.net) < _SAME[1] * r.net for r, f in shafts)


def _unshown(project: Project) -> str:
    """The storeys the section has and no plan shows; without a section the plans are taken for all there are."""
    return unseen(project) if project.of("kat") else ""


def read_ways(project: Project, floors: list[Floor], walks: dict[str, dict]) -> None:
    """How far each lift of the ground floor is from the building's door, and the steps on that way."""
    for floor in floors:
        if not is_ground(floor):
            continue
        for item in project.of("asansör"):
            room = next((r for r in floor.rooms if r.uids == item.uids), None) if item.part == floor.index else None
            way = way_beyond(room, [walks.get(u, {}).get("exit") for u in room.uids]) if room else []
            if len(way) < 2:
                continue
            steps, hidden = _steps(floor, way)
            item.values["asansor_girise_uzaklik"] = Value(round(math.fsum(distance(a, b) for a, b in zip(way, way[1:], strict=False)), 2))
            item.values["asansor_yolunda_basamak"] = Value(steps, AT_LEAST if hidden else "", "yol merdiven yuvasından geçiyor; oradaki basamaklar sayılmadı" if hidden else "")
            item.shapes.append(Shape("path", way, of=("asansor_girise_uzaklik", "asansor_yolunda_basamak")))


def _steps(floor: Floor, way: list[Point]) -> tuple[int, bool]:
    """How many steps are drawn across the way, and whether it crosses a stair's own, which one need not climb."""
    drawn = [t for t in floor.things if _is_step(t)]
    stairs = [r for r in floor.rooms if r.kind == "merdiven"]
    places: list[float] = []
    hidden = False
    for far, at in crossed(way, [(t.points[0], t.points[-1]) for t in drawn]):
        if any(r.has(at) for r in stairs):
            hidden = True
        elif not any(abs(far - p) < 0.05 for p in places):
            places.append(far)
    return len(places), hidden


def _is_step(thing: Thing) -> bool:
    return thing.kind == "line" and layer_role(thing.layer) == "stair" and _STEP[0] <= distance(thing.points[0], thing.points[-1]) <= _STEP[1]

