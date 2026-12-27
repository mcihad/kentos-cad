"""An institution's document made into rules on made-up clauses: what a person and a model write is read back as it was
meant, what is wrong is sent back with the right way to write it, two readings are held against each other, and a
clause goes by its rules only when a person approved all of them. The model is a script."""

import tempfile
import unittest
from pathlib import Path
from typing import Any

from kentos import ext
from mevzuat_denetimi import approving, proposing
from mevzuat_denetimi.documents import SHIPPED, Document, add, load, load_all, parse, renew
from mevzuat_denetimi.limits import numbers_in
from mevzuat_denetimi.project import MEASURES
from mevzuat_denetimi.rules import AT_LEAST_OP, BETWEEN, PRESENT
from mevzuat_denetimi.tried import agreed, alike, examples, holds_somewhere, outdone
from mevzuat_denetimi.wording import FLAGS, figure_words, formula, only_words, part, parts, role, rule_words

NOTE = """PLAN NOTLARI
1- Ön bahçe mesafesi en az 5.00 metredir.
2- Yan bahçe mesafesi 4 kata kadar en az 3.00 metredir; 4 kattan sonra her kat için 0.50 metre artırılır.
3- Kapalı çıkmalar 1.20 metreyi geçemez.
4- Zemin etüt raporu onaylanmadan ruhsat düzenlenmez.
"""


def rule(measure: str, limit: float | str, op: str = AT_LEAST_OP, title: str = "Kural", **more: Any) -> dict[str, Any]:
    return {"title": title, "tests": [{"measure": measure, "op": op, "limit": limit}], **more}


SIDE, HIGHER = rule("cekme_mesafesi", 3.0, roles=["yan"]), rule("cekme_mesafesi", "3.00 + 0.50 * (kat_adedi - 4)", roles=["yan"], when="kat_adedi > 4")


def document(text: str, checks: dict[str, Any] | None = None) -> Document:
    out = Document("not", "Plan notu", "Plan notu", "plan", checks=checks or {})
    out.clauses = parse(text, out.id)
    return out


class Words(unittest.TestCase):
    def test_every_kind_of_building_is_read_back_from_its_words(self) -> None:
        for name, (yes, no, _) in FLAGS.items():
            with self.subTest(name):
                self.assertEqual((part(yes), part(no)), (name, f"not {name}"))

    def test_a_condition_as_a_person_writes_it(self) -> None:
        for text, meant in (
            ("4 kattan fazla", "kat_adedi > 4"),
            ("kat adedi 5 ve üzeri, ayrık nizam", "kat_adedi >= 5 and ayrik"),
            ("bina yüksekliği <= 21,50", "bina_yuksekligi <= 21.5"),
            ("parsel alanı 250-600", "parsel_alani >= 250 and parsel_alani <= 600"),
            ("konut, ticaret değil", "konut and not ticaret"),
            ("", ""),
        ):
            with self.subTest(text):
                self.assertEqual(parts(text), meant)
                self.assertEqual(parts(only_words(meant)), meant, "what the form shows is read back as it was")
        for text in ("konut ya da ticaret", "deniz kenarı", "5 metre"):
            with self.subTest(text), self.assertRaises(ValueError):
                parts(text)

    def test_a_limit_as_a_person_writes_it(self) -> None:
        for text, meant in (("3,50", 3.5), ("3.5 m", 3.5), ("%33", 33.0), ("3,00 + 0,50 × (kat adedi − 4)", "3.00 + 0.50 * (kat_adedi - 4)"), ("bina yüksekliği ÷ 2", "bina_yuksekligi / 2")):
            with self.subTest(text):
                self.assertEqual(formula(text), meant)
                self.assertEqual(formula(figure_words(meant)), meant, "what the form shows is read back as it was")
        for text in ("üç", "3 +", "deniz × 2", "konut", "120 cm"):
            with self.subTest(text), self.assertRaises(ValueError):
                formula(text)

    def test_a_kind_is_known_by_its_name(self) -> None:
        self.assertEqual(role("cekme_mesafesi", "Yan ve arka"), ["yan", "arka"])
        self.assertEqual(role("cekme_mesafesi", "hepsi"), [])
        with self.assertRaisesRegex(ValueError, "Türler: ön, yan, arka"):
            role("cekme_mesafesi", "kuzey")

    def test_a_garden_s_name_is_no_number(self) -> None:
        self.assertEqual(numbers_in("Ön bahçe"), set())
        self.assertEqual(numbers_in("on kat"), {10.0})


