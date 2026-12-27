"""A floor plan's rooms, doors, windows, stairs, lifts and projections, measured. KentOS finds the walls, the openings
and the rooms on a copy of the drawing (Planı tanı, Mahalleri bul); here they get their names, their flats and their
measures."""

from __future__ import annotations

import re
from collections import defaultdict
from dataclasses import dataclass, field

from .geometry import (
    Point,
    area,
    box_of,
    centre,
    distance,
    free_way,
    hull,
    in_box,
    inside,
    middle,
    narrowest,
    to_ring,
)
from .project import AT_LEAST, AT_MOST, Item, Part, Project, Shape, Value
from .sheets import Thing
from .vocabulary import APART, AREA, COMMON, UNIT, fold, is_name, layer_role, number, room_kind, storey_key

#: The openings KentOS reads where a wall is broken and no leaf is drawn: a passage, not a door.
PASSAGE = "bosluk"

CORRIDORS = ("hol", "bina girişi", "kat holü")
#: A room's number: as the digital project regulation writes it (K00_D01_001), else as offices do (Z01, B-104, 1.02).
NUMBER = re.compile(r"[A-Z0-9]{3}_[A-Z0-9]{3}_[0-9]{3}")
NUMBERS = re.compile(r"(?=.*\d)(?=.*[A-Z_-])[A-Z]{0,3}\d{1,3}(?:[-_.][A-Z]{0,3}\d{1,3}){1,2}|[A-Z]{1,2}\d{2,3}")
#: The most a door's frame and leaf take of its drawn opening.
FRAME = 0.15
#: What makes joined rooms a flat: rooms one lives in. Stores and washrooms by themselves are none.
LIVED = {"yatak odası", "oturma odası", "mutfak", "oda", ""}
#: The flat of the one who looks after the building: a common part of it, no unit of its own.
KEEPER, KEEPERS = "kapıcı dairesi", "Kapıcı dairesi"
_KEEPER = re.compile(r"\bkapici|\bapartman gorevli|\bgorevli (?:daire|konut)")
#: What a door leads out of a room to is no way out of it.
CLOSETS = {"tuvalet", "banyo", "depo", "kiler", "hava bacası", "ışıklık", "asansör"}
OPEN = "bitişik mahalle arasında duvar yok; alan çizimde yazılandan alındı"


@dataclass(eq=False)
class Room:
    rings: list[list[Point]]
    net: float
    narrow: float
    uids: list[str]
    name: str = ""
    kind: str = ""
    number: str = ""
    written: float | None = None
    #: The other rooms its walls hold: an open kitchen's name in the living room, with the area written under it.
    more: list[tuple[str, str, float | None]] = field(default_factory=list)
    across: tuple[Point, Point] | None = None
    unit: str = ""
    #: The flat or the shop it is a room of; none for the building's own rooms.
    home: Home | None = field(default=None, repr=False)
    windows: float = 0.0

    def has(self, p: Point) -> bool:
        return any(inside(ring, p) for ring in self.rings)

    @property
    def kinds(self) -> set[str]:
        """What it is, and what else its walls hold."""
        return {self.kind, *(kind for _, kind, _ in self.more)}

    @property
    def lived(self) -> bool:
        """Whether it is a room of a flat."""
        return self.home is not None and self.home.kind == "daire"


@dataclass(eq=False)
class Home:
    """The rooms of one flat or one shop on a storey, joined by the doors between them."""

    #: “daire” or “dükkân”.
    kind: str
    rooms: list[Room]
    unit: str = ""
    #: The home this is a further storey of, where one lives on two.
    of: Home | None = field(default=None, repr=False)
    #: Whether it is the caretaker's.
    keeper: bool = False
    #: What tells it from every other home of the project.
    key: str = ""
    item: Item | None = None

    @property
    def whole(self) -> Home:
        return self.of or self

    def has(self, kind: str) -> bool:
        return any(kind in r.kinds for r in self.rooms)


@dataclass
class Opening:
    uid: str
    form: str
    width: float
    clear: float | None
    ring: list[Point]
    sides: tuple[int | None, int | None] = (None, None)


def _ring(points: list[dict[str, float]]) -> list[Point]:
    return [(p["x"], p["y"]) for p in points]


