"""What is read out of a drawing's plain lines and words: the storeys of a section, the ramps and the parking places of
a site plan, and what the building has to have by its flats and shops. The objects are made up here; whole drawings are
read in KentOS's own tests."""

import unittest
from collections import defaultdict
from itertools import count
from types import SimpleNamespace

from mevzuat_denetimi.building import Site, read_site
from mevzuat_denetimi.floors import Opening, Room, _clear, _flights, _uneven
from mevzuat_denetimi.geometry import Point, box_of, crossed
from mevzuat_denetimi.needs import add_needs, persons
from mevzuat_denetimi.parking import DISABLED, ELECTRIC, read_places
from mevzuat_denetimi.project import AT_LEAST, Item, Part, Project, Value
from mevzuat_denetimi.ramps import CARS, PEOPLE, read_ramps
from mevzuat_denetimi.section import is_storey, read_sections
from mevzuat_denetimi.sheets import Thing, parts_of
from mevzuat_denetimi.vocabulary import percent, room_kind, storey_key, storeys_of

_IDS = count(1)


def thing(kind: str, layer: str, points: list[Point], words: list[str] | None = None) -> Thing:
    box = box_of(points)
    assert box is not None
    return Thing(f"n{next(_IDS)}", kind, layer, points, box, {}, words or [])


def rect(layer: str, x0: float, y0: float, x1: float, y1: float) -> Thing:
    return thing("polygon", layer, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)])


def line(layer: str, x0: float, y0: float, x1: float, y1: float) -> Thing:
    return thing("line", layer, [(x0, y0), (x1, y1)])


def text(words: str, x: float, y: float) -> Thing:
    return thing("text", "YAZI", [(x, y - 0.1), (x + 1.0, y + 0.1)], [words])