class Tried(unittest.TestCase):
    def test_a_rule_another_one_leaves_nothing_to_say(self) -> None:
        self.assertEqual(outdone([SIDE, rule("cekme_mesafesi", 4.0, roles=["yan"])]), {0: 1})
        self.assertEqual(outdone([SIDE, HIGHER]), {}, "the one of the higher houses says more only there")
        self.assertEqual(outdone([SIDE, rule("cekme_mesafesi", 5.0, roles=["ön"])]), {}, "another garden's is another rule")

    def test_two_readings_are_held_by_what_they_ask(self) -> None:
        self.assertTrue(alike([SIDE], [SIDE | {"title": "Başka adla"}]))
        self.assertFalse(alike([SIDE], [SIDE, HIGHER]))
        both = [rule("cekme_mesafesi", 3.0, roles=["yan", "arka"])]
        self.assertTrue(alike(both, [SIDE, rule("cekme_mesafesi", 3.0, roles=["arka"])]), "one row or two, it is asked alike")
        self.assertTrue(agreed(SIDE, [SIDE, HIGHER]))
        self.assertFalse(agreed(HIGHER, [SIDE]))

    def test_what_a_worked_out_limit_comes_to(self) -> None:
        self.assertEqual(dict(examples(HIGHER))["8 katlı"], 5.0)
        self.assertNotIn("4 katlı", dict(examples(HIGHER)), "it does not hold there")
        self.assertEqual(examples(SIDE), [])
        self.assertFalse(holds_somewhere(SIDE | {"when": "kat_adedi > 4 and kat_adedi < 3"}))

    def test_the_made_up_buildings_are_of_every_kind(self) -> None:
        for name in FLAGS:
            for when in (name, f"not {name}"):
                with self.subTest(when):
                    self.assertTrue(holds_somewhere(SIDE | {"when": when}), "a rule of such a building would be refused")


