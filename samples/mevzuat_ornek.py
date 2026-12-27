"""An apartment house as an office's drawing file has it: the site plan, the ground and the typical floor, a section
and the zoning table side by side, plain lines, arcs and texts on the office's own layers, nothing of KentOS's objects.
The regulation audit's extension is tried on it (docs/adr/9522): what is wrong in the four-storey one is known
(``KNOWN``), everything else the audit measures is right. The nine-storey one has the same plans under more storeys,
so that it breaks what the fire, parking and shelter regulations ask of a taller house (``TALL``). The third stands on
a wider parcel over a basement with a shelter and a car park, with a ramp to each of its doors: its flats and its
stairs have the first one's faults (``INSIDE``), the rest has its own (``CELLAR``).

Run from the repository root:

    .run/py/bin/python samples/mevzuat_ornek.py

It writes ``samples/mevzuat-ornek.dwg``, ``samples/mevzuat-ornek-9-kat.dwg`` and ``samples/mevzuat-ornek-bodrumlu.dwg``.
Geometry is in metres.
"""

from __future__ import annotations

import copy
from pathlib import Path

from konut_3_1 import Plan, door, m2, rect, shapes, window

from kentos.cad import Document

HERE = Path(__file__).resolve().parent

#: What the drawing breaks on purpose: the article, what is measured, the value and the limit. The second bedroom of
#: flat 1, 2.40 m and 8.40 m², is none of them: article 29/1 asks for one bedroom of 2.50 m and 9.00 m², and there is.
INSIDE = [
    ("PAİY 28/1-c", "zemin kat yüksekliği", 3.90, 3.60),
    ("PAİY 29/1", "WC dar kenarı", 0.95, 1.00),
    ("PAİY 29/3", "hol genişliği", 1.05, 1.20),
    ("PAİY 30/1", "bina giriş koridoru", 1.10, 1.50),
    ("PAİY 31/1-a", "merdiven kolu", 1.10, 1.20),
    ("PAİY 31/1-a", "kat sahanlığı", 1.15, 1.20),
    ("PAİY 31/2-b", "basamak genişliği", 0.25, 0.27),
    ("PAİY 31/2-b", "2a+b", 58.4, 60.0),
    ("PAİY 32/2-a", "ışıklık dar kenarı", 1.10, 1.50),
    ("PAİY 32/2-a", "ışıklık alanı", 4.40, 4.50),
    ("PAİY 34/2", "asansör kabini dar kenarı", 1.10, 1.20),
    ("PAİY 34/2", "asansör kabini alanı", 1.65, 1.80),
    ("PAİY 34/2", "asansör kapısı", 0.80, 0.90),
    ("PAİY 39/1-b", "bina giriş kapısı", 1.20, 1.50),
    ("PAİY 39/1-c", "daire giriş kapısı", 0.90, 1.00),
    ("PAİY 39/1-c", "banyo ve WC kapısı", 0.80, 0.90),
    ("PAİY 41/1-b", "balkon çıkması", 1.80, 1.50),
]
KNOWN = [
    ("PAİY 23/1-b", "doğu yan bahçe", 2.60, 3.00),
    ("Otopark 5/1-h-7", "otopark yerlerinin önündeki yol", 1.20, 4.90),
    *INSIDE,
]

#: What the nine-storey one breaks besides.
TALL = [
    ("BYKHY 48/5-b", "merdiven sayısı", 1, 2),
    ("BYKHY 48/5-b", "her daireden ulaşılan merdiven", 1, 2),
    ("BYKHY 41/1", "doğrudan dışarı açılan merdiven", 0, 1),
    ("BYKHY 41/7", "zemin katta basamak yüksekliği", 0.177, 0.175),
    ("BYKHY 33/2", "merdiven kolu", 1.10, 1.20),
    ("BYKHY 33/2", "bina giriş koridoru", 1.10, 1.20),
    ("Otopark 8/1", "otopark yeri sayısı", 5, 9),
    ("Sığınak 8/a", "sığınak alanı", 0, 54.00),
]

