"""The audit's own reckoning on made-up projects: how a limit is read from a clause and worked out, how a measure is
held against it, how a document falls into clauses, how a layer's name is judged. ``kentos kek test`` runs these in the
extension's environment; what is read out of a drawing is tried in KentOS's own tests."""

import unittest
from pathlib import Path
from unittest import mock

import mevzuat_denetimi
from mevzuat_denetimi import layer_names, marks, report, stages
from mevzuat_denetimi.audit import by_rules, jobs_of, precede
from mevzuat_denetimi.auditor import Verdict
from mevzuat_denetimi.documents import RULES, Clause, Document, load_all, parse
from mevzuat_denetimi.expression import Unknown, Wrong, names_in, names_read, reckoned, work_out
from mevzuat_denetimi.geometry import area, free_way, inside, narrowest
from mevzuat_denetimi.layer_names import better, fault
from mevzuat_denetimi.limits import limits_in, same
from mevzuat_denetimi.project import AT_LEAST, AT_MOST, MEASURES, Item, Layer, Part, Project, Shape, Value
from mevzuat_denetimi.result import Finding, Row, _measures
from mevzuat_denetimi.rules import ASKED, AT_LEAST_OP, AT_MOST_OP, BETWEEN, BROKEN, KEPT, LACKING, OUTSIDE, PRESENT, REVIEW, Condition, check, matches, measured, metres, settle, told_as
from mevzuat_denetimi.section import counted
from mevzuat_denetimi.vocabulary import number, room_kind, storeys_of, title_kind

#: The documents that come with the extension.
SHIPPED = Path(mevzuat_denetimi.__file__).parent / "belgeler"


def room(name: str, role: str, unit: str, width: float, space: float) -> Item:
    values = {"mahal_dar_kenar": Value(width), "mahal_alani": Value(space)}
    return Item(f"{unit}-{name}", "mahal", name, role=role, storey="Zemin kat", unit=unit, part=0, values=values)


def garden(side: str, metres_: float, bound: str = "") -> Item:
    return Item(side, "bahçe", f"{side} bahçe", role=side, part=0, values={"cekme_mesafesi": Value(metres_, bound)})


class Expressions(unittest.TestCase):
    def test_a_limit_that_hangs_on_the_project(self) -> None:
        extra = "3.00 + 0.50 * max(kat_adedi - 4, 0)"
        self.assertEqual(work_out(extra, {"kat_adedi": 4}), 3.0)
        self.assertEqual(work_out(extra, {"kat_adedi": 7}), 4.5)
        self.assertEqual(work_out("1.20 if konut else 1.50", {"konut": False}), 1.5)
        self.assertEqual(names_in(extra), {"kat_adedi"})

    def test_a_value_the_project_does_not_have_is_named(self) -> None:
        with self.assertRaises(Unknown) as why:
            work_out("kat_adedi * 2", {"kat_adedi": None})
        self.assertEqual(str(why.exception), "kat_adedi")
        # The part that is not reached asks for nothing.
        self.assertTrue(work_out("konut or asansor_sayisi > 1", {"konut": True}))

    def test_a_value_that_may_be_missing_has_another_in_its_place(self) -> None:
        line = "known(plan_yan_bahce, 3.00 + 0.50 * (kat_adedi - 4), 3.00) - 1.50"
        self.assertEqual(work_out(line, {"plan_yan_bahce": 5.0, "kat_adedi": 8}), 3.5)
        self.assertEqual(work_out(line, {"kat_adedi": 8}), 3.5)
        self.assertEqual(work_out(line, {}), 1.5)
        with self.assertRaises(Unknown):
            work_out("known(kat_adedi, toplam_kat)", {})
        # Only what the limit really came from is told as its reason.
        self.assertEqual(names_read(line, {"plan_yan_bahce": 5.0, "kat_adedi": 8}), ["plan_yan_bahce"])
        self.assertEqual(names_read(line, {"kat_adedi": 8}), ["kat_adedi"])
        self.assertEqual(names_read("1.30 if konut else taks", {"konut": True, "taks": 0.4}), ["konut"])

    def test_nothing_but_arithmetic_is_read(self) -> None:
        for text in ("__import__('os')", "(1).__class__", "open('x')", "[1, 2]", "9 ** 9 ** 9", "1 +", "1 / 0", "lambda: 1"):
            with self.subTest(text), self.assertRaises(Wrong):
                work_out(text, {})


