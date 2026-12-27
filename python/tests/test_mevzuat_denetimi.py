"""The regulation audit's extension (paket/eklentiler/mevzuat-denetimi, docs/adr/9522) run as KentOS runs it, on the
sample apartment house whose faults are written down (samples/mevzuat_ornek.py): all of them are found and nothing
else is, its commands do what their buttons say, and what an institution adds takes part. The model is a script; the
pictures are blank but for one, since a plan's picture has its own tests (test_picture.py)."""

from __future__ import annotations

import base64
import builtins
import importlib
import importlib.util
import io
import json
import re
import subprocess
import symtable
import sys
import tempfile
import unittest
from collections import Counter
from collections.abc import Callable
from pathlib import Path
from typing import Any
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
FOLDER = ROOT / "paket" / "eklentiler" / "mevzuat-denetimi"
SAMPLES = ROOT / "samples"
sys.path[:0] = [str(FOLDER / "src"), str(ROOT / "python" / "tests")]

from ext_double import Host  # noqa: E402
from mevzuat_denetimi import layer_names  # noqa: E402
from mevzuat_denetimi.result import Result  # noqa: E402
from mevzuat_denetimi.rules import BROKEN, KEPT, REVIEW  # noqa: E402
from mevzuat_denetimi.store import Store  # noqa: E402

from kentos import ext, ext_ai  # noqa: E402
from kentos.cad import Document  # noqa: E402
from kentos.cad.document import Picture  # noqa: E402


def blank(self: Document, *, bbox: tuple[float, float, float, float], side: int = 1500, **_: Any) -> Picture:
    """A white picture where the plan's would be, with the same size and the same places on it."""
    from PIL import Image

    wide, high = bbox[2] - bbox[0], bbox[3] - bbox[1]
    scale = side / max(wide, high)
    size = (max(1, round(wide * scale)), max(1, round(high * scale)))
    file = io.BytesIO()
    Image.new("L", size, 255).save(file, "PNG")
    return Picture.of(
        {
            "image": {"data": base64.b64encode(file.getvalue()).decode()},
            "width": size[0],
            "height": size[1],
            "bbox": list(bbox),
            "scale": 100.0,
            "pixelsPerUnit": scale,
            "center": [(bbox[0] + bbox[2]) / 2, (bbox[1] + bbox[3]) / 2],
        }
    )


def sample() -> Any:
    """The sample's own list of what it breaks."""
    spec = importlib.util.spec_from_file_location("mevzuat_ornek", SAMPLES / "mevzuat_ornek.py")
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    with mock.patch.object(sys, "path", [str(SAMPLES), *sys.path]):
        spec.loader.exec_module(module)
    return module


def article(text: str) -> tuple[str, str]:
    """“PAİY 23/1-b” and “PAİY madde 23 (1) b” alike: the document's short name, the article with its paragraph where
    it has any (“Sığınak 8/a” has none)."""
    found = re.search(r"(\d+)(?:\s*[/(]\s*(\d+))?", text)
    assert found, text
    return text.split()[0], f"{found[1]}/{found[2] or ''}"


def number(text: str) -> float:
    """The first number of “en az 3,00 m”; what is absent is none."""
    found = re.search(r"\d+(?:,\d+)?", text)
    return float(found[0].replace(",", ".")) if found else 0.0


def broken(result: Result, document: str = "") -> Counter[tuple[str, str, float, float]]:
    """What a document's broken clauses measured and asked, each once whatever its places. Without one, every
    document's but the digital project's, whose rules measure nothing."""
    own = [f for f in result.of(BROKEN) if (f.clause[0] == document if document else f.stage != "dijital")]
    return Counter({(*article(f.article), number(r.measured), number(r.wanted)) for f in own for r in f.rows if r.state == BROKEN})