#: What the one with a basement breaks besides its flats and stairs: in its basement, on its ramps, and by its height
#: of 21,90 m from the basement's floor. Its shelter of 35,51 m² is too small for 36 people; since a closed car park may
#: be built as the shelter (Sığınak 14), that is left to be looked at.
CELLAR = [
    ("PAİY 29/3", "bodrum holünün genişliği", 1.10, 1.20),
    ("PAİY 30/12", "giriş rampasının eğimi", 10, 6.25),
    ("Otopark 5/1-h-2", "otopark kapısı", 2.60, 2.75),
    ("Otopark 5/1-h-5", "otopark rampasının eğimi", 22, 20),
    ("BYKHY 48/5-b", "merdiven sayısı", 1, 2),
    ("BYKHY 48/5-b", "her daireden ulaşılan merdiven", 1, 2),
    ("BYKHY 41/1", "doğrudan dışarı açılan merdiven", 0, 1),
    ("BYKHY 41/7", "zemin katta basamak yüksekliği", 0.177, 0.175),
]

#: What all of them break of the digital project's rules: an office's file drawn before them.
DIGITAL = [
    ("EK-2 2.1", "dosya adı"),
    ("EK-3 3.1", "mahal numaraları"),
    ("EK-4 4.11", "katman adları"),
    ("EK-4 4.12.2", "emsal katmanları"),
    ("EK-4 4.18.2", "kapı ve pencereler blok değil"),
    ("EK-4 4.21.2", "ölçü yazısının tipi"),
    ("8/2", "bütün planlar tek çizimde"),
]

W, D = 16.40, 12.40  # the building, outside
E = 0.25  # its outer walls
PARCEL = (22.00, 24.00)
SITE = (3.00, 5.00)  # the building's south-west corner on the parcel
WIDE_PARCEL, WIDE_SITE = (25.40, 32.40), (4.50, 5.00)  # the same of the one with a basement
MID = W / 2
LIFT_DOOR = (7.20, 4.25, 8.00, 4.35)  # its two panels slide along the wall


def mirrored(box):
    x0, y0, x1, y1 = box
    return (W - x1, y0, W - x0, y1)


# ---- a flat, on the west side; the east one is its mirror with a wider second bedroom
def flat(second: float):
    """Walls, doors, windows and rooms of the west flat, its second bedroom ``second`` wide."""
    b2 = 3.65 + second
    walls = [
        (4.45, E, 4.55, 4.75),  # salon | mutfak
        (E, 4.65, 6.95, 4.75),  # salon, mutfak | hol
        (E, 5.80, 3.65, 5.90),  # hol | banyo, WC
        (4.85, 5.80, 6.95, 5.90),  # hol | kiler
        (2.50, 5.90, 2.60, 7.55),  # banyo | WC
        (3.55, 5.80, 3.65, 12.15),  # WC, yatak 1 | koridor, yatak 2
        (E, 7.45, 3.55, 7.55),  # banyo, WC | yatak 1
        (4.85, 5.90, 4.95, 8.65),  # koridor | kiler
        (3.65, 8.55, 6.95, 8.65),  # koridor, kiler | yatak 2
        (b2, 8.65, b2 + 0.10, 12.15),  # yatak 2 | depo
        (6.95, E, 7.05, 12.15),  # the flat | the core
    ]
    doors = [
        ((3.30, 4.65, 4.20, 4.75), "a", -1),  # salon
        ((5.30, 4.65, 6.20, 4.75), "a", -1),  # mutfak
        ((1.00, 5.80, 1.80, 5.90), "a", +1),  # banyo
        ((2.65, 5.80, 3.45, 5.90), "a", +1),  # WC
        ((3.55, 7.60, 3.65, 8.50), "a", -1),  # yatak 1
        ((3.75, 8.55, 4.65, 8.65), "a", +1),  # yatak 2
        ((4.85, 7.20, 4.95, 8.10), "a", +1),  # kiler
        ((6.95, 4.82, 7.05, 5.72), "a", -1),  # the flat's own door
    ]
    windows = [
        (1.20, 0.0, 3.40, E),  # salon
        (4.95, 0.0, 6.35, E),  # mutfak
        (0.0, 6.60, E, 7.20),  # banyo
        (1.00, D - E, 2.60, D),  # yatak 1
        (4.10, D - E, 5.50, D),  # yatak 2
    ]
    rooms = [
        ("SALON", [(E, E, 4.45, 4.65)], (2.30, 2.60)),
        ("MUTFAK", [(4.55, E, 6.95, 4.65)], (5.75, 2.60)),
        ("HOL", [(E, 4.75, 6.95, 5.80), (3.65, 5.80, 4.85, 8.55)], (2.30, 5.27)),
        ("BANYO", [(E, 5.90, 2.50, 7.45)], (1.35, 6.95)),
        ("WC", [(2.60, 5.90, 3.55, 7.45)], (3.08, 7.00)),
        ("KİLER", [(4.95, 5.90, 6.95, 8.55)], (6.00, 7.00)),
        ("YATAK ODASI 1", [(E, 7.55, 3.55, 12.15)], (1.95, 10.40)),
        ("YATAK ODASI 2", [(3.65, 8.65, b2, 12.15)], (3.65 + second / 2, 10.40)),
    ]
    if 6.95 - (b2 + 0.10) > 0.5:  # the wider bedroom leaves no store
        doors.append(((b2, 10.80, b2 + 0.10, 11.70), "a", +1))
        rooms.append(("DEPO", [(b2 + 0.10, 8.65, 6.95, 12.15)], ((b2 + 0.10 + 6.95) / 2, 11.40)))
    return walls, doors, windows, rooms