class Sums(unittest.TestCase):
    """How a limit that was worked out tells where it came from."""

    WIDTH = "6.00 + 0.60 * (kat_adedi - 4) + known(plan_yan_bahce, 3.00 + 0.50 * max(0, kat_adedi - 4)) * yan_bahce_sayisi + 5.00 * yan_yol_sayisi"

    def told(self, text: str | float, **names: float) -> str:
        return reckoned(text, names, lambda name, value: str(value) if name.endswith(("adedi", "sayisi")) else metres(value, ""))

    def test_the_sum_has_what_was_taken_and_nothing_else(self) -> None:
        self.assertEqual(self.told(self.WIDTH, kat_adedi=6, yan_bahce_sayisi=2, yan_yol_sayisi=0), "6,00 + 0,60 × (6 − 4) + (3,00 + 0,50 × (6 − 4)) × 2")
        self.assertEqual(self.told(self.WIDTH, kat_adedi=6, yan_bahce_sayisi=1, yan_yol_sayisi=1, plan_yan_bahce=4.0), "6,00 + 0,60 × (6 − 4) + 4,00 + 5,00")
        self.assertEqual(self.told(self.WIDTH, kat_adedi=4, yan_bahce_sayisi=2, yan_yol_sayisi=0), "6,00 + 3,00 × 2")
        self.assertEqual(self.told("max(3.00, bina_yuksekligi / 2)", bina_yuksekligi=13.5), "13,50 ÷ 2")
        self.assertEqual(self.told("1.50 - (kat_adedi - 2) * (kat_adedi - 1) / (kat_adedi + 1)", kat_adedi=3), "1,50 − (3 − 2) × (3 − 1) ÷ (3 + 1)")

    def test_what_is_no_sum_is_not_told_as_one(self) -> None:
        for text in (3, 3.5, "100 / 12", "1.20 if kat_adedi else 1.50", "plan_yan_bahce", "2 * ceil(kat_adedi / 20)", "max(3.00, plan_yan_bahce)"):
            with self.subTest(text):
                self.assertEqual(self.told(text, kat_adedi=6, plan_yan_bahce=4.0), "")

    def test_it_comes_to_the_limit_it_explains(self) -> None:
        """Every sum of the shipped documents, read back, is the limit; ``tried`` has the buildings they are tried on."""
        limits = {t.limit for d in load_all(SHIPPED) for known in d.checks.values() for raw in known.get("conditions") or [] for t in Condition.of(raw).tests if isinstance(t.limit, str)}
        sums = 0
        for storeys in (2, 4, 5, 9, 12):
            for roads in (0, 1):
                names = dict.fromkeys(set().union(*(names_in(t) for t in limits)), 1.0) | {"kat_adedi": storeys, "plan_kat_adedi": storeys, "bahce_kat_adedi": storeys, "bina_yuksekligi": 62.0 + storeys, "yapi_yuksekligi": 3.0 * storeys, "yan_yol_sayisi": roads, "yan_bahce_sayisi": 2 - roads, "ayrik": True, "plan_yan_bahce": None, "plan_on_bahce": None, "plan_arka_bahce": None, "cikma_cephe_mesafesi": 5.25}
                for text in limits:
                    if said := reckoned(text, names, lambda name, value: metres(value, "")):
                        sums += 1
                        back = said.replace(",", ".").replace("−", "-").replace("×", "*").replace("÷", "/")
                        self.assertAlmostEqual(work_out(f"({back})", {}), work_out(text, names), places=2, msg=f"{text}: {said}")
        self.assertGreater(sums, 100)

    def test_a_finding_tells_its_sum(self) -> None:
        project = Project(items=[Item("P1", "proje", "Proje", values={"parsel_cephesi": Value(12.0), "bina_yuksekligi": Value(30.0, note="kesitten")})])
        clause = Clause("d", "1", text="Hüküm.")
        rule = {"title": "Genişlik", "measure": "parsel_cephesi", "op": AT_LEAST_OP, "limit": "bina_yuksekligi / 2"}
        made = by_rules(project, Document("d", "Belge", "Belge", clauses=[clause], checks={"1": {"conditions": [rule]}}), clause)
        assert made is not None
        self.assertEqual(made.reason, "Genişlik: en az 15,00 m istenir, 12,00 m ölçüldü. Sınırın hesabı: 30,00 ÷ 2 = 15,00 m. Sınırı belirleyen: bina yüksekliği 30,00 m (kesitten).")


class Pictures(unittest.TestCase):
    def test_a_parcel_s_width_is_shown_on_the_whole_parcel(self) -> None:
        parcel = [(0.0, 0.0), (12.0, 0.0), (12.0, 30.0), (0.0, 30.0)]
        project = Project(parts=[Part("vaziyet", "VAZİYET PLANI", (-20.0, -15.0, 60.0, 45.0))])
        item = Item("P1", "proje", "Proje", part=0, shapes=[Shape("line", [(0.0, 0.0), (12.0, 0.0)]), Shape("around", parcel)])
        seen: list[tuple[float, float, float, float]] = []
        doc = mock.Mock(picture=lambda bbox, side: seen.append(bbox))
        with mock.patch.object(marks, "_draw", return_value=b""):
            marks.pictures(doc, project, [marks.Mark(1, item, "12,00 m", shapes=item.shapes)])
        ((x0, y0, x1, y1),) = seen
        self.assertTrue(x0 < 0 and y0 < 0 and x1 > 12 and y1 > 30, seen)


class Limits(unittest.TestCase):
    def test_which_way_a_number_binds(self) -> None:
        for text, value, unit, op in (
            ("Hol genişlikleri 1.20 metreden az olamaz.", 1.2, "m", AT_LEAST_OP),
            ("Çıkmalar en fazla 1,50 m olabilir.", 1.5, "m", AT_MOST_OP),
            ("Asgari 9.00 m2 alan aranır.", 9.0, "m²", AT_LEAST_OP),
            ("Rıht yüksekliği 18 cm’yi aşamaz.", 18.0, "cm", AT_MOST_OP),
            ("Çatılar en fazla % 40 eğimle yapılır.", 40.0, "%", AT_MOST_OP),
            ("Çatı eğimi %33’ü geçemez.", 33.0, "%", AT_MOST_OP),
            ("Eğim en çok yüzde 8 olur.", 8.0, "%", AT_MOST_OP),
        ):
            with self.subTest(text):
                found = limits_in(text)
                self.assertEqual([(x.value, x.unit, x.op) for x in found], [(value, unit, op)])

    def test_the_same_limit_in_another_unit(self) -> None:
        limit = limits_in("Basamak genişliği 27 cm’den az olamaz.")[0]
        self.assertTrue(same(limit, 0.27, "m"))
        self.assertFalse(same(limit, 0.28, "m"))


class Shapes(unittest.TestCase):
    CORNER = [(0.0, 0.0), (6.0, 0.0), (6.0, 1.2), (1.05, 1.2), (1.05, 5.0), (0.0, 5.0)]

    def test_area_and_inside(self) -> None:
        self.assertAlmostEqual(area(self.CORNER), 6 * 1.2 + 1.05 * 3.8)
        self.assertTrue(inside(self.CORNER, (0.5, 4.0)))
        self.assertFalse(inside(self.CORNER, (3.0, 3.0)))

    def test_a_hall_is_as_wide_as_its_narrowest_part(self) -> None:
        found = narrowest([self.CORNER])
        assert found is not None
        self.assertAlmostEqual(found[0], 1.05)

    def test_a_niche_does_not_make_a_hall_narrow(self) -> None:
        niche = [(0.0, 0.0), (5.0, 0.0), (5.0, 1.5), (3.0, 1.5), (3.0, 1.8), (2.6, 1.8), (2.6, 1.5), (0.0, 1.5)]
        found = narrowest([niche])
        assert found is not None
        self.assertAlmostEqual(found[0], 1.5)

    def test_the_way_to_the_wall_goes_through_what_is_open(self) -> None:
        stair, passage, hall = ([(0.0, a), (2.4, a), (2.4, b), (0.0, b)] for a, b in ((4.0, 8.0), (3.9, 4.0), (2.6, 3.9)))
        self.assertAlmostEqual(free_way((1.2, 5.0), (0.0, -1.0), [stair, passage, hall]), 2.4)
        self.assertAlmostEqual(free_way((1.2, 5.0), (0.0, -1.0), [stair, hall]), 1.0, msg="a wall stands between them")


