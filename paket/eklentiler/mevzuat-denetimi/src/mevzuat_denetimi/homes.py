"""Whose a room is. The storeys of one home are joined and every flat and shop is counted; on the copy of the drawing each
storey, home and room gets its name, so that KentOS's own measures know a flat from its neighbour: its gross and net
area, and the way out of every room."""

from __future__ import annotations

import math
from typing import Any

from .building import merge, unseen
from .floors import KEEPER, Floor, Home, Opening, Room
from .geometry import Point, box_of, centre, distance
from .project import AT_LEAST, Project, Shape, Value
from .vocabulary import fold, storey_key

#: How KentOS is told that a stair's further pieces, and the stair where the street is the way out, are no exits.
PIECE = "Kol"
#: What stands within a flat's walls and is no part of its area (PAİY 4/1-ğ).
_NOT_COUNTED = {"balkon", "ışıklık", "hava bacası"}
#: The halls a flat's own door leads to. A stair is none: in a house it leads from one of its storeys to the other.
_HALLS = {"kat holü", "bina girişi", "ortak alan", "asansör", "yangın güvenlik holü"}
#: The rooms a home is counted by; a dressing room or a laundry is none of them.
_LIVING = ("oturma odası", "yatak odası", "oda")
_SERVING = ("giyinme", "camasir")


# ---------------------------------------------------------------- the storeys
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


def _levels(floor: Floor) -> tuple[int, int]:
    """The lowest and the highest storey a plan stands for, the ground floor 0."""
    found = []
    for name in floor.part.storeys:
        key = storey_key(name)
        found.append(0 if key == "z" else -int(key[1:]) if key.startswith("b") and key[1:].isdigit() else int(key) if key.isdigit() else 0)
    return (min(found), max(found)) if found else (0, 0)


def join_storeys(project: Project, floors: list[Floor]) -> None:
    """One home on two storeys is one: rooms without a kitchen that no door of the building's halls leads to are
    reached from inside, from the home under them, else over them."""
    fresh = True
    while fresh:
        fresh = False
        for floor in floors:
            for home in floor.homes:
                if home.kind != "daire" or home.of or home.has("mutfak"):
                    continue
                main = _other_storey(floor, home, floors)
                if main is None:
                    continue
                where, whole = main
                home.of, home.unit, fresh = whole, whole.unit, True
                for room in home.rooms:
                    room.unit = whole.unit
                project.notes.append(f"{floor.storey}: mutfağı ve ortak alana açılan kapısı olmayan bölüm, {where.storey} planındaki konutun öteki katı sayıldı.")


def _other_storey(floor: Floor, home: Home, floors: list[Floor]) -> tuple[Floor, Home] | None:
    low, high = _levels(floor)
    here = place_on(floor, [ring for r in home.rooms for ring in r.rings])
    own = _own_door(floor, home)
    near = []
    for other in floors:
        bottom, top = _levels(other)
        step = 0 if top == low - 1 else 1 if bottom == high + 1 else None
        if step is None:
            continue
        for h in other.homes:
            if h.kind == "daire" and (h.of or h.has("mutfak")) and not (own and _own_door(other, h.whole if h.whole in other.homes else h)):
                near.append((step, distance(here, place_on(other, [ring for r in h.rooms for ring in r.rings])), len(near), other, h.whole))
    return min(near, key=lambda n: n[:3])[3:] if near else None


def _own_door(floor: Floor, home: Home) -> bool:
    """Whether the home has a door of its own on this storey: to the building's halls, on the ground floor to the
    street."""
    for o in floor.openings:
        rooms = [floor.rooms[s] if s is not None else None for s in o.sides]
        if o.form == "window" or not any(r is not None and r.home is home for r in rooms):
            continue
        if any(r is not None and r.kind in _HALLS for r in rooms) or None in rooms and is_ground(floor):
            return True
    return False


def place_on(floor: Floor, rings: list[list[Point]]) -> Point:
    """Where a home or a room lies on its storey, by the storey's own corner: the plans of a sheet stand apart."""
    box, own = box_of(floor.outline), box_of(p for ring in rings for p in ring)
    if box is None or own is None:
        return (0.0, 0.0)
    at = centre(own)
    return (at[0] - box[0], at[1] - box[1])


def count_homes(project: Project, floors: list[Floor]) -> None:
    """The flats and the shops of every storey a plan stands for, and who looks after them: the caretaker's flat and
    the guard's room are the building's own, no unit of it."""
    every = above = flats = keepers = guards = 0
    for floor in floors:
        storeys, times = floor.part.storeys, max(1, len(floor.part.storeys))
        own = [h for h in floor.homes if h.of is None and not h.keeper]
        every += len(own) * times
        flats += sum(h.kind == "daire" for h in own) * times
        above += sum(h.kind == "daire" for h in own) * sum(storey_key(s)[0] not in "zab" for s in storeys)
        keepers += sum(h.keeper for h in floor.homes if h.of is None) * times
        guards += sum(r.kind == "bekçi odası" for r in floor.rooms) * times
    if not every:
        return
    why = unseen(project)
    merge(project, {"bagimsiz_bolum_sayisi": Value(every), "ust_kat_konut_sayisi": Value(above), "konut_sayisi": Value(flats)})
    merge(project, {name: Value(n, "" if n or not why else AT_LEAST, "" if n else why) for name, n in (("kapici_dairesi_sayisi", keepers), ("bekci_odasi_sayisi", guards))})