def storey(ground: bool):
    outer = [(0, 0, W, E), (0, D - E, W, D), (0, 0, E, D), (W - E, 0, W, D)]
    walls, doors, windows, rooms = list(outer), [], [], []
    for side, second in ((False, 2.40), (True, 3.20)):
        w, d, g, r = flat(second)
        turn = mirrored if side else (lambda box: box)
        walls += [turn(b) for b in w]
        windows += [turn(b) for b in g]
        for box, hinge, swing in d:
            horizontal = box[2] - box[0] > box[3] - box[1]
            if side:
                hinge = {"a": "b", "b": "a"}[hinge] if horizontal else hinge
                swing = swing if horizontal else -swing
            doors.append((turn(box), hinge, swing))
        rooms += [(n, [turn(b) for b in rects], (W - x if side else x, y)) for n, rects, (x, y) in r]
    # The core: the hall, the stair behind it, the lift in front of it.
    walls += [
        (7.05, 4.25, 8.15, 4.35),  # asansör | kat holü
        (8.15, 2.65, 8.25, 4.35),  # asansör | koridor (ışıklık)
        (7.05, 2.65, 8.25, 2.75),  # asansör | giriş
        (7.05, 7.15, 9.35, 7.25),  # kat holü | merdiven
    ]
    doors.append(((7.75, 7.15, 8.65, 7.25), "a", +1))  # merdiven
    core = [("ASANSÖR", [(7.05, 2.75, 8.15, 4.25)], (7.60, 3.45)), ("MERDİVEN", [(7.05, 7.25, 9.35, 12.15)], (8.20, 7.85))]
    if ground:
        doors.append(((7.60, 0.0, 8.80, E), "a", +1))  # the building's door
        core += [
            ("BİNA GİRİŞ HOLÜ", [(7.05, E, 9.35, 2.65)], (8.20, 1.75)),
            ("BİNA GİRİŞ KORİDORU", [(8.25, 2.65, 9.35, 4.35)], (8.80, 3.45)),
            ("KAT HOLÜ", [(7.05, 4.35, 9.35, 7.15)], (8.20, 6.30)),
        ]
        walls.append((7.05, 2.65, 8.25, 2.75))
    else:
        windows.append((8.40, 0.0, 9.20, E))
        walls += [(8.15, E, 8.25, 2.75), (8.25, 4.25, 9.35, 4.35)]
        core += [
            ("IŞIKLIK", [(8.25, E, 9.35, 4.25)], (8.80, 2.20)),
            ("ORTAK ALAN", [(7.05, E, 8.15, 2.65)], (7.60, 1.40)),
            ("KAT HOLÜ", [(7.05, 4.35, 9.35, 7.15)], (8.20, 6.30)),
        ]
    return walls, doors, windows, rooms + core