class Rules(unittest.TestCase):
    def state(self, project: Project, **raw: object) -> str:
        return settle(check(project, Condition.of({"title": "Kural", **raw})))

    def test_every_one_of_them_keeps_it(self) -> None:
        project = Project(items=[garden("yan", 3.0), garden("yan", 2.6), garden("arka", 7.0)])
        side = {"measure": "cekme_mesafesi", "op": AT_LEAST_OP, "roles": ["yan"]}
        self.assertEqual(self.state(project, **side, limit=2.5), KEPT)
        self.assertEqual(self.state(project, **side, limit=3.0), BROKEN)
        self.assertEqual(self.state(project, **{**side, "roles": ["ön"]}, limit=3.0), LACKING)

    def test_what_is_not_sure_is_for_a_person(self) -> None:
        side = {"measure": "cekme_mesafesi", "op": AT_LEAST_OP, "limit": 3.0}
        # At most 3,20 m is there: whether 3,00 m is, is not known. At most 2,60 m surely is not enough.
        self.assertEqual(self.state(Project(items=[garden("yan", 3.2, AT_MOST)]), **side), REVIEW)
        self.assertEqual(self.state(Project(items=[garden("yan", 2.6, AT_MOST)]), **side), BROKEN)
        self.assertEqual(self.state(Project(items=[garden("yan", 2.6, AT_LEAST)]), **side), REVIEW)
        self.assertEqual(self.state(Project(items=[garden("yan", 2.6)]), **side, doubt="komşu bitişikse aranmaz"), REVIEW)

    def test_the_plan_goes_before_the_regulation(self) -> None:
        project = Project(items=[garden("yan", 3.2)], facts={"Yan bahçe": "4.00 m"})
        side = {"measure": "cekme_mesafesi", "op": AT_LEAST_OP, "limit": 3.0, "plan": "Yan bahçe"}
        found = check(project, Condition.of({"title": "Yan bahçe", **side}))
        self.assertEqual([(o.state, o.limit, o.by_plan) for o in found], [(BROKEN, 4.0, True)])

    def test_one_room_of_a_flat_is_enough(self) -> None:
        bedroom = {"tests": [{"measure": "mahal_dar_kenar", "op": AT_LEAST_OP, "limit": 2.5}, {"measure": "mahal_alani", "op": AT_LEAST_OP, "limit": 9.0}], "roles": ["yatak odası"], "scope": "daire"}
        flat = [room("Yatak odası 1", "yatak odası", "Daire 1", 3.0, 12.0), room("Yatak odası 2", "yatak odası", "Daire 1", 2.4, 8.4)]
        self.assertEqual(self.state(Project(items=flat), **bedroom), KEPT)
        small = [room("Yatak odası", "yatak odası", "Daire 2", 2.4, 8.4)]
        found = check(Project(items=flat + small), Condition.of({"title": "Yatak odası", **bedroom}))
        self.assertEqual({o.item.unit for o in found if o.state == BROKEN and o.item}, {"Daire 2"})

    def test_an_exception_no_drawing_shows_leaves_a_breach_open(self) -> None:
        # Whatever the rule holds for: each room, one of a flat's, one of the building's.
        small = [room("Yatak odası", "yatak odası", "Daire 1", 2.4, 8.4)]
        for scope in ("her", "daire", "bina"):
            rule = {"measure": "mahal_dar_kenar", "op": AT_LEAST_OP, "limit": 2.5, "roles": ["yatak odası"], "scope": scope}
            with self.subTest(scope):
                self.assertEqual(self.state(Project(items=small), **rule), BROKEN)
                self.assertEqual(self.state(Project(items=small), **rule, doubt="idareye sorun"), REVIEW)

    def test_a_rule_of_another_kind_of_building_does_not_bind(self) -> None:
        side = {"measure": "cekme_mesafesi", "op": AT_LEAST_OP, "limit": 5.0, "when": "umumi"}
        self.assertEqual(self.state(Project(items=[garden("yan", 3.0)], facts={"Kullanım": "Konut"}), **side), OUTSIDE)
        self.assertEqual(self.state(Project(items=[garden("yan", 3.0)]), **side), LACKING)

    def test_between_two_limits(self) -> None:
        step = Item("m", "merdiven", "Merdiven", part=0, values={"basamak_formulu": Value(58.4)})
        rule = {"measure": "basamak_formulu", "op": BETWEEN, "limit": 60.0, "high": 64.0}
        self.assertEqual(self.state(Project(items=[step]), **rule), BROKEN)
        step.values["basamak_formulu"] = Value(62.0)
        self.assertEqual(self.state(Project(items=[step]), **rule), KEPT)

    def test_storeys_for_the_gardens_are_counted_by_their_height(self) -> None:
        # Five storeys of 3,60 m count as six; a rest of just 2,50 m is not one yet (PAİY 23/1-d).
        self.assertEqual([counted(h).amount for h in (18.0, 12.9, 14.5, 14.55, 27.9)], [6, 4, 4, 5, 9])

    def test_a_projection_is_spoken_of_by_its_kind_and_its_garden(self) -> None:
        balcony = Item("c", "çıkma", "Balkon", role="açık", side="yan")
        self.assertTrue(all(matches(balcony, [r]) for r in ("açık", "yan", "açık yan", "Açık Yan")))
        self.assertFalse(any(matches(balcony, [r]) for r in ("kapalı", "ön", "kapalı yan")))

    def test_a_clause_is_kept_only_when_all_of_it_was_judged(self) -> None:
        project = Project(items=[garden("yan", 3.4)])
        side = {"title": "Bahçe", "measure": "cekme_mesafesi", "op": AT_LEAST_OP, "limit": 3.0}
        found = [o for role in ("yan", "arka") for o in check(project, Condition.of({**side, "roles": [role]}))]
        self.assertEqual(settle(found), LACKING)

    def test_numbers_are_written_the_turkish_way(self) -> None:
        self.assertEqual((metres(1234.5, "m²"), metres(2.6, "m")), ("1.234,50 m²", "2,60 m"))
        self.assertEqual((metres(8.3, "%"), metres(40.0, "%")), ("%8,3", "%40"))
        self.assertEqual([told_as(n, 0.0) for n in ("otopark_sayisi", "siginak_alani", "cekme_mesafesi")], ["yok", "yok", "0,00 m"])

    def test_what_is_not_there_has_no_measure(self) -> None:
        dark = Item("M1", "mahal", "WC", role="tuvalet", values={"mahal_penceresi": Value(0.0)})
        found = check(Project(items=[dark]), Condition.of({"title": "Pencere", "measure": "mahal_penceresi", "op": PRESENT, "limit": 1}))
        self.assertEqual([(o.state, measured(o)) for o in found], [(BROKEN, "yok")])

    def said(self, sizes: dict[str, float], **raw: object) -> str:
        document = Document("ek", "Ek belge", "Ek", kind="yonetmelik", clauses=[Clause("ek", "1", text="Hüküm.")])
        document.checks["1"] = {"conditions": [{"title": "Kural", **raw}]}
        made = by_rules(Project(items=[Item("P1", "proje", "Proje", values={n: Value(v) for n, v in sizes.items()})]), document, document.clauses[0])
        assert made is not None
        return made.reason

    def test_what_is_counted_is_told_as_found_not_as_measured(self) -> None:
        self.assertEqual(self.said({"otopark_sayisi": 5}, measure="otopark_sayisi", op=AT_LEAST_OP, limit=9), "Kural: en az 9 istenir, 5 bulundu.")
        self.assertEqual(self.said({"otopark_sayisi": 0}, measure="otopark_sayisi", op=AT_LEAST_OP, limit=9), "Kural: en az 9 istenir, bulunamadı.")
        self.assertEqual(self.said({"on_bahce_otopark": 2}, measure="on_bahce_otopark", op=AT_MOST_OP, limit=0), "Kural: olmamalı, 2 bulundu.")
        self.assertEqual(self.said({"engelli_erisimi": 0}, measure="engelli_erisimi", op=PRESENT, limit=1), "Kural: bulunamadı.")
        because = self.said({"siginak_alani": 20.0, "gereken_siginak_alani": 36.0}, measure="siginak_alani", op=AT_LEAST_OP, limit="gereken_siginak_alani")
        self.assertEqual(because, "Kural: en az 36,00 m² istenir, 20,00 m² ölçüldü. Sınırı belirleyen: gereken sığınak alanı 36,00 m².")


