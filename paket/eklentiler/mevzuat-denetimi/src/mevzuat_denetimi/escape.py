"""The ways out, from KentOS's own walk through the named rooms: from a flat's farthest corner to its door, from there to
the stair or outside, and from the stair's foot to the building's door."""

from __future__ import annotations

import math

from .coded import Found, check, place
from .floors import Floor, Home, Room
from .geometry import Point, box_of, centre, distance
from .homes import elevation, is_ground
from .project import AT_LEAST, AT_MOST, Item, Project, Shape, Value
from .rules import KEPT, LACKING, OUTSIDE, kinds_of
from .vocabulary import fold

#: The floor area for one person (BYKHY Ek-5/A), by the words of a shop's name; the first line that has one.
PERSONS = ((("ofis", "buro"), 10.0), (("lokanta", "restoran", "kafe", "cafe", "kahve"), 1.5), ((), 5.0))


def read_escape(project: Project, floors: list[Floor], walks: dict[str, dict]) -> None:
    """Writes the escape's measures into the project; ``walks``: every room's way out by its object."""
    for floor in floors:
        for home in floor.homes:
            (_flat if home.kind == "daire" else _shop)(project, floor, home, walks)
        for room in floor.rooms:
            if room.kind == "yangın güvenlik holü":
                _hall(project, floor, room)
        _exits(project, floor, walks)


# ---------------------------------------------------------------- the walk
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
def _flat(project: Project, floor: Floor, home: Home, walks: dict[str, dict]) -> None:
    """The flat's farthest corner to its door, and its door to the storey's way out."""
    own = [walks.get(u, {}) for r in home.rooms for u in r.uids]
    inner = [w for w in own if w.get("entrance")]
    if home.item is None or not inner:
        return
    far = max(inner, key=lambda w: w["entrance"]["length"])
    values = {"kapiya_uzaklik": Value(round(far["entrance"]["length"], 2))}
    shapes = [Shape("path", _path(far["entrance"]), of=("kapiya_uzaklik",))]
    out = [w for w in inner if w.get("exit")]
    if out:
        longest = max(out, key=lambda w: w["exit"]["length"] - w["entrance"]["length"])
        before = longest["entrance"]["length"]
        total, one = longest["exit"]["length"] - before, max(0.0, longest["exit"]["oneWay"] - before)
        values["cikisa_uzaklik"] = Value(round(total, 2))
        values["cikisa_tek_yon"] = Value(round(one, 2))
        if not is_ground(floor):
            values["ulasilan_merdiven_sayisi"] = Value(longest["exit"]["exits"])
        shapes.append(Shape("path", _after(_path(longest["exit"]), before), of=("cikisa_uzaklik", "cikisa_tek_yon", "ulasilan_merdiven_sayisi")))
    elif not any(w.get("storeyExits") for w in inner):
        project.notes.append(f"{floor.storey}: merdiven ya da dış kapı bulunamadı; kapıdan çıkışa uzaklık ölçülemedi.")
    home.item.values |= values
    home.item.shapes += shapes


def _shop(_: Project, floor: Floor, home: Home, walks: dict[str, dict]) -> None:
    """How many people a shop holds, how many doors it has to the street and how far the farthest corner is from one."""
    if home.item is None:
        return
    indexes = {floor.rooms.index(r) for r in home.rooms}
    doors = sum(1 for o in floor.openings if o.form != "window" and indexes & set(o.sides) and None in o.sides)
    each = next(area for words, area in PERSONS if not words or any(w in fold(home.item.label) for w in words))
    # A shop's store and washroom hold nobody of their own.
    sold = [r for r in home.rooms if r.kind == "dükkân"] or home.rooms
    net = math.fsum(r.net for r in sold)
    values = {
        "kullanici_sayisi": Value(math.ceil(net / each - 1e-9), AT_LEAST, f"net {net:.0f} m², kişi başına {each:g} m²; brüt alanla artar".replace(".", ",", 1)),
        "dis_kapi_sayisi": Value(doors),
    }
    shapes = [Shape("area", ring, of=("kullanici_sayisi", "dis_kapi_sayisi")) for r in sold for ring in r.rings]
    walk = max((w for r in home.rooms for u in r.uids if (w := walks.get(u, {}).get("exit"))), key=lambda w: w["length"], default=None)
    if walk and doors:
        values["dis_kapiya_uzaklik"] = Value(round(walk["length"], 2))
        shapes.append(Shape("path", _path(walk), of=("dis_kapiya_uzaklik",)))
    home.item.values |= values
    home.item.shapes += shapes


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
def _exits(project: Project, floor: Floor, walks: dict[str, dict]) -> None:
    """The storey's common stairs, how many of them are closed off, and on the ground floor the way from each outside."""
    drawn = [i for i in project.of("merdiven") if i.part == floor.index and i.role != "iç merdiven"]
    stairs = [r for r in floor.rooms if r.kind == "merdiven" and not r.lived]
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
    floor.add("X", "kat çıkışı", "Ortak merdiven" if shapes else "Kat çıkışı", role=where, values=values, shapes=shapes or [Shape("area", floor.outline)])


def _middle(item: Item) -> Point:
    box = box_of(p for s in item.shapes if s.kind == "area" for p in s.points)
    return centre(box) if box else (math.inf, math.inf)


def way_beyond(room: Room, walks: list[dict | None]) -> list[Point]:
    """The longest walk out of a room from where it leaves the room itself; empty where there is none."""
    walk = max((w for w in walks if w), key=lambda w: w["length"], default=None)
    path = _path(walk)
    last = max((i for i, p in enumerate(path) if room.has(p)), default=-1)
    return path[last + 1 :]


def _foot(room: Room, item: Item, walks: list[dict | None]) -> None:
    """From where the stair lets out to the building's door."""
    if not any(walks):
        return
    rest = way_beyond(room, walks)
    item.values["merdiven_cikis_uzakligi"] = Value(round(_long(rest), 2))
    if len(rest) > 1:
        item.shapes.append(Shape("path", rest, of=("merdiven_cikis_uzakligi",)))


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