def _rooms(home: Home) -> list[str]:
    """The kinds of the rooms one lives and sleeps in."""
    names = [(r.name, r.kind) for r in home.rooms] + [(name, kind) for r in home.rooms for name, kind, _ in r.more]
    return [kind for name, kind in names if kind in _LIVING and not any(w in fold(name) for w in _SERVING)]


# ---------------------------------------------------------------- the names on the copy
def read_homes(copy: Any, project: Project, floors: list[Floor]) -> dict[str, dict]:
    """The flats and the shops as things of the project, with their areas. Gives every room's way out by its object
    (KentOS's ``escape`` of it); none where the plan's homes could not be named."""
    try:
        walks, areas = _named(copy, floors)
    except Exception as refused:  # noqa: BLE001 — the other subjects go on without it
        project.notes.append(f"Daireler adlandırılamadı ({refused}): kaçış uzaklıkları ve daire alanları ölçülemedi.")
        return {}
    parts = [(h, floor) for floor in floors for h in floor.homes]
    for home, floor in parts:
        rings = [ring for r in home.rooms if r.kind not in _NOT_COUNTED for ring in r.rings]
        uids = [u for r in home.rooms for u in r.uids]
        storeys = [h for h, _ in parts if h.whole is home]
        gross, net = (math.fsum(areas.get(h.key, (0.0, 0.0))[n] for h in storeys) for n in (0, 1))
        if home.kind == "daire":
            values = {}
            if home.of is None and gross:
                note = "konutun bütün katları birlikte" if len(storeys) > 1 else ""
                values = {"daire_brut_alani": Value(round(gross, 2), note=note), "daire_net_alani": Value(round(net, 2), note=note)}
                rooms = [k for h in storeys for k in _rooms(h)]
                values |= {"oda_sayisi": Value(len(rooms)), "yatak_odasi_sayisi": Value(len(rooms) - rooms.count("oturma odası"))}
            shapes = [Shape("area", ring, of=tuple(values)) for ring in rings] if values else []
            home.item = floor.add("D", "daire", home.unit or "Konut", role="konut", side=KEEPER if home.whole.keeper else "", unit=home.unit, values=values, shapes=shapes, uids=uids)
        else:
            shop = next(r for r in home.rooms if "dükkân" in r.kinds)
            values = {"dukkan_brut_alani": Value(round(gross, 2))} if gross else {}
            values["dukkan_tuvalet_sayisi"] = Value(sum(kind == "tuvalet" for r in home.rooms for kind in (r.kind, *(k for _, k, _ in r.more))))
            shapes = [Shape("area", ring, of=("dukkan_brut_alani", "dukkan_tuvalet_sayisi")) for ring in rings]
            home.item = floor.add("T", "dükkân", shop.name, role="dükkân", unit=home.unit, values=values, shapes=shapes, uids=uids)
    return walks


def _named(copy: Any, floors: list[Floor]) -> tuple[dict[str, dict], dict[str, tuple[float, float]]]:
    """Every room's walk by its object, and every home's gross and net area by its key."""
    from kentos.cad import levels, program, settings, spaces
    from kentos.cad.types import ArchSettings, BuildingProgram, ProgramAssign, SetSpacesOperation

    settings.set(copy, arch=ArchSettings.from_json({"levels": [{"id": f"k{n}", "name": f.storey or f"Kat {n}", "elevation": elevation(f), "height": 3.0} for n, f in enumerate(floors)]}))
    units, assign = [], []
    for n, floor in enumerate(floors):
        levels.assign(copy, level=f"k{n}", uids=floor.walls + [u for r in floor.rooms for u in r.uids])
        for room in floor.rooms:
            stair = room.kind == "merdiven" and not room.lived and not is_ground(floor)
            for uid in room.uids:
                # Of a stair in pieces one is the exit, or it would be counted as two ways out.
                name = ("Merdiven" if uid == _entry(floor, room) else PIECE) if stair else PIECE if room.kind == "merdiven" else room.name or "Adsız"
                spaces.edit(copy, uids=[uid], operation=SetSpacesOperation(name=name))
        for home in floor.homes:
            uids = [u for r in home.rooms if r.kind not in _NOT_COUNTED for u in r.uids]
            if uids:
                units.append({"id": home.key, "number": home.key, "kind": "unit", "nature": "Daire", "name": home.unit or home.key})
                assign.append(ProgramAssign.from_json({"unit": home.key, "uids": uids}))
    if units:
        program.edit(copy, program=BuildingProgram.from_json({"units": units}), assign=assign)
    facts = copy.audit_facts()["project"].get("architecture") or {}
    walks = {r["uid"]: r.get("escape") or {} for r in facts.get("rooms", [])}
    return walks, {u["id"]: (u.get("gross") or 0.0, u.get("net") or 0.0) for u in facts.get("units", [])}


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