def basement():
    """The shelter with its own washroom and kitchen on the west, the car park on the east, the core between them."""
    walls = [
        (0, 0, W, E), (0, D - E, W, D), (0, 0, E, D), (W - E, 0, W, D),
        (6.95, E, 7.05, 12.15), (9.35, E, 9.45, 12.15),  # the core
        (7.05, 7.15, 9.35, 7.25),  # hol | merdiven
        (7.05, 4.25, 8.15, 4.35), (8.15, 2.65, 8.25, 4.35), (7.05, 2.65, 8.25, 2.75),  # asansör
        (E, 4.85, 6.95, 4.95),  # depo | sığınağın ıslak hacimleri
        (E, 6.75, 6.95, 6.85),  # sığınak
        (1.75, 4.95, 1.85, 6.75), (3.85, 4.95, 3.95, 6.75),
    ]
    doors = [
        ((7.75, 7.15, 8.65, 7.25), "a", +1),  # merdiven
        ((6.95, 5.40, 7.05, 6.40), "a", -1),  # sığınak girişi
        ((5.00, 6.75, 6.00, 6.85), "a", +1),  # sığınak
        ((0.60, 6.75, 1.50, 6.85), "a", -1),  # WC
        ((2.40, 6.75, 3.30, 6.85), "a", -1),  # mutfak nişi
        ((6.95, 1.00, 7.05, 1.90), "a", -1),  # depo
        ((9.35, 5.20, 9.45, 6.20), "a", +1),  # otopark
        ((11.50, D - E, 14.10, D), "a", -1),  # the car park's gate
    ]
    rooms = [
        ("SIĞINAK", [(E, 6.85, 6.95, 12.15)], (3.60, 9.60)),
        ("WC", [(E, 4.95, 1.75, 6.75)], (1.00, 5.80)),
        ("MUTFAK NİŞİ", [(1.85, 4.95, 3.85, 6.75)], (2.85, 5.80)),
        ("SIĞINAK GİRİŞİ", [(3.95, 4.95, 6.95, 6.75)], (5.45, 5.80)),
        ("DEPO", [(E, E, 6.95, 4.85)], (3.60, 2.60)),
        ("HOL", [(7.05, 4.35, 9.35, 7.15), (8.25, 2.65, 9.35, 4.35), (7.05, E, 9.35, 2.65)], (8.20, 6.30)),
        ("ASANSÖR", [(7.05, 2.75, 8.15, 4.25)], (7.60, 3.45)),
        ("MERDİVEN", [(7.05, 7.25, 9.35, 12.15)], (8.20, 7.85)),
        ("KAPALI OTOPARK", [(9.45, E, 16.15, 12.15)], (12.80, 8.60)),
    ]
    return walls, doors, [], rooms


# ------------------------------------------------------------------ drawing
class Office(Plan):
    """The sample's pen with an origin: each part of the sheet is drawn at its own place."""

    def __init__(self) -> None:
        self.doc = Document.new("Lale Apartmanı", drawing_unit="m", plot_scale=100)
        self.layers = {}
        self.pending = {}
        self.origin = (0.0, 0.0)
        for key, name, color, weight in (
            ("parsel", "PARSEL", "#d02020", 0.5),
            ("yapi", "YAPI", "#303030", 0.6),
            ("yol", "YOL", "#808080", 0.25),
            ("otopark", "OTOPARK", "#2a7ab0", 0.18),
            ("duvar", "DUVAR", "#202020", 0.5),
            ("kapi", "KAPI", "#8a5a20", 0.18),
            ("pencere", "PENCERE", "#2a7ab0", 0.18),
            ("merdiven", "MERDIVEN", "#707070", 0.18),
            ("cikma", "CIKMA", "#3a8a3a", 0.25),
            ("kesit", "KESIT", "#303030", 0.35),
            ("kot", "KOT", "#a02080", 0.18),
            ("mahal", "MAHAL-YAZI", "#303030", 0.18),
            ("tablo", "TABLO", "#404040", 0.18),
            ("baslik", "BASLIK", "#101010", 0.25),
        ):
            self.layer(key, name, color, weight)

    def add(self, layer, geometry, **extra):
        moved = copy.deepcopy(geometry)
        dx, dy = self.origin

        def move(value):
            if isinstance(value, dict):
                if set(value) == {"x", "y"}:
                    value["x"] = round(value["x"] + dx, 6)
                    value["y"] = round(value["y"] + dy, 6)
                    return
                for key, inner in value.items():
                    if key != "major":
                        move(inner)
            elif isinstance(value, list):
                for inner in value:
                    move(inner)

        move(moved)
        super().add(layer, moved, **extra)

    def title(self, x, y, text, scale):
        self.text("baslik", (x, y), text, 0.45, "bottomCenter")
        self.text("baslik", (x, y - 0.15), f"ÖLÇEK {scale}", 0.22, "topCenter")
        self.line("baslik", (x - 2.6, y - 0.07), (x + 2.6, y - 0.07))
        self.flush()


