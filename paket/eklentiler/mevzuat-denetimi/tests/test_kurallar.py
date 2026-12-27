"""The audit's own reckoning on made-up projects: how a limit is read from a clause and worked out, how a measure is
held against it, how a document falls into clauses, how a layer's name is judged. ``kentos kek test`` runs these in the
extension's environment; what is read out of a drawing is tried in KentOS's own tests."""

import unittest
from pathlib import Path

import mevzuat_denetimi
from mevzuat_denetimi import layer_names, stages
from mevzuat_denetimi.audit import by_rules, jobs_of, precede
from mevzuat_denetimi.auditor import Verdict
from mevzuat_denetimi.building import counted
from mevzuat_denetimi.documents import RULES, Clause, Document, load_all, parse
from mevzuat_denetimi.expression import Unknown, Wrong, names_in, names_read, work_out
from mevzuat_denetimi.geometry import area, free_way, inside, narrowest
from mevzuat_denetimi.layer_names import better, fault
from mevzuat_denetimi.limits import limits_in, same
from mevzuat_denetimi.project import AT_LEAST, AT_MOST, MEASURES, Item, Layer, Project, Value
from mevzuat_denetimi.rules import ASKED, AT_LEAST_OP, AT_MOST_OP, BETWEEN, BROKEN, KEPT, LACKING, OUTSIDE, REVIEW, Condition, check, matches, metres, settle
from mevzuat_denetimi.vocabulary import number, room_kind, storeys_of, title_kind


def room(name: str, role: str, unit: str, width: float, space: float) -> Item:
    values = {"mahal_dar_kenar": Value(width), "mahal_alani": Value(space)}
    return Item(f"{unit}-{name}", "mahal", name, role=role, storey="Zemin kat", unit=unit, part=0, values=values)


def garden(side: str, metres_: float, bound: str = "") -> Item:
    return Item(side, "cekme", f"{side} bahçe", role=side, part=0, values={"cekme_mesafesi": Value(metres_, bound)})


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


class Limits(unittest.TestCase):
    def test_which_way_a_number_binds(self) -> None:
        for text, value, unit, op in (
            ("Hol genişlikleri 1.20 metreden az olamaz.", 1.2, "m", AT_LEAST_OP),
            ("Çıkmalar en fazla 1,50 m olabilir.", 1.5, "m", AT_MOST_OP),
            ("Asgari 9.00 m2 alan aranır.", 9.0, "m²", AT_LEAST_OP),
            ("Rıht yüksekliği 18 cm’yi aşamaz.", 18.0, "cm", AT_MOST_OP),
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


class Documents(unittest.TestCase):
    def test_a_regulation_falls_into_its_paragraphs(self) -> None:
        found = parse("Bahçe mesafeleri\nMADDE 5 – (1) Ön bahçe en az 5 m’dir.\n(2) Yan bahçe en az 3 m’dir.\nÇıkmalar\nMADDE 6 – (1) Çıkma 1.50 m’yi geçemez.", "yerel")
        self.assertEqual([(c.id, c.title) for c in found], [("5-1", "Bahçe mesafeleri"), ("5-2", "Bahçe mesafeleri"), ("6-1", "Çıkmalar")])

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

    DOCUMENTS = {d.id: d for d in load_all(Path(mevzuat_denetimi.__file__).parent / "belgeler")}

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