class Sections(unittest.TestCase):
    """A section 10 m wide whose level marks stand at its right."""

    def read(self, *drawings: list[Thing]) -> Project:
        project = Project()
        titles = ("A-A KESİTİ", "B-B KESİTİ")
        read_sections(project, [(n, Part("kesit", titles[n], box_of(p for t in d for p in t.points) or (0, 0, 0, 0)), d) for n, d in enumerate(drawings)])
        return project

    def marks(self, *levels: float, over: float = 0.0) -> list[Thing]:
        return [text(f"{v:+.2f}" if v else "±0.00", 11, v + over) for v in levels]

    def names(self, *named: tuple[str, float]) -> list[Thing]:
        return [text(name, 4, y) for name, y in named]

    def slabs(self, *tops: float, thick: float = 0.15) -> list[Thing]:
        return [rect("KESIT", 0, top - thick, 10, top) for top in tops]

    def heights(self, project: Project) -> dict[str, tuple[float | None, ...]]:
        amounts = ("kat_yuksekligi", "ic_yukseklik")
        return {i.label: tuple(i.values[n].amount if n in i.values else None for n in amounts) for i in project.of("kat")}

    def size(self, project: Project, name: str) -> float | None:
        found = project.sizes().get(name)
        return found.amount if found else None

    BASEMENT = (("BODRUM KAT", -1.8), ("ZEMİN KAT", 1.8), ("1. KAT", 5.2))

    def test_the_ground_outside_is_no_storey(self) -> None:
        drawing = [*self.marks(-3.0, -0.6, 0.0, 3.6, 6.6, 9.4), text("TABİİ ZEMİN", 13, -0.6), *self.names(*self.BASEMENT), *self.slabs(0.0, 3.6, 6.6)]
        project = self.read(drawing)
        self.assertEqual(self.heights(project), {"Bodrum kat": (3.0, 2.85), "Zemin kat": (3.6, 3.45), "1. kat": (3.0, 2.85)})
        sizes = [self.size(project, n) for n in ("kat_adedi", "toplam_kat", "bina_yuksekligi", "yapi_yuksekligi", "mahya_yuksekligi")]
        self.assertEqual(sizes, [2, 3, 7.2, 9.6, 2.8])
        self.assertFalse(project.notes)

    def test_a_mark_no_word_tells_of_is_the_ground_s_when_it_lies_near_it(self) -> None:
        above = [*self.names(("ZEMİN KAT", 1.5), ("1. KAT", 4.5)), *self.slabs(0.0, 3.0, 6.0)]
        self.assertEqual(self.size(self.read([*self.marks(-0.45, 0.0, 3.0, 6.0), *above]), "bina_yuksekligi"), 6.45)
        # That deep it is a foundation's; with the word beside it, wherever it is.
        self.assertEqual(self.size(self.read([*self.marks(-2.5, 0.0, 3.0, 6.0), *above]), "bina_yuksekligi"), 6.0)
        project = self.read([*self.marks(-1.2, -0.3, 0.0, 3.0, 6.0), text("Temel alt kotu", 12.5, -1.2), *above])
        self.assertEqual(self.size(project, "bina_yuksekligi"), 6.3)
        self.assertEqual(self.size(self.read([*self.marks(0.0, 3.0, 6.0), text("TABİİ ZEMİN KOTU -0.90", 13, -0.9), *above]), "bina_yuksekligi"), 6.9)

    def test_the_numbers_stand_over_their_lines_and_the_slabs_are_drawn_by_lines(self) -> None:
        drawing = [*self.marks(-3.0, 0.0, 3.6, 6.6, over=0.24), *self.names(*self.BASEMENT)]
        for top in (0.0, 3.6, 6.6):
            # A line of the floor's finish, then the slab's two in two pieces each.
            drawing += [line("KESIT", 0, top, 10, top), line("KESIT", 0, top - 0.05, 10, top - 0.05)]
            drawing += [line("KESIT", a, top - 0.2, b, top - 0.2) for a, b in ((0, 4), (4.2, 10))]
        project = self.read(drawing)
        self.assertEqual(self.heights(project), {"Bodrum kat": (3.0, 2.8), "Zemin kat": (3.6, 3.4), "1. kat": (3.0, 2.8)})
        shown = {p[1] for i in project.of("kat") for s in i.shapes for p in s.points}
        self.assertEqual({round(y, 2) for y in shown}, {-3.0, 0.0, 3.6, 6.6}, "the storeys are marked at the lines")

    def test_marks_of_doors_and_sills_are_no_floors(self) -> None:
        drawing = [*self.marks(0.0, 0.9, 2.2, 3.0, 3.9, 5.2, 6.0), *self.names(("ZEMİN KAT", 1.5), ("1. NORMAL KAT", 4.5)), *self.slabs(0.0, 3.0, 6.0)]
        # A dimension's number without a sign tells no level where the others are signed.
        project = self.read([*drawing, text("2.85", 8, 1.4), text("1.10", 8, 4.0)])
        self.assertEqual(self.heights(project), {"Zemin kat": (3.0, 2.85), "1. normal kat": (3.0, 2.85)})

    def test_levels_written_without_a_sign_or_with_the_altitude(self) -> None:
        above = [*self.names(("ZEMİN KAT", 1.5), ("1. KAT", 4.5)), *self.slabs(0.0, 3.0, 6.0)]
        self.assertEqual(list(self.heights(self.read([*(text(w, 11, y) for w, y in (("0.00", 0), ("3.00 m", 3), ("6,00", 6))), *above]))), ["Zemin kat", "1. kat"])
        written = [text(w, 11, y) for w, y in (("±0.00 = 1284.50", 0), ("(+3.00)", 3), ("+6.00 SAÇAK KOTU", 6))]
        self.assertEqual(self.size(self.read([*written, *above]), "bina_yuksekligi"), 6.0)

    def test_a_storey_without_a_name_is_counted_by_its_neighbours_numbers(self) -> None:
        levels = (0.0, 3.0, 6.0, 9.0, 12.0)
        project = self.read([*self.marks(*levels), *self.names(("ZEMİN KAT", 1.5), ("3. KAT", 10.5)), *self.slabs(*levels)])
        self.assertEqual([i.storey for i in project.of("kat")], ["Zemin kat", "1. kat", "2. kat", "3. kat"])
        # Three floors lie under the fifth storey: which they are the names do not tell.
        project = self.read([*self.marks(*levels), *self.names(("ZEMİN KAT", 1.5), ("5. KAT", 10.5)), *self.slabs(*levels)])
        self.assertEqual((self.size(project, "kat_adedi"), len(project.notes)), (2, 1))

    def test_two_sections_tell_of_one_building(self) -> None:
        levels = (0.0, 3.0, 6.0)
        names = self.names(("ZEMİN KAT", 1.5), ("1. KAT", 4.5))
        one = [*self.marks(*levels), *names, *self.slabs(*levels)]
        project = self.read([*self.marks(*levels), *names], [*one, line("CATI", 0, 6.0, 5, 8.0)])
        self.assertEqual(self.heights(project), {"Zemin kat": (3.0, 2.85), "1. kat": (3.0, 2.85)}, "each storey once, with what either tells")
        self.assertEqual([self.size(project, n) for n in ("kat_adedi", "cati_egimi")], [2, 40.0])
        self.assertFalse(project.notes)
        lower = [*self.marks(0.0, 2.7, 5.7), *names, *self.slabs(0.0, 2.7, 5.7)]
        project = self.read(one, lower)
        self.assertEqual(self.heights(project), {"Zemin kat": (3.0, 2.85), "1. kat": (3.0, 2.85), "Zemin kat (B-B kesiti)": (2.7, 2.55)})
        self.assertEqual((self.size(project, "toplam_kat"), len(project.notes)), (2, 1))
        self.assertIn("2,70 m, öbür kesitte 3,00 m", project.notes[0])

    def test_what_cannot_be_read_is_said(self) -> None:
        self.assertIn("kot yazısı", self.read(self.slabs(0.0, 3.0)).notes[0])
        self.assertIn("kat adları", self.read(self.marks(0.0, 3.0, 6.0)).notes[0])
        small = [text(w, 11, y / 2) for w, y in (("±0.00", 0), ("+3.00", 3), ("+6.00", 6))]
        self.assertIn("uyuşmuyor", self.read([*small, *self.names(("ZEMİN KAT", 0.75), ("1. KAT", 2.25))]).notes[0])

    def test_the_roof_s_slope(self) -> None:
        body = [*self.marks(0.0, 3.0, 5.0), *self.names(("ZEMİN KAT", 1.5)), *self.slabs(0.0, 3.0)]
        drawn = [line("CATI", 0, 3.0, 5, 5.0), line("CATI", 5, 5.0, 10, 3.0)]
        self.assertEqual(self.size(self.read([*body, *drawn]), "cati_egimi"), 40.0)
        self.assertEqual(self.size(self.read([*body, *drawn, text("ÇATI EĞİMİ % 33", 4, 4)]), "cati_egimi"), 33.0)
        self.assertIsNone(self.size(self.read([*body, text("RAMPA EĞİMİ %15", 4, 4)]), "cati_egimi"))

    def test_how_high_the_ground_floor_stands(self) -> None:
        above = [*self.names(("ZEMİN KAT", 1.5), ("1. KAT", 4.5)), *self.slabs(0.0, 3.0, 6.0)]
        self.assertEqual(self.size(self.read([*self.marks(-0.6, 0.0, 3.0, 6.0), *above]), "su_basman_yuksekligi"), 0.6)
        self.assertIsNone(self.size(self.read([*self.marks(0.0, 3.0, 6.0), *above]), "su_basman_yuksekligi"), "without the ground's mark ±0.00 may be the floor's own")
        raised = [*self.marks(0.45, 3.45, 6.45), text("±0.00", 11, 0), *self.names(("ZEMİN KAT", 1.9), ("1. KAT", 4.9)), *self.slabs(0.45, 3.45, 6.45)]
        self.assertEqual(self.size(self.read(raised), "su_basman_yuksekligi"), 0.45)
        # Below the ground it is less than nothing, not missing.
        self.assertEqual(self.size(self.read([*self.marks(-0.6, 0.0, 3.0), text("TABİİ ZEMİN", 12.5, 0.0), *self.names(("ZEMİN KAT", 1.0)), *self.slabs(-0.6, 3.0)]), "su_basman_yuksekligi"), -0.6)

    def eaves(self, *roof: Thing, floor: float = 0.0) -> list[tuple[str, float]]:
        """The eaves of a house of two storeys between walls at 0 and 10, whose last floor goes ``floor`` past the left
        one."""
        walls = [rect("KESIT", x, low, x + 0.25, low + 2.85) for x in (0.0, 9.75) for low in (0.0, 3.0)]
        slabs = [*self.slabs(0.0, 6.0), rect("KESIT", -floor, 2.85, 10, 3.0)]
        project = self.read([*self.marks(0.0, 3.0, 6.0), *self.names(("ZEMİN KAT", 1.5), ("1. KAT", 4.5)), *walls, *slabs, *roof])
        return [(i.role, i.values["sacak_genisligi"].amount) for i in project.of("saçak")]

    def test_how_far_the_roof_stands_out(self) -> None:
        self.assertEqual(self.eaves(thing("polygon", "KESIT", [(-0.6, 6.0), (11.2, 6.0), (5, 8.0)])), [("cepheden", 0.6), ("cepheden", 1.2)])
        self.assertEqual(self.eaves(line("CATI", -1.1, 5.7, 5, 8.0), line("CATI", 5, 8.0, 10, 6.0)), [("cepheden", 1.1)], "a rafter comes down beside the slab")
        self.assertEqual(self.eaves(), [], "a flat roof has none")
        # Before a storey that stands out of the wall it is told from there.
        self.assertEqual(self.eaves(thing("polygon", "KESIT", [(-2.0, 6.0), (10.5, 6.0), (5, 8.0)]), floor=1.5), [("çıkmadan", 0.5), ("cepheden", 0.5)])
        # What stands beside the house is no part of it.
        self.assertEqual(self.eaves(line("YOL", -6, 6.2, -2, 6.2), rect("AGAC", 11, 5, 13, 7)), [])

    def test_a_drawing_of_a_few_lines_is_one_of_its_own(self) -> None:
        site = [rect("PARSEL", 0, 0, 38, 23), rect("YAPI", 4, 5, 34, 18), line("YOL", -3, -2, 41, -2), text("VAZİYET PLANI", 15, -5), line("BASLIK", 14, -5.2, 24, -5.2)]
        plan = [line("DUVAR", 60, y, 90, y) for y in range(15)] + [text("ZEMİN KAT PLANI", 72, -3)]
        self.assertEqual([(p.kind, p.box[2] <= 41) for p, _ in parts_of([*site, *plan])], [("vaziyet", True), ("kat", False)])
        # Its road and its title may lie apart from it, and each be nothing by itself.
        apart = [*site[:3], line("YOL", -3, -10, 41, -10), text("VAZİYET PLANI", 15, -14)]
        self.assertEqual([(p.kind, len(group)) for p, group in parts_of([*apart, *plan])], [("vaziyet", 5), ("kat", 16)])
        # A title that lies apart with its line belongs to the drawing it is nearest to.
        walls = [thing for thing in plan if thing.kind == "line"]
        loose = [text("ZEMİN KAT PLANI", 72, -9), line("DUVAR", 71, -9.2, 80, -9.2)]
        self.assertEqual([(p.kind, len(group)) for p, group in parts_of([*site, *walls, *loose])], [("vaziyet", 5), ("kat", 17)])

    def test_the_names_of_storeys(self) -> None:
        for name in ("ZEMİN KAT", "1. NORMAL KAT", "KAT 2 (TİPİK)", "BİRİNCİ KAT", "2.BODRUM KAT", "ZEMİN", "1. - 5. NORMAL KAT"):
            with self.subTest(name):
                self.assertTrue(is_storey(name))
        for name in ("KAT HOLÜ", "KAT YÜKSEKLİĞİ", "1. KAT PLANI", "ZEMİN KAT KOTU ±0.00", "TABİİ ZEMİN", "2. KAT MERDİVENİ", "KAT ADEDİ: 4"):
            with self.subTest(name):
                self.assertFalse(is_storey(name))
        self.assertEqual([storey_key(n) for n in ("BİRİNCİ KAT", "2. BODRUM KAT", "KAT 3")], ["1", "b2", "3"])
        self.assertEqual(storeys_of("İKİNCİ KAT PLANI"), ["2. kat"])