def site_plan(p: Office, storeys: int, wide: bool = False) -> None:
    w, d = WIDE_PARCEL if wide else PARCEL
    x, y = WIDE_SITE if wide else SITE
    p.poly("parsel", rect(0, 0, w, d))
    p.poly("yapi", rect(x, y, x + W, y + D))
    p.line("yol", (-3, -1.5), (w + 3, -1.5))
    p.line("yol", (-3, -8.5), (w + 3, -8.5))
    p.text("yol", (w / 2, -5), "LALE CADDESİ (10.00 m)", 0.45)
    p.text("mahal", (x + W / 2, y + D / 2 + 0.4), f"{storeys} KATLI KONUT", 0.45)
    p.text("mahal", (x + W / 2, y + D / 2 - 0.6), f"TABAN ALANI {m2(W * D)}", 0.3)
    p.text("mahal", (3.0, d - 1.1), "ADA 1245  PARSEL 7", 0.35)
    p.text("mahal", (3.0, d - 1.7), f"PARSEL ALANI {m2(w * d)}", 0.25)
    first, y0, places = (4.0, 27.4, 4) if wide else (4.0, 18.6, 5)
    for i in range(places):
        x0 = first + i * 2.5
        p.poly("otopark", rect(x0, y0, x0 + 2.5, y0 + 5.0))
        p.text("otopark", (x0 + 1.25, y0 + 1.8), f"P{i + 1}", 0.3)
    p.text("otopark", (first + 1.25 * places, y0 - 0.5), f"AÇIK OTOPARK ({places} ARAÇ)", 0.25)
    if wide:
        # The way down to the car park's gate, and the one up to the building's door.
        p.poly("rampa", rect(x + 11.30, y + D, x + 14.30, y + D + 12.30))
        p.text("rampa", (x + 12.80, y + D + 6.4), "OTOPARK RAMPASI", 0.25)
        p.text("rampa", (x + 12.80, y + D + 5.9), "%22 EĞİM", 0.22)
        p.poly("rampa", rect(x + 8.90, y - 1.30, x + 14.90, y - 0.10))
        p.text("rampa", (x + 11.90, y - 0.55), "GİRİŞ RAMPASI", 0.2)
        p.text("rampa", (x + 11.90, y - 0.90), "%10 EĞİM", 0.18)
    p.dim((x + 2, 0), (x + 2, y), 0.0)
    p.dim((0, y + 3), (x, y + 3), 0.0)
    p.dim((x + W, y + 3), (w, y + 3), 0.0)
    p.dim((x + 12, y + D), (x + 12, d), 0.0)
    p.flush()
    p.title(w / 2, -11.0, "VAZİYET PLANI", "1/200")


def flats(west: bool, storeys: int) -> str:
    """The numbers of the flats above the ground floor on one side: “3-5-7”."""
    return "-".join(str(n) for n in range(3 if west else 4, 2 * storeys + 1, 2))


def cellar_plan(p: Office) -> None:
    drawn(p, *basement(), sliding=[LIFT_DOOR])
    steps(p, 18, 3.00)
    for i in range(2):
        x0 = 11.15 + 2.5 * i
        p.poly("otopark", rect(x0, E, x0 + 2.5, E + 5.0))
        p.text("otopark", (x0 + 1.25, 1.90), f"K{i + 1}", 0.3)
    p.dim((0, D), (W, D), 1.0)
    p.dim((0, 0), (0, D), 1.0)
    p.flush()
    p.title(W / 2, -4.2, "BODRUM KAT PLANI", "1/50")