class Documents(unittest.TestCase):
    def test_a_regulation_falls_into_its_paragraphs(self) -> None:
        found = parse("Bahçe mesafeleri\nMADDE 5 – (1) Ön bahçe en az 5 m’dir.\n(2) Yan bahçe en az 3 m’dir.\nÇıkmalar\nMADDE 6 – (1) Çıkma 1.50 m’yi geçemez.", "yerel")
        self.assertEqual([(c.id, c.title) for c in found], [("5-1", "Bahçe mesafeleri"), ("5-2", "Bahçe mesafeleri"), ("6-1", "Çıkmalar")])

    def test_a_heading_after_an_amendment_s_note_is_its_own(self) -> None:
        text = "Kapsam\nMADDE 5 – (1) Ön bahçe en az 5 m’dir (yola bakan cephede.)\n(2) (Mülga: RG-1/1/2020-30999)\nÇıkmalar\nMADDE 6 – (1) Çıkma 1.50 m’yi geçemez."
        self.assertEqual([(c.id, c.title) for c in parse(text, "yonetmelik")][-1], ("6-1", "Çıkmalar"))

    def test_a_plan_note_falls_into_its_numbers(self) -> None:
        found = parse("PLAN NOTLARI\n1- Yan bahçe 4.00 m’den az olamaz.\n2.1. Kapıcı dairesi zorunludur.\n", "plan")
        self.assertEqual([c.id for c in found], ["1", "2.1"])

    def test_nothing_that_may_ask_is_left_unseen(self) -> None:
        for text in ("Cephe renkleri belediyesince onaylanır.", "Yağmur suyu toplama sarnıcı yapılacaktır.", "Kapalı çıkma yapılamaz.", "Mevcut ağaçlara uyulur."):
            with self.subTest(text):
                self.assertTrue(stages.asks(text))
        self.assertFalse(stages.asks("Merkez Mahallesi, 1/1000 ölçekli plan"))