class Parcel(unittest.TestCase):
    """A parcel of 20 × 30 m on a road at its south, a building of 12 × 12 m in it: 5 m before, 13 m behind it."""

    def site(self, *things: Thing, notes: tuple[str, ...] = ()) -> tuple[Project, Site]:
        project = Project()
        own = [rect("PARSEL", 0, 0, 20, 30), rect("YAPI", 4, 5, 16, 17), line("YOL", -5, -2, 25, -2), *things]
        project.texts = [(w, (0.0, 0.0), 0) for t in own for w in t.words] + [(w, (0.0, 0.0), 0) for w in notes]
        site = read_site(project, Part("vaziyet", "VAZİYET PLANI", (-5, -2, 25, 30)), 0, own, None)
        assert site is not None
        return project, site

    def places(self, *things: Thing, notes: tuple[str, ...] = ()) -> Project:
        project, site = self.site(*things, notes=notes)
        project.items.append(Item("Z1", "kat", "Zemin kat", storey="Zemin kat", values={"kat_yuksekligi": Value(3.0)}))
        project.parts = [Part("kat", "ZEMİN KAT PLANI", (0, 0, 1, 1), ["Zemin kat"])]
        read_places(None, project, [site], [], defaultdict(int))
        return project

    def counted(self, project: Project, *names: str) -> list[float]:
        return [project.sizes()[n].amount for n in names]

    #: The parcel's own sizes: its width and depth, the neighbours it leaves a garden to, the roads beside its front.
    OWN = ("parsel_cephesi", "parsel_derinligi", "yan_bahce_sayisi", "yan_yol_sayisi")
    #: How many of the parcel's sides lie on a road.
    ROADS = "yol_sayisi"

    def own(self, parcel: list[Point] | None, *things: Thing, building: tuple[float, float, float, float] = (4, 5, 16, 17)) -> tuple[Project, list[float]]:
        ring = thing("polygon", "PARSEL", parcel or [(0, 0), (20, 0), (20, 30), (0, 30)])
        project = Project()
        site = read_site(project, Part("vaziyet", "VAZİYET PLANI", (-5, -2, 25, 30)), 0, [ring, rect("YAPI", *building), *things], None)
        assert site is not None
        return project, self.counted(project, *self.OWN) if "parsel_cephesi" in project.sizes() else []

    ROAD = (-5, -2, 25, -2)

    def test_the_parcel_s_own_sizes(self) -> None:
        south = line("YOL", *self.ROAD)
        project, sizes = self.own(None, south)
        self.assertEqual((sizes, project.flags), ([20, 30, 2, 0], {"kose": False}))
        shown = {s.of: s.points for i in project.of("proje") for s in i.shapes if s.of and s.of[0].startswith("parsel_") and s.kind == "line"}
        self.assertEqual({frozenset(p) for p in shown.values()}, {frozenset({(0, 0), (20, 0)}), frozenset({(10, 30), (10, 0)})}, "both are drawn on its picture")
        self.assertEqual(self.own([(0, 0), (8, 0), (20, 0), (20, 30), (0, 30)], south)[1], [20, 30, 2, 0], "a front drawn in two pieces is one")
        self.assertEqual(self.own([(0, 0), (20, 0), (20, 26), (0, 30)], south)[1][:2], [20, 28], "a slanting rear side lies in the middle of its corners")
        self.assertEqual(self.own(None, south, building=(0, 5, 16, 17))[1][2], 1, "built against one neighbour")
        project, sizes = self.own(None)
        self.assertEqual((sizes, len(project.notes)), ([], 1), "without a road nobody knows its front")

    def test_a_parcel_on_two_roads(self) -> None:
        south, east = line("YOL", *self.ROAD), line("YOL", 22, -2, 22, 32)
        project, sizes = self.own(None, south, east)
        self.assertEqual((sizes, project.flags), ([20, 30, 1, 1], {"kose": True}), "the shorter side of a corner is its front")
        self.assertEqual((self.counted(project, self.ROADS), [i.role for i in project.of("bahçe")]), ([2], ["ön", "ön", "yan", "yan"]))
        self.assertEqual(self.own([(0, 0), (40, 0), (40, 25), (0, 25)], line("YOL", -5, -2, 45, -2), line("YOL", 42, -2, 42, 32))[1], [25, 40, 1, 1])
        # Between two roads the wider one's side is the front, where the plan writes how wide they are.
        ring = [(0.0, 0.0), (20.0, 0.0), (24.0, 30.0), (0.0, 30.0)]
        streets = [text("LALE CADDESİ 12.00 m", 9, 34), text("GÜL SOKAK (7 M)", 9, -4)]
        self.assertEqual(self.own(ring, *streets)[1][:2], [24, 30])
        project, sizes = self.own(ring, text("LALE CADDESİ", 9, 34), text("GÜL SOKAK", 9, -4))
        self.assertEqual((sizes, project.flags, self.counted(project, self.ROADS)), ([20, 30, 2, 0], {"kose": False}, [2]))
        self.assertIn("genişliği yazılı değil", project.sizes()["parsel_cephesi"].note)

    def test_a_booth_in_the_garden(self) -> None:
        project, _ = self.own(None, line("YOL", *self.ROAD), rect("YAPI", 0.5, 0.5, 3.5, 3.0), text("GÜVENLİK KULÜBESİ", 1, 1.7))
        (booth,) = project.of("kulübe")
        self.assertEqual({n: v.amount for n, v in booth.values.items()}, {"kulube_alani": 7.5, "kulube_yapiya_uzaklik": 2.062})
        self.assertEqual(self.counted(project, "kulube_sayisi", "taban_alani"), [1, 144])
        project, _ = self.own(None, line("YOL", *self.ROAD), text("GÜVENLİK KULÜBESİ YAPILACAKTIR", 1, 1.7))
        self.assertEqual((project.of("kulübe"), self.counted(project, "kulube_sayisi")), ([], [0]), "a note about one is none")

    ROW = [(4.0 + 2.5 * n, 24.0) for n in range(4)]

    def test_a_row_of_rings_in_the_rear_garden(self) -> None:
        project = self.places(*(rect("OTOPARK", x, y, x + 2.5, y + 5.0) for x, y in self.ROW))
        self.assertEqual(self.counted(project, "otopark_sayisi", "on_bahce_otopark", "arka_bahce_otopark"), [4, 0, 4])
        own = [(i.side, *(round(i.values[n].amount, 2) for n in ("otopark_genisligi", "otopark_uzunlugu", "otopark_yolu_genisligi", "otopark_yapiya_uzaklik"))) for i in project.of("otopark")]
        self.assertEqual(own, [("arka", 2.5, 5.0, 7.0, 7.0)] * 4)
        self.assertEqual(self.counted(project, "parsel_cephesi"), [20.0])

    def test_a_row_drawn_by_the_lines_between_its_places(self) -> None:
        lines = [line("OTOPARK", 4.0 + 2.5 * n, 24.0, 4.0 + 2.5 * n, 29.0) for n in range(5)]
        self.assertEqual(self.counted(self.places(*lines), "otopark_sayisi"), [4])

    def test_a_terrace_as_large_as_a_car_is_no_place(self) -> None:
        project = self.places(rect("OTOPARK", 5, 18, 10, 20.7), text("TERAS", 7, 19), rect("OTOPARK", 1, 24, 3.5, 29))
        self.assertEqual(self.counted(project, "otopark_sayisi"), [1])

    def test_whom_a_place_is_kept_for(self) -> None:
        rings = [rect("OTOPARK", x, y, x + 2.5, y + 5.0) for x, y in self.ROW]
        project = self.places(*rings, text("ENGELLİ", 4.7, 26), text("ELEKTRİKLİ ŞARJ", 7.2, 26))
        self.assertEqual([i.role for i in project.of("otopark")][:2], [DISABLED, ELECTRIC])
        self.assertEqual(self.counted(project, "otopark_sayisi", "engelli_otopark", "sarjli_otopark"), [4, 1, 1])

    def test_what_lies_between_two_places_for_the_disabled(self) -> None:
        def strips(*xs: float, words: str = "ENGELLİ") -> list[float | None]:
            things = [t for x in xs for t in (rect("OTOPARK", x, 24, x + 2.5, 29), text(words, x + 0.7, 26))]
            return [v.amount if (v := i.values.get("transfer_genisligi")) else None for i in self.places(*things).of("otopark")]

        self.assertEqual(strips(4.0, 8.0), [1.5, 1.5], "the strip is of both")
        self.assertEqual((strips(4.0, 6.5), strips(4.0, 7.7, 11.5)), ([0.0, 0.0], [1.2, 1.2, 1.3]), "the narrowest beside it")
        # A place alone, or one a car's width from the next, has no strip of its own; other places have none at all.
        self.assertEqual((strips(4.0), strips(4.0, 9.0), strips(4.0, 8.0, words="MİSAFİR")), ([None], [None, None], [None, None]))

    def test_what_a_place_beside_the_house_leaves_of_its_garden(self) -> None:
        # The side garden is 4 m wide: a place along the house leaves 1,50 m of it.
        project = self.places(rect("OTOPARK", 16, 8, 18.5, 13))
        place = project.of("otopark")[0]
        self.assertEqual((place.side, place.values["otopark_yaninda_kalan"].amount), ("yan", 1.5))
        self.assertNotIn("otopark_yolu_genisligi", place.values, "a place alone has no way before it to ask for")

    def test_a_place_that_opens_to_the_street_has_no_way_to_measure(self) -> None:
        project = self.places(rect("OTOPARK", 4, 0, 6.5, 5), rect("OTOPARK", 6.5, 0, 9, 5))
        self.assertEqual(self.counted(project, "on_bahce_otopark"), [2])
        self.assertFalse([i for i in project.of("otopark") if "otopark_yolu_genisligi" in i.values])

    def test_a_number_written_for_the_open_ones_is_held_against_them(self) -> None:
        rings = [rect("OTOPARK", x, y, x + 2.5, y + 5.0) for x, y in self.ROW]
        self.assertFalse(self.places(*rings, notes=("AÇIK OTOPARK (4 ARAÇ)", "GEREKEN OTOPARK: 9")).notes)
        self.assertIn("5 yazılı, çizilen 4", self.places(*rings, notes=("OTOPARK: 5",)).notes[0])
        self.assertIn("2 yazılı, çizilen 0", self.places(*rings, notes=("KAPALI OTOPARK 2 ARAÇ",)).notes[0])
        # Nothing drawn: what is written is all there is, and whom those places are kept for nobody knows.
        project = self.places(notes=("AÇIK OTOPARK (4 ARAÇ)", "KAPALI OTOPARK 6 ARAÇ"))
        self.assertEqual((self.counted(project, "otopark_sayisi"), "engelli_otopark" in project.sizes()), ([10], False))
        self.assertEqual(self.counted(self.places(), "otopark_sayisi", "engelli_otopark"), [0, 0])

    def ramps(self, *things: Thing) -> Project:
        project, site = self.site(*things)
        floor = SimpleNamespace(index=1, storey="Zemin kat", things=[], rooms=[])
        read_ramps(project, [site], [floor], defaultdict(int))  # type: ignore[list-item]
        return project

    def test_whose_a_ramp_is(self) -> None:
        for things, role, label in (
            ((rect("RAMPA", 0, 5, 3, 17), text("OTOPARK RAMPASI %18", 1, 11)), CARS, "Otopark rampası"),
            ((rect("PEYZAJ", 16, 1, 18, 5), text("ENGELLİ RAMPASI", 16.5, 3)), PEOPLE, "Giriş rampası"),
            # No word but the layer's: what a car and what a wheelchair can take tells it.
            ((rect("RAMPA", 0, 5, 3, 17),), CARS, "Otopark rampası"),
            ((rect("RAMPA", 16, 0.5, 17.2, 4.5),), PEOPLE, "Giriş rampası"),
            ((rect("RAMPA", 16, 0.5, 17.2, 4.5), text("%15", 16.1, 2)), CARS, "Otopark rampası"),
        ):
            with self.subTest(label, words=[w for t in things for w in t.words]):
                (ramp,) = self.ramps(*things).of("rampa")
                self.assertEqual((ramp.role, ramp.label), (role, label))

    def test_a_ramp_s_slope_and_width(self) -> None:
        project = self.ramps(rect("RAMPA", 0, 5, 3, 17), text("OTOPARK RAMPASI %18 EĞİM", 1, 11), rect("RAMPA", 16, 0.5, 17.2, 4.5), text("GİRİŞ RAMPASI % 8,3", 16.1, 2))
        own = {i.label: (i.values["rampa_egimi"].amount, i.values["rampa_genisligi"].amount) for i in project.of("rampa")}
        self.assertEqual(own, {"Otopark rampası": (18.0, 3.0), "Giriş rampası": (8.3, 1.2)})
        self.assertEqual(self.counted(project, "engelli_erisimi"), [1])

    def test_how_far_a_ramp_goes_up(self) -> None:
        def up(ramp: Thing, words: str = "GİRİŞ RAMPASI %8") -> tuple[float | None, float | None]:
            x, y = ramp.points[0]
            (item,) = self.ramps(ramp, text(words, x + 0.2, y + 0.6)).of("rampa")
            long, high = (item.values.get(n) for n in ("rampa_uzunlugu", "rampa_yuksekligi"))
            return long and long.amount, high and high.amount

        self.assertEqual(up(rect("RAMPA", 16, 0.5, 17.2, 6.5)), (6.0, 48.0))
        self.assertEqual(up(rect("RAMPA", 16, 0.5, 17.2, 6.5), "GİRİŞ RAMPASI"), (6.0, None), "its slope is not written")
        self.assertEqual(up(rect("RAMPA", 16, 0.5, 17.2, 11.5)), (11.0, None), "somewhere in it lies a landing")
        turned = thing("polygon", "RAMPA", [(16, 0.5), (19, 0.5), (19, 1.7), (17.2, 1.7), (17.2, 4.5), (16, 4.5)])
        self.assertEqual(up(turned), (None, None), "it turns")

    def test_a_note_about_ramps_is_none(self) -> None:
        project = self.ramps(text("Rampa eğimi en fazla %8 olacaktır.", 18, 20), text("RAMPA DETAYI", 18, 22))
        self.assertFalse(project.of("rampa"))
        self.assertEqual((project.sizes()["engelli_erisimi"].amount, project.sizes()["engelli_erisimi"].bound), (0, AT_LEAST))
        self.assertEqual(self.counted(self.ramps(text("ENGELLİ PLATFORMU", 8, 3)), "engelli_erisimi"), [1])