class Approved(unittest.TestCase):
    def test_a_clause_goes_by_its_rules_when_all_are_approved(self) -> None:
        known: dict[str, Any] = {"topic": "bahçe", "rules": [dict(SIDE, ok=True), dict(HIGHER)], "second": [dict(SIDE)], "by_hand": "köşe parseller"}
        approving.decided(known)
        self.assertTrue(approving.waits(known))
        self.assertNotIn("conditions", known, "one of them still waits")
        known["rules"][1]["ok"] = True
        approving.decided(known)
        self.assertEqual([c["tests"][0]["limit"] for c in known["conditions"]], [3.0, "3.00 + 0.50 * (kat_adedi - 4)"])
        self.assertNotIn("ok", known["conditions"][0])
        self.assertEqual(known["paper"], {"why": "köşe parseller"}, "what no rule could hold is a person's to look at")
        self.assertNotIn("second", known)
        known["rules"][0].pop("ok")
        approving.decided(known)
        self.assertNotIn("conditions", known, "an approval taken back takes the check away")
        approving.forget(known)
        self.assertEqual(known, {"topic": "bahçe"})

    def test_what_is_asked_of_one_room_is_asked_of_it_together(self) -> None:
        own = {"scope": "daire", "roles": ["yatak odası"], "ok": True}
        joined = approving.joined([rule("mahal_alani", 9.0, title="Alanı", **own), rule("mahal_dar_kenar", 2.5, title="Dar kenarı", **own)])
        self.assertEqual([(c["title"], len(c["tests"])) for c in joined], [("Yatak odası", 2)])

    def test_a_clause_is_left_out_left_to_a_person_and_taken_back(self) -> None:
        known: dict[str, Any] = {"topic": "bahçe", "by_hand": "cephe uzunluğu en çok 30 m"}
        approving.leave_to_person(known)
        self.assertEqual((known["how"], known["why"]), ("belge", "cephe uzunluğu en çok 30 m"))
        approving.take_back(known)
        approving.leave_out(known)
        self.assertTrue(approving.is_left_out(known) and not approving.is_left_to_person(known))
        approving.take_back(known)
        self.assertEqual(known, {"topic": "bahçe", "by_hand": "cephe uzunluğu en çok 30 m"})

    def test_rules_that_cannot_both_be_right_name_each_other(self) -> None:
        text = "NOTLAR\n1- Yan bahçe en az 3.00 metredir.\n2- Yan bahçe kamusal alana komşuysa en az 5.00 metredir.\n"
        two = document(text, {"1": {"rules": [dict(SIDE)]}, "2": {"rules": [rule("cekme_mesafesi", 5.0, roles=["yan"])]}})
        found = approving.against(two)
        self.assertEqual(set(found), {("1", 0), ("2", 0)})
        self.assertIn("en az 5,00 m", found["1", 0])
        two.checks["2"]["how"] = "ilgisiz"
        self.assertEqual(approving.against(two), {}, "a clause left out speaks against nothing")
        again = document(text, {"1": {"rules": [dict(SIDE)]}, "2": {"rules": [rule("cekme_mesafesi", 3.0, roles=["yan"], title="Komşuya uzaklık")]}})
        self.assertEqual(approving.against(again), {}, "a limit written twice is a repeat")

    def test_the_documents_of_the_extension_do_not_contradict_themselves(self) -> None:
        for shipped in load_all(SHIPPED):
            with self.subTest(shipped.id):
                rules = {id: {"rules": [c if "tests" in c else {**c, "tests": [{k: c[k] for k in ("measure", "op", "limit", "high") if k in c}]} for c in known["conditions"]]} for id, known in shipped.checks.items() if known.get("conditions")}
                plain = {id: {"rules": [r for r in known["rules"] if len(r["tests"]) == 1 and not r.get("plan")]} for id, known in rules.items()}
                self.assertEqual(approving.against(Document(**{**vars(shipped), "checks": plain})), {})

    def test_a_rule_written_by_hand(self) -> None:
        clause = document(NOTE).clauses[0]
        (made,) = approving.written(clause, None, title="Yan bahçe.", measure="cekme_mesafesi", roles="yan", op=AT_LEAST_OP, limit="3,00 + 0,50 × (kat adedi − 4)", when="kat adedi > 4, ayrık nizam", doubt="köşe parselde")
        self.assertEqual({k: made[k] for k in ("title", "roles", "when", "doubt")}, {"title": "Yan bahçe", "roles": ["yan"], "when": "kat_adedi > 4 and ayrik", "doubt": "köşe parselde"})
        self.assertEqual(rule_words(made), "bahçe (çekme) mesafesi (yan) en az 3,00 + 0,50 × (kat adedi − 4) m; yalnız kat adedi > 4 ve ayrık nizam; istisna: köşe parselde")
        kept = made | {"plan": "Yan bahçe", "quote": "hükmün sözü"}
        (again,) = approving.written(clause, kept, title="Yan bahçe", measure="cekme_mesafesi", roles="yan", op=AT_LEAST_OP, limit="4")
        self.assertEqual((again["plan"], again["quote"]), ("Yan bahçe", "hükmün sözü"), "what the form does not ask stays")
        for wrong, said in (
            ({"title": " "}, "ad yazın"),
            ({"limit": ""}, "sınırını yazın"),
            ({"limit": "çok"}, "okunamadı"),
            ({"roles": "kuzey"}, "diye bir tür yok"),
            ({"when": "kat adedi > 4, kat adedi < 3"}, "birlikte sağlanmaz"),
            ({"op": BETWEEN, "limit": "3", "high": "2"}, "büyük olmalı"),
        ):
            with self.subTest(wrong), self.assertRaisesRegex(approving.WrongField, said) as found:
                approving.written(clause, None, **{"title": "Ad", "measure": "cekme_mesafesi", "op": AT_LEAST_OP, "limit": "3", **wrong})  # type: ignore[arg-type]
            self.assertEqual(found.exception.field, list(wrong)[-1])
        (there,) = approving.written(None, None, title="Balkon", measure="mahal_alani", roles="balkon", op=PRESENT, scope="daire")
        self.assertNotIn("limit", there["tests"][0])

    def test_a_rule_that_stands_back_for_the_plan_is_one_for_each_garden(self) -> None:
        clause = document("NOTLAR\n1- Planda aksi belirtilmedikçe ön ve yan bahçeler en az 5.00 metredir.\n").clauses[0]
        made = approving.written(clause, None, title="Bahçeler", measure="cekme_mesafesi", roles="ön, yan", op=AT_LEAST_OP, limit="5")
        self.assertEqual([(r["roles"], r["plan"]) for r in made], [(["ön"], "Ön bahçe"), (["yan"], "Yan bahçe")])