class Shipped(unittest.TestCase):
    """The documents that come with the extension, and which of two goes first."""

    DOCUMENTS = {d.id: d for d in load_all(SHIPPED)}

    def test_every_ready_check_stands_on_its_clause(self) -> None:
        subjects = {t.id for t in stages.TOPICS}
        names = {*MEASURES, *ASKED, "oda_sayisi"}
        for document in self.DOCUMENTS.values():
            for id, known in document.checks.items():
                with self.subTest(f"{document.id} {id}"):
                    clause = document.clause(id)
                    assert clause is not None
                    words = " ".join(clause.plain.split())
                    self.assertIn(known["topic"], subjects)
                    self.assertLessEqual(set(known.get("measures", [])), set(MEASURES))
                    for raw in known.get("conditions", []):
                        condition = Condition.of(raw)
                        self.assertIn(" ".join(condition.quote.split()), words)
                        self.assertTrue(condition.quote, "a limit says where it was read")
                        for text in (condition.when, condition.needed, condition.spare, *(x for t in condition.tests for x in (t.limit, t.high or 0))):
                            self.assertLessEqual(names_in(text or 0), names)
                        self.assertLessEqual({t.measure for t in condition.tests}, set(MEASURES))

    def test_a_paper_is_asked_for_beside_what_was_measured(self) -> None:
        def asked(area_: float) -> tuple[set[str], set[str]]:
            shelter = Item("P1", "proje", "Proje", values={"siginak_alani": Value(area_), "gereken_siginak_alani": Value(30.0)})
            jobs, papers = jobs_of(Project(items=[shelter]), [self.DOCUMENTS["siginak"]], stages.WHOLE, "kural")
            return {j.clause.id for j in jobs}, {p.clause.id for p in papers}

        jobs, papers = asked(36.0)
        self.assertLessEqual({"7", "8-a", "8-c"}, jobs)
        self.assertLessEqual({"8-b", "8-c", "14"}, papers, "one part of 8/c is measured, the other looked at")
        # Without a shelter there is no wall and no door to look at, but its place in the other projects is asked for.
        self.assertEqual({"8-b", "8-c", "14"} & asked(0.0)[1], {"14"})

    def test_the_annex_s_row_is_shown_with_the_clause_it_belongs_to(self) -> None:
        parking = self.DOCUMENTS["otopark"]
        clause = parking.clause("8-1")
        assert clause is not None
        self.assertTrue(any(line.startswith("Ek-1") for line in parking.text(clause).split("\n")))

    def test_a_municipality_s_regulation_binds_in_its_own_place(self) -> None:
        self.assertEqual({d.id: d.place for d in self.DOCUMENTS.values() if d.place}, {"sivas": "Sivas"})
        self.assertTrue(all(d.kind == "yerel" for d in self.DOCUMENTS.values() if d.place))

    def judged(self, project: Project, *found: Verdict) -> list[tuple[str, int]]:
        precede(project, list(found))
        return [(v.state, len(v.outcomes)) for v in found]

    def limit(self, project: Project, kind: str, limit: float, by: str = "kural") -> Verdict:
        document = Document("ek", "Ek belge", "Ek", kind=kind, clauses=[Clause("ek", "1", text=f"Yan bahçe en az {limit} metredir.")])
        document.checks["1"] = {"conditions": [{"title": "Yan bahçe", "measure": "cekme_mesafesi", "roles": ["yan"], "op": AT_LEAST_OP, "limit": limit}]}
        made = by_rules(project, document, document.clauses[0])
        assert made is not None
        made.by = by
        return made

    def general(self, project: Project, document: str = "paiy", clause: str = "23-1-b") -> Verdict:
        shipped = self.DOCUMENTS[document]
        found = shipped.clause(clause)
        assert found is not None
        made = by_rules(project, shipped, found)
        assert made is not None
        return made

    def test_a_fault_is_told_once_by_the_limit_that_binds(self) -> None:
        project = Project(items=[garden("yan", 2.6)])
        stricter = self.judged(project, self.limit(project, "yerel", 3.5), low := self.general(project))
        self.assertEqual(stricter, [(BROKEN, 1), (OUTSIDE, 0)])
        self.assertIn("Ek, madde 1", low.reason)
        looser = self.judged(project, self.limit(project, "plan", 2.0), self.general(project))
        self.assertEqual(looser, [(KEPT, 1), (OUTSIDE, 0)])
        # What the general one finds kept is not told beside the limit that binds either.
        wide = Project(items=[garden("yan", 3.2)])
        self.assertEqual(self.judged(wide, self.limit(wide, "yerel", 3.5), self.general(wide)), [(BROKEN, 1), (OUTSIDE, 0)])

    def test_an_institution_s_own_rule_goes_before_its_regulation(self) -> None:
        project = Project(items=[garden("yan", 3.2)])
        own, local = self.limit(project, "yerel", 3.5), self.limit(project, "yerel", 3.0)
        own.document.id = RULES
        self.assertEqual(self.judged(project, own, local), [(BROKEN, 1), (OUTSIDE, 0)])

    def test_what_a_model_added_to_a_ready_check_does_not_hide_a_fault(self) -> None:
        project = Project(items=[garden("yan", 2.6)])
        high = self.limit(project, "yerel", 3.0, by="kural+model")
        high.outcomes[0].state, high.outcomes[0].read = REVIEW, True
        self.assertEqual(self.judged(project, high, self.general(project))[1], (BROKEN, 1))

    def test_the_same_demand_on_paper_is_listed_once(self) -> None:
        used = [self.DOCUMENTS["sivas"], self.DOCUMENTS["paiy"]]
        both, alone = ({(p.document.id, p.clause.id) for p in jobs_of(Project(), documents, stages.WHOLE, "kural")[1]} for documents in (used, used[1:]))
        self.assertIn(("paiy", "43-1"), alone)
        self.assertIn(("sivas", "43-1"), both)
        self.assertNotIn(("paiy", "43-1"), both)
        # The two articles 40/6 ask for different things: each is told.
        self.assertLessEqual({("sivas", "40-6"), ("paiy", "40-6")}, both)

    def test_what_a_model_alone_read_clears_no_breach(self) -> None:
        project = Project(items=[garden("yan", 2.6)])
        found = self.judged(project, self.limit(project, "yerel", 2.0, by="model"), low := self.general(project))
        self.assertEqual(found, [(KEPT, 1), (REVIEW, 1)])
        self.assertIn("doğrulayın", low.outcomes[0].note)

    def test_no_municipality_goes_before_another_regulation(self) -> None:
        project = Project(items=[garden("yan", 2.6)])
        national = self.limit(project, "yonetmelik", 3.0)
        self.assertEqual(self.judged(project, self.limit(project, "yerel", 2.0), national), [(KEPT, 1), (BROKEN, 1)])