def faults(*known: list[tuple[str, str, float, float]]) -> Counter[tuple[str, str, float, float]]:
    """The sample's own lists as ``broken`` tells them."""
    return Counter({(*article(a), v, w) for rows in known for a, _, v, w in rows})


class Scripted:
    """The person's own agent as the audit sees it: ``answer`` judges each clause it is asked, through the audit's own
    tools as a model would."""

    def __init__(self, answer: Callable[[str, dict[str, ext.Tool]], Any]) -> None:
        self.answer, self.asked = answer, []
        self.usage = ext_ai.AgentUsage()

    def info(self) -> ext.AgentInfo:
        return ext.AgentInfo("Büro", "Ollama", "küçük model", near=True)

    def check(self) -> ext.AgentCheck:
        return ext.AgentCheck(True, "küçük model yanıt verdi.", seconds=0.4)

    def ask(self, task: str, *, tools: Any = (), finish: ext.Tool, **_: Any) -> ext.AgentReply:
        self.asked.append(task)
        value = self.answer(task, {t.name: t for t in (*tools, finish)})
        self.usage.input += 100
        return ext.AgentReply(value=value, usage=ext_ai.AgentUsage(100, 0, 20))

    def each(self, items: Any, work: Any, **_: Any) -> Any:
        for item in items:
            yield item, work(item)


class Case(unittest.TestCase):
    def setUp(self) -> None:
        self._folder = tempfile.TemporaryDirectory(prefix="mevzuat-")
        self.addCleanup(self._folder.cleanup)
        self.data = Path(self._folder.name) / "veri"
        self.out = Path(self._folder.name)
        light = mock.patch.object(Document, "picture", blank)
        light.start()
        self.addCleanup(light.stop)

    def host(self, drawing: str = "mevzuat-ornek.dwg", agent: Any = None) -> Host:
        return Host(FOLDER, Document.open(SAMPLES / drawing), self.data, agent)

    def result(self, host: Host, scope: str) -> Result:
        store = Store(self.data)
        found = store.result(store.place(host.doc, scope))
        assert found is not None
        return found


class TheSample(Case):
    def test_a_whole_audit_finds_every_fault_and_no_other(self) -> None:
        host, known = self.host(), sample()
        revision = host.doc.revision
        said = host.run("denetle-tam")
        result = self.result(host, "tam")
        self.assertEqual(broken(result), faults(known.KNOWN))
        digital = {f.ref for f in result.of(BROKEN) if f.clause[0].startswith("dijital")}
        self.assertEqual(len(digital), len(known.DIGITAL), digital)
        self.assertIn(f"{len(result.of(BROKEN))} aykırı", str(said.message))
        self.assertEqual(host.doc.revision, revision, "an audit writes nothing into the drawing")

    def test_the_taller_one_breaks_what_is_asked_of_a_taller_house(self) -> None:
        host, known = self.host("mevzuat-ornek-9-kat.dwg"), sample()
        found: Counter[tuple[str, str, float, float]] = Counter()
        for stage in ("yangin", "otopark"):
            host.run(f"denetle-{stage}")
            found += broken(self.result(host, stage))
        # The rear garden's five places stand as they do in the first one.
        self.assertEqual(found, faults(known.TALL, [k for k in known.KNOWN if k[0].startswith("Otopark")]))

    def test_the_one_with_a_basement_a_car_park_and_a_shelter(self) -> None:
        host, known = self.host("mevzuat-ornek-bodrumlu.dwg"), sample()
        host.run("denetle-tam")
        result = self.result(host, "tam")
        self.assertEqual(broken(result), faults(known.INSIDE, known.CELLAR))
        (shelter,) = (f for f in result.of(REVIEW) if f.clause == ("siginak", "8-a"))
        self.assertEqual((shelter.rows[0].measured, shelter.rows[0].wanted), ("35,51 m²", "en az 36,00 m²"))
        self.assertIn("madde 14", shelter.rows[0].note)
        told = {title: value for title, value, _ in result.measures}
        self.assertEqual((told["Otopark yeri sayısı"], told["Kapalı otopark yeri"], told["Bodrumlar dâhil kat adedi"]), ("6", "2", "7"))
        self.assertFalse([n for n in result.notes if "tutmuyor" in n], "what the sheet writes agrees with what it shows")


