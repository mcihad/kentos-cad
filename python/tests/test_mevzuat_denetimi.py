"""The regulation audit's extension (paket/eklentiler/mevzuat-denetimi, docs/adr/9522) run as KentOS runs it, on the
sample apartment house whose faults are written down (samples/mevzuat_ornek.py): all of them are found and nothing
else is, its commands do what their buttons say, and what an institution adds takes part. The model is a script; the
pictures are blank but for one, since a plan's picture has its own tests (test_picture.py)."""

from __future__ import annotations

import base64
import builtins
import dataclasses
import importlib
import importlib.util
import io
import json
import re
import shutil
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
from mevzuat_denetimi import answer as answering  # noqa: E402
from mevzuat_denetimi.answer import WRITES_REPORT  # noqa: E402
from mevzuat_denetimi.forms import NONE  # noqa: E402
from mevzuat_denetimi.reader import read_project  # noqa: E402
from mevzuat_denetimi.result import Result  # noqa: E402
from mevzuat_denetimi.rules import BROKEN, KEPT, LACKING, OUTSIDE, REVIEW  # noqa: E402
from mevzuat_denetimi.store import About, Store  # noqa: E402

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
    it has any (“Sığınak 8/a” has none); a form's by the question's number (“Erişilebilirlik Formu soru 7.3”)."""
    if asked := re.search(r"soru (\d+(?:\.\d+)+)", text):
        return text.split()[0], asked[1]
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
        self.opened: dict[int, tuple[Document, dict[str, Any]]] = {}
        real = Document.info
        told = lambda doc: dataclasses.replace(real(doc), **self.opened.get(id(doc), (doc, {}))[1])  # noqa: E731
        for name, stand_in in (("picture", blank), ("info", told)):
            light = mock.patch.object(Document, name, stand_in)
            light.start()
            self.addCleanup(light.stop)

    def host(self, drawing: str = "mevzuat-ornek.dwg", agent: Any = None) -> Host:
        return Host(FOLDER, Document.open(SAMPLES / drawing), self.data, agent)

    def front(self, opening: str, file: Path | None, drawing: str = "mevzuat-ornek.dwg") -> Document:
        """A drawing as KentOS has it open: under a name for this opening of it, with the file it is saved to."""
        doc = Document.open(SAMPLES / drawing)
        self.saved(doc, file, opening=opening)
        return doc

    def saved(self, doc: Document, file: Path | None, **more: Any) -> None:
        told = self.opened.get(id(doc), (doc, {}))[1]
        self.opened[id(doc)] = doc, {**told, **more, "path": file, "name": file.stem if file else "Yeni proje"}

    def result(self, host: Host, scope: str) -> Result:
        store = Store(host.data)
        found = store.result(store.place(store.key(host.doc), scope))
        assert found is not None
        return found

    def about(self, doc: Document) -> About:
        store = Store(self.data)
        return store.about(store.key(doc))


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
        written = json.dumps(dataclasses.asdict(result), ensure_ascii=False)
        self.assertNotIn("\u0307", written, "“İ” in lower case is “i”, not “i” with a second dot")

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
        # Among everything else the accessibility form's papers are told by its parts, not question by question.
        parts = [p for p in result.papers if p.article.startswith("Erişilebilirlik")]
        self.assertTrue(any(re.search(r"soru \d+\.\d+(?:, |–)\d+\.\d+", p.article) for p in parts), [p.article for p in parts])

    def test_the_accessibility_stage_answers_the_control_form(self) -> None:
        host = self.host("mevzuat-ornek-bodrumlu.dwg")
        host.run("denetle-erisim")
        result = self.result(host, "erisim")

        def asked(state: str) -> set[str]:
            return {" ".join(article(f.article)) for f in result.of(state)}

        self.assertEqual(asked(BROKEN), {"PAİY 30/12", *(f"Erişilebilirlik {q}" for q in ("2.3", "2.15", "2.16", "3.4", "3.5", "6.2", "7.3", "7.4"))})
        self.assertEqual(asked(KEPT), {"PAİY 30/11", "PAİY 34/9", *(f"Erişilebilirlik {q}" for q in ("2.8", "4.2", "4.3", "6.3", "6.5", "6.8", "7.2", "7.5"))})
        # What a regulation asks as well is told there, and what two questions ask by the first of them.
        why = {f.clause[1]: f.reason for f in result.of(OUTSIDE) if f.clause[0] == "erisilebilirlik"}
        self.assertEqual((why["4.4"], why["7.1"]), ("Aynı ölçüyü PAİY, madde 30 (12) istiyor; orada denetlendi.", "Aynı ölçüyü Erişilebilirlik Formu, soru 2.8 istiyor; orada denetlendi."))
        # What no drawing decides is listed question by question, each with where one looks.
        papers = [p for p in result.papers if p.article.startswith("Erişilebilirlik")]
        self.assertTrue(papers and all(p.why and re.fullmatch(r"Erişilebilirlik Formu soru \d+(\.\d+)+", p.article) for p in papers))
        told = {title: value for title, value, _ in result.measures}
        self.assertEqual((told["Girişe engelli erişimi"], told["Asansörün durmadığı kat sayısı"]), ("1", "yok"))


class ALiftsDoor(Case):
    """What stands in the gap of a lift's shaft: panels that slide, a leaf that opens outwards, or nothing."""

    def lift(self, draw: Callable[[Any, Any], None]) -> dict[str, Any]:
        m = sample()
        pen, cut, plain = m.Office(), m.shapes, m.drawn
        m.shapes = lambda walls, openings: cut(walls, [*openings, m.LIFT_DOOR])
        m.drawn = lambda p, *things, sliding=(): plain(p, *things)
        m.floor_plan(pen, True, 4)
        draw(m, pen)
        pen.flush()
        (lift,) = read_project(pen.doc).of("asansör")
        return {name.removeprefix("asansor_"): value for name, value in lift.values.items()}

    def test_a_door_that_slides_needs_less_before_it(self) -> None:
        x0, y0, x1, y1 = sample().LIFT_DOOR
        half = (x0 + x1) / 2

        def panels(*rings: tuple[float, float, float, float]) -> Callable[[Any, Any], None]:
            return lambda m, pen: [pen.poly("kapi", m.rect(*r)) for r in rings] and None

        ways: dict[str, tuple[Callable[[Any, Any], None], int]] = {
            "nothing": (lambda m, pen: None, 0),
            "a line": (lambda m, pen: pen.line("kapi", (x0, 4.30), (x1, 4.30)), 0),
            "two panels in the wall": (panels((x0, 4.27, half + 0.02, 4.30), (half - 0.02, 4.30, x1, 4.33)), 0),
            "two panels in the shaft": (panels((x0 - 0.05, 4.18, half, 4.21), (half - 0.05, 4.21, x1, 4.24)), 0),
            "a leaf standing open": (lambda m, pen: pen.line("kapi", (x0, y1), (x0, y1 + x1 - x0)), 1),
            "a leaf with its swing": (lambda m, pen: m.door(pen, m.LIFT_DOOR, "a", +1), 1),
        }
        for how, (draw, leaf) in ways.items():
            with self.subTest(how):
                own = self.lift(draw)
                self.assertEqual((own["kapi_kanadi"].amount, own["kapisi"].amount), (leaf, 0.8))
                self.assertEqual("sürgülü sayıldı" in own["kapi_kanadi"].note, how == "nothing", "what nobody drew is told as taken")
                self.assertGreater(own["onu_genisligi"].amount, 1.5)