def _opening(uid: str, data: dict, clear: float | None) -> Opening:
    a, b, c, d = _ring(data["place"])
    form = "passage" if PASSAGE in data.get("style", "") or data.get("form") not in ("door", "window") else data["form"]
    return Opening(uid, form, data["width"], clear, [a, b, d, c])


def _sides(opening: Opening, rooms: list[Room]) -> tuple[int | None, int | None]:
    """The rooms on the opening's two sides."""
    a, b, c, d = opening.ring
    here = ((a[0] + c[0]) / 2, (a[1] + c[1]) / 2)
    across = (b[0] - a[0], b[1] - a[1])
    thick = distance(a, b) or 0.1
    reach = 0.5 + 0.2 / thick
    found: list[int | None] = []
    for turn in (1, -1):
        p = (here[0] + across[0] * reach * turn, here[1] + across[1] * reach * turn)
        found.append(next((i for i, r in enumerate(rooms) if r.has(p)), None))
    return found[0], found[1]


class Floor:
    """One floor plan read into items; ``serial`` gives each kind its running number over the whole project."""

    def __init__(self, project: Project, part: Part, index: int, things: list[Thing], serial: dict[str, int]) -> None:
        self.project, self.part, self.index, self.things, self.serial = project, part, index, things, serial
        self.rooms: list[Room] = []
        self.openings: list[Opening] = []
        #: The walls KentOS made of the plan, and each room's own ring before pieces were joined.
        self.walls: list[str] = []
        self.rings: dict[str, list[Point]] = {}
        self.outline: list[Point] = []
        #: The flats and the shops.
        self.homes: list[Home] = []
        self.storey = part.storey or part.title

    def id(self, letter: str) -> str:
        self.serial[letter] += 1
        return f"{letter}{self.serial[letter]}"

    # -------------------------------------------------------------- reading
    def read(self, found: list[tuple[str, dict]], measured: dict[str, dict], clears: dict[str, float]) -> None:
        """The rooms, the openings and the homes. ``found``: the walls, openings and rooms KentOS made of the plan;
        ``measured``: its rooms' own measures."""
        walls: list[Point] = []
        for uid, data in found:
            if data["kind"] == "wall":
                self.walls.append(uid)
                half = data.get("width", 0.0) / 2
                for x, y in _ring(data["pts"]):
                    walls += [(x - half, y - half), (x + half, y - half), (x + half, y + half), (x - half, y + half)]
            elif data["kind"] == "opening":
                self.openings.append(_opening(uid, data, clears.get(uid)))
            elif data["kind"] == "space":
                rings = [_ring(p["outer"]["pts"]) for p in data["parts"]]
                self.rings[uid] = rings[0]
                own = measured.get(uid, {})
                net = own.get("net") or sum(area(r) for r in rings)
                box = box_of(rings[0])
                assert box is not None
                narrow = own.get("narrow") or min(box[2] - box[0], box[3] - box[1])
                self.rooms.append(Room(rings, net, narrow, [uid], name=data.get("name") or "", kind=room_kind(data.get("name") or ""), number=data.get("number") or ""))
        self.outline = hull(walls)
        self._names()
        self._through_passages()
        for opening in self.openings:
            opening.sides = _sides(opening, self.rooms)
        for room in self.rooms:
            # A corridor is as narrow as it gets anywhere; so is a room put together from pieces.
            if (room.kind in CORRIDORS or len(room.rings) > 1) and (found_ := narrowest(room.rings)):
                room.narrow, room.across = found_
        self._homes()

    def write(self) -> None:
        """The storey's things with their measures, once it is known whose each room is."""
        self._write_rooms()
        self._write_doors()
        self._write_stairs()
        self._write_shafts()
        self._write_projections()

    def _names(self) -> None:
        """Each room's name and written area from the texts inside it."""
        texts = [(w, centre(t.box), t.height) for t in self.things for w in t.words]
        # A mark that stands in several rooms is a door's or a window's, not a room's number.
        marks = [w for w, p, _ in texts if NUMBERS.fullmatch(w) and any(r.has(p) for r in self.rooms)]
        for room in self.rooms:
            here = [t for t in texts if room.has(t[1])]
            numbers = [w for w, _, _ in here if NUMBER.fullmatch(w)] or [w for w, _, _ in here if marks.count(w) == 1]
            room.number = room.number or next(iter(numbers), "")
            here = [t for t in here if t[0] != room.number]
            if room.kind:
                continue
            areas = [(float(m[1].replace(",", ".")), p) for w, p, _ in here if (m := AREA.search(w))]
            names = [(w, p, h) for w, p, h in here if not AREA.fullmatch(w) and not UNIT.search(w) and is_name(w)]
            known = sorted((n for n in names if room_kind(n[0])), key=lambda n: -n[2])

            def written(at: Point, areas: list[tuple[float, Point]] = areas) -> float | None:
                near = min(areas, key=lambda a: distance(a[1], at), default=None)
                return near[0] if near and distance(near[1], at) < 1.0 else None

            if known:
                room.name, at, _ = known[0]
                room.kind = room_kind(room.name)
                room.written = written(at)
                seen = {room.kind}
                for name, p, _ in known[1:]:
                    kind = room_kind(name)
                    if kind not in seen and written(p) is not None:
                        seen.add(kind)
                        room.more.append((name, kind, written(p)))
            elif names and max(n[2] for n in names) >= 0.15:
                room.name = max(names, key=lambda n: n[2])[0]

    def _through_passages(self) -> None:
        """A piece without a name is a part of the named room it opens to without a door: the hall's arm, the stair's
        landing. Two named rooms stay two."""
        while True:
            best = None
            for opening in self.openings:
                if opening.form != "passage":
                    continue
                a, b = _sides(opening, self.rooms)
                if a is None or b is None or a == b or self.rooms[a].kind and self.rooms[b].kind:
                    continue
                if not self.rooms[a].kind and not self.rooms[b].kind:
                    continue
                if best is None or opening.width > best[0].width:
                    best = (opening, a, b)
            if best is None:
                return
            opening, a, b = best
            keep, piece = (a, b) if self.rooms[a].kind else (b, a)
            to, lost = self.rooms[keep], self.rooms[piece]
            to.rings += [opening.ring, *lost.rings]
            to.net += lost.net + area(opening.ring)
            to.uids += lost.uids
            to.number = to.number or lost.number
            to.written = to.written if to.written is not None else lost.written
            del self.rooms[piece]

    def _homes(self) -> None:
        """The flats and the shops: rooms joined by doors, parted from the halls of the building."""
        parent = list(range(len(self.rooms)))

        def find(i: int) -> int:
            while parent[i] != i:
                i = parent[i]
            return i

        for opening in self.openings:
            a, b = opening.sides
            if a is None or b is None or opening.form == "window":
                continue
            if self.rooms[a].kind in APART or self.rooms[b].kind in APART:
                continue
            parent[find(a)] = find(b)
        joined = defaultdict(list)
        for i, room in enumerate(self.rooms):
            if room.kind not in APART:
                joined[find(i)].append(room)
        labels = [(m[1].strip(" ,.-"), centre(t.box)) for t in self.things for w in t.words if (m := UNIT.search(w))]
        keepers = [centre(t.box) for t in self.things if any(_KEEPER.search(fold(w)) for w in t.words)]
        for rooms in joined.values():
            kinds = {k for r in rooms for k in r.kinds}
            if "dükkân" in kinds and not kinds & {"yatak odası", "oturma odası"}:
                self.homes.append(Home("dükkân", rooms))
            elif len(rooms) > 1 and kinds & LIVED:
                label = next((n for n, p in labels if any(r.has(p) for r in rooms)), "")
                keeper = any(r.has(p) for p in keepers for r in rooms)
                self.homes.append(Home("daire", rooms, KEEPERS if keeper else f"Daire {label}" if label else "", keeper=keeper))
        flats = [h for h in self.homes if h.kind == "daire"]
        self.flats = len(flats)
        for n, home in enumerate(flats, start=1):
            if self.flats > 1 and not home.unit:
                home.unit = f"Numarasız daire {n}"
        for n, home in enumerate(self.homes):
            home.key = f"k{self.index}-{n}"
            for room in home.rooms:
                room.home, room.unit = home, home.unit
        for n, room in enumerate(self.rooms):
            # A hall that is in no flat and opens to the building's own rooms is one of them: a basement's “HOL”.
            if room.kind == "hol" and not room.home and any(o.form != "window" and n in o.sides and any(s is not None and self.rooms[s].kind in APART for s in o.sides) for o in self.openings):
                room.kind = "kat holü"
        self.common = any(r.kind in COMMON - {"merdiven"} for r in self.rooms)

    # -------------------------------------------------------------- the items
    def add(self, letter: str, kind: str, label: str, **more) -> Item:
        item = Item(self.id(letter), kind, label, storey=self.storey, part=self.index, **more)
        self.project.items.append(item)
        return item

    def _write_rooms(self) -> None:
        for opening in self.openings:
            if opening.form == "window":
                for side in opening.sides:
                    if side is not None and None in opening.sides:
                        self.rooms[side].windows += opening.width
        for room in self.rooms:
            shapes = [Shape("area", ring) for ring in room.rings]
            if room.kind in ("asansör", "ışıklık", "hava bacası"):
                continue
            values = {"mahal_alani": Value(round(room.net, 3)), "mahal_dar_kenar": Value(round(room.narrow, 3))}
            if room.more:
                # Rooms without a wall between them: each has the area its own text writes, no side of its own.
                values = {"mahal_alani": Value(room.written, note=OPEN)} if room.written is not None else {}
            elif room.written is not None and abs(room.written - room.net) > max(0.1, 0.02 * room.net):
                values["mahal_alani"].note = f"çizimde {room.written:.2f} m² yazılı"
            if room.kind not in COMMON - {"bekçi odası"} and room.kind != "balkon":
                values["mahal_penceresi"] = Value(round(room.windows, 3))
            if room.kind == "pasaj":
                values["mahal_uzunlugu"] = _length(room)
            values |= self._height(room)
            if not room.lived and room.kind not in COMMON - {"sığınak", "ortak alan", "teknik hacim"}:
                values["mahal_cikis_sayisi"] = Value(self._ways_out(room))
            across = room.across
            if across is None and (found_ := narrowest(room.rings)) and abs(found_[0] - room.narrow) < 0.02:
                across = found_[1]
            if across:
                shapes.append(Shape("line", list(across), of=("mahal_dar_kenar",)))
            words = {k: v for k, v in (("ad", room.name), ("mahal_no", room.number)) if v}
            whose = {"unit": room.unit, "home": room.home.whole.key if room.home and room.lived else "", "side": KEEPER if room.home and room.home.whole.keeper else ""}
            self.add("M", "mahal", room.name or "Adsız mahal", role=room.kind or "adsız", values=values, shapes=shapes, uids=room.uids, words=words, **whose)
            for name, kind, area_ in room.more:
                own = {"mahal_alani": Value(area_, note=OPEN), "mahal_penceresi": Value(round(room.windows, 3))}
                self.add("M", "mahal", name, role=kind, values=own, shapes=shapes, uids=room.uids, **whose)

    def _height(self, room: Room) -> dict[str, Value]:
        """The storey's inner height; under a car park's beams it is less."""
        heights = [i.values["ic_yukseklik"].amount for i in self.project.of("kat") if i.storey in self.part.storeys and "ic_yukseklik" in i.values]
        if not heights or room.kind == "balkon":
            return {}
        return {"mahal_ic_yuksekligi": Value(min(heights), AT_MOST, "döşemeler arası; kiriş altı bundan azdır") if room.kind == "otopark" else Value(min(heights))}

    def _ways_out(self, room: Room) -> int:
        """The doors that lead on: to another room but a closet, or outside."""
        index = self.rooms.index(room)
        out = 0
        for o in self.openings:
            if o.form != "window" and index in o.sides and o.sides[0] != o.sides[1]:
                other = o.sides[1] if o.sides[0] == index else o.sides[0]
                out += other is None or self.rooms[other].kind not in CLOSETS
        return out

    def _write_doors(self) -> None:
        doors = [(o, *(self.rooms[s] if s is not None else None for s in o.sides)) for o in self.openings if o.form == "door"]
        outer = [o for o, a, b in doors if (a is None) != (b is None)]
        for opening, a, b in doors:
            role, label, unit = self._door_role(a, b)
            if outer == [opening] and not self.common and storey_key(self.storey) == "z":
                # A house's only way out is its entrance, whatever room it leads into.
                role, label = "bina girişi", "Bina giriş kapısı"
            least = opening.clear if opening.clear is not None else opening.width - FRAME
            value = Value(round(opening.width, 3), AT_MOST, "çizilen açıklık; net genişlik kasa ve kanat payı kadar daha azdır", round(min(least, opening.width - 0.08), 3))
            self.add("K", "kapı", label, role=role, unit=unit, values={"kapi_genisligi": value}, shapes=[Shape("area", opening.ring)], uids=[opening.uid])

    def _door_role(self, a: Room | None, b: Room | None) -> tuple[str, str, str]:
        if a is None or b is None:
            room = a or b
            if room is None:
                return "iç kapı", "Kapı", ""
            if room.kind in ("otopark", "rampa"):
                return "otopark kapısı", f"{room.name} kapısı", ""
            if room.kind == "bekçi odası":
                return "ortak alan kapısı", f"{room.name} kapısı", ""
            if room.kind in COMMON or room.kind in ("hol", "giriş") and not self.common:
                return "bina girişi", "Bina giriş kapısı", room.unit
            if room.kind == "dükkân":
                return "daire girişi", f"{room.name} giriş kapısı", room.unit
            return "balkon kapısı", f"{room.name or 'Mahal'} dış kapısı", room.unit
        shared = [r for r in (a, b) if r.kind in COMMON]
        if len(shared) == 2:
            room = next((r for r in (a, b) if r.kind != "kat holü"), a)
            return "ortak alan kapısı", f"{room.name} kapısı", ""
        if len(shared) == 1:
            own = b if shared[0] is a else a
            if own.unit or own.kind in ("hol", "dükkân", "oturma odası"):
                return "daire girişi", f"{own.unit or own.name} giriş kapısı", own.unit
            # Nobody's way out leads through a washroom's door or a kitchen's.
            role = {"tuvalet": "tuvalet kapısı", "banyo": "iç kapı", "mutfak": "iç kapı"}.get(own.kind, "ortak alan kapısı")
            return role, f"{own.name or 'Mahal'} kapısı", own.unit
        if "balkon" in (a.kind, b.kind):
            return "balkon kapısı", "Balkon kapısı", a.unit or b.unit
        # It is the door of the room it leads into: the smaller one, unless that is the hall.
        room = min((r for r in (a, b) if r.kind not in ("hol", "")), key=lambda r: r.net, default=b)
        return "tuvalet kapısı" if room.kind == "tuvalet" else "iç kapı", f"{room.name or 'Mahal'} kapısı", room.unit

    # ---- stairs
    def _write_stairs(self) -> None:
        treads = [t for t in self.things if t.kind == "line" and layer_role(t.layer) == "stair"]
        rooms = [r for r in self.rooms if r.kind == "merdiven"]
        if not treads:
            treads = [t for t in self.things if t.kind == "line" and any(r.has(centre(t.box)) for r in rooms)]
        flights = _flights(treads)
        if not flights:
            return
        groups: dict[int, list[Flight]] = defaultdict(list)
        for flight in flights:
            home = next((i for i, r in enumerate(self.rooms) if r.has(flight.middle)), -1)
            groups[home].append(flight)
        for home, run in groups.items():
            room = self.rooms[home] if home >= 0 else None
            values = {
                "merdiven_kol_genisligi": Value(round(min(f.width for f in run), 3)),
                "basamak_genisligi": Value(round(min(f.tread for f in run), 3)),
                "kol_basamak_sayisi": Value(max(f.lines for f in run)),
            }
            words = [w for t in self.things for w in t.words if room is None or room.has(centre(t.box))]
            riser = _riser(words)
            if riser is None:
                height = next((i.values["kat_yuksekligi"].amount for i in self.project.of("kat") if i.storey in self.part.storeys), None)
                count = sum(f.lines for f in run)
                if height and count > 2 and height / count < 0.35:
                    riser = height / count
            if riser is not None:
                values["basamak_yuksekligi"] = Value(round(riser, 4))
                values["basamak_formulu"] = Value(round(200 * riser + 100 * values["basamak_genisligi"].amount, 1))
            if room is not None:
                values |= self._landings(home, run)
            inner = room is None or room.lived
            shapes = [Shape("area", f.ring) for f in run]
            escape = room is not None and any(w in fold(room.name) for w in ("yangin", "kacis"))
            role = "yangın merdiveni" if escape else "iç merdiven" if inner and self.flats else "ortak merdiven"
            self.add("S", "merdiven", "Yangın merdiveni" if escape else "Merdiven", role=role, unit=room.unit if room else "", values=values, shapes=shapes, uids=[u for f in run for u in f.uids])

    def _landings(self, home: int, run: list[Flight]) -> dict[str, Value]:
        """The depth left at each end of the flights, to the wall opposite. The end with a door or an open passage
        beyond it is where the stair comes to the storey, and goes on through the hall; the other lies between two."""
        box = box_of(p for f in run for p in f.ring)
        assert box is not None
        up = run[0].up
        rings = [ring for room in self.rooms for ring in room.rings] + [o.ring for o in self.openings if o.form == "passage"]
        ways = [centre(b) for o in self.openings if o.form != "window" and home in o.sides and (b := box_of(o.ring))]
        found: dict[str, list[float]] = defaultdict(list)
        for sign, line in ((-1.0, box[up]), (1.0, box[up + 2])):
            measure = "kat_sahanligi_genisligi" if any((w[up] - line) * sign > -0.05 for w in ways) else "sahanlik_genisligi"
            for flight in run:
                own = box_of(flight.ring)
                assert own is not None
                for share in (0.2, 0.5, 0.8):
                    across, start = own[1 - up] + (own[3 - up] - own[1 - up]) * share, line + 0.01 * sign
                    depth = free_way((across, start) if up else (start, across), (0.0, sign) if up else (sign, 0.0), rings) + 0.01
                    if depth > 0.3:
                        found[measure].append(depth)
        return {measure: Value(round(min(depths), 3)) for measure, depths in found.items()}

    # ---- lifts, light shafts, vents
    def _write_shafts(self) -> None:
        for room in self.rooms:
            shapes = [Shape("area", ring) for ring in room.rings]
            if room.kind == "asansör":
                note = "çizilen kuyunun ölçüsü; kabin bundan küçüktür"
                values = {"asansor_dar_kenar": Value(round(room.narrow, 3), AT_MOST, note), "asansor_alani": Value(round(room.net, 3), AT_MOST, note)}
                self.add("A", "asansör", room.name, role="asansör", values=values, shapes=shapes, uids=room.uids)
            elif room.kind == "ışıklık":
                values = {"isiklik_dar_kenar": Value(round(room.narrow, 3)), "isiklik_alani": Value(round(room.net, 3))}
                self.add("I", "ışıklık", room.name, role="ışıklık", values=values, shapes=shapes, uids=room.uids)
            elif room.kind == "hava bacası":
                values = {"hava_bacasi_dar_kenar": Value(round(room.narrow, 3)), "hava_bacasi_alani": Value(round(room.net, 3))}
                self.add("H", "hava bacası", room.name, role="hava bacası", values=values, shapes=shapes, uids=room.uids)

    # ---- projections
    def _write_projections(self) -> None:
        if len(self.outline) < 3:
            return
        for thing in self.things:
            if thing.kind not in ("polygon", "polyline") or len(thing.points) < 3 or layer_role(thing.layer) != "projection":
                continue
            out = [p for p in thing.points if not inside(self.outline, p)]
            if not out:
                continue
            deep = max(to_ring(p, self.outline) for p in out)
            if deep < 0.2:
                continue
            words = [w for t in self.things for w in t.words if in_box(centre(t.box), thing.box) and room_kind(w)]
            name = words[0] if words else "Çıkma"
            role = "açık" if room_kind(name) == "balkon" else "kapalı"
            values = {"cikma_derinligi": Value(round(deep, 3))} | self._over_ground()
            self.add("C", "çıkma", name, role=role, values=values, shapes=[Shape("area", thing.points)], uids=[thing.uid])

    @property
    def raised(self) -> bool:
        """Whether what stands out of its walls hangs over the ground: a terrace or a canopy of the ground floor is no
        projection (PAİY 41/3)."""
        return bool(self.part.storeys) and storey_key(self.part.storeys[0])[0] not in "zb"

    def _over_ground(self) -> dict[str, Value]:
        """How high the underside of this plan's projections lies over the natural ground, by its lowest storey."""
        if not self.raised or (key := storey_key(self.part.storeys[0])) not in self.project.floors:
            return {}
        level, slab = self.project.floors[key]
        ground = self.project.ground
        if ground is None and slab is None:
            return {}
        high = round(level - (slab or 0.0) - (ground or 0.0), 3)
        if slab is None:
            return {"cikma_alti_yuksekligi": Value(high, AT_MOST, "çıkma döşemesinin kalınlığı kesitte çizili değil; düşülmedi")}
        if ground is None:
            return {"cikma_alti_yuksekligi": Value(high, AT_LEAST, "tabii zemin kotu kesitte yazılı değil; ±0.00 kotundan ölçüldü")}
        return {"cikma_alti_yuksekligi": Value(high, note=f"{ground:+.2f} kotundaki tabii zeminden çıkma döşemesinin altına")}