class TheCommands(Case):
    """The panel's own way: each control's command, one after another on the zoning stage's audit."""

    def setUp(self) -> None:
        super().setUp()
        self.kentos = self.host()
        self.kentos.run("denetle-imar")
        self.panel = self.kentos.panel("denetim")

    def said(self) -> str:
        return " ".join(str(v) for row in self.panel.lists["hukum"] for v in row.values())

    def test_a_ribbon_button_shows_what_it_found(self) -> None:
        self.assertEqual(self.panel.values["kapsam"], "imar")
        self.assertEqual(self.panel.tab, "Sonuçlar")
        rows = self.panel.lists["bulgular"]
        self.assertEqual([(r["Bulgu"], r["Durum"]) for r in rows], [("Yan bahçe mesafesi", "Aykırı")])
        self.assertTrue(rows[0]["bbox"], "a finding pressed shows its place in the drawing")
        self.assertIn("23 (1)", self.said())
        self.assertTrue(self.panel.parts["resim"]["image"], "its marked picture is there")
        places = self.panel.lists["yerler"]
        self.assertEqual((places[0]["Ölçülen"], places[0]["İstenen"]), ("2,60 m", "en az 3,00 m"))
        self.kentos.run("yer-ac", on="denetim", yerler=places[0]["key"])

    def test_the_list_shows_what_is_asked_for(self) -> None:
        self.kentos.run("bulgu-suz", on="denetim", goster="uygun")
        kept = self.panel.lists["bulgular"]
        self.assertTrue(kept and all("Durum" not in r for r in kept))
        self.kentos.run("bulgu-ac", on="denetim", bulgular=kept[-1]["key"])
        self.assertIn("Uygun", self.said())
        self.kentos.run("bulgu-suz", on="denetim", goster="belge")
        self.kentos.run("sonuc-ac", on="denetim")

    def test_a_person_decides_and_the_next_audit_remembers(self) -> None:
        key = self.panel.lists["bulgular"][0]["key"]
        self.kentos.run("karar-ver", on="denetim", bulgular=key, answers=({"karar": "uygun", "aciklama": "Komşu parselle tevhit edilecek"},))
        result = self.result(self.kentos, "imar")
        self.assertFalse(result.of(BROKEN))
        decided = next(f for f in result.of(KEPT) if f.audited)
        self.assertEqual((decided.audited, decided.remark), (BROKEN, "Komşu parselle tevhit edilecek"))
        self.kentos.run("denetle", on="denetim", kapsam="imar")
        again = self.result(self.kentos, "imar")
        self.assertFalse(again.of(BROKEN), "found the same, so the person's word stays")
        self.kentos.run("karar-ver", on="denetim", bulgular=key, denetim_secimi=self.panel.values["denetim_secimi"], answers=(None,))
        self.assertEqual(len(self.result(self.kentos, "imar").of(BROKEN)), 0, "given up, nothing changes")

    def test_what_the_person_writes_goes_before_the_drawing(self) -> None:
        self.kentos.run("bilgileri-kaydet", on="denetim", yan_bahce=2.5)
        self.kentos.run("denetle-imar")
        result = self.result(self.kentos, "imar")
        self.assertEqual(result.facts["Yan bahçe"], "2.5")
        self.assertEqual(self.panel.values["yan_bahce"], 2.5)

    def test_the_report_says_what_was_found_and_whose_it_is(self) -> None:
        from pypdf import PdfReader

        self.kentos.run("kurum-ac")
        self.kentos.run("kurum-kaydet", on="kurum", kurum_adi="Örnek Belediyesi", birim="İmar ve Şehircilik Müdürlüğü")
        self.kentos.run("rapor-ac", on="denetim")
        self.assertEqual(self.panel.tab, "Rapor")
        path = self.out / "rapor.pdf"
        said = self.kentos.run("rapor-yaz", on="denetim", dosya=str(path), proje="Lale Apartmanı", denetleyen="D. Yılmaz", yazinca_ac=True)
        self.assertIn(str(path), str(said.message))
        assert self.kentos.context is not None
        self.assertEqual(self.kentos.context.opened, [str(path)])
        read = PdfReader(path)
        pages = " ".join(" ".join(page.extract_text().split()) for page in read.pages)
        self.assertNotIn("☐", pages, "the report's faces have no such letter: a box to tick is drawn")
        for words in ("Lale Apartmanı", "Örnek Belediyesi", "D. Yılmaz", "Yan bahçe", "23 (1)", "2,60 m", "3,00 m"):
            with self.subTest(words):
                self.assertIn(words, pages)

    def test_the_report_s_page_is_filled_with_the_audit_and_keeps_what_is_typed(self) -> None:
        shown = self.panel.values
        self.assertEqual((shown["proje"], shown["parsel"]), ("Lale Apartmanı", "1245 / 7"))
        self.assertEqual(Path(shown["dosya"]), (SAMPLES / "mevzuat-ornek-imar-ve-yaklasma-mesafeleri.pdf").resolve())
        self.assertIn("sağlanmıyor", self.panel.parts["rapor_ozeti"]["text"])
        zoning = shown["denetim_secimi"]
        shown.update(yer="Merkez", muellif="A. Kaya", dosya=str(self.out / "x.pdf"))
        self.kentos.run("denetle", on="denetim", kapsam="konu:çıkma")
        self.assertEqual((shown["yer"], shown["muellif"], shown["proje"]), ("Merkez", "A. Kaya", "Lale Apartmanı"))
        self.assertEqual(Path(shown["dosya"]), self.out / "mevzuat-ornek-cikmalar.pdf", "the folder stays, the file is this audit's")
        shown["yer"] = "Merkez Mahallesi"
        self.kentos.run("sonuc-ac", on="denetim", denetim_secimi=zoning)
        self.assertEqual((shown["denetim_secimi"], shown["yer"]), (zoning, "Merkez Mahallesi"))
        self.assertEqual(set(Store(self.data).about(self.kentos.doc).report), {"yer", "muellif", "klasor"}, "what the drawing says itself is not written over it")

    def test_one_drawing_s_panel_says_nothing_of_another(self) -> None:
        shown = self.panel.values
        shown.update(yan_bahce=2.5, proje="Lale", dosya=str(self.out / "lale.pdf"))
        lale, self.kentos.doc = self.kentos.doc, Document.open(SAMPLES / "konut-3-1.dwg")
        store = Store(self.data)
        for command, given in (("rapor-yaz", {}), ("bilgileri-kaydet", {}), ("karar-ver", {"bulgular": "0"}), ("bulgu-ac", {"bulgular": "0"})):
            with self.subTest(command):
                self.kentos.doc = lale
                self.kentos.run("panel-ac")
                shown.update(yan_bahce=2.5, proje="Lale", dosya=str(self.out / "lale.pdf"))
                self.kentos.doc = Document.open(SAMPLES / "konut-3-1.dwg")
                said = self.kentos.run(command, on="denetim", **given)
                self.assertIn("Panel önceki çizimi gösteriyordu", str(said.message))
                self.assertEqual((shown["yan_bahce"], shown["proje"], self.panel.lists["bulgular"]), (None, "", []))
        self.assertFalse((self.out / "lale.pdf").exists())
        self.kentos.doc = lale
        self.kentos.run("panel-ac")
        shown["yan_bahce"] = 2.5
        house = self.kentos.doc = Document.open(SAMPLES / "konut-3-1.dwg")
        self.kentos.run("denetle", on="denetim", kapsam="imar")
        self.assertFalse(store.about(house).facts, "the other drawing's side garden is not this one's")
        self.assertTrue(self.result(self.kentos, "imar"))

    def test_an_audit_without_the_panel_leaves_the_facts_as_they_are(self) -> None:
        self.kentos.run("bilgileri-kaydet", on="denetim", yan_bahce=2.5)
        self.kentos.run("denetle", kapsam="imar")
        self.assertEqual(self.result(self.kentos, "imar").facts["Yan bahçe"], "2.5")

    def test_a_report_is_not_written_without_an_audit_or_a_place(self) -> None:
        self.kentos.run("rapor-ac", on="denetim")
        self.assertIn("dosyayı seçin", str(self.kentos.run("rapor-yaz", on="denetim", dosya="").message))
        fresh = Host(FOLDER, Document.open(SAMPLES / "konut-3-1.dwg"), self.data)
        self.assertIn("denetim yapılmadı", str(fresh.run("rapor-ac").message))

    def test_no_drawing_is_said_and_nothing_done(self) -> None:
        empty = Host(FOLDER, None, self.data)
        self.assertIn("çizimi açın", str(empty.run("denetle-tam").message))
        self.assertFalse(empty.panels)

    def test_trying_the_agent(self) -> None:
        self.assertIn("ajansız da çalışır", str(self.kentos.run("ajani-dene", on="denetim").message))
        self.kentos.agent = Scripted(lambda *_: None)
        self.assertIn("yanıt verdi", str(self.kentos.run("ajani-dene", on="denetim").message))