class Model:
    """A model that answers with the rows it was given, one answer after another."""

    def __init__(self, *answers: dict[str, Any]) -> None:
        self.answers, self.sent_back, self.asked = list(answers), [], []

    def info(self) -> ext.AgentInfo:
        return ext.AgentInfo("Büro", "Ollama", "küçük model", near=True)

    def ask(self, task: str, *, finish: ext.Tool, **_: Any) -> ext.AgentReply:
        self.asked.append(task)
        while self.answers:
            try:
                return ext.AgentReply(value=finish.run(**self.answers.pop(0)), usage=None)  # type: ignore[arg-type]
            except ext.TryAgain as why:
                self.sent_back.append(str(why))
        raise AssertionError(f"no answer is left; sent back: {self.sent_back}")

    def each(self, items: Any, work: Any, **_: Any) -> Any:
        for item in items:
            yield item, work(item)


def row(ad: str, sinir: float | None, *, olcum: str = "cekme_mesafesi", tur: str = "hepsi", kosul: str = "en_az", **more: Any) -> dict[str, Any]:
    return {"ad": ad, "olcum": olcum, "tur": tur, "kosul": kosul, "sinir": sinir, "alinti": "", **more}


class Read(unittest.TestCase):
    """One clause read by a model."""

    def made(self, clause: int, *answers: dict[str, Any]) -> tuple[dict[str, Any], list[str]]:
        doc, model = document(NOTE), Model(*answers)
        doc.checks = {str(n): {"topic": t, "measures": m} for n, t, m in ((1, "bahçe", ["cekme_mesafesi"]), (2, "bahçe", ["cekme_mesafesi"]), (3, "çıkma", ["cikma_derinligi"]))}
        return proposing.ask(model, doc, doc.clauses[clause - 1]), model.sent_back  # type: ignore[arg-type]

    def test_what_the_clause_says_is_taken(self) -> None:
        made, sent_back = self.made(1, {"kurallar": [row("Ön bahçe mesafesi", 5.0, tur="ön")]})
        self.assertEqual(sent_back, [])
        self.assertEqual([(r["title"], r["roles"], r["tests"][0]["limit"]) for r in made["rules"]], [("Ön bahçe mesafesi", ["ön"], 5.0)])

    def test_what_is_wrong_is_sent_back_with_the_right_way(self) -> None:
        right = {"kurallar": [row("Ön bahçe mesafesi", 5.0, tur="ön")]}
        for wrong, said in (
            (row("Ön bahçe mesafesi", 7.0, tur="ön"), "7 bu hükümde yazmıyor. Hükümdeki sayılar: 5 m"),
            (row("Ön bahçe mesafesi", 5.0, tur="ön", kosul="en_cok"), "bu sınır en_az"),
            (row("Ön bahçe mesafesi", 5.0, tur="kuzey"), "Türler: ön, yan, arka"),
            (row("Ön bahçe mesafesi", None, tur="ön"), "sinir eksik"),
            (row("Ön bahçe mesafesi", 5.0, tur="ön", yalniz=["konut ya da ticaret"]), "ayrı kural yazın"),
            (row("Ön bahçe mesafesi", None, tur="ön", hesap="5.00 if konut else 5.00"), "yapı türüdür"),
        ):
            with self.subTest(said):
                made, sent_back = self.made(1, {"kurallar": [wrong]}, right)
                self.assertIn(said, sent_back[0])
                self.assertEqual(len(made["rules"]), 1)

    def test_a_limit_passed_over_is_spoken_of(self) -> None:
        up = row("Yan bahçe mesafesi, 4 kattan sonra", None, tur="yan", hesap="3.00 + 0.50 * (kat_adedi - 4)", yalniz=["kat_adedi > 4"])
        made, sent_back = self.made(2, {"kurallar": [up]}, {"kurallar": [row("Yan bahçe mesafesi", 3.0, tur="yan", yalniz=["kat_adedi <= 4"]), up]})
        self.assertEqual(sent_back, [], "3.00 is in the worked-out limit already")
        made, sent_back = self.made(2, {"kurallar": [row("Yan bahçe mesafesi", 3.0, tur="yan")]}, {"kurallar": [row("Yan bahçe mesafesi", 3.0, tur="yan"), up]})
        self.assertEqual(len(made["rules"]), 2 if sent_back else 1)

    def test_a_limit_left_to_a_person_is_not_asked_of_again(self) -> None:
        made, sent_back = self.made(3, {"kurallar": [], "elle_bakilacak": "kapalı çıkma en çok 1,20 m"})
        self.assertEqual((sent_back, made["by_hand"]), ([], "kapalı çıkma en çok 1,20 m"))
        made, sent_back = self.made(3, *[{"kurallar": [], "elle_bakilacak": "çıkmalar"}] * 2)
        self.assertIn("kurala girmeyen sınır var", sent_back[0], "what it did not speak of is asked of once")
        self.assertEqual(len(sent_back), 1)

    def test_a_rule_that_changes_nothing_goes_to_the_person(self) -> None:
        useless = {"kurallar": [row("Çıkma", 1.2, olcum="cikma_derinligi", tur="kapalı", kosul="en_cok"), row("Yan çıkma", 1.2, olcum="cikma_derinligi", tur="kapalı yan", kosul="en_cok")]}
        made, sent_back = self.made(3, *[useless] * (proposing.PATIENCE + 1))
        self.assertIn("hiçbir yapıda sonucu değiştirmiyor", sent_back[0])
        self.assertEqual(len(sent_back), proposing.PATIENCE, "its answers are sent back so many times and no more")
        self.assertEqual([r["title"] for r in made["rules"]], ["Çıkma"])
        self.assertIn("Yan çıkma", made["by_hand"])

    def test_no_rule_needs_a_reason(self) -> None:
        made, sent_back = self.made(3, {"kurallar": []}, {"kurallar": [], "neden": "ölçü listede yok"}, {"kurallar": [], "neden": "ölçü listede yok"})
        self.assertIn("neden", sent_back[0])
        self.assertEqual((made["rules"], made["none"]), ([], "Ölçü listede yok"))