class OtherBuildings(Case):
    """Two buildings unlike the sample, drawn here with its pen: its house at a corner with a caretaker's flat and a
    booth in the garden, and a row of shops on a passage."""

    def setUp(self) -> None:
        super().setUp()
        self.known = sample()

    def audited(self, pen: Any, *used: str) -> Result:
        kentos = Host(FOLDER, pen.doc, self.data, None)
        for document in used:
            kentos.run("belgeler-ac")
            kentos.run("belge-kullan", on="belgeler", belgeler=document)
        kentos.run("denetle-tam")
        return self.result(kentos, "tam")

    def told(self, result: Result, state: str) -> set[tuple[str, str]]:
        """The articles that came out so, but for the digital project's."""
        return {article(f.article) for f in result.of(state) if f.stage != "dijital"}

    def corner(self) -> Any:
        m = self.known
        pen = m.Office()
        m.site_plan(pen, 4)
        wide, deep = m.PARCEL
        for x in (wide + 1.5, wide + 8.5):
            pen.line("yol", (x, -3), (x, deep + 3))
        pen.text("yol", (wide + 5, deep / 2), "GÜL SOKAK (7.00 m)", 0.45)
        pen.poly("yapi", m.rect(0.3, 0.3, 3.8, 3.3))
        pen.text("mahal", (2.0, 1.8), "GÜVENLİK KULÜBESİ", 0.2)
        pen.origin = (40.0, 5.0)
        m.floor_plan(pen, True, 4)
        pen.text("mahal", (2.3, 1.2), "KAPICI DAİRESİ", 0.2)
        pen.origin = (65.0, 5.0)
        m.floor_plan(pen, False, 4)
        pen.origin = (92.0, 5.0)
        m.section(pen, 4)
        pen.origin = (118.0, 8.0)
        m.zoning_table(pen, 4)
        pen.flush()
        return pen

    def passage(self, washroom: str = "WC") -> Any:
        """Six shops 5 m deep on both sides of a passage 3 m wide and 29.50 m long, one storey 3.30 m high."""
        m = self.known
        rect, e, wide, deep = m.rect, m.E, 30.0, 13.0
        pen = m.Office()
        pen.poly("parsel", rect(0, 0, 38, 23))
        pen.poly("yapi", rect(4, 5, 4 + wide, 5 + deep))
        for y in (-1.5, -8.5):
            pen.line("yol", (-3, y), (41, y))
        pen.text("yol", (19, -5), "LALE CADDESİ (10.00 m)", 0.45)
        pen.title(19, -11.0, "VAZİYET PLANI", "1/200")
        pen.origin = (60.0, 5.0)
        walls = [(0, 0, wide, e), (0, deep - e, wide, deep), (0, 0, e, deep), (wide - e, 0, wide, deep), (e, 5.0, wide - e, 5.1), (e, 8.1, wide - e, 8.2)]
        doors = [((0.0, 5.8, e, 7.4), "a", +1), ((wide - e, 5.8, wide, 7.4), "a", -1)]
        windows, rooms = [], [("PASAJ", [(e, 5.1, wide - e, 8.1)], (15, 6.6))]
        for n in range(3):
            x0, x1 = e + 9.8 * n, e + 9.8 * (n + 1) - 0.1
            if n:
                walls += [(x0 - 0.1, e, x0, 5.0), (x0 - 0.1, 8.2, x0, deep - e)]
            rooms.append((f"DÜKKÂN {n + 1}", [(x0, e, x1, 5.0)], (x0 + 4.5, 2.5)))
            doors += [((x0 + 3, 5.0, x0 + 4, 5.1), "a", +1), ((x0 + 3, 8.1, x0 + 4, 8.2), "a", +1)]
            windows += [(x0 + 1, 0, x0 + 4, e), (x0 + 3, deep - e, x0 + 6, deep)]
            if n < 2:
                walls += [(x1 - 1.6, 11.0, x1 - 1.5, deep - e), (x1 - 1.5, 11.0, x1, 11.1)]
                doors.append(((x1 - 1.6, 11.5, x1 - 1.5, 12.3), "a", +1))
                rooms += [(washroom, [(x1 - 1.5, 11.1, x1, deep - e)], (x1 - 0.75, 11.9)), (f"DÜKKÂN {n + 4}", [(x0, 8.2, x1, deep - e)], (x0 + 3.5, 10))]
            else:
                walls += [(x0 + 1.8, 8.2, x0 + 1.9, deep - e), (x0, 10.2, x0 + 1.8, 10.3)]
                doors.append(((x0 + 0.4, 8.1, x0 + 1.3, 8.2), "a", +1))
                rooms += [("BEKÇİ ODASI", [(x0, 8.2, x0 + 1.8, 10.2)], (x0 + 0.9, 9.2)), ("DEPO", [(x0, 10.3, x0 + 1.8, deep - e)], (x0 + 0.9, 11.5)), ("DÜKKÂN 6", [(x0 + 1.9, 8.2, x1, deep - e)], (x0 + 5, 10))]
        m.drawn(pen, walls, doors, windows, rooms)
        pen.title(wide / 2, -2.0, "ZEMİN KAT PLANI", "1/50")
        pen.origin = (100.0, 5.0)
        pen.line("kesit", (-3, -1.40), (deep + 3, -1.40))
        for at, words in ((-1.40, "-1.40"), (0.0, "±0.00"), (3.30, "+3.30"), (5.80, "+5.80")):
            pen.text("kot", (deep + 3.2, at), words, 0.2, "middleLeft")
        pen.text("mahal", (deep + 4.4, -1.40), "TABİİ ZEMİN", 0.18, "middleLeft")
        pen.text("mahal", (deep / 2, 1.4), "ZEMİN KAT", 0.25)
        for at in (0.0, 3.30):
            pen.poly("kesit", rect(0, at - 0.15, deep, at))
        for x in (0.0, deep - e):
            pen.poly("kesit", rect(x, 0, x + e, 3.15))
        pen.poly("kesit", [(-1.2, 3.30), (deep + 1.2, 3.30), (deep / 2, 5.80)])
        pen.title(deep / 2, -4.0, "A-A KESİTİ", "1/50")
        pen.origin = (130.0, 8.0)
        for i, (name, value) in enumerate((("YAPI NİZAMI", "AYRIK"), ("KULLANIM", "TİCARET (PASAJ)"), ("KAT ADEDİ", "1"), ("TOPLAM İNŞAAT ALANI", "390,00 m²"))):
            pen.text("tablo", (0.2, 5 - 0.6 * i), name, 0.2, "middleLeft")
            pen.text("tablo", (5.4, 5 - 0.6 * i), value, 0.2, "middleLeft")
        pen.flush()
        return pen

    def test_a_house_at_a_corner_with_a_caretaker_and_a_booth(self) -> None:
        result = self.audited(self.corner())
        # What the sample breaks inside, and what is new: its east side is a front now.
        own = [
            ("PAİY 23/1-a", "doğudaki yol tarafındaki bahçe", 2.60, 5.00),
            ("PAİY 44/2-ç", "kapıcı dairesinin ikinci yatak odası", 2.40, 2.50),
            ("PAİY 44/2-ç", "kapıcı dairesinin ikinci yatak odası", 8.40, 9.00),
            ("PAİY 44/4-b", "kulübenin alanı", 10.50, 9.00),
            ("PAİY 44/4-ç", "kulübenin yapıya uzaklığı", 1.70, 2.00),
        ]
        self.assertEqual(broken(result), faults(self.known.INSIDE, own, [k for k in self.known.KNOWN if k[0].startswith("Otopark")]))
        kept = {f.clause[1]: f.kept for f in result.of(KEPT) if f.clause[0] == "paiy"}
        self.assertIn("22,00 m (en az 14,00 m)", kept["6-2"], "6 m, the neighbour's 3 m and the road's 5 m")
        self.assertIn("24,00 m (en az 18,00 m)", kept["6-3"])
        (rear,) = (f for f in result.of(OUTSIDE) if f.clause == ("paiy", "23-1-c"))
        self.assertIn("köşe başında", rear.reason)
        told = {title: value for title, value, _ in result.measures}
        self.assertEqual((told["Bağımsız bölüm sayısı"], told["Kapıcı dairesi sayısı"]), ("7", "1"), "the caretaker's flat is no unit")

    def test_shops_on_a_passage(self) -> None:
        result = self.audited(self.passage())
        own = [
            ("PAİY 39/1-c", "WC kapısı", 0.80, 0.90),
            ("PAİY 44/3", "bekçi odasının alanı", 3.60, 4.00),
            ("PAİY 44/3", "bekçi odasının penceresi", 0, 0),
            ("PAİY 47/1-a", "pasajın iç yüksekliği", 3.15, 3.50),
            ("PAİY 47/1-a", "pasajın uzunluğu", 29.50, 30.00),
            ("PAİY 48/1", "engelli tuvaleti", 0, 2),
            ("Otopark 4/1-ı", "engelli otopark yeri", 0, 1),
            ("Otopark 8/1", "otopark yeri sayısı", 0, 7),
        ]
        self.assertEqual(broken(result), faults(own))
        # What no drawing decides is left to a person; nobody asks a shop for a bedroom or for a storey over it.
        looked = {("PAİY", "4/1"), ("PAİY", "42/1"), ("PAİY", "32/9"), ("PAİY", "30/11"), ("BYKHY", "47/1")}
        self.assertEqual((self.told(result, REVIEW), self.told(result, LACKING)), (looked, set()))
        self.assertLessEqual({("PAİY", "29/1"), ("PAİY", "29/3"), ("PAİY", "32/1"), ("PAİY", "30/1"), ("BYKHY", "32/8")}, self.told(result, OUTSIDE))

    def test_a_public_building_s_washrooms_for_the_disabled(self) -> None:
        result = self.audited(self.passage("ENGELLİ WC"))
        self.assertNotIn(("PAİY", "48/1"), self.told(result, BROKEN))
        kept = {f.clause: f.kept for f in result.of(KEPT)}
        self.assertIn("2 (en az 2)", kept["paiy", "48-1"])
        self.assertIn("1,50 m (en az 1,50 m)", kept["erisilebilirlik", "8.6"], "a wheelchair turns in it")
        self.assertIn(("PAİY", "39/1"), self.told(result, BROKEN), "its door is told once, by the regulation")

    def test_the_municipality_lets_a_washroom_s_door_be_narrower(self) -> None:
        result = self.audited(self.passage(), "sivas")
        self.assertEqual({f.clause[0] for f in result.of(BROKEN) if f.clause[0] in ("sivas", "paiy")}, {"sivas"})
        self.assertNotIn(("Sivas", "39/1"), self.told(result, BROKEN))
        self.assertNotIn(("Sivas", "29/9"), self.told(result, BROKEN), "in a passage a shop needs no washroom of its own")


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
        self.assertEqual(set(self.about(self.kentos.doc).report), {"yer", "muellif", "klasor"}, "what the drawing says itself is not written over it")

    def test_one_drawing_s_panel_says_nothing_of_another(self) -> None:
        shown, lale, house = self.panel.values, self.kentos.doc, Document.open(SAMPLES / "konut-3-1.dwg")
        typed = {"yan_bahce": 2.5, "proje": "Lale", "dosya": str(self.out / "lale.pdf")}
        for command, given in (("rapor-yaz", {}), ("bilgileri-kaydet", {}), ("karar-ver", {"bulgular": "0"}), ("bulgu-ac", {"bulgular": "0"})):
            with self.subTest(command):
                self.kentos.doc = lale
                self.kentos.run("panel-ac")
                shown.update(typed)
                self.kentos.doc = house
                said = self.kentos.run(command, on="denetim", **given)
                self.assertIn("Panel önceki çizimi gösteriyordu", str(said.message))
                self.assertEqual((shown["yan_bahce"], shown["proje"], self.panel.lists["bulgular"]), (None, "", []))
        self.assertFalse((self.out / "lale.pdf").exists())
        self.kentos.doc = lale
        self.kentos.run("panel-ac")
        self.assertEqual((shown["yan_bahce"], shown["proje"], Path(shown["dosya"]).parent), (2.5, "Lale", self.out), "what was typed waits for its own drawing")
        shown["yan_bahce"] = 2.4
        self.kentos.doc = house
        self.kentos.run("denetle", on="denetim", kapsam="imar")
        self.assertFalse(self.about(house).facts, "the other drawing's side garden is not this one's")
        self.assertTrue(self.result(self.kentos, "imar"))
        self.assertEqual(self.about(lale).facts, {"Yan bahçe": "2.4"})

    def test_an_audit_without_the_panel_leaves_the_facts_as_they_are(self) -> None:
        self.kentos.run("bilgileri-kaydet", on="denetim", yan_bahce=2.5)
        self.kentos.run("denetle", kapsam="imar")
        self.assertEqual(self.result(self.kentos, "imar").facts["Yan bahçe"], "2.5")

    def test_a_ribbon_button_goes_by_what_is_typed_in_the_open_panel(self) -> None:
        self.panel.set("yan_bahce", value=2.5)
        self.kentos.run("denetle-imar")
        self.assertEqual(self.result(self.kentos, "imar").facts["Yan bahçe"], "2.5")
        self.assertEqual(self.about(self.kentos.doc).facts, {"Yan bahçe": "2.5"}, "kept for the drawing")

    def test_a_panel_nothing_was_filled_in_loses_nothing(self) -> None:
        self.kentos.run("bilgileri-kaydet", on="denetim", yan_bahce=2.5)
        fresh = Host(FOLDER, self.kentos.doc, self.data)
        fresh.panel("denetim").set("on_bahce", value=5.0)
        fresh.run("denetle-imar")
        self.assertEqual(self.about(self.kentos.doc).facts, {"Yan bahçe": "2.5", "Ön bahçe": "5"})

    def test_an_agent_is_answered_with_what_was_found(self) -> None:
        said = self.kentos.ask("denetle-imar").data
        self.assertLess(len(json.dumps(said, ensure_ascii=False)), 4000, "a small model reads all of it")
        self.assertEqual(said["counts"]["Aykırı"], 1)
        side = said["findings"][0]
        self.assertEqual((side["state"], side["title"]), ("Aykırı", "Yan bahçe mesafesi"))
        self.assertIn("23 (1)", side["article"])
        self.assertEqual((side["found"], side["where"]), ("en az 3,00 m istenir, 2,60 m ölçüldü.", "Yan bahçe (doğu)"))
        self.assertIn("yan_bahce", said["askUser"], "the drawing does not say it")
        self.assertFalse({"taks", "yencok"} & said["askUser"].keys(), "the drawing says the one, the other is not looked at")
        self.assertIn("PDF", said["next"])
        # What was found is read again without another audit, the person's word on it with it.
        self.kentos.run("karar-ver", on="denetim", answers=({"karar": "inceleme", "aciklama": "Bitişik parselle birleşecek."},))
        again = self.kentos.ask("panel-ac")
        self.assertIn("Son denetim: İmar", str(again.message))
        self.assertEqual([f.get("reviewer") for f in again.data["findings"]], ["Bitişik parselle birleşecek."])
        fresh = Host(FOLDER, Document.open(SAMPLES / "konut-3-1.dwg"), self.data).ask("panel-ac")
        self.assertEqual((fresh.message, fresh.data), ("Bu çizim henüz denetlenmedi.", None))

    def test_an_agent_gives_what_the_user_told_it(self) -> None:
        said = self.kentos.ask("denetle-imar", yan_bahce=4).data
        self.assertNotIn("yan_bahce", said["askUser"])
        self.assertIn("en az 4,00 m", said["findings"][0]["found"])
        self.assertEqual(self.panel.values["yan_bahce"], 4, "the person sees what was given")
        self.assertEqual(self.about(self.kentos.doc).facts, {"Yan bahçe": "4"})
        # On another drawing's panel only what was given now is this one's.
        lale, house = self.kentos.doc, Document.open(SAMPLES / "konut-3-1.dwg")
        self.kentos.doc = house
        self.kentos.ask("denetle-imar", kat_adedi=2)
        self.assertEqual(self.about(house).facts, {"Kat adedi": "2"})
        self.assertEqual(self.about(lale).facts, {"Yan bahçe": "4"})

    def test_an_agents_zero_is_not_the_plans(self) -> None:
        self.kentos.ask("denetle-imar", yan_bahce=4)
        said = self.kentos.ask("denetle-imar", yan_bahce=0, arka_bahce=0, kat_adedi=4, yagmurlama="Yok").data
        self.assertEqual(self.about(self.kentos.doc).facts, {"Yan bahçe": "4", "Kat adedi": "4", "Yağmurlama sistemi": "Yok"})
        self.assertIn("(Yan bahçe, Arka bahçe)", said["notTaken"])
        self.assertIn("en az 4,00 m", said["findings"][0]["found"], "what was told before holds")
        self.assertEqual((self.panel.values["yan_bahce"], self.panel.values["arka_bahce"]), (4, None))
        self.assertNotIn("notTaken", self.kentos.ask("denetle-imar", yan_bahce=3).data)
        # The person's own 0 is the plan's.
        self.kentos.run("bilgileri-kaydet", on="denetim", arka_bahce=0)
        self.assertEqual(self.about(self.kentos.doc).facts["Arka bahçe"], "0")

    def test_an_agent_has_the_report_written_beside_what_is_there(self) -> None:
        manifest = json.loads((FOLDER / "manifest.json").read_text(encoding="utf-8"))
        self.assertEqual(WRITES_REPORT, f"ext.{manifest['id']}.rapor-yaz")
        here = self.out / "proje"
        here.mkdir()
        (here / "lale.dwg").write_bytes((SAMPLES / "mevzuat-ornek.dwg").read_bytes())
        kentos = Host(FOLDER, Document.open(here / "lale.dwg"), self.data)
        self.assertIn("denetim yapılmadı", str(kentos.ask("rapor-yaz").message))
        kentos.ask("denetle-imar")
        first = kentos.ask("rapor-yaz", muellif="A. Kaya").data["file"]
        self.assertEqual(Path(first), here / "lale-imar-ve-yaklasma-mesafeleri.pdf")
        size = Path(first).stat().st_size
        # Another's panel, or one never filled: the report is this drawing's all the same.
        again = Host(FOLDER, kentos.doc, self.data)
        second = again.ask("rapor-yaz").data["file"]
        self.assertEqual(Path(second), here / "lale-imar-ve-yaklasma-mesafeleri-2.pdf", "nothing is written over")
        self.assertEqual(Path(first).stat().st_size, size)
        self.assertEqual(again.panel("denetim").values["muellif"], "A. Kaya", "kept for the drawing")

    def test_an_agent_has_each_audits_report_written(self) -> None:
        here = self.out / "proje"
        here.mkdir()
        (here / "lale.dwg").write_bytes((SAMPLES / "mevzuat-ornek.dwg").read_bytes())
        kentos = Host(FOLDER, Document.open(here / "lale.dwg"), self.data)
        kentos.ask("denetle-imar")
        self.assertNotIn("others", kentos.ask("rapor-yaz").data)
        kentos.ask("denetle-konu-kacis")
        # The person looks at the first again; an agent that names none means the last one made.
        store = Store(self.data)
        kentos.run("sonuc-ac", on="denetim", denetim_secimi=store.place(store.key(kentos.doc), "imar"))
        said = kentos.ask("rapor-yaz").data
        self.assertEqual(Path(said["file"]).name, "lale-yangin-merdiveni-ve-kacis-yolu.pdf")
        self.assertEqual([(o["kapsam"], o["audit"]) for o in said["others"]], [("imar", "İmar ve yaklaşma mesafeleri")])
        named = kentos.ask("rapor-yaz", kapsam="imar").data
        self.assertEqual((Path(named["file"]).name, named["audit"]), ("lale-imar-ve-yaklasma-mesafeleri-2.pdf", "İmar ve yaklaşma mesafeleri"))
        self.assertEqual(named["others"][0]["kapsam"], "konu:kaçış")
        self.assertIn("denetlenmedi. Denetlenenler: ", str(kentos.ask("rapor-yaz", kapsam="otopark").message))
        self.assertEqual(len(list(here.glob("*.pdf"))), 3)

    def test_opening_a_panel_loses_nothing_typed_in_it(self) -> None:
        key = self.panel.lists["bulgular"][-1]["key"]
        self.kentos.run("bulgu-suz", on="denetim", goster="hepsi")
        self.panel.values.update(yan_bahce=2.5, muellif="A. Kaya", bulgular=key)
        for command, words in (("panel-ac", "Son denetim: İmar"), ("rapor-ac", "PDF raporu yaz")):
            with self.subTest(command):
                self.assertIsNone(self.kentos.run(command), "it is seen, not told")
                self.assertIn(words, self.panel.said[-1][1])
                shown = self.panel.values
                self.assertEqual((shown["yan_bahce"], shown["muellif"], shown["goster"], shown["bulgular"]), (2.5, "A. Kaya", "hepsi", key))
        self.kentos.ask("rapor-ac", yer="Merkez")
        self.assertEqual((self.panel.values["yer"], self.about(self.kentos.doc).report["yer"]), ("Merkez", "Merkez"))

    def test_a_whole_audits_answer_tells_every_finding(self) -> None:
        said = self.kentos.ask("denetle-tam").data
        self.assertLess(len(json.dumps(said, ensure_ascii=False)), 11000)
        pressing = sum(said["counts"].get(state, 0) for state in ("Aykırı", "Uzman incelemesi"))
        self.assertEqual(pressing, len(said["findings"]))
        self.assertTrue(all(f.get("where") or f.get("rows") for f in said["findings"]))
        layers = next(f for f in said["findings"] if f["title"] == "Katman adı")
        self.assertEqual((len(layers["rows"]), layers["moreRows"]), (3, 12))
        self.assertIn("notJudged", said)
        # Of a project with more of them the last stages' are counted, with the audits that tell them.
        with mock.patch.object(answering, "MOST", 12):
            short = answering.answer(self.result(self.kentos, "tam"))
        self.assertEqual(len(short["findings"]) + sum(short["moreFindings"].values()), pressing)
        manifest = json.loads((FOLDER / "manifest.json").read_text(encoding="utf-8"))
        ids = {f"ext.{manifest['id']}.{c['id']}" for c in manifest["entrypoints"]["commands"]}
        self.assertLessEqual(short["moreFindings"].keys(), ids)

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