NOTE = """PLAN NOTLARI
1- Yapıların yan bahçe mesafesi 4.00 metreden az olamaz.
2- Bina cephelerinde kullanılacak renkler belediyesince onaylanır.
"""


def reads(task: str, tools: dict[str, ext.Tool]) -> Any:
    """A model that reads the note's first clause right and leaves the second to a person."""
    if "4.00 metreden" in task:
        tools["karsilastir"].run(kosullar=[{"olcum": "cekme_mesafesi", "tur": "yan", "kosul": "en_az", "sinir": 4.0, "neden": "yan bahçe"}])
        return tools["sonuc_bildir"].run(sonuc="aykiri", gerekce="Yan bahçeler 4,00 metreden az.", alinti="yan bahçe mesafesi 4.00 metreden az olamaz")
    return tools["sonuc_bildir"].run(sonuc="bilgi_eksik", gerekce="Renk çizimde yok.", alinti="renkler belediyesince onaylanır", eksik="cephe renkleri")


class AnInstitution(Case):
    """What a municipality adds: its plan notes, its rules, its name, all in one file for its other computers."""

    def note(self, kentos: Host, **more: Any) -> str:
        path = self.out / "plan-notu.txt"
        path.write_text(NOTE, encoding="utf-8")
        kentos.run("belgeler-ac")
        return str(kentos.run("belge-ekle", on="belgeler", dosya=str(path), ad="Merkez Mahallesi plan notları", kisa="Plan notu", belge_turu="plan", **{"siniflandir": False, **more}).message)

    def test_a_plan_note_is_asked_of_the_agent_once_and_then_known(self) -> None:
        agent = Scripted(reads)
        kentos = self.host(agent=agent)
        self.assertIn("2 hüküm", self.note(kentos))
        kentos.run("denetle-imar")
        found = next(f for f in self.result(kentos, "imar").of(BROKEN) if f.article.startswith("Plan notu"))
        self.assertEqual({(number(r.measured), number(r.wanted)) for r in found.rows if r.state == BROKEN}, {(2.6, 4.0), (3.0, 4.0)})
        self.assertIn("4.00 metreden az olamaz", " ".join(found.quotes))
        asked = len(agent.asked)
        self.assertTrue(asked)
        kentos.run("denetle-imar")
        self.assertEqual(len(agent.asked), asked, "what was learnt is not asked, and not paid for, again")
        self.assertTrue(any(f.article.startswith("Plan notu") for f in self.result(kentos, "imar").of(BROKEN)))
        kentos.run("kurum-ac")
        kentos.run("ogrenilen-sil", on="kurum", answers=(True,))
        kentos.run("denetle-imar")
        self.assertGreater(len(agent.asked), asked, "forgotten, it is asked again")

    def test_an_agent_that_stops_does_not_stop_the_audit(self) -> None:
        def gone(*_: Any) -> Any:
            raise ext.AgentFailed("network", "Sunucuya ulaşılamıyor.")

        kentos = self.host(agent=Scripted(gone))
        self.note(kentos)
        said = str(kentos.run("denetle-imar").message)
        self.assertIn("yarıda kaldı: Sunucuya ulaşılamıyor.", said)
        result = self.result(kentos, "imar")
        self.assertTrue(any(f.clause[0] == "paiy" for f in result.of(BROKEN)), "the ready checks have judged")
        note = next(f for f in result.findings if f.article.startswith("Plan notu") and "4.00" in f.text)
        self.assertEqual(note.state, REVIEW, "what could not be asked is a person's to look at, never right")

    def test_without_an_agent_a_plan_note_is_left_to_a_person(self) -> None:
        kentos = self.host()
        self.note(kentos)
        kentos.run("denetle-imar")
        result = self.result(kentos, "imar")
        self.assertTrue(any(p.article.startswith("Plan notu") for p in result.papers))
        self.assertTrue(any("Yapay zekâ ajanı kullanılamadı" in n for n in result.notes))

    def test_a_document_is_switched_off_and_removed(self) -> None:
        kentos = self.host()
        self.note(kentos)
        panel = kentos.panel("belgeler")
        own = panel.values["belgeler"]
        self.assertIn("Kapalı", str(kentos.run("belge-kullan", on="belgeler").message) + str(panel.lists["belgeler"]))
        kentos.run("belge-sec", on="belgeler", belgeler="paiy")
        self.assertIn("silinmez", str(kentos.run("belge-sil", on="belgeler", belgeler="paiy").message))
        kentos.run("belge-sil", on="belgeler", belgeler=own, answers=(False,))
        self.assertIn(own, [r["key"] for r in panel.lists["belgeler"]])
        kentos.run("belge-sil", on="belgeler", belgeler=own, answers=(True,))
        self.assertNotIn(own, [r["key"] for r in panel.lists["belgeler"]])

    def test_a_document_is_sorted_by_the_agent(self) -> None:
        def sorts(task: str, tools: dict[str, ext.Tool]) -> Any:
            take = tools["siniflandir"].run
            with self.assertRaises(ext.TryAgain):
                take(satirlar=[{"no": 1, "konu": "bahçe", "bakis": "olculur"}])
            return take(satirlar=[{"no": 1, "konu": "bahçe", "bakis": "olculur", "olculer": ["cekme_mesafesi"]}, {"no": 2, "konu": "diğer", "bakis": "belge_ister"}])

        kentos = self.host(agent=Scripted(sorts))
        said = self.note(kentos, siniflandir=True)
        self.assertIn("1 hüküm çizimde denetlenecek, 1 hüküm belgesinden bakılacak", said)
        self.assertIn("sınıflandırılmış gelir", str(kentos.run("belge-ayir", on="belgeler", belgeler="paiy").message))

    def test_an_own_rule_judges_without_an_agent(self) -> None:
        kentos = self.host()
        kentos.run("belgeler-ac")
        given = {"kural_adi": "Kurum yan bahçesi", "konu": "bahçe", "olcu": "cekme_mesafesi", "tur": "yan", "kosul": "en az", "sinir": 3.5, "dayanak": "Meclis kararı 12"}
        kentos.run("kural-olcusu", on="belgeler", olcu="cekme_mesafesi")
        self.assertIn("ad yazın", str(kentos.run("kural-ekle", on="belgeler", **{**given, "kural_adi": ""}).message))
        kentos.run("kural-ekle", on="belgeler", **given)
        kentos.run("denetle-imar")
        found = next(f for f in self.result(kentos, "imar").of(BROKEN) if f.title == "Kurum yan bahçesi")
        self.assertEqual({(number(r.measured), number(r.wanted)) for r in found.rows if r.state == BROKEN}, {(2.6, 3.5), (3.0, 3.5)})
        self.assertIn("Meclis kararı 12", found.text)
        kentos.run("kural-sil", on="belgeler", kurallar=kentos.panel("belgeler").lists["kurallar"][0]["key"])
        kentos.run("denetle-imar")
        self.assertNotIn("Kurum yan bahçesi", [f.title for f in self.result(kentos, "imar").findings])

    def test_the_set_up_goes_to_another_computer(self) -> None:
        kentos = self.host()
        self.note(kentos)
        kentos.run("kurum-ac")
        kentos.run("kurum-kaydet", on="kurum", kurum_adi="Örnek Belediyesi", birim="İmar Müdürlüğü", kapi=True)
        pack = self.out / "kurum.kurum"
        self.assertIn("1 belge", str(kentos.run("paket-yaz", on="kurum", paket_yeri=str(pack)).message))
        kentos.run("denetle-imar")

        other = Host(FOLDER, kentos.doc, self.out / "oteki")
        other.run("kurum-ac")
        other.run("paket-al", on="kurum", paket_dosyasi=str(pack), answers=(False,))
        self.assertFalse(Store(other.data).own_documents.exists(), "given up, nothing is taken")
        self.assertIn("Örnek Belediyesi", str(other.run("paket-al", on="kurum", paket_dosyasi=str(pack), answers=(True,)).message))
        self.assertEqual((other.panel("kurum").values["kurum_adi"], other.panel("kurum").values["kapi"]), ("Örnek Belediyesi", True))
        store = Store(other.data)
        self.assertEqual([d.name for d in store.documents() if store.is_own(d)], ["Merkez Mahallesi plan notları"])
        self.assertFalse(store.audits(), "the drawings audited stay where they are")
        wrong = self.out / "yanlis.kurum"
        wrong.write_bytes(b"PK")
        self.assertIn("paket", str(other.run("paket-al", on="kurum", paket_dosyasi=str(wrong), answers=(True,)).message).lower())

    def test_a_municipality_s_own_regulation_goes_before_the_general_one(self) -> None:
        kentos = self.host()
        kentos.run("belgeler-ac")
        used = lambda: {r["key"]: r["Kullanım"] for r in kentos.panel("belgeler").lists["belgeler"]}  # noqa: E731
        self.assertEqual(used()["sivas"], "Kapalı", "it binds in its own place alone")
        kentos.run("kurum-ac")
        self.assertIn("Sivas Belediyesi İmar Yönetmeliği", str(kentos.run("kurum-kaydet", on="kurum", kurum_adi="Sivas Belediyesi").message))
        kentos.run("belgeler-ac")
        self.assertEqual(used()["sivas"], "Kullanılıyor")
        kentos.run("denetle-imar")
        result = self.result(kentos, "imar")
        self.assertEqual({f.clause[0] for f in result.of(BROKEN)}, {"sivas"}, "a fault is told once, by the limit that binds")
        self.assertEqual(broken(result, "sivas"), Counter({("Sivas", "23/1", 2.6, 3.0): 1, ("Sivas", "23/1", 6.6, 6.75): 1}))
        self.assertIn("bina yüksekliği 13,50 m", " ".join(f.reason for f in result.of(BROKEN)))
        kentos.run("belge-kullan", on="belgeler", belgeler="sivas")
        self.assertEqual(used()["sivas"], "Kapalı", "a person's word goes before the place")
        kentos.run("denetle-imar")
        self.assertEqual(broken(self.result(kentos, "imar"), "paiy"), Counter({("PAİY", "23/1", 2.6, 3.0): 1}))

    def test_an_institution_may_stop_at_the_zoning_stage(self) -> None:
        kentos = self.host()
        kentos.run("kurum-ac")
        kentos.run("kurum-kaydet", on="kurum", kapi=True)
        kentos.run("denetle-tam")
        result = self.result(kentos, "tam")
        self.assertEqual({f.stage for f in result.findings}, {"imar"})
        self.assertTrue(any("sonraki aşamalara geçilmedi" in n for n in result.notes))