class ADocument(unittest.TestCase):
    def setUp(self) -> None:
        held = tempfile.TemporaryDirectory()
        self.addCleanup(held.cleanup)
        self.home = Path(held.name)
        self.file = self.home / "not.txt"
        self.file.write_text(NOTE, encoding="utf-8")
        self.doc = add(self.home / "belgeler", self.file, "Plan notu", "plan")
        self.doc.checks = {"1": {"topic": "bahçe", "measures": ["cekme_mesafesi"]}, "2": {"topic": "bahçe", "measures": ["cekme_mesafesi"]}, "3": {"topic": "çıkma", "measures": ["cikma_derinligi"]}, "4": {"topic": "diğer", "how": "belge", "why": "rapor"}}
        approving.keep(self.doc)

    def test_its_measured_clauses_are_read_twice_and_kept_as_they_come(self) -> None:
        front = {"kurallar": [row("Ön bahçe mesafesi", 5.0, tur="ön")]}
        low = row("Yan bahçe mesafesi, 4 kata kadar", 3.0, tur="yan", yalniz=["kat_adedi <= 4"])
        up = row("Yan bahçe mesafesi, 4 kattan sonra", None, tur="yan", hesap="3.00 + 0.50 * (kat_adedi - 4)", yalniz=["kat_adedi > 4"])
        model = Model(front, front, {"kurallar": [low, up]}, {"kurallar": [low]}, {"kurallar": [low]}, {"kurallar": [low]})

        class Run:
            ai = model

            def progress(self, *_: Any) -> None:
                pass

        with self.assertRaises(AssertionError):
            proposing.propose(Run(), self.doc)
        kept = load(self.doc.folder).checks  # type: ignore[arg-type]
        self.assertEqual(len(kept["1"]["rules"]), 1)
        self.assertNotIn("second", kept["1"], "two readings alike")
        self.assertEqual((len(kept["2"]["rules"]), len(kept["2"]["second"])), (2, 1), "where they part, both are kept")
        self.assertEqual(kept["2"]["model"], "küçük model")
        self.assertNotIn("rules", kept["3"])
        self.assertEqual([c.id for c in proposing.to_ask(load(self.doc.folder))], ["3"], "it goes on where it stopped")  # type: ignore[arg-type]

    def test_a_new_text_keeps_what_is_known_of_the_clauses_that_stayed(self) -> None:
        self.doc.checks["1"] |= {"rules": [dict(SIDE, ok=True)], "conditions": [SIDE]}
        approving.keep(self.doc)
        fresh = self.home / "yeni.txt"
        fresh.write_text(NOTE.replace("1.20 metreyi", "1.00 metreyi").replace("4- Zemin", "4- Bahçe duvarı en çok 2.00 metredir.\n5- Zemin"), encoding="utf-8")
        made, same = renew(self.doc, fresh, "2026-12-01")
        self.assertEqual((made.id, made.name, made.source, made.date, same), (self.doc.id, "Plan notu", "yeni.txt", "2026-12-01", 3))
        self.assertEqual(made.checks["1"]["conditions"], [SIDE])
        self.assertEqual(made.checks["5"]["why"], "rapor", "it is known by its words, not by its number")
        self.assertEqual({c.id for c in made.clauses} - set(made.checks), {"3", "4"}, "the changed one and the new one are to be read")
        self.assertEqual([f.name for f in (self.home / "belgeler").iterdir()], [self.doc.id])
        empty = self.home / "bos.txt"
        empty.write_text("\n", encoding="utf-8")
        with self.assertRaises(ValueError):
            renew(made, empty)
        self.assertEqual(len(load(made.folder).clauses), 5, "a file without a clause changes nothing")  # type: ignore[arg-type]


class Measures(unittest.TestCase):
    def test_a_clause_is_offered_its_subject_s_measures(self) -> None:
        self.assertEqual(proposing.measures_for({"topic": "bahçe"})[0], "cekme_mesafesi")
        named = proposing.measures_for({"topic": "bahçe", "measures": ["cikma_derinligi"]})
        self.assertEqual(named[0], "cikma_derinligi", "what its sorting named comes first")
        self.assertTrue(set(named) <= set(MEASURES))


if __name__ == "__main__":
    unittest.main()