class Reckoned(unittest.TestCase):
    """The clauses whose limits hang on the building: on its parcel, on who looks after it, on its shops."""

    #: A room by which one knows that a floor plan was read.
    HALL = Item("M9", "mahal", "HOL", role="kat holü")

    def judged(self, clause: str, *things: Item, document: str = "paiy", facts: dict[str, str] | None = None, **sizes: float) -> list[tuple[str, float | None]]:
        """What each place comes to under the clause and the limit it is held to; without what does not apply."""
        shipped = Shipped.DOCUMENTS[document]
        found = shipped.clause(clause)
        assert found is not None
        own = [Item("P1", "proje", "Proje", values={n: Value(v) for n, v in sizes.items()})] if sizes else []
        made = by_rules(Project(items=[*own, *things], facts=facts or {}), shipped, found)
        assert made is not None
        return [(o.state, None if o.limit is None else round(o.limit, 3)) for o in made.outcomes if o.state != OUTSIDE]

    def asked(self, clause: str, storeys: int, use: str = "Konut", order: str = "Ayrık", document: str = "paiy", gardens: int = 2, roads: int = 0, **plan: str) -> float | None:
        """How wide or deep the parcel of such a building has to be; the plan's own values by their names."""
        said = {"Kullanım": use, "Yapı nizamı": order} | {name.replace("_", " "): value for name, value in plan.items()}
        found = self.judged(clause, document=document, facts=said, kat_adedi=storeys, parsel_cephesi=99.0, parsel_derinligi=99.0, yan_bahce_sayisi=gardens, yan_yol_sayisi=roads)
        self.assertLessEqual(len(found), 1, "one rule at a time holds for a building")
        return found[0][1] if found else None

    def test_how_wide_a_parcel_has_to_be(self) -> None:
        # 6/2: what the building needs, and the gardens beside it; those widen by half a metre a storey over the fourth.
        for storeys, general, local in ((1, 12.0, 12.0), (4, 12.0, 12.0), (5, 13.6, 16.0), (6, 15.2, 17.0), (9, 20.0, 20.0), (10, 24.0, 24.0), (12, 26.0, 26.0)):
            with self.subTest(storeys=storeys):
                self.assertEqual((self.asked("6-2", storeys), self.asked("6-2", storeys, document="sivas")), (general, local))
        self.assertEqual(self.asked("6-2", 4, order="Bitişik", gardens=0), 6.0)
        self.assertEqual(self.asked("6-2", 4, order="Blok", gardens=1), 9.0, "at the end of a block one garden")
        self.assertEqual(self.asked("6-2", 4, gardens=1), 12.0, "a free standing house owes both, built against a neighbour or not")
        self.assertEqual(self.asked("6-2", 4, gardens=1, roads=1), 14.0, "along a second road the front garden's depth (6/2-e)")
        self.assertEqual(self.asked("6-2", 4, gardens=1, roads=1, Ön_bahçe="3.00", Yan_bahçe="4.00"), 13.0)
        self.assertEqual(self.asked("6-2", 4, Kat_adedi="6"), 15.2, "by the storeys the plan allows, not the ones drawn")
        self.assertEqual(self.asked("6-2", 1, "Ticaret"), 11.0)
        self.assertEqual(self.asked("6-2", 1, "Konut ve ticaret"), 12.0)

    def test_how_deep_a_parcel_has_to_be(self) -> None:
        self.assertEqual((self.asked("6-3", 4), self.asked("6-3", 4, Ön_bahçe="3.00")), (18.0, 16.0))
        self.assertEqual(self.asked("6-3", 4, order="Bitişik", gardens=0), 13.0)
        self.assertEqual((self.asked("6-3", 1, "Ticaret"), self.asked("6-3", 3, "Küçük sanayi")), (10.0, 11.0))

    def test_a_parcel_by_what_stands_on_it(self) -> None:
        for use, wide, deep in (("Sanayi", 30.0, 30.0), ("Akaryakıt istasyonu", 40.0, 40.0), ("Konut dışı kentsel çalışma", 40.0, 40.0), ("İlkokul", None, None)):
            with self.subTest(use):
                self.assertEqual((self.asked("6-2", 2, use), self.asked("6-3", 2, use)), (wide, deep))
        self.assertEqual(self.judged("6-4", facts={"Kullanım": "Konut dışı kentsel çalışma"}, parsel_alani=1500.0), [(REVIEW, 2000.0)])
        self.assertEqual(self.judged("6-4", facts={"Kullanım": "Konut"}, parsel_alani=500.0), [])

    def test_a_small_parcel_is_looked_at(self) -> None:
        # Between built neighbours it may stay as it is (8/4): no drawing shows that.
        small = {"kat_adedi": 3, "parsel_cephesi": 10.0, "yan_bahce_sayisi": 2, "yan_yol_sayisi": 0}
        self.assertEqual(self.judged("6-2", facts={"Kullanım": "Konut", "Yapı nizamı": "Ayrık"}, **small), [(REVIEW, 12.0)])
        self.assertEqual([state for state, _ in self.judged("6-2", **small)], [LACKING] * 7, "its use is not told")

    def test_who_looks_after_the_building(self) -> None:
        for flats, asked in ((40, []), (41, [(REVIEW, 1)]), (60, [(REVIEW, 1)]), (61, [(BROKEN, 1)]), (150, [(BROKEN, 1)]), (151, [(BROKEN, 2)]), (301, [(BROKEN, 3)])):
            with self.subTest(flats=flats):
                self.assertEqual(self.judged("44-1", facts={"Kullanım": "Konut"}, konut_sayisi=flats, kapici_dairesi_sayisi=0), asked)
        self.assertEqual(self.judged("44-1", facts={"Kullanım": "Konut"}, konut_sayisi=160, kapici_dairesi_sayisi=2), [(KEPT, 2)])
        offices = {"konut_sayisi": 0, "kapici_dairesi_sayisi": 0, "bekci_odasi_sayisi": 0}
        self.assertEqual(self.judged("44-1", facts={"Kullanım": "İşyeri ve büro (ticaret)"}, insaat_alani=2400.0, **offices), [(BROKEN, 1)])
        self.assertEqual(self.judged("44-1", facts={"Kullanım": "Ticaret"}, insaat_alani=1900.0, **offices), [])

    def test_a_shop_s_washrooms(self) -> None:
        def shop(area_: float, wcs: int) -> Item:
            return Item("T1", "dükkân", "DÜKKÂN", role="dükkân", values={"dukkan_brut_alani": Value(area_), "dukkan_tuvalet_sayisi": Value(wcs)})

        def judged(area_: float, wcs: int, use: str = "Ticaret") -> list[tuple[str, float | None]]:
            return self.judged("29-9", shop(area_, wcs), self.HALL, document="sivas", facts={"Kullanım": use})

        # The other two rules of the clause are of the shop's own room, which the plan shows none of.
        self.assertEqual([judged(*s) for s in ((12.0, 0), (40.0, 0), (40.0, 1), (200.0, 1), (200.0, 2))], [[(REVIEW, 1)], [(BROKEN, 1)], [(KEPT, 1)], [(BROKEN, 2)], [(KEPT, 2)]])
        self.assertEqual(judged(40.0, 0, "Pasaj (ticaret)"), [])

    def test_what_is_there_without_its_measure_is_not_told_as_absent(self) -> None:
        stair = Item("S1", "merdiven", "Merdiven", role="ortak merdiven", values={"merdiven_kol_genisligi": Value(1.5)})
        def landings(*things: Item, storeys: int = 1) -> set[str]:
            return {state for state, _ in self.judged("41-4", *things, document="bykhy", facts={"Kullanım": "Ticaret"}, toplam_kat=storeys)}

        self.assertEqual(landings(self.HALL, stair), {LACKING}, "its landings could not be read")
        self.assertEqual(landings(self.HALL), set(), "a shop on the ground has none")
        self.assertEqual(landings(self.HALL, storeys=3), {LACKING}, "somewhere there is one")
        # What shows a thing may be missing itself: a plan for a stair, a section for an eave, the site plan for a booth.
        storey = Item("Z1", "kat", "Zemin kat", values={"kat_yuksekligi": Value(3.0)})
        self.assertEqual(landings(), {LACKING})
        self.assertEqual((self.judged("42-1"), self.judged("42-1", storey)), ([(LACKING, 1.0)], []))
        self.assertEqual(({s for s, _ in self.judged("44-4", self.HALL)}, self.judged("44-4", self.HALL, garden("yan", 3.0))), ({LACKING}, []))

    def test_a_shop_that_opens_to_a_passage(self) -> None:
        def ways(**sizes: float) -> list[tuple[str, float | None]]:
            shop = Item("T1", "dükkân", "DÜKKÂN", role="dükkân", values={n: Value(v) for n, v in sizes.items()})
            return self.judged("32-8", shop, self.HALL, document="bykhy")

        self.assertEqual(ways(dis_kapi_sayisi=1, kullanici_sayisi=9, dis_kapiya_uzaklik=27.0), [(BROKEN, 25.0)])
        self.assertEqual(ways(dis_kapi_sayisi=0, kullanici_sayisi=9), [], "it has no door to the street")
        self.assertEqual([state for state, _ in ways(dis_kapi_sayisi=1, kullanici_sayisi=9)], [LACKING], "its way out could not be walked")

    def test_a_shop_is_no_home(self) -> None:
        shop = [Item(f"M{n}", "mahal", name, role=role, values={"mahal_alani": Value(20.0), "mahal_dar_kenar": Value(3.0), "mahal_penceresi": Value(1.0)}) for n, (name, role) in enumerate((("DÜKKÂN 1", "dükkân"), ("WC", "tuvalet")))]
        for clause in ("29-1", "29-3", "32-1"):
            with self.subTest(clause):
                self.assertEqual(self.judged(clause, *shop, facts={"Kullanım": "Ticaret"}), [], "nobody lives there")
        self.assertEqual([state for state, _ in self.judged("29-3", *shop, facts={"Kullanım": "Konut"})], [LACKING], "a home has a hall")
        # Under flats a shop is asked for no bedroom either.
        flat = [Item(f"D{n}", "mahal", role, role=role, unit="Daire 1", home="k1-0", values={"mahal_alani": Value(20.0), "mahal_dar_kenar": Value(3.0)}) for n, role in enumerate(("oturma odası", "yatak odası", "mutfak", "banyo", "tuvalet"))]
        self.assertEqual({state for state, _ in self.judged("29-1", *flat, *shop, facts={"Kullanım": "Konut ve ticaret"})}, {KEPT})

    def test_a_parcel_between_roads_has_no_rear_garden(self) -> None:
        sides = [garden("ön", 5.0), garden("yan", 3.0)]
        for document in ("paiy", "sivas"):
            with self.subTest(document):
                self.assertEqual(self.judged("23-1-c", *sides, document=document, yol_sayisi=2, bina_yuksekligi=6.0), [])
                self.assertEqual(self.judged("23-1-c", *sides, document=document, yol_sayisi=1, bina_yuksekligi=6.0), [(LACKING, 3.0)])
                self.assertEqual(self.judged("23-1-c", document=document, bina_yuksekligi=6.0), [(LACKING, 3.0)], "no site plan")


