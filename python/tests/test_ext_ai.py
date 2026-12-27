"""``ctx.ai`` (kentos.ext_ai, docs/adr/9521) against a stand-in for KentOS and its model: what a small model gets wrong
is read or sent back with the right form, nothing runs away, a busy server is waited for, Durdur ends it. No network."""

from __future__ import annotations

import json
import threading
import unittest
from collections.abc import Callable
from typing import Any

from kentos import _native, ext

Said = dict[str, Any]


def call(name: str, given: Any, id: str = "c1", tokens: int = 0) -> Said:
    """The model calls a tool."""
    said: Said = {"call": {"id": id, "name": name, "input": given}}
    if tokens:
        said["usage"] = {"input": tokens, "cached": 0, "output": 5}
    return said


def text(words: str) -> Said:
    """The model answers in words."""
    return {"done": {"text": words}, "usage": {"input": 40, "cached": 10, "output": 8}}


def failed(kind: str, message: str = "olmadı", after: float | None = None) -> Said:
    return {"failed": {"kind": kind, "message": message, "retryAfter": after}, "usage": {}}


class Kentos:
    """KentOS's side of ``ai.…``: gives what the script says next, one conversation after another, and keeps what it
    was asked. A script's item may be a function of the last request, to answer by what the tool gave."""

    def __init__(self, *script: Said | Callable[[Said], Said], agent: Said | None = None) -> None:
        self.script = list(script)
        self.agent = agent or {"name": "Büro", "provider": "Ollama", "model": "küçük", "local": False, "near": True}
        self.asked: list[tuple[str, Said]] = []
        self.told: list[Said] = []
        self.stop = threading.Event()
        self.turns = 0
        self.open: set[int] = set()
        self._guard = threading.Lock()

    def ask(self, method: str, params: Said) -> Any:
        with self._guard:
            self.asked.append((method, json.loads(json.dumps(params))))
            if self.stop.is_set():
                raise _native.HostError("stopped", "Çalıştırma durduruldu.")
            if method == "ai.agent":
                return self.agent
            if method == "ai.start":
                self.turns += 1
                self.open.discard(int(params.get("follow", 0)))
                self.open.add(self.turns)
                return {"turn": self.turns}
            if method == "ai.stop":
                self.open.discard(params["turn"])
                return True
            says = self.script.pop(0)
        return says(params) if callable(says) else says

    def sent(self, method: str) -> list[Said]:
        return [p for m, p in self.asked if m == method]


def rooms(kat: str | None = None) -> list[Said]:
    if kat == "çatı":
        raise ext.TryAgain("“çatı” katı yok. Katlar: zemin, 1.")
    return [{"ad": "Yatak odası", "alan": 12.4000004}, {"ad": "Banyo", "alan": 3.1}]


def verdict(sonuc: str, gerekce: str, olcu: float | None = None) -> Said:
    if sonuc == "aykiri" and olcu is None:
        raise ext.TryAgain("Aykırı sonuçta olcu gerekir: ölçtüğün değeri yaz.")
    return {"sonuc": sonuc, "gerekce": gerekce, "olcu": olcu}


ROOMS = ext.Tool("mahaller", "Kattaki mahaller.", rooms, kat=ext.Field("text", "Kat", required=False))
VERDICT = ext.Tool(
    "sonuc_bildir",
    "Sonucu bildirir.",
    verdict,
    sonuc=ext.Field("choice", "Karar", options=["uygun", "aykiri", "bilgi_eksik"]),
    gerekce=ext.Field("text", "Tek cümle"),
    olcu=ext.Field("number", "Ölçülen", required=False, unit="m"),
)


def context(kentos: Kentos) -> ext.CommandContext:
    link = ext._Link(kentos.told.append, 1, kentos.stop, kentos.ask)
    return ext.CommandContext(link, None)