class Needs(unittest.TestCase):
    """The parking places and the shelter a building is asked for."""

    def project(self, *homes: tuple[str, float, int, int], storeys: int = 1, **sizes: float) -> Project:
        """``homes`` are a storey's: the name, the gross area, its rooms and the bedrooms among them."""
        project = Project(facts={"Kullanım": "Konut"})
        project.items.append(Item("P1", "proje", "Proje", values={n: Value(v) for n, v in sizes.items()}))
        own = []
        for name, gross, rooms, beds in homes:
            flat = name == "Daire"
            values = {"daire_brut_alani": Value(gross), "oda_sayisi": Value(rooms), "yatak_odasi_sayisi": Value(beds)} if flat else {"dukkan_brut_alani": Value(gross)}
            own.append(SimpleNamespace(of=None, keeper=False, kind="daire" if flat else "dükkân", item=Item("D", "daire" if flat else "dükkân", name, values=values)))
        floor = SimpleNamespace(part=Part("kat", "", (0, 0, 1, 1), [f"{n + 1}. kat" for n in range(storeys)]), homes=own, rooms=[], openings=[])
        add_needs(project, [floor])  # type: ignore[list-item]
        return project

    def need(self, name: str, *homes: tuple[str, float, int, int], storeys: int = 1, **sizes: float) -> float | None:
        found = self.project(*homes, storeys=storeys, **sizes).sizes().get(name)
        return found.amount if found else None

    def test_the_rows_of_the_annex(self) -> None:
        for gross, storeys, places in ((75.0, 3, 1), (75.0, 4, 2), (100.0, 3, 2), (150.0, 3, 3), (200.0, 3, 6)):
            with self.subTest(gross=gross, flats=storeys):
                self.assertEqual(self.need("gereken_otopark", ("Daire", gross, 3, 2), storeys=storeys), places)

    def test_a_flat_near_a_row_s_limit_is_told_by_both(self) -> None:
        flats = self.project(("Daire", 79.8, 3, 2), storeys=6).sizes()
        self.assertEqual((flats["gereken_otopark"].amount, flats["gereken_otopark_ust"].amount), (2, 3))
        self.assertIsNone(self.need("gereken_otopark_ust", ("Daire", 79.4, 3, 2), storeys=6))

    def test_a_shop_by_its_kind(self) -> None:
        # A shop has one place at the least, a market one for each 40 m², an eating house one for each 30 m².
        for name, gross, places in (("DÜKKÂN", 35.0, 1), ("DÜKKÂN", 120.0, 3), ("MARKET", 120.0, 3), ("KAFE", 120.0, 4)):
            with self.subTest(name, gross=gross):
                self.assertEqual(self.need("gereken_otopark", (name, gross, 0, 0)), places)

    def test_the_people_of_a_shelter(self) -> None:
        self.assertEqual([persons(n) for n in (0, 1, 2, 3, 5)], [2, 2, 3, 4, 4])
        sizes = self.project(("Daire", 90.0, 3, 2), ("Daire", 60.0, 2, 1), storeys=6).sizes()
        self.assertEqual((sizes["gereken_siginak_alani"].amount, sizes["gereken_siginak_ust"].amount), (6 * (3 + 2), 6 * (4 + 3)))

    def test_who_needs_no_shelter(self) -> None:
        self.assertEqual(self.need("gereken_siginak_alani", ("Daire", 90.0, 3, 2), storeys=9), 0)
        self.assertEqual(self.need("gereken_siginak_alani", ("Daire", 90.0, 3, 2), storeys=10), 30)
        mixed = (("Daire", 90.0, 3, 2), ("DÜKKÂN", 40.0, 0, 0))
        self.assertEqual(self.need("gereken_siginak_alani", *mixed, storeys=3, insaat_alani=900.0), 0)
        # Near the area where it begins to be asked for, the ratio's own reckoning decides.
        project = self.project(*mixed, storeys=3, insaat_alani=1600.0)
        self.assertNotIn("gereken_siginak_alani", project.sizes())
        self.assertIn("1500 m²", project.notes[0])