class Reports(unittest.TestCase):
    """What the report writes of a finding, apart from how the file draws it."""

    LONG = "\n".join(["Otoparklar şöyle düzenlenir:", "a) " + "Birinci hüküm uzundur. " * 30, "b) Kapı en az 2.75 m olur.", "c) " + "Üçüncü hüküm uzundur. " * 30])

    def finding(self, text: str, *quotes: str, rows: tuple[Row, ...] = ()) -> Finding:
        return Finding(BROKEN, "Ek", "madde 1", "Kapı", "Otopark", text, quotes=list(quotes), rows=list(rows))

    def lines(self, text: str, *quotes: str) -> list[str]:
        return ["".join(words for words, _ in line) for line in report.quoted(self.finding(text, *quotes))]

    def test_a_short_clause_is_quoted_whole(self) -> None:
        text = "Kapılar:\na) Kapı en az 2.75 m olur.\nb) Rampa en çok %20 olur."
        self.assertEqual(self.lines(text, "en az 2.75 m"), text.split("\n"))
        self.assertIn([("a) Kapı ", False), ("en az 2.75 m", True), (" olur.", False)], report.quoted(self.finding(text, "en az 2.75 m")))

    def test_of_a_long_clause_the_lines_that_decide_are_quoted(self) -> None:
        self.assertGreater(len(self.LONG), report.LONG_CLAUSE)
        self.assertEqual(self.lines(self.LONG, "en az 2.75 m"), ["Otoparklar şöyle düzenlenir:", "…", "b) Kapı en az 2.75 m olur.", "…"])
        # Nothing of it named: as much of it as fits, from its beginning.
        first = self.lines(self.LONG)
        self.assertEqual((first[0], first[-1]), ("Otoparklar şöyle düzenlenir:", "…"))
        self.assertLess(sum(map(len, first)), report.LONG_CLAUSE)

    def test_things_of_one_kind_are_named_together(self) -> None:
        rows = [Row(BROKEN, name, "", "", "1,20 m", "en az 4,90 m", mark=n) for n, name in enumerate(["Otopark yeri 1", "Otopark yeri 2", "Otopark yeri 3", "Otopark yeri 7", "Kapı"], start=1)]
        self.assertEqual(report.what(rows), "Otopark yeri 1–3, 7, Kapı")
        table = report.places_table(self.finding("Yol.", rows=tuple(rows)))
        self.assertEqual([r[:2] for r in table.rows], [["1, 2, 3, 4", "Otopark yeri 1–3, 7"], ["5", "Kapı"]])

    def test_the_sizes_of_one_subject_s_report(self) -> None:
        sizes = {"parsel_alani": 528.0, "taks": 0.385, "otopark_sayisi": 5, "gereken_otopark": 4, "gereken_otopark_ust": 4, "toplam_kat": 4}
        flat = Item("D1", "daire", "Daire 1", storey="Zemin kat", values={"daire_brut_alani": Value(86.81), "daire_net_alani": Value(75.89), "oda_sayisi": Value(3), "yatak_odasi_sayisi": Value(2)})
        storeys = [Item(f"Z{n}", "kat", f"{n}. kat", values={"kat_yuksekligi": Value(3.0)}) for n in (1, 2, 3)]
        project = Project(items=[Item("P1", "proje", "Proje", values={n: Value(v) for n, v in sizes.items()}), flat, *storeys])
        parking = {title: told for title, told, _ in _measures(project, frozenset({"otopark"}))}
        self.assertEqual({parking[MEASURES[n].title] for n in ("parsel_alani", "otopark_sayisi", "gereken_otopark", "toplam_kat")}, {"528,00 m²", "5", "4"})
        self.assertNotIn(MEASURES["taks"].title, parking)
        self.assertNotIn(MEASURES["gereken_otopark_ust"].title, parking, "the other reading is told only where it differs")
        self.assertEqual(parking["Daire 1, zemin kat (brüt / net alan)"], "86,81 m² / 75,89 m²")
        whole = {title: told for title, told, _ in _measures(project, stages.WHOLE.topics)}
        self.assertEqual((whole["1. kat – 3. kat yüksekliği"], whole[MEASURES["taks"].title]), ("3,00 m", "0,385"))