class TheDrawingInFront(Case):
    """KentOS runs the panel's ``onDocument`` when another drawing comes to the front and when this one is saved as another
    file."""

    def shown(self, kentos: Host) -> dict[str, Any]:
        self.assertIsNone(kentos.run("cizime-uy", on="denetim"), "nobody asked for it, so nothing is told")
        return kentos.panel("denetim").values

    def test_the_panel_follows_it_and_what_is_typed_waits(self) -> None:
        kentos = self.host()
        lale, house = kentos.doc, self.front("a-2", self.out / "ev.dwg", "konut-3-1.dwg")
        self.assertEqual(self.shown(kentos)["denetim_secimi"], NONE, "opened by hand, it is filled")
        kentos.run("denetle", on="denetim", kapsam="imar")
        kentos.panel("denetim").values.update(yan_bahce=2.5, kullanim="Konut", muellif="A. Kaya", denetleyen="D. Yılmaz")
        kentos.doc = house
        shown = self.shown(kentos)
        self.assertEqual((shown["yan_bahce"], shown["kullanim"], shown["muellif"], shown["proje"]), (None, NONE, "", ""))
        self.assertEqual((shown["denetleyen"], kentos.panel("denetim").lists["bulgular"]), ("D. Yılmaz", []))
        shown.update(yan_bahce=4.0, yer="Merkez")
        kentos.doc = lale
        shown = self.shown(kentos)
        self.assertEqual((shown["yan_bahce"], shown["kullanim"], shown["muellif"], shown["yer"]), (2.5, "Konut", "A. Kaya", ""))
        self.assertTrue(kentos.panel("denetim").lists["bulgular"])
        self.assertEqual((self.about(house).facts, self.about(house).report), ({"Yan bahçe": "4"}, {"yer": "Merkez"}), "typed before any audit")

    def test_the_first_save_takes_what_was_kept_along(self) -> None:
        kentos = self.host()
        new = kentos.doc = self.front("a-1", None)
        kentos.run("denetle-imar")
        kentos.run("bulgu-suz", on="denetim", goster="hepsi")
        panel = kentos.panel("denetim")
        self.assertEqual((panel.values["proje"], Path(panel.values["dosya"])), ("Yeni proje", Path.home() / "yeni-proje-imar-ve-yaklasma-mesafeleri.pdf"))
        chosen = panel.lists["bulgular"][-1]["key"]
        kentos.run("bulgu-ac", on="denetim", bulgular=chosen)
        panel.values.update(yan_bahce=2.5, muellif="A. Kaya")
        self.saved(new, self.out / "lale.dwg")
        shown = self.shown(kentos)
        self.assertEqual((shown["proje"], Path(shown["dosya"])), ("lale", self.out / "lale-imar-ve-yaklasma-mesafeleri.pdf"))
        self.assertEqual((shown["yan_bahce"], shown["muellif"]), (2.5, "A. Kaya"))
        self.assertEqual((shown["goster"], shown["bulgular"]), ("hepsi", chosen), "it is the same drawing: the panel stays as it was")
        self.assertEqual(self.result(kentos, "imar").drawing, str(self.out / "lale.dwg"))
        kentos.run("bulgu-ac", on="denetim", bulgular=chosen)
        store = Store(self.data)
        self.assertEqual({k.of for k in store.audits()}, {store.key(new)})
        self.assertFalse([p for p in self.data.rglob("yeni*")], "the drawing without a name leaves nothing behind")

    def test_saved_as_another_file_it_has_its_audits_there_too(self) -> None:
        kentos = self.host()
        first, second = self.out / "lale.dwg", self.out / "tadilat" / "lale-2.dwg"
        doc = kentos.doc = self.front("a-1", first)
        kentos.run("denetle", on="denetim", kapsam="imar", yan_bahce=2.5)
        # What was kept for a file written over goes with it.
        old = kentos.doc = self.front("a-0", second, "konut-3-1.dwg")
        kentos.run("denetle", on="denetim", kapsam="konu:kapı")
        kentos.run("bilgileri-kaydet", on="denetim", kat_adedi=2)
        kentos.doc = doc
        self.shown(kentos)
        self.saved(doc, second)
        shown = self.shown(kentos)
        self.assertEqual((shown["yan_bahce"], shown["kat_adedi"], Path(shown["dosya"]).parent), (2.5, None, second.parent))
        self.assertEqual([o["label"].split(",")[0] for o in kentos.panel("denetim").parts["denetim_secimi"]["options"]], ["İmar ve yaklaşma mesafeleri"])
        # The first file is as it was, opened again under another name.
        kentos.doc = self.front("a-3", first)
        self.assertEqual((self.shown(kentos)["yan_bahce"], self.result(kentos, "imar").drawing), (2.5, str(first)))
        self.assertEqual(old.info().path, second)

    def test_drawings_without_a_file_share_nothing(self) -> None:
        kentos = self.host()
        one, two = self.front("a-1", None), self.front("a-2", None)
        kentos.doc = one
        kentos.run("denetle", on="denetim", kapsam="imar", yan_bahce=2.5)
        kentos.doc = two
        self.assertEqual((self.shown(kentos)["yan_bahce"], kentos.panel("denetim").lists["bulgular"]), (None, []))
        self.assertIn("denetim yapılmadı", str(kentos.run("rapor-ac").message))

    def test_a_save_no_one_was_told_of_is_found_at_the_next_press(self) -> None:
        """The panel was out of sight when the drawing was saved: a button of the ribbon comes first."""
        kentos = self.host()
        doc = kentos.doc = self.front("a-1", None)
        kentos.run("denetle", on="denetim", kapsam="imar")
        kentos.panel("denetim").values.update(yan_bahce=2.5)
        self.saved(doc, self.out / "lale.dwg")
        kentos.run("denetle-konu-kapi")
        self.assertEqual(self.about(doc).facts, {"Yan bahçe": "2.5"}, "typed for this drawing, whatever it was called then")
        self.assertEqual(len(Store(self.data).audits_of(Store(self.data).key(doc))), 2)

    def test_a_folder_taken_away_by_hand_stops_nothing(self) -> None:
        kentos = self.host()
        doc = kentos.doc = self.front("a-1", None)
        kentos.run("denetle", on="denetim", kapsam="imar")
        shutil.rmtree(self.data / "denetimler" / Store(self.data).audits()[0].id)
        self.saved(doc, self.out / "lale.dwg")
        self.assertEqual(self.shown(kentos)["denetim_secimi"], NONE)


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

        agent = Scripted(gone)
        kentos = self.host(agent=agent)
        self.note(kentos)
        before = len(agent.asked)
        said = str(kentos.run("denetle-imar").message)
        self.assertEqual(len(agent.asked), before + 1, "given up, it is not asked again")
        self.assertIn("yarıda kaldı: Sunucuya ulaşılamıyor.", said)
        result = self.result(kentos, "imar")
        self.assertTrue(any(f.clause[0] == "paiy" for f in result.of(BROKEN)), "the ready checks have judged")
        note = next(f for f in result.findings if f.article.startswith("Plan notu") and "4.00" in f.text)
        self.assertEqual(note.state, REVIEW, "what could not be asked is a person's to look at, never right")
        self.assertIn(note.title.removesuffix("…"), note.text, "a note's clause goes by its own words, not the whole note's heading")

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

        def once(task: str, tools: dict[str, ext.Tool]) -> Any:
            if "siniflandir" in tools:
                return sorts(task, tools)
            raise ext.AgentFailed("network", "Sunucuya ulaşılamıyor.")

        kentos = self.host(agent=Scripted(once))
        said = self.note(kentos, siniflandir=True)
        self.assertIn("1 hüküm çizimde denetlenecek, 1 hüküm belgesinden bakılacak", said)
        self.assertIn("yarıda kaldı: Sunucuya ulaşılamıyor.", said, "its rules are made when the server is there again")

    def test_a_documents_rules_are_opened_from_the_list(self) -> None:
        kentos = self.host()
        self.note(kentos)
        panel = kentos.panel("belgeler")
        own = panel.lists["belge"][0]
        self.assertIn("henüz okumadı", own["Yapay zekâ"])
        self.assertIn("kuralları hazırdır", str(kentos.run("belge-kurallari", on="belgeler", belgeler="paiy").message))
        self.assertIsNone(kentos.run("belge-kurallari", on="belgeler", belgeler=panel.values["oneri_belgesi"]))
        self.assertEqual((panel.tab, panel.parts["cikar"]["visible"]), ("Öneriler", True), "there it is read into rules")

    def test_an_own_rule_judges_without_an_agent(self) -> None:
        kentos = self.host()
        kentos.run("belgeler-ac")
        given = {"kural_adi": "Kurum yan bahçesi", "konu": "bahçe", "olcu": "cekme_mesafesi", "tur": "yan", "kosul": "en az", "sinir": "3,50", "dayanak": "Meclis kararı 12"}
        kentos.run("kural-olcusu", on="belgeler", olcu="cekme_mesafesi")
        for wrong, said in (({"kural_adi": ""}, "ad yazın"), ({"sinir": ""}, "sınırını yazın"), ({"sinir": "çok"}, "okunamadı"), ({"ek_kosul": "deniz kenarı"}, "anlaşılmadı")):
            with self.subTest(wrong):
                self.assertIn(said, str(kentos.run("kural-ekle", on="belgeler", **{"ek_kosul": "", **given, **wrong}).message))
        kentos.panel("belgeler").values["ek_kosul"] = ""
        kentos.run("kural-ekle", on="belgeler", **given)
        kentos.run("denetle-imar")
        found = next(f for f in self.result(kentos, "imar").of(BROKEN) if f.title == "Kurum yan bahçesi")
        self.assertEqual({(number(r.measured), number(r.wanted)) for r in found.rows if r.state == BROKEN}, {(2.6, 3.5), (3.0, 3.5)})
        self.assertIn("Meclis kararı 12", found.text)
        self.assertEqual(found.by, "kurumun kuralı")
        kentos.run("kural-sil", on="belgeler", kurallar=kentos.panel("belgeler").lists["kurallar"][0]["key"])
        # The house has four storeys: the higher ones' rule asks 3,50 m of it.
        kentos.run("kural-ekle", on="belgeler", **{**given, "sinir": "3,00 + 0,50 × (kat adedi − 3)", "ek_kosul": "kat adedi > 3", "dayanak": ""})
        kentos.run("denetle-imar")
        found = next(f for f in self.result(kentos, "imar").of(BROKEN) if f.title == "Kurum yan bahçesi")
        self.assertEqual({number(r.wanted) for r in found.rows if r.state == BROKEN}, {3.5})
        self.assertIn("kat adedi 4", found.reason, "what the limit was worked out from is said")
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
        self.assertEqual([d.name for d in store.documents() if d.own], ["Merkez Mahallesi plan notları"])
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