class Ways(unittest.TestCase):
    """What a person on foot and one in a wheelchair meet: a stair's steps, a step across a way, a washroom."""

    def flight(self, *steps: float) -> list[Thing]:
        ys = [0.0]
        for step in steps:
            ys.append(ys[-1] + step)
        return [line("MERDIVEN", 0, y, 1.2, y) for y in ys]

    def test_how_unlike_a_stair_s_treads_are(self) -> None:
        for steps, differ in (([0.28] * 8, 0.0), ([0.28] * 6 + [0.284, 0.28], 0.0), ([0.28] * 6 + [0.30, 0.28], 2.0), ([0.28] * 4 + [0.35], 7.0)):
            with self.subTest(steps):
                self.assertEqual(_uneven(_flights(self.flight(*steps))).amount, differ)
        # The landing between two flights is no step of either.
        self.assertEqual(_uneven(_flights(self.flight(*[0.28] * 5, 1.2, *[0.28] * 5))).amount, 0.0)

    def test_the_steps_across_a_way(self) -> None:
        steps = [((x, 0.0), (x, 1.4)) for x in (4.0, 4.3)]
        met = crossed([(0.0, 0.7), (6.0, 0.7), (6.0, 5.0)], [*steps, ((9.0, 0.0), (9.0, 2.0)), ((5.0, 3.0), (7.0, 3.0))])
        self.assertEqual([(round(far, 2), at) for far, at in sorted(met)], [(4.0, (4.0, 0.7)), (4.3, (4.3, 0.7)), (8.3, (6.0, 3.0))])

    def test_how_much_of_a_door_stays_free(self) -> None:
        # Half of a sliding door of two panels stays shut; a lift's go into the walls beside it.
        door = Opening("n1", "door", 1.6, 0.75, [(0, 0), (0, 0.1), (1.6, 0.1), (1.6, 0)])
        self.assertEqual([(v.amount, v.least) for v in (_clear(door), _clear(door, parts=True))], [(1.6, 0.75), (1.6, 1.45)])
        gap = Opening("n1", "passage", 0.9, None, door.ring)
        self.assertEqual((_clear(gap).amount, _clear(gap).least), (0.9, 0.75))

    def test_a_washroom_for_the_disabled_by_its_name(self) -> None:
        for name, for_them in (("ENGELLİ WC", True), ("ENG. WC", True), ("ÖZÜRLÜ TUVALETİ", True), ("ERİŞİLEBİLİR TUVALET", True), ("BAY WC", False), ("WC", False), ("ENGELLİ OTOPARKI", False)):
            with self.subTest(name):
                self.assertEqual(Room([[(0, 0), (2, 0), (2, 2), (0, 2)]], 4.0, 2.0, [], name, room_kind(name)).accessible, for_them)


class Read(unittest.TestCase):
    def test_a_slope_in_percent(self) -> None:
        for words, slope in (("ÇATI EĞİMİ %45", 45.0), ("% 33,3 EĞİM", 33.3), ("yüzde 8", 8.0), ("12.5 %", 12.5), ("EĞİM 1/3", None)):
            with self.subTest(words):
                self.assertEqual(percent(words), slope)

    def test_what_serves_a_shelter_is_none_of_it(self) -> None:
        for name, kind in (("SIĞINAK", "sığınak"), ("SIĞINAK GİRİŞİ", "kat holü"), ("SIĞINAK HOLÜ", "kat holü"), ("SIĞINAK WC", "tuvalet"), ("SIĞINAK (36 m²)", "sığınak"), ("SIĞINAK MUTFAK NİŞİ", "mutfak")):
            with self.subTest(name):
                self.assertEqual(room_kind(name), kind)


if __name__ == "__main__":
    unittest.main()
