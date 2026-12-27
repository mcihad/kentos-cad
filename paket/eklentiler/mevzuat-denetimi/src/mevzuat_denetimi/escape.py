"""The ways out. On the copy every storey, flat and room gets its name, so that KentOS's own escape walk knows a flat's
door from the stair's and the stair from the street; what it walks is measured here: from a flat's farthest corner to
its door, from there to the stair or outside, and from the stair's foot to the building's door."""

from __future__ import annotations

import math
from collections import defaultdict
from typing import Any

from .coded import Found, check, place
from .floors import Floor, Opening, Room
from .geometry import Point, box_of, centre, distance
from .project import AT_LEAST, AT_MOST, Item, Project, Shape, Value
from .rules import KEPT, LACKING, OUTSIDE, kinds_of
from .vocabulary import fold, storey_key

#: The floor area for one person (BYKHY Ek-5/A), by the words of a shop's name; the first line that has one.
PERSONS = ((("ofis", "buro"), 10.0), (("lokanta", "restoran", "kafe", "cafe", "kahve"), 1.5), ((), 5.0))
#: How KentOS is told that a stair's further pieces, and the stair where the street is the way out, are no exits.
PIECE = "Kol"


def read_escape(copy: Any, project: Project, floors: list[Floor]) -> None:
    """Writes the escape's measures into the project; a plan no way out can be walked on is told in its notes."""
    try:
        rooms = _walk(copy, floors)
    except Exception as refused:  # noqa: BLE001 — the other stages go on without it
        project.notes.append(f"Kaçış yolları yürünemedi ({refused}); kaçış uzaklıkları denetlenmedi.")
        return
    serial: dict[str, int] = defaultdict(int)
    for floor in floors:
        for flat in range(floor.flats):
            _flat(project, floor, [r for r in floor.rooms if r.flat == flat], rooms, serial)
        for room in floor.rooms:
            if room.kind == "dükkân":
                _shop(project, floor, room, rooms, serial)
            elif room.kind == "yangın güvenlik holü":
                _hall(project, floor, room)
        _exits(project, floor, rooms, serial)


# ---------------------------------------------------------------- the walk
def elevation(floor: Floor) -> float:
    """How a storey stands to the street: only the ground floor and a basement lead outside."""
    key = storey_key(floor.part.storeys[0]) if floor.part.storeys else "z"
    if key == "z":
        return 0.0
    if key.startswith("b"):
        return -3.0 * int(key[1:] or 1)
    return 3.0 * int(key) if key.isdigit() else 3.0


def is_ground(floor: Floor) -> bool:
    return elevation(floor) == 0.0


def _walk(copy: Any, floors: list[Floor]) -> dict[str, dict]:
    """Every room's walk by its object: KentOS's ``escape`` of it."""
    from kentos.cad import levels, program, settings, spaces
    from kentos.cad.types import ArchSettings, BuildingProgram, ProgramAssign, SetSpacesOperation

    settings.set(copy, arch=ArchSettings.from_json({"levels": [{"id": f"k{n}", "name": f.storey or f"Kat {n}", "elevation": elevation(f), "height": 3.0} for n, f in enumerate(floors)]}))
    units, assign = [], []
    for n, floor in enumerate(floors):
        levels.assign(copy, level=f"k{n}", uids=floor.walls + [u for r in floor.rooms for u in r.uids])
        groups: dict[str, list[Room]] = defaultdict(list)
        for i, room in enumerate(floor.rooms):
            if room.flat >= 0 or room.kind == "dükkân":
                groups[f"k{n}-{room.flat}" if room.flat >= 0 else f"k{n}-d{i}"].append(room)
            stair = room.kind == "merdiven" and room.flat < 0 and not is_ground(floor)
            for uid in room.uids:
                # Of a stair in pieces one is the exit, or it would be counted as two ways out.
                name = ("Merdiven" if uid == _entry(floor, room) else PIECE) if stair else PIECE if room.kind == "merdiven" else room.name or "Adsız"
                spaces.edit(copy, uids=[uid], operation=SetSpacesOperation(name=name))
        for id, rooms in groups.items():
            units.append({"id": id, "number": id, "kind": "unit", "nature": "Daire", "name": rooms[0].unit or id})
            assign.append(ProgramAssign.from_json({"unit": id, "uids": [u for r in rooms for u in r.uids]}))
    if units:
        program.edit(copy, program=BuildingProgram.from_json({"units": units}), assign=assign)
    facts = copy.audit_facts()["project"]
    return {r["uid"]: r.get("escape") or {} for r in (facts.get("architecture") or {}).get("rooms", [])}