class TheFiles(unittest.TestCase):
    def test_what_is_made_from_other_files_is_as_they_give_it(self) -> None:
        done = subprocess.run([sys.executable, str(ROOT / "scripts" / "mevzuat" / "denetim_eklentisi.py"), "--check"], capture_output=True, text=True, check=False)
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)

    def test_layer_names_are_judged_as_the_rule_package_judges_them(self) -> None:
        """Two checks of EK-4 4.11, the extension's and the standard rule package's, on the same names."""
        with mock.patch.object(sys, "path", [str(ROOT / "catalog" / "standards" / "dijital-proje" / "src"), *sys.path]):
            from dijital_proje import ek34  # type: ignore[import-not-found]

            data = ek34.veri()
            names = "0 Defpoints MM-DUVR-GENEL MM-KOLN-GENEL mm-duvr-genel MM_DUVR MM-DUVR MM-DUVR-ÇOKUZUN DUVAR MM-XXXX-YENI MM-XXXX XX-DUVR-GENEL ST-SPRN-GENEL IM-TEML-RADYE HR-PARS-SINIR MM--DUVR MM-DUVR- PY-AGAC-GENEL".split()
            for name in names:
                with self.subTest(name):
                    found = layer_names.fault(name)
                    # A code of the author's own, which the regulation lets be, is told but is no fault.
                    self.assertEqual(found is None or not found[1], ek34._katman_adi(name, data) is None)

    def test_every_name_a_module_uses_is_there(self) -> None:
        """An import forgotten shows only when its line runs, in front of the person."""
        for file in sorted((FOLDER / "src" / "mevzuat_denetimi").glob("*.py")):
            module = importlib.import_module(f"mevzuat_denetimi.{file.stem}") if file.stem != "__init__" else importlib.import_module("mevzuat_denetimi")
            left = [symtable.symtable(file.read_text(encoding="utf-8"), str(file), "exec")]
            while left:
                table = left.pop()
                left += table.get_children()
                for symbol in table.get_symbols():
                    if symbol.is_global() and symbol.is_referenced() and not symbol.is_assigned():
                        with self.subTest(f"{file.stem}.{table.get_name()}: {symbol.get_name()}"):
                            self.assertTrue(hasattr(module, symbol.get_name()) or hasattr(builtins, symbol.get_name()))

    def test_every_button_has_its_command_and_every_command_its_control(self) -> None:
        manifest = json.loads((FOLDER / "manifest.json").read_text(encoding="utf-8"))
        commands = {c["id"] for c in manifest["entrypoints"]["commands"]}
        used = {str(v).rsplit("/", 1)[-1] for v in _values(manifest["contributions"], "command")}
        for file in sorted((FOLDER / "ui").glob("*.panel.json")):
            used |= {str(v) for key in ("command", "onChange", "onSelect") for v in _values(json.loads(file.read_text(encoding="utf-8")), key)}
        self.assertEqual(commands, used)


def _values(held: Any, name: str) -> list[Any]:
    if isinstance(held, dict):
        return [v for k, v in held.items() if k == name] + [x for v in held.values() for x in _values(v, name)]
    return [x for v in held for x in _values(v, name)] if isinstance(held, list) else []


if __name__ == "__main__":
    unittest.main()