class AskTest(unittest.TestCase):
    def ask(self, *script: Any, **more: Any) -> tuple[ext.AgentReply, Kentos]:
        kentos = Kentos(*script)
        given: dict[str, Any] = {"tools": [ROOMS], "finish": VERDICT, "system": "Denetle.", **more}
        return context(kentos).ai.ask("Yatak odası en az 9 m² mi?", **given), kentos

    def test_the_model_measures_with_a_tool_and_ends_with_its_verdict(self) -> None:
        heard: list[str] = []
        reply, kentos = self.ask(
            call("mahaller", {"kat": "zemin"}, tokens=900),
            call("sonuc_bildir", {"sonuc": "uygun", "gerekce": "12,4 m²"}, id="c2"),
            watch=lambda c: heard.append(c.name),
        )
        self.assertEqual(reply.value, {"sonuc": "uygun", "gerekce": "12,4 m²", "olcu": None})
        self.assertIsNone(reply.why)
        self.assertEqual(heard, ["mahaller", "sonuc_bildir"])
        begun = kentos.sent("ai.start")[0]
        self.assertEqual([t["name"] for t in begun["tools"]], ["mahaller", "sonuc_bildir"])
        self.assertIn("sonuc_bildir aracını çağırarak", begun["system"])
        self.assertEqual(begun["tools"][1]["inputSchema"]["required"], ["sonuc", "gerekce"])
        self.assertEqual(begun["tools"][1]["inputSchema"]["properties"]["olcu"]["description"], "Ölçülen (m)")
        # The tool's answer went back short: four decimals are plenty for a model.
        answer = kentos.sent("ai.next")[1]["answer"]
        self.assertEqual((answer["id"], answer["value"][0]["alan"]), ("c1", 12.4))
        self.assertEqual(reply.usage.input, 900)
        self.assertFalse(kentos.open, "the conversation is let go of")

    def test_a_call_written_a_little_wrong_is_read(self) -> None:
        for given in (
            {"Sonuç": "UYGUN", "Gerekçe": "tamam", "Ölçü": "3,50 m"},
            {"input": {"sonuc": "Uygun.", "gerekce": "tamam", "olcu": 3.5}},
            '{"sonuc": "uygun", "gerekce": "tamam", "olcu": "350 cm"}',
            '```json\n{"sonuc": "uygun", "gerekce": "tamam", "olcu": 3.5}\n```',
            {"arguments": '{"sonuc": "uygun", "gerekce": "tamam", "olcu": "3.5"}', },
            {"sonuc": "uygun", "gerekcesi": "tamam", "olcu": 3.5, "fazla": 1},
        ):
            reply, _ = self.ask(call("sonuc-bildir", given))
            self.assertEqual(reply.value, {"sonuc": "uygun", "gerekce": "tamam", "olcu": 3.5}, given)

    def test_other_words_for_a_choice_are_read(self) -> None:
        bound = ext.Field("choice", "Koşul", options=["en_az", "en_cok"], also={"en fazla": "en_cok", "azami": "en_cok", "≤": "en_cok"})
        tool = ext.Tool("sinir", "Sınırı alır.", lambda kosul: kosul, kosul=bound)
        for said, meant in {"en çok": "en_cok", "En Fazla": "en_cok", "AZAMİ": "en_cok", "≤": "en_cok", "en az": "en_az"}.items():
            self.assertEqual(tool.read({"kosul": said}), {"kosul": meant}, said)
        # A sign it was not told is none of them, and the model is offered the options alone.
        for said in (">", "eşit"):
            with self.assertRaisesRegex(ext.TryAgain, "en_az, en_cok"):
                tool.read({"kosul": said})
        self.assertEqual(tool.spec()["inputSchema"]["properties"]["kosul"]["enum"], ["en_az", "en_cok"])
        with self.assertRaisesRegex(ValueError, "arasında"):
            ext.Field("choice", "Koşul", options=["en_az"], also={"arası": "arasında"})

    def test_what_cannot_be_read_is_sent_back_with_the_right_form(self) -> None:
        reply, kentos = self.ask(
            call("sonuc_bildir", {"sonuc": "uygun"}),
            call("sonuc_bildir", {"sonuc": "olur", "gerekce": "x"}),
            call("sonuc_bildir", {"sonuc": "aykiri", "gerekce": "dar"}),
        )
        said = [p["answer"]["error"] for p in kentos.sent("ai.next")[1:]]
        self.assertIn("Eksik alan: gerekce", said[0])
        self.assertIn('sonuc_bildir {"sonuc": "uygun", "gerekce": "…"}', said[0])
        self.assertIn("uygun, aykiri, bilgi_eksik", said[1])
        # Refused three times by its function: no verdict, and why.
        self.assertIsNone(reply.value)
        self.assertIn("Aykırı sonuçta olcu gerekir", reply.why or "")

    def test_an_unknown_tool_and_a_tools_own_refusal_are_said(self) -> None:
        reply, kentos = self.ask(
            call("odalari_getir", {}),
            call("mahaller", {"kat": "çatı"}),
            call("Mahaller", {"kat": "zemin"}),
            call("sonuc_bildir", {"sonuc": "uygun", "gerekce": "x"}),
        )
        said = [p["answer"] for p in kentos.sent("ai.next")[1:]]
        self.assertIn("Araçlar: mahaller, sonuc_bildir", said[0]["error"])
        self.assertIn("Katlar: zemin, 1", said[1]["error"])
        self.assertEqual(said[2]["value"][0]["ad"], "Yatak odası")
        self.assertEqual([c.ok for c in reply.calls], [False, False, True, True])

    def test_a_loop_is_answered_from_before_and_the_calls_end(self) -> None:
        reply, kentos = self.ask(
            call("mahaller", {"kat": "zemin"}),
            call("mahaller", {"kat": "zemin"}),
            call("mahaller", {"kat": "1"}),
            call("mahaller", {"kat": "2"}),
            call("mahaller", {"kat": "3"}),
            call("mahaller", {"kat": "4"}),
            max_calls=3,
        )
        said = [p["answer"] for p in kentos.sent("ai.next")[1:]]
        self.assertIn("daha önce çağırdın", said[1]["value"]["not"])
        self.assertIn("Araç hakkın bitti", said[3]["error"])
        self.assertIsNone(reply.value)
        self.assertIn("3 araç çağrısında", reply.why or "")

    def test_a_model_that_writes_its_calls_is_read_from_its_words(self) -> None:
        reply, kentos = self.ask(
            text('<think>{"arac": "mahaller"} mi?</think> Bakıyorum: {"name": "mahaller", "arguments": {"kat": "1"}}'),
            text('```json\n{"sonuc": "uygun", "gerekce": "12,4 m²"}\n```'),
        )
        self.assertEqual(reply.value["sonuc"], "uygun")
        self.assertEqual([c.name for c in reply.calls], ["mahaller", "sonuc_bildir"])
        self.assertIn("mahaller aracının sonucu", kentos.sent("ai.start")[1]["text"])

    def test_plain_words_are_asked_again_twice_then_left(self) -> None:
        reply, kentos = self.ask(text("Bence uygun."), text("Uygun dedim."), text("Uygun."))
        self.assertIsNone(reply.value)
        self.assertIn("Uygun.", reply.why or "")
        self.assertIn('"gerekce": "…"', kentos.sent("ai.start")[1]["text"])
        self.assertEqual(len(kentos.sent("ai.start")), 3)

    def test_without_a_last_tool_the_words_are_the_answer(self) -> None:
        reply, _ = self.ask(text("Merhaba."), finish=None, tools=[])
        self.assertEqual((reply.text, reply.usage.cached), ("Merhaba.", 10))

    def test_a_server_that_refuses_tools_is_told_them_in_words(self) -> None:
        kentos = Kentos(
            failed("badRequest", "Ollama: küçük does not support tools"),
            text('{"arac": "sonuc_bildir", "girdi": {"sonuc": "uygun", "gerekce": "x"}}'),
            text('{"arac": "sonuc_bildir", "girdi": {"sonuc": "uygun", "gerekce": "y"}}'),
        )
        ai = context(kentos).ai
        self.assertEqual(ai.ask("?", finish=VERDICT).value["gerekce"], "x")
        begun = kentos.sent("ai.start")
        self.assertNotIn("tools", begun[1])
        self.assertIn('"sonuc": <uygun | aykiri | bilgi_eksik: Karar>', begun[1]["system"])
        # Known from then on.
        self.assertEqual(ai.ask("?", finish=VERDICT).value["gerekce"], "y")
        self.assertNotIn("tools", kentos.sent("ai.start")[2])

    def test_a_busy_server_is_waited_for_and_a_refused_key_is_not(self) -> None:
        reply, kentos = self.ask(
            failed("rateLimit", after=0.01),
            failed("network", after=0.01),
            call("sonuc_bildir", {"sonuc": "uygun", "gerekce": "x"}),
        )
        self.assertEqual(reply.value["sonuc"], "uygun")
        self.assertEqual([p.get("text") for p in kentos.sent("ai.start")[1:]], ["", ""])
        with self.assertRaises(ext.AgentFailed) as refused:
            self.ask(failed("auth", "Anahtar geçersiz."))
        self.assertEqual((refused.exception.kind, str(refused.exception)), ("auth", "Anahtar geçersiz."))

    def test_a_server_that_is_off_is_asked_once_more_and_told(self) -> None:
        off = failed("network", "Sunucu yanıt vermiyor.", after=0.01)
        kentos = Kentos(*[off] * 5)
        with self.assertRaises(ext.AgentFailed) as gone:
            context(kentos).ai.ask("?", finish=VERDICT)
        self.assertEqual((gone.exception.kind, str(gone.exception)), ("network", "Sunucu yanıt vermiyor."))
        self.assertEqual(len(kentos.sent("ai.start")), 2, "nobody waits a minute for what is not there")
        # One that answered before in this run is waited for: it has only broken off.
        kentos = Kentos(text("Merhaba."), *[off] * 4, text("Buradayım."))
        ai = context(kentos).ai
        self.assertEqual([ai.ask("?").text, ai.ask("?").text], ["Merhaba.", "Buradayım."])

    def test_the_run_says_what_it_waits_for(self) -> None:
        kentos = Kentos(failed("rateLimit", after=0.01), text("Merhaba."), failed("stream", after=0.01), text("Evet."))
        ctx = context(kentos)
        ctx.ai.ask("?")
        ctx.progress(2, 5, "Madde 6")
        ctx.ai.ask("?")
        self.assertEqual(
            [(m["done"], m.get("total"), m["text"]) for m in kentos.told],
            [
                (0, None, "Yapay zekâ meşgul; 1 sn sonra yeniden sorulacak"),
                (0, None, "Yapay zekâya yeniden soruluyor"),
                (2, 5, "Madde 6"),
                (2, 5, "Yapay zekânın yanıtı yarıda kaldı; 1 sn sonra yeniden sorulacak"),
                (2, 5, "Madde 6"),
            ],
        )

    def test_a_context_that_dropped_the_question_is_noticed(self) -> None:
        with self.assertRaises(ext.AgentFailed) as cut:
            self.ask(call("mahaller", {}, tokens=2048), system="Madde metni. " * 3000)
        self.assertEqual(cut.exception.kind, "contextCut")
        self.assertIn("16384", str(cut.exception))
        # A server that counts only what it had not cached says a small number: nothing is wrong.
        reply, _ = self.ask(
            call("sonuc_bildir", {"sonuc": "uygun", "gerekce": "x"}, tokens=12), system="Madde metni. " * 3000
        )
        self.assertEqual(reply.value["sonuc"], "uygun")

    def test_long_lists_are_cut_and_say_so(self) -> None:
        many = ext.Tool("hepsi", "Hepsi.", lambda: [{"ad": f"Mahal {i}", "alan": i} for i in range(2000)])
        _, kentos = self.ask(
            call("hepsi", {}), call("sonuc_bildir", {"sonuc": "uygun", "gerekce": "x"}), tools=[many]
        )
        given = kentos.sent("ai.next")[1]["answer"]["value"]
        self.assertIn("2000 satırın ilk", given["kesildi"])
        self.assertLessEqual(len(json.dumps(given, ensure_ascii=False, separators=(",", ":"))), 6000)

    def test_the_agents_refusals_are_the_users_words(self) -> None:
        class Refusing(Kentos):
            def ask(self, method: str, params: Said) -> Any:
                raise _native.HostError("no_agent", "Henüz bir yapay zekâ ajanı yok.")

        with self.assertRaises(ext.NoAgent) as none:
            context(Refusing()).ai.info()
        self.assertEqual(str(none.exception), "Henüz bir yapay zekâ ajanı yok.")

    def test_durdur_ends_a_question(self) -> None:
        def pressed(_params: Said) -> Said:
            kentos.stop.set()
            return call("mahaller", {})

        kentos = Kentos(pressed)
        with self.assertRaises(ext.Stopped):
            context(kentos).ai.ask("?", tools=[ROOMS], finish=VERDICT)