def drawn(p: Office, walls, doors, windows, rooms, sliding=()) -> None:
    """The walls with their openings, and each room's name over its area."""
    openings = [d[0] for d in doors] + windows + list(sliding)
    for ring, holes in shapes(walls, openings):
        p.poly("duvar", ring, holes=())
        for hole in holes:
            p.poly("duvar", hole)
    for box in windows:
        window(p, box)
    for box, hinge, swing in doors:
        door(p, box, hinge, swing)
    for x0, y0, x1, y1 in sliding:
        half, y = (x0 + x1) / 2, (y0 + y1) / 2
        p.poly("kapi", rect(x0, y - 0.03, half + 0.03, y))
        p.poly("kapi", rect(half - 0.03, y, x1, y + 0.03))
    for name, rects, (x, y) in rooms:
        area = sum((x1 - x0) * (y1 - y0) for x0, y0, x1, y1 in rects)
        p.text("mahal", (x, y + 0.05), name, 0.18, "bottomCenter")
        if name not in ("ASANSÖR", "MERDİVEN"):
            p.text("mahal", (x, y - 0.05), m2(area), 0.14, "topCenter")
    p.flush()


def steps(p: Office, risers: int, height: float) -> None:
    """The stair: two flights of half the risers each, treads of 25 cm, 1.10 m wide."""
    for x0, x1 in ((7.05, 8.15), (8.25, 9.35)):
        for i in range(risers // 2):
            p.line("merdiven", (x0, 8.40 + 0.25 * i), (x1, 8.40 + 0.25 * i))
    p.poly("merdiven", rect(8.15, 8.40, 8.25, 8.40 + 0.25 * (risers // 2 - 1)))
    p.text("merdiven", (8.20, 11.60), f"{risers} x {100 * height / risers:.1f} / 25", 0.16)
    p.flush()


def floor_plan(p: Office, ground: bool, storeys: int) -> None:
    drawn(p, *storey(ground), sliding=[LIFT_DOOR])
    steps(p, *((22, 3.90) if ground else (18, 3.00)))
    p.text("mahal", (5.70, 5.27), "DAİRE 1" if ground else f"DAİRE {flats(True, storeys)}", 0.16)
    p.text("mahal", (W - 5.70, 5.27), "DAİRE 2" if ground else f"DAİRE {flats(False, storeys)}", 0.16)
    if ground:
        p.text("mahal", (8.20, -0.9), "BİNA GİRİŞİ", 0.22)
    else:
        for x0, x1 in ((0.90, 4.10), (W - 4.10, W - 0.90)):
            p.poly("cikma", rect(x0, -1.80, x1, 0.0))
            p.text("mahal", ((x0 + x1) / 2, -0.85), "BALKON", 0.18, "bottomCenter")
            p.text("mahal", ((x0 + x1) / 2, -0.95), m2((x1 - x0) * 1.80), 0.14, "topCenter")
    p.dim((0, D), (W, D), 1.0)
    p.dim((0, 0), (0, D), 1.0)
    p.flush()
    upper = "1. 2. 3." if storeys == 4 else f"1. - {storeys - 1}."
    p.title(W / 2, -4.2, "ZEMİN KAT PLANI" if ground else f"{upper} NORMAL KAT PLANI", "1/50")


def section(p: Office, storeys: int, cellar: bool = False) -> None:
    kots = [*([-3.00] if cellar else []), 0.00, *(round(3.90 + 3.00 * n, 2) for n in range(storeys))]
    names = [*(["BODRUM KAT"] if cellar else []), "ZEMİN KAT", *(f"{n}. KAT" for n in range(1, storeys)), "ÇATI"]
    roof = kots[-1]
    p.line("kesit", (-3, -0.60), (D + 3, -0.60))
    p.text("kot", (D + 3.2, -0.60), "-0.60", 0.2, "middleLeft")
    p.text("mahal", (D + 4.4, -0.60), "TABİİ ZEMİN", 0.18, "middleLeft")
    for at, name in zip(kots, names):
        p.poly("kesit", rect(0, at - 0.15, D, at))
        p.line("kot", (D + 0.2, at), (D + 3.0, at))
        p.text("kot", (D + 3.2, at), "±0.00" if at == 0 else f"{at:+.2f}", 0.2, "middleLeft")
        if name != "ÇATI":
            p.text("mahal", (D / 2, at + 1.4), name, 0.25)
    for x in (0.0, D - E):
        for low, high in zip(kots, kots[1:]):
            p.poly("kesit", rect(x, low, x + E, high - 0.15))
    p.poly("kesit", [(-0.5, roof), (D + 0.5, roof), (D / 2, roof + 3.00)])
    p.text("kot", (D / 2 + 0.3, roof + 3.15), f"+{roof + 3.00:.2f}", 0.2, "middleLeft")
    p.text("mahal", (D / 4, roof + 0.85), "ÇATI EĞİMİ %45", 0.18)
    p.flush()
    p.title(D / 2, kots[0] - 3.2, "A-A KESİTİ", "1/50")


def zoning_table(p: Office, storeys: int, parcel: tuple[float, float] = PARCEL, cellars: int = 0) -> None:
    rows = [
        ("ADA / PARSEL", "1245 / 7"),
        ("YAPI NİZAMI", "AYRIK"),
        ("KULLANIM", "KONUT"),
        ("KAT ADEDİ", str(storeys)),
        ("TAKS", "0.40"),
        ("KAKS (EMSAL)", f"{0.40 * storeys:.2f}"),
        ("PARSEL ALANI", m2(parcel[0] * parcel[1])),
        ("TABAN ALANI", m2(W * D)),
        ("TOPLAM İNŞAAT ALANI", m2((storeys + cellars) * W * D)),
        ("BAĞIMSIZ BÖLÜM SAYISI", str(2 * storeys)),
    ]
    high = 0.6 * (len(rows) + 1)
    p.poly("tablo", rect(0, 0, 9.0, high))
    p.text("tablo", (4.5, high - 0.3), "İMAR DURUMU", 0.28)
    for i, (name, value) in enumerate(rows):
        y = high - 0.6 * (i + 1)
        p.line("tablo", (0, y), (9.0, y))
        p.text("tablo", (0.2, y - 0.3), name, 0.2, "middleLeft")
        p.text("tablo", (5.4, y - 0.3), value, 0.2, "middleLeft")
    p.line("tablo", (5.2, 0), (5.2, high - 0.6))
    p.flush()


def draw(storeys: int, path: Path) -> None:
    p = Office()
    site_plan(p, storeys)
    p.origin = (40.0, 5.0)
    floor_plan(p, True, storeys)
    p.origin = (65.0, 5.0)
    floor_plan(p, False, storeys)
    p.origin = (92.0, 5.0)
    section(p, storeys)
    p.origin = (118.0, 8.0)
    zoning_table(p, storeys)
    save(p, path)


def draw_cellar(path: Path) -> None:
    p, storeys = Office(), 6
    p.layer("rampa", "RAMPA", "#707070", 0.18)
    site_plan(p, storeys, wide=True)
    for x, plan in ((40.0, lambda: cellar_plan(p)), (65.0, lambda: floor_plan(p, True, storeys)), (90.0, lambda: floor_plan(p, False, storeys))):
        p.origin = (x, 5.0)
        plan()
    p.origin = (117.0, 8.0)
    section(p, storeys, cellar=True)
    p.origin = (143.0, 8.0)
    zoning_table(p, storeys, WIDE_PARCEL, cellars=1)
    save(p, path)


def save(p: Office, path: Path) -> None:
    p.doc.save(path)
    path.with_suffix(".dwg.bak").unlink(missing_ok=True)
    print("yazıldı:", path)


def main() -> None:
    draw(4, HERE / "mevzuat-ornek.dwg")
    draw(9, HERE / "mevzuat-ornek-9-kat.dwg")
    draw_cellar(HERE / "mevzuat-ornek-bodrumlu.dwg")


if __name__ == "__main__":
    main()