#: A plan note with a clause for each way a rule comes out: read alike twice, read differently, no measure for it, a paper.
MEASURED = """PLAN NOTLARI
1- Yapıların yan bahçe mesafesi 4.00 metreden az olamaz.
2- Kat yüksekliği en çok 3.50 metredir.
3- Bina cephe uzunluğu 30.00 metreyi geçemez.
4- Bina cephelerinde kullanılacak renkler belediyesince onaylanır.
"""


def row(ad: str, olcum: str, sinir: float, kosul: str = "en_az", tur: str = "hepsi") -> dict[str, Any]:
    return {"ad": ad, "olcum": olcum, "tur": tur, "kosul": kosul, "sinir": sinir, "alinti": ""}


class Lawyer(Scripted):
    """A model that sorts the note, makes rules of its clauses and judges the ones an audit asks of it."""

    def __init__(self) -> None:
        super().__init__(self.reply)
        self.read: Counter[str] = Counter()

    def reply(self, task: str, tools: dict[str, ext.Tool]) -> Any:
        if "siniflandir" in tools:
            sorted_ = {
                "4.00 metreden": {"konu": "bahçe", "bakis": "olculur", "olculer": ["cekme_mesafesi"]},
                "3.50 metredir": {"konu": "kat yüksekliği", "bakis": "olculur", "olculer": ["kat_yuksekligi"]},
                "30.00 metreyi": {"konu": "bahçe", "bakis": "olculur", "olculer": ["parsel_cephesi"]},
            }
            lines = task.split("\n")
            found = [(int(m[1]), line) for line in lines if (m := re.match(r"\s*(\d+)[).\]:-]?\s", line))]
            return tools["siniflandir"].run(satirlar=[{"no": n, **next((k for w, k in sorted_.items() if w in line), {"konu": "diğer", "bakis": "belge_ister"})} for n, line in found])
        if "kurallari_bildir" not in tools:
            if "4.00 metreden" in task:
                return reads(task, tools)
            quote = next(line.split(" ", 1)[1] for line in MEASURED.splitlines()[1:] if line.split(" ", 1)[1] in task)
            return tools["sonuc_bildir"].run(sonuc="bilgi_eksik", gerekce="Çizimde yok.", alinti=quote, eksik="bu bilgi")
        take = tools["kurallari_bildir"].run
        clause = next(w for w in ("4.00 metreden", "3.50 metredir", "30.00 metreyi") if w in task)
        self.read[clause] += 1
        if clause == "4.00 metreden":
            return take(kurallar=[row("Yan bahçe mesafesi", "cekme_mesafesi", 4.0, tur="yan")])
        if clause == "3.50 metredir":
            return take(kurallar=[row("Kat yüksekliği", "kat_yuksekligi", 3.5, "en_cok", "normal kat" if self.read[clause] == 1 else "hepsi")])
        return take(kurallar=[], elle_bakilacak="cephe uzunluğu en çok 30,00 m")