def _entry(floor: Floor, room: Room) -> str:
    """The piece of a stair its door stands in: the first one a door touches, else the first."""
    doors = [middle_of(o) for o in floor.openings if o.form == "door" and floor.rooms.index(room) in o.sides]
    for uid in room.uids:
        ring = floor.rings.get(uid)
        box = box_of(ring) if ring else None
        if box and any(box[0] - 0.4 <= x <= box[2] + 0.4 and box[1] - 0.4 <= y <= box[3] + 0.4 for x, y in doors):
            return uid
    return room.uids[0]


def middle_of(opening: Opening) -> Point:
    box = box_of(opening.ring)
    assert box is not None
    return centre(box)


def _path(walk: dict | None) -> list[Point]:
    return [(p[0], p[1]) for p in (walk or {}).get("path", [])]


def _after(path: list[Point], length: float) -> list[Point]:
    """What is left of a walk after its first ``length`` metres."""
    gone = 0.0
    for i, (a, b) in enumerate(zip(path, path[1:], strict=False)):
        step = distance(a, b)
        if gone + step >= length - 1e-6:
            t = max(0.0, min(1.0, (length - gone) / step)) if step else 0.0
            return [(a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])), *path[i + 1 :]]
        gone += step
    return path[-1:]


def _long(path: list[Point]) -> float:
    return math.fsum(distance(a, b) for a, b in zip(path, path[1:], strict=False))


# ---------------------------------------------------------------- a flat and a shop
def _flat(project: Project, floor: Floor, rooms: list[Room], walks: dict[str, dict], serial: dict[str, int]) -> None:
    """The flat's farthest corner to its door, and its door to the storey's way out."""
    own = [walks.get(u, {}) for r in rooms for u in r.uids]
    inner = [w for w in own if w.get("entrance")]
    if not inner:
        return
    far = max(inner, key=lambda w: w["entrance"]["length"])
    values = {"kapiya_uzaklik": Value(round(far["entrance"]["length"], 2))}
    shapes = [Shape("path", _path(far["entrance"]), of="kapiya_uzaklik")]
    out = [w for w in inner if w.get("exit")]
    if out:
        longest = max(out, key=lambda w: w["exit"]["length"] - w["entrance"]["length"])
        before = longest["entrance"]["length"]
        total, one = longest["exit"]["length"] - before, max(0.0, longest["exit"]["oneWay"] - before)
        values["cikisa_uzaklik"] = Value(round(total, 2))
        values["cikisa_tek_yon"] = Value(round(one, 2))
        if not is_ground(floor):
            values["ulasilan_merdiven_sayisi"] = Value(longest["exit"]["exits"])
        tail = _after(_path(longest["exit"]), before)
        shapes += [Shape("path", tail, of=name) for name in ("cikisa_uzaklik", "cikisa_tek_yon", "ulasilan_merdiven_sayisi")]
    elif not any(w.get("storeyExits") for w in inner):
        project.notes.append(f"{floor.storey}: merdiven ya da dış kapı bulunamadı; kapıdan çıkışa uzaklık ölçülemedi.")
    serial["D"] += 1
    unit = rooms[0].unit
    project.items.append(Item(f"D{serial['D']}", "daire", unit or "Konut", role="konut", storey=floor.storey, unit=unit, part=floor.index, values=values, shapes=shapes, uids=[u for r in rooms for u in r.uids]))


def _shop(project: Project, floor: Floor, room: Room, walks: dict[str, dict], serial: dict[str, int]) -> None:
    """How many people a shop holds, how many doors it has to the street and how far the farthest corner is from one."""
    index = floor.rooms.index(room)
    doors = sum(1 for o in floor.openings if o.form != "window" and index in o.sides and None in o.sides)
    each = next(area for words, area in PERSONS if not words or any(w in fold(room.name) for w in words))
    values = {
        "kullanici_sayisi": Value(math.ceil(room.net / each - 1e-9), AT_LEAST, f"net {room.net:.0f} m², kişi başına {each:g} m²; brüt alanla artar".replace(".", ",", 1)),
        "dis_kapi_sayisi": Value(doors),
    }
    shapes = [Shape("area", r, of=n) for n in ("kullanici_sayisi", "dis_kapi_sayisi") for r in room.rings]
    walk = max((w for u in room.uids if (w := walks.get(u, {}).get("exit"))), key=lambda w: w["length"], default=None)
    if walk and doors:
        values["dis_kapiya_uzaklik"] = Value(round(walk["length"], 2))
        shapes.append(Shape("path", _path(walk), of="dis_kapiya_uzaklik"))
    serial["T"] += 1
    project.items.append(Item(f"T{serial['T']}", "dükkân", room.name, role="dükkân", storey=floor.storey, unit=room.unit, part=floor.index, values=values, shapes=shapes, uids=room.uids))