class Words(unittest.TestCase):
    def test_titles_and_storeys(self) -> None:
        self.assertEqual(title_kind("1. 2. 3. NORMAL KAT PLANI"), "kat")
        self.assertEqual(storeys_of("1. 2. 3. NORMAL KAT PLANI"), ["1. kat", "2. kat", "3. kat"])
        self.assertEqual(storeys_of("1-3. KAT PLANI"), ["1. kat", "2. kat", "3. kat"])
        self.assertEqual(title_kind("A-A KESİTİ"), "kesit")

    def test_rooms_by_their_names(self) -> None:
        self.assertEqual([room_kind(n) for n in ("YATAK ODASI 2", "WC", "SALON")], ["yatak odası", "tuvalet", "oturma odası"])
        self.assertEqual((number("±0.00"), number("+2,80")), (0.0, 2.8))


class Stages(unittest.TestCase):
    def test_zoning_comes_first_and_every_subject_has_a_stage(self) -> None:
        self.assertEqual(stages.STAGES[0].id, "imar")
        self.assertTrue(all(stages.stage_of(t.id).id != "" for t in stages.TOPICS))
        self.assertEqual(len({s.id for s in stages.scopes()}), len(stages.scopes()))
        self.assertEqual(stages.subject("Yan bahçe mesafeleri", ""), "bahçe")


class LayerNames(unittest.TestCase):
    def test_what_is_wrong_with_a_name(self) -> None:
        self.assertIsNone(fault("MM-KOLN-BETONARME"))
        self.assertIsNone(fault("PY-YAPS-AGAC"))
        for name in ("DUVAR", "MM-KOLN", "mm-koln-genel", "MM KOLN GENEL", "MM-KOLN-GENEL-X-Y", "PY-YAPS-AGACLAR"):
            with self.subTest(name):
                found = fault(name)
                self.assertTrue(found and found[1])

    def test_a_name_it_should_have(self) -> None:
        for name, right in (
            ("DUVAR", "MM-DUVA-GENEL"),
            ("Kolon Betonarme", "MM-KOLN-BETONARME"),
            ("BETONARME", "MM-TASI-GENEL"),
            ("MIM-DUVAR", "MM-DUVA-GENEL"),
            ("MM--DUVA", "MM-DUVA-GENEL"),
            ("zemin$0$DUVAR", "MM-DUVA-GENEL"),
            ("MM-DUVR-TUGLA", "MM-DUVA-TUGLA"),
            ("MM-DUVA-COKUZUNBIRMALZEME", "MM-DUVA-COKUZUNBIRMALZE"),
        ):
            with self.subTest(name):
                self.assertEqual(better(Layer(name, count=4)), right)
        for layer in ("KAPI", "PENCERE", "MOBILYA", "Merdiven"):
            with self.subTest(layer):
                made = better(Layer(layer, count=1))
                self.assertTrue(not made or fault(made) is None)

    def test_the_tables_are_the_regulation_s(self) -> None:
        self.assertEqual(layer_names.codes()["items"]["MM"]["KOLN"], "Kolon")


if __name__ == "__main__":
    unittest.main()