def _length(room: Room) -> Value:
    """How long a passage is: its area by its width. Where it widens on the way that is the most it can be."""
    box = box_of(p for ring in room.rings for p in ring)
    assert box is not None
    long = room.net / max(room.narrow, 0.1)
    even = len(room.rings) == 1 and room.net > 0.98 * (box[2] - box[0]) * (box[3] - box[1])
    return Value(round(long, 2)) if even else Value(round(long, 2), AT_MOST, "alanının dar kenarına bölümü; genişlediği yer varsa boyu bundan azdır")


@dataclass
class Flight:
    width: float
    tread: float
    lines: int
    ring: list[Point]
    middle: Point
    uids: list[str]
    #: Which way it is climbed: 1 up the sheet, 0 across it.
    up: int


def _flights(lines: list[Thing]) -> list[Flight]:
    """Runs of parallel lines of one length at one spacing: a stair's treads."""
    rows = defaultdict(list)
    for thing in lines:
        (ax, ay), (bx, by) = thing.points[0], thing.points[-1]
        length = distance((ax, ay), (bx, by))
        if not 0.6 <= length <= 4.0:
            continue
        if abs(ay - by) < 0.01:
            rows["h", round(min(ax, bx), 1), round(length, 1)].append((ay, thing, length))
        elif abs(ax - bx) < 0.01:
            rows["v", round(min(ay, by), 1), round(length, 1)].append((ax, thing, length))
    out = []
    for (lies, *_), run in rows.items():
        run.sort(key=lambda r: r[0])
        start = 0
        for i in range(1, len(run) + 1):
            step = run[i][0] - run[i - 1][0] if i < len(run) else 0.0
            first = run[start + 1][0] - run[start][0] if start + 1 < len(run) else step
            if i < len(run) and 0.15 <= step <= 0.45 and abs(step - first) < 0.02:
                continue
            piece = run[start:i]
            start = i
            if len(piece) < 4:
                continue
            tread = (piece[-1][0] - piece[0][0]) / (len(piece) - 1)
            box = box_of(p for _, t, _ in piece for p in t.points)
            assert box is not None
            ring = [(box[0], box[1]), (box[2], box[1]), (box[2], box[3]), (box[0], box[3])]
            out.append(Flight(min(r[2] for r in piece), tread, len(piece), ring, centre(box), [t.uid for _, t, _ in piece], int(lies == "h")))
    return out


_RISER = re.compile(r"(\d+)\s*[x×*]\s*(\d+(?:[.,]\d+)?)\s*/\s*(\d+(?:[.,]\d+)?)", re.IGNORECASE)


def _riser(words: list[str]) -> float | None:
    """The riser a stair's note writes: “18 x 16.7 / 28” is 18 risers of 16,7 cm on 28 cm treads."""
    for word in words:
        if (found := _RISER.search(word)) and (a := number(found[2])) and 10 <= a <= 25:
            return a / 100
    return None


def label_place(shape: Shape) -> Point:
    return middle(shape.points) if shape.kind == "area" else shape.points[0]