def _hall(project: Project, floor: Floor, room: Room) -> None:
    """A security hall's length in the way of escape: across the stair's door."""
    index = floor.rooms.index(room)
    item = next((i for i in project.items if i.kind == "mahal" and i.part == floor.index and i.uids == room.uids), None)
    door = next((o for o in floor.openings if index in o.sides and any(s is not None and floor.rooms[s].kind == "merdiven" for s in o.sides)), None)
    box = box_of(p for ring in room.rings for p in ring)
    if item is None or door is None or box is None:
        return
    a, b = door.ring[0], door.ring[1]
    across = abs(b[0] - a[0]) > abs(b[1] - a[1])
    item.values["kacis_yonu_boyu"] = Value(round(box[2] - box[0] if across else box[3] - box[1], 3))


# ---------------------------------------------------------------- the storey's stairs
def _exits(project: Project, floor: Floor, walks: dict[str, dict], serial: dict[str, int]) -> None:
    """The storey's common stairs, how many of them are closed off, and on the ground floor the way from each outside."""
    drawn = [i for i in project.of("merdiven") if i.part == floor.index and i.role != "iç merdiven"]
    stairs = [r for r in floor.rooms if r.kind == "merdiven" and r.flat < 0]
    loose = [i for i in drawn if not any(r.has(_middle(i)) for r in stairs)]
    closed = outside = 0
    for room in stairs:
        index = floor.rooms.index(room)
        # The openings between a stair's own pieces lead nowhere.
        ways = [o for o in floor.openings if o.form != "window" and index in o.sides and o.sides[0] != o.sides[1]]
        closed += bool(ways) and all(o.form == "door" for o in ways)
        outside += any(None in o.sides for o in ways)
        item = next((i for i in drawn if room.has(_middle(i))), None)
        if item is None:
            continue
        lifts = [o for o in ways if any(s is not None and floor.rooms[s].kind == "asansör" for s in o.sides)]
        item.values["merdivene_acilan_asansor"] = Value(len(lifts))
        if is_ground(floor):
            _foot(room, item, [walks.get(u, {}).get("exit") for u in room.uids])
    where = "bodrum kat" if elevation(floor) < 0 else "zemin kat" if is_ground(floor) else "normal kat"
    halls = [r for r in floor.rooms if r.kind == "yangın güvenlik holü"]
    values = {
        "merdiven_sayisi": Value(len(stairs) + len(loose)),
        "kapali_merdiven_sayisi": Value(closed, AT_MOST, "yuva duvar ve kapıyla çevrili çizilmiş; duvarın ve kapının yangın dayanımına belgesinden bakılır" if closed else ""),
        "guvenlik_holu_sayisi": Value(len(halls)),
    }
    if is_ground(floor):
        values["disari_acilan_merdiven_sayisi"] = Value(outside)
    shapes = [Shape("area", ring) for r in stairs for ring in r.rings] + [s for i in loose for s in i.shapes if s.kind == "area"]
    serial["X"] += 1
    project.items.append(Item(f"X{serial['X']}", "kat çıkışı", "Ortak merdiven" if len(shapes) else "Kat çıkışı", role=where, storey=floor.storey, part=floor.index, values=values, shapes=shapes or [Shape("area", floor.outline)]))


def _middle(item: Item) -> Point:
    box = box_of(p for s in item.shapes if s.kind == "area" for p in s.points)
    return centre(box) if box else (math.inf, math.inf)


def _foot(room: Room, item: Item, walks: list[dict | None]) -> None:
    """From where the stair lets out to the building's door: the walk's part beyond the stair's own room."""
    walk = max((w for w in walks if w), key=lambda w: w["length"], default=None)
    if walk is None:
        return
    path = _path(walk)
    last = max((i for i, p in enumerate(path) if room.has(p)), default=-1)
    rest = path[last + 1 :]
    item.values["merdiven_cikis_uzakligi"] = Value(round(_long(rest), 2))
    if len(rest) > 1:
        item.shapes.append(Shape("path", rest, of="merdiven_cikis_uzakligi"))


# ---------------------------------------------------------------- the exemption
@check("kacis-muafiyeti", "Normal merdivenle kaçış")
def exempt(project: Project) -> Found:
    """BYKHY 48/1: a house of at most four storeys, basements among them, is left by its ordinary stair."""
    names = kinds_of(project)
    if names.get("konut") is None or names.get("toplam_kat") is None:
        what = "Yapının kullanımı" if names.get("konut") is None else "Kat adedi"
        return Found([place(LACKING, "Normal merdivenle kaçış", note=f"{what} bilinmiyor")])
    storeys = int(names["toplam_kat"])
    if names["konut"] and storeys <= 4:
        said = f"Yapı bodrumlar dâhil {storeys} katlı konut: kaçış normal merdivenle sağlanır, kaçış uzaklığı ve ikinci merdiven aranmaz."
        return Found([place(KEPT, "Normal merdivenle kaçış", said=said)], said)
    return Found([place(OUTSIDE, "Normal merdivenle kaçış")], f"Yapı bodrumlar dâhil {storeys} katlı: bu kolaylık uygulanmaz." if names["konut"] else "Yapı konut değil: bu kolaylık uygulanmaz.")