class RulesOfADocument(Case):
    """An institution's document read into rules once: a person approves them, and the audits ask nobody any more."""

    def setUp(self) -> None:
        super().setUp()
        self.agent = Lawyer()
        self.kentos = self.host(agent=self.agent)
        self.kentos.run("belgeler-ac")
        self.file = self.out / "plan-notu.txt"
        self.file.write_text(MEASURED, encoding="utf-8")
        self.said = str(self.kentos.run("belge-ekle", on="belgeler", dosya=str(self.file), ad="Merkez plan notları", kisa="Plan notu", belge_turu="plan", siniflandir=True).message)
        self.panel = self.kentos.panel("belgeler")

    def states(self) -> dict[str, str]:
        return {r["key"]: r["Durum"] for r in self.panel.lists["oneriler"]}

    def press(self, command: str, *answers: Any, **chosen: Any) -> str:
        made = self.kentos.run(command, on="belgeler", answers=answers, **chosen)
        return str(made.message) if made else ""

    def found(self, article: str) -> Any:
        self.kentos.run("denetle-tam")
        return next((f for f in self.result(self.kentos, "tam").findings if f.article == f"Plan notu madde {article}"), None)

    def test_its_rules_wait_for_a_person_and_then_judge_without_an_agent(self) -> None:
        self.assertIn("3 ölçülü hükümden 2 kural çıkarıldı. 1 hükmü iki okuma ayrı anladı. 1 hükümden kural çıkmadı.", self.said)
        self.assertEqual(self.panel.tab, "Öneriler")
        self.assertEqual(self.states(), {"1#0": "Bekliyor", "2#0": "Dikkat"})
        self.assertEqual(self.panel.values["oneriler"], "1#0")
        asked = len(self.agent.asked)
        self.kentos.run("denetle-imar")
        self.assertGreater(len(self.agent.asked), asked, "a rule that waits judges nothing: the clause is asked as any other")
        result = self.result(self.kentos, "imar")
        self.assertTrue(any("1 hükmün önerilen kuralı onayınızı bekliyor" in n for n in result.notes), result.notes)
        self.kentos.run("kurum-ac")
        self.kentos.run("ogrenilen-sil", on="kurum", answers=(True,))

        self.assertIn("Madde 1 bundan sonra yapay zekâya sorulmadan denetlenir", self.press("oneri-onayla"))
        self.assertEqual(self.panel.values["oneriler"], "2#0", "the next one that waits is shown")
        self.assertIn("ikinci okumada başka anladı", self.panel.lists["oneri"][0]["İkinci okuma"])
        self.assertIn("zaten onaylı", self.press("oneri-onayla", oneriler="1#0"))
        asked = len(self.agent.asked)
        self.kentos.run("denetle-imar")
        self.assertFalse([t for t in self.agent.asked[asked:] if "4.00 metreden" in t], "an approved rule asks nobody")
        judged = next(f for f in self.result(self.kentos, "imar").of(BROKEN) if f.article == "Plan notu madde 1")
        self.assertEqual({(number(r.measured), number(r.wanted)) for r in judged.rows if r.state == BROKEN}, {(2.6, 4.0), (3.0, 4.0)})
        self.assertEqual(judged.by, "kurumun kuralı")

    def test_a_person_corrects_a_rule_and_writes_one(self) -> None:
        typed = {"ad": "Normal kat yüksekliği", "olcu": "kat_yuksekligi", "tur": "normal kat", "kosul": "en çok", "sinir": "2,80", "ust_sinir": "", "kapsam": "her", "yalniz": "konut", "istisna": ""}
        said = self.press("oneri-duzelt", {**typed, "sinir": "iki seksen"}, typed, oneriler="2#0")
        self.assertIn("Normal kat yüksekliği düzeltildi ve onaylandı", said)
        assert self.kentos.context
        first, second = (body for _, body in self.kentos.context.asked)
        self.assertEqual([p["value"] for p in first if p.get("id") == "sinir"], ["3,5"], "the form opens with the rule as it is")
        self.assertEqual(first[0], second[0], "the clause is there to be read again")
        self.assertEqual([p["value"] for p in second if p.get("id") in ("ad", "sinir")], ["Normal kat yüksekliği", "iki seksen"])
        self.assertIsNone(self.kentos.context.wrong[0])
        field, why = self.kentos.context.wrong[1] or ("", "")
        self.assertEqual(field, "sinir")
        self.assertIn("“iki seksen” okunamadı", why)
        judged = self.found("2")
        self.assertEqual((judged.state, judged.by, {number(r.wanted) for r in judged.rows}), (BROKEN, "kurumun kuralı", {2.8}))

        self.press("oneri-ac", oneri_goster="kuralsiz")
        self.assertEqual(self.states(), {"3#0": "Kural yok"})
        self.assertIn("“Düzelt…”", self.press("oneri-onayla"))
        self.assertIn("cephe uzunluğu", self.panel.lists["oneri"][0]["Elle bakılacak"])
        self.assertTrue(self.kentos.run("oneri-duzelt", on="belgeler").cancelled, "given up, nothing is written")
        own = {**typed, "ad": "Parsel cephesi", "olcu": "parsel_cephesi", "tur": "", "sinir": "30", "yalniz": ""}
        self.press("oneri-duzelt", own)
        self.press("oneri-ac", oneri_goster="onayli")
        self.press("oneri-diger", {"ne": "yaz"}, {**own, "kosul": "en az", "sinir": "12"}, oneriler="3#0")
        self.assertEqual(self.states(), {"2#0": "Onaylı", "3#0": "Onaylı", "3#1": "Onaylı"})

    def test_a_clause_is_left_to_a_person_left_out_or_read_again(self) -> None:
        self.press("oneri-ac", oneri_goster="hepsi")
        self.assertTrue(self.kentos.run("oneri-diger", on="belgeler", oneriler="1#0").cancelled)
        self.press("oneri-diger", {"ne": "disi"}, oneriler="1#0")
        self.press("oneri-diger", {"ne": "elle"}, oneriler="3#0")
        self.press("oneri-diger", {"ne": "kural"}, oneriler="2#0")
        self.assertEqual(self.states(), {"1#0": "Denetim dışı", "2#0": "Kural yok", "3#0": "Elle"})
        self.press("oneri-diger", {"ne": "yeniden"}, oneriler="2#0")
        self.assertNotIn("2#0", self.states())
        asked = len(self.agent.asked)
        self.assertIsNone(self.found("1"), "a clause left out is looked at no more")
        self.assertFalse([t for t in self.agent.asked[asked:] if "4.00 metreden" in t or "30.00 metreyi" in t])
        papers = {p.article: p.why for p in self.result(self.kentos, "tam").papers}
        self.assertEqual(papers["Plan notu madde 3"], "cephe uzunluğu en çok 30,00 m")

        self.assertIn("1 ölçülü hükümden", self.press("oneri-cikar"), "only what was forgotten is read again")
        self.press("oneri-diger", {"ne": "al"}, oneriler="1#0", oneri_goster="hepsi")
        self.assertEqual(self.states()["1#0"], "Bekliyor")
        self.press("oneri-onayla", oneriler="1#0")
        self.press("oneri-diger", {"ne": "onay"}, oneriler="1#0")
        self.assertEqual(self.states()["1#0"], "Bekliyor")

    def test_a_new_text_and_another_computer_keep_what_was_approved(self) -> None:
        self.press("oneri-onayla", oneriler="1#0")
        own = self.panel.values["oneri_belgesi"]
        self.file.write_text(MEASURED.replace("3.50 metredir", "3.40 metredir"), encoding="utf-8")
        said = self.press("belge-ekle", dosya=str(self.file), yerine=own, siniflandir=False)
        self.assertIn("4 hükmün 3 tanesi aynı kaldı", said)
        self.press("oneri-ac", oneri_belgesi=own, oneri_goster="hepsi")
        self.assertEqual(self.states(), {"1#0": "Onaylı", "3#0": "Kural yok"}, "the changed clause is to be read again")
        self.assertIn("1 hüküm yeni ya da değişti", self.panel.parts["oneri_sozu"]["text"])
        self.assertEqual(self.found("1").by, "kurumun kuralı")

        pack = self.out / "kurum.zip"
        self.kentos.run("paket-yaz", on="kurum", paket_yeri=str(pack))
        other = Host(FOLDER, self.kentos.doc, self.out / "oteki")
        other.run("kurum-ac")
        other.run("paket-al", on="kurum", paket_dosyasi=str(pack), answers=(True,))
        other.run("denetle-imar")
        self.assertEqual(next(f for f in self.result(other, "imar").of(BROKEN) if f.article == "Plan notu madde 1").by, "kurumun kuralı", "another computer needs no approval, and no agent")

    def test_without_an_agent_a_document_is_added_all_the_same(self) -> None:
        kentos = self.host()
        kentos.run("belgeler-ac")
        said = str(kentos.run("belge-ekle", on="belgeler", dosya=str(self.file), ad="Not", belge_turu="plan", siniflandir=True).message)
        self.assertIn("4 hüküm. Yapay zekâ okumadı: Yapay zekâ ajanı ayarlı değil.", said)
        self.assertEqual(kentos.panel("belgeler").tab, "Belgeler")
        self.assertIn("kendi belgenizi ekleyin", str(kentos.run("oneri-onayla", on="belgeler", oneri_belgesi=NONE).message))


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
            used |= {str(v) for key in ("command", "onChange", "onSelect", "onDocument") for v in _values(json.loads(file.read_text(encoding="utf-8")), key)}
        self.assertEqual(commands, used)


def _values(held: Any, name: str) -> list[Any]:
    if isinstance(held, dict):
        return [v for k, v in held.items() if k == name] + [x for v in held.values() for x in _values(v, name)]
    return [x for v in held for x in _values(v, name)] if isinstance(held, list) else []


if __name__ == "__main__":
    unittest.main()