class EachTest(unittest.TestCase):
    def test_several_questions_go_at_once_and_come_as_they_end(self) -> None:
        kentos = Kentos(*[call("sonuc_bildir", {"sonuc": "uygun", "gerekce": str(i)}) for i in range(9)])
        ai = context(kentos).ai
        done = dict(ai.each(range(9), lambda n: ai.ask(f"{n}?", finish=VERDICT).value["sonuc"]))
        self.assertEqual(done, dict.fromkeys(range(9), "uygun"))
        self.assertFalse(kentos.open)

    def test_an_error_ends_them_all(self) -> None:
        kentos = Kentos(*[failed("auth", "Anahtar geçersiz.")] * 9)
        ai = context(kentos).ai
        with self.assertRaises(ext.AgentFailed):
            list(ai.each(range(9), lambda n: ai.ask(f"{n}?", finish=VERDICT)))
        self.assertLess(len(kentos.sent("ai.start")), 9)


class CheckTest(unittest.TestCase):
    def test_the_agent_is_tried_with_a_long_text(self) -> None:
        good = context(Kentos(call("sayiyi_bildir", {"sayi": 4271}, tokens=9000))).ai.check()
        self.assertTrue(good.ok and good.calls_tools, good)
        words = context(Kentos(text('{"sayi": 4271}'))).ai.check()
        self.assertTrue(words.ok and not words.calls_tools, words)
        wrong = context(Kentos(call("sayiyi_bildir", {"sayi": 12}))).ai.check()
        self.assertFalse(wrong.ok)
        self.assertIn("OLLAMA_CONTEXT_LENGTH", wrong.words)
        cut = context(Kentos(call("sayiyi_bildir", {"sayi": 12}, tokens=2048))).ai.check()
        self.assertFalse(cut.ok)
        off = context(Kentos(*[failed("auth", "Anahtar geçersiz.")])).ai.check()
        self.assertEqual((off.ok, off.words), (False, "Anahtar geçersiz."))


if __name__ == "__main__":
    unittest.main()
