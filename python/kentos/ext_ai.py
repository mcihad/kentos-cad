"""``ctx.ai``: the user's own AI agent, asked by an extension (docs/adr/9521).

KentOS keeps the agents (Uygulama ayarları › Yapay zekâ): a provider's, the office's own model server, one on this
computer. An extension the user granted ``ai.agent`` puts its questions to the one chosen there and never sees its key
or its address. The model calls the extension's tools, which answer here, in the extension's process::

    from kentos import ext

    rooms = ext.Tool("mahaller", "Kattaki mahalleri alanlarıyla verir.", list_rooms,
                     kat=ext.Field("text", "Katın adı", required=False))
    verdict = ext.Tool("sonuc_bildir", "Denetimin sonucunu bildirir.", check_verdict,
                       sonuc=ext.Field("choice", "Karar", options=["uygun", "aykiri", "belirsiz"]),
                       gerekce=ext.Field("text", "Tek cümle"))
    reply = ctx.ai.ask("Yatak odaları en az 9 m² mi?", system="…", tools=[rooms], finish=verdict)
    reply.value      # what check_verdict returned; None when the model did not get there (reply.why)

It is made so that a small model works as well as it can, whoever runs it:

- **The end is a tool too** (``finish``). Its function checks what the model says; :class:`TryAgain` sends it back with
  the reason. What it returns ends the question at once, without another round to the model.
- **A call is read kindly:** a field's name written a little differently, a number written as text (``"3,50 m"``), a
  choice in capitals, an input wrapped in another object. What cannot be read is said with the right form of the call.
- **A model that cannot call tools** writes the call as text; it is read from there. A server that refuses tools is
  asked the same in words.
- **Nothing runs away:** a tool called twice with the same input is answered from before, the calls are counted, the
  model is told when they end, long lists are cut and say so.
- **A server that reads less than it is sent is noticed** (a local server's short context drops the question's
  beginning without a word): :class:`AgentFailed` ``contextCut``. ``ctx.ai.check()`` tries the agent before a long work.
- **A busy server is waited for** and the run says so; one that never answered is asked once more and told, for it is
  off or its address is wrong. Durdur ends everything at once (:class:`kentos.ext.Stopped`).
"""

from __future__ import annotations

import difflib
import json
import math
import re
import threading
import time
from collections.abc import Callable, Iterable, Iterator, Mapping, Sequence
from concurrent.futures import FIRST_COMPLETED, Future, ThreadPoolExecutor, wait
from dataclasses import dataclass, field
from typing import Any, Literal, TypeVar

from . import _native

T = TypeVar("T")
R = TypeVar("R")

#: How often a request a busy server did not answer is sent again, and the seconds between.
RETRY_WAITS = (2.0, 6.0, 15.0, 40.0)

#: The failures a second try may mend, and what the run says while it waits for it.
_WAITS_FOR = {
    "network": "Yapay zekâ yanıt vermiyor",
    "stream": "Yapay zekânın yanıtı yarıda kaldı",
    "rateLimit": "Yapay zekâ meşgul",
    "overloaded": "Yapay zekâ meşgul",
}

#: The most characters of a tool's answer the model is given.
MOST_RESULT = 6_000

#: The characters a token carries at the very most, whatever the model and the language (Turkish text comes to about
#: three): a server that counts fewer tokens than this says it was sent did not read all of it.
MOST_IN_A_TOKEN = 7

#: What to do about a context too short, for the user.
CONTEXT_WORDS = (
    "Sunucuda modelin bağlam uzunluğunu en az 16384 yapın (Ollama'da OLLAMA_CONTEXT_LENGTH=16384 ortam değişkeni) ve "
    "yeniden deneyin."
)

FieldKind = Literal["text", "number", "integer", "flag", "choice", "texts", "rows"]


class TryAgain(Exception):
    """Raised by a tool's function: what is wrong with the call and what to do, for the model to read and mend. The
    model calls again; the words are its only help, so say the right value or where to find it."""


class AgentFailed(Exception):
    """The agent could not be asked, or did not answer: ``kind`` (``auth``, ``rateLimit``, ``overloaded``, ``network``,
    ``stream``, ``badRequest``, ``budget``, ``refused``, ``valuesWithheld``, ``contextCut``) and the words for the
    user."""

    def __init__(self, kind: str, message: str) -> None:
        super().__init__(message)
        self.kind = kind


class NoAgent(AgentFailed):
    """The user set no AI agent up, or its key is missing: the message says where to."""


@dataclass(frozen=True)
class Field:
    """A tool's input: its kind (``text``, ``number``, ``integer``, ``flag``: yes or no, ``choice``: one of
    ``options``, ``texts``: a list of texts, ``rows``: a list of objects of ``fields``), what it is, whether it is
    needed. ``unit`` is written into its description (``m``, ``m²``). ``also`` names the other words a model writes for
    an option (``{"en fazla": "en_cok", "≤": "en_cok"}``): each costs a small model one call less."""

    kind: FieldKind
    about: str
    required: bool = True
    options: Sequence[str] = ()
    unit: str | None = None
    fields: Mapping[str, Field] | None = None
    also: Mapping[str, str] | None = None

    def __post_init__(self) -> None:
        if strange := sorted(set((self.also or {}).values()) - set(self.options)):
            raise ValueError(f"also yalnız options'taki bir seçeneği gösterir; {', '.join(strange)} orada yok.")

    def schema(self) -> dict[str, Any]:
        """Its JSON Schema."""
        about = f"{self.about} ({self.unit})" if self.unit else self.about
        if self.kind == "number":
            return {"type": "number", "description": about}
        if self.kind == "integer":
            return {"type": "integer", "description": about}
        if self.kind == "flag":
            return {"type": "boolean", "description": about}
        if self.kind == "choice":
            return {"type": "string", "enum": list(self.options), "description": about}
        if self.kind == "texts":
            item: dict[str, Any] = {"type": "string"}
            if self.options:
                item["enum"] = list(self.options)
            return {"type": "array", "items": item, "description": about}
        if self.kind == "rows":
            return {"type": "array", "items": _object_schema(self.fields or {}), "description": about}
        return {"type": "string", "description": about}

    def _example(self) -> Any:
        if self.kind in ("number", "integer"):
            return 1
        if self.kind == "flag":
            return True
        if self.kind == "choice":
            return self.options[0] if self.options else "…"
        if self.kind == "texts":
            return [self.options[0] if self.options else "…"]
        if self.kind == "rows":
            return [{n: f._example() for n, f in (self.fields or {}).items() if f.required}]
        return "…"

    def _words(self) -> str:
        """In a line, for a model told its tools in words."""
        kinds = {"text": "metin", "number": "sayı", "integer": "tam sayı", "flag": "true/false", "texts": "metin listesi"}
        if self.kind == "choice":
            what = " | ".join(self.options)
        elif self.kind == "rows":
            inner = ", ".join(f'"{n}": {f._words()}' for n, f in (self.fields or {}).items())
            what = f"[{{{inner}}}]"
        else:
            what = kinds[self.kind]
        unit = f", {self.unit}" if self.unit else ""
        return f"<{what}{unit}{'' if self.required else ', isteğe bağlı'}: {self.about}>"


def _object_schema(fields: Mapping[str, Field]) -> dict[str, Any]:
    out: dict[str, Any] = {"type": "object", "properties": {n: f.schema() for n, f in fields.items()}}
    needed = [n for n, f in fields.items() if f.required]
    if needed:
        out["required"] = needed
    return out


class Tool:
    """A tool the model may call: ``name`` (small letters, digits, ``_``), ``about`` (when to use it and what it gives,
    in a sentence or two), ``run`` (called with the fields the model gave, by name; returns what JSON can hold) and its
    inputs, each a :class:`Field` given by name. Few tools with few plain inputs work best."""

    __slots__ = ("name", "about", "run", "fields")

    def __init__(self, name: str, about: str, run: Callable[..., Any], /, **fields: Field) -> None:
        if not re.fullmatch(r"[a-z][a-z0-9_]{0,47}", name):
            raise ValueError(f"“{name}” bir araç adı olamaz: küçük harf, rakam ve _ (ör. mahal_listesi).")
        self.name = name
        self.about = about
        self.run = run
        self.fields: dict[str, Field] = dict(fields)

    def spec(self) -> dict[str, Any]:
        """As KentOS offers it to the model."""
        return {"name": self.name, "description": self.about, "inputSchema": _object_schema(self.fields)}

    def example(self) -> dict[str, Any]:
        """A call's input in the right form, with its needed fields."""
        return {n: f._example() for n, f in self.fields.items() if f.required}

    def read(self, raw: Any) -> dict[str, Any]:
        """What the model wrote as the function's inputs; :class:`TryAgain` when it cannot be read, with the right
        form."""
        return _read_object(raw, self.fields, self.name)


@dataclass
class AgentCall:
    """A tool the model called: its input as read, what it was given back, whether that was an answer or a refusal."""

    name: str
    input: dict[str, Any]
    result: Any
    ok: bool = True
    seconds: float = 0.0


@dataclass
class AgentUsage:
    """The tokens spent: sent, of them found in the provider's cache, written by the model."""

    input: int = 0
    cached: int = 0
    output: int = 0

    @property
    def total(self) -> int:
        """Sent and written."""
        return self.input + self.output

    def __iadd__(self, other: AgentUsage) -> AgentUsage:
        self.input += other.input
        self.cached += other.cached
        self.output += other.output
        return self


@dataclass
class AgentReply:
    """What a question came to: ``value`` (what ``finish`` returned; None when the model did not get there, ``why``
    saying it), the model's last ``text``, every tool ``calls`` in order, the tokens."""

    value: Any = None
    why: str | None = None
    text: str = ""
    calls: list[AgentCall] = field(default_factory=list)
    usage: AgentUsage = field(default_factory=AgentUsage)


@dataclass(frozen=True)
class AgentInfo:
    """The agent that answers: the name the user gave it, its provider and model, whether it runs on this computer
    (``local``) or in the office's own network (``near``: what it is sent does not leave the office)."""

    name: str
    provider: str
    model: str
    local: bool = False
    near: bool = False


@dataclass(frozen=True)
class AgentCheck:
    """What trying the agent showed (:meth:`Agent.check`): whether it can do an extension's work (``ok``), said for the
    user (``words``), whether it calls tools itself or writes them in words, and the seconds an answer took."""

    ok: bool
    words: str
    calls_tools: bool = True
    seconds: float = 0.0


class Agent:
    """The user's AI agent, as an extension asks it (``ctx.ai``). Needs the ``ai.agent`` capability."""

    def __init__(self, link: Any) -> None:
        self._link = link
        self._info: AgentInfo | None = None
        # A server that refuses tools is told them in words from then on.
        self._in_words = False
        # Whether it called one itself, as a tool and not as text.
        self._calls_seen = False
        # Whether it answered at all, be it that it is busy.
        self._reached = False
        #: What every question asked so far spent.
        self.usage = AgentUsage()
        self._open: set[int] = set()
        self._guard = threading.Lock()

    # -------------------------------------------------------------- the agent

    def info(self) -> AgentInfo:
        """The agent that would answer; :class:`NoAgent` when the user set none up."""
        if self._info is None:
            raw = self._host("ai.agent", {})
            self._info = AgentInfo(
                name=str(raw.get("name", "")),
                provider=str(raw.get("provider", "")),
                model=str(raw.get("model", "")),
                local=bool(raw.get("local")),
                near=bool(raw.get("near")),
            )
        return self._info

    def check(self, reads: int = 24_000) -> AgentCheck:
        """Tries the agent once, as a long work will use it: a text of ``reads`` characters with a number at its very
        beginning, to be given back by calling a tool. A server that is off, a model that cannot call tools and one whose
        context is too short are found here, not in the middle of the work."""
        number = 4271
        lines = "\n".join(f"{i}. satır: bu satırda aranan sayı yoktur." for i in range(1, max(2, reads // 45)))
        tell = Tool("sayiyi_bildir", "Metnin ilk satırında yazan sayıyı bildirir.", lambda sayi: sayi,
                    sayi=Field("integer", "İlk satırdaki sayı"))
        began = time.monotonic()
        try:
            reply = self.ask(
                f"Aranan sayı: {number}\n{lines}\n\nİlk satırda yazan aranan sayıyı sayiyi_bildir aracıyla bildir.",
                system="Metni oku ve istenen sayıyı bildir.",
                finish=tell,
            )
        except AgentFailed as e:
            return AgentCheck(False, str(e))
        seconds = time.monotonic() - began
        calls_tools = not self._in_words and self._calls_seen
        if reply.value != number:
            return AgentCheck(
                False,
                "Model uzun bir metnin başındaki sayıyı bulup bildiremedi: bağlamı kısa ya da araç kullanamıyor. "
                f"{CONTEXT_WORDS}",
                calls_tools,
                seconds,
            )
        how = "araçları çağırıyor" if calls_tools else "araçları yazıyla çağırıyor (daha yavaş ve daha az güvenilir)"
        return AgentCheck(True, f"Model yanıt verdi ve {how}: {seconds:.0f} sn.", calls_tools, seconds)

    # ------------------------------------------------------------- a question

    def ask(
        self,
        task: str,
        *,
        system: str = "",
        tools: Sequence[Tool] = (),
        finish: Tool | None = None,
        max_calls: int = 12,
        max_refusals: int = 3,
        watch: Callable[[AgentCall], None] | None = None,
    ) -> AgentReply:
        """Puts ``task`` to the agent and lets it call ``tools`` until it calls ``finish`` (or, without one, answers in
        words: ``reply.text``). At most ``max_calls`` tool calls; ``finish`` refused ``max_refusals`` times ends it with
        ``value`` None. ``watch`` hears every call as it is answered. Waits; :class:`kentos.ext.Stopped` on Durdur,
        :class:`AgentFailed` when the agent cannot be reached or its limit is spent."""
        return _Question(self, task, system, list(tools), finish, max_calls, max_refusals, watch).run()

    def each(
        self, items: Iterable[T], work: Callable[[T], R], *, at_once: int | None = None
    ) -> Iterator[tuple[T, R]]:
        """Runs ``work`` (which asks the agent) on every item, several at a time, and gives each with its answer as they
        come. ``at_once``: 4 with a provider's agent, 2 with a server of the office or this computer. An error of one
        ends all and is raised here."""
        info = self.info()
        lanes = max(1, min(8, at_once if at_once else (2 if info.near else 4)))
        todo = list(items)
        with ThreadPoolExecutor(max_workers=lanes, thread_name_prefix="kentos-ajan") as pool:
            running: dict[Future[R], T] = {}
            at = 0
            try:
                while at < len(todo) or running:
                    self._check()
                    while at < len(todo) and len(running) < lanes:
                        running[pool.submit(work, todo[at])] = todo[at]
                        at += 1
                    done, _ = wait(running, timeout=0.25, return_when=FIRST_COMPLETED)
                    for one in done:
                        yield running.pop(one), one.result()
            finally:
                # Left early (an error, Durdur, the caller's break): the questions still open are given up.
                for one in running:
                    one.cancel()
                if running:
                    self._give_up()

    # ---------------------------------------------------------------- inside

    def _check(self) -> None:
        if self._link.stop.is_set():
            from .ext import Stopped

            raise Stopped()

    def _give_up(self) -> None:
        with self._guard:
            turns = list(self._open)
        for turn in turns:
            try:
                self._link.ask("ai.stop", {"turn": turn})
            except _native.HostError:
                pass

    def _pause(self, seconds: float, why: str) -> None:
        self._link.waiting(f"{why}; {max(1, round(seconds))} sn sonra yeniden sorulacak")
        self._link.stop.wait(seconds)
        self._check()
        self._link.waiting(None)

    def _host(self, method: str, params: dict[str, Any]) -> Any:
        """Asks KentOS; its refusals as this module's errors."""
        self._check()
        try:
            return self._link.ask(method, params)
        except _native.HostError as e:
            code, words = (str(e.args[0]), str(e.args[1])) if len(e.args) == 2 else ("host", str(e))
            if code == "stopped":
                from .ext import Stopped

                raise Stopped() from None
            if code in ("no_agent", "no_key"):
                raise NoAgent("auth", words) from None
            kinds = {
                "agent_refused": "refused",
                "capability": "refused",
                "values_withheld": "valuesWithheld",
                "token_limit": "budget",
            }
            raise AgentFailed(kinds.get(code, code), words) from None


class _Question:
    """One question's work: the conversation with the model until its end."""

    def __init__(
        self,
        agent: Agent,
        task: str,
        system: str,
        tools: list[Tool],
        finish: Tool | None,
        max_calls: int,
        max_refusals: int,
        watch: Callable[[AgentCall], None] | None,
    ) -> None:
        self.agent = agent
        self.task = task
        self.system = system.strip()
        self.finish = finish
        self.tools = {t.name: t for t in (*tools, *((finish,) if finish else ()))}
        if len(self.tools) != len(tools) + (1 if finish else 0):
            raise ValueError("İki aracın adı aynı.")
        self.max_calls = max_calls
        self.max_refusals = max_refusals
        self.watch = watch
        self.reply = AgentReply()
        self.turn = 0
        self.seen: dict[str, Any] = {}
        self.spent = 0
        self.over = 0
        self.refused = 0
        self.nudged = 0
        self.failures = 0
        self.ended = False
        self.told = 0

    def run(self) -> AgentReply:
        try:
            self._begin()
            answer: dict[str, Any] | None = None
            while not self.ended:
                params: dict[str, Any] = {"turn": self.turn}
                if answer is not None:
                    params["answer"] = answer
                    answer = None
                said = self.agent._host("ai.next", params)
                self._usage(said.get("usage") or {})
                if (said.get("failed") or {}).get("kind") != "network":
                    self.agent._reached = True
                if "call" in said:
                    self.failures = 0
                    self.agent._calls_seen = True
                    call = said["call"]
                    result, ok = self._called(str(call.get("name", "")), call.get("input"))
                    if self.ended:
                        break
                    answer = {"id": call.get("id"), "value" if ok else "error": result if ok else str(result)}
                    self.told += len(result) if isinstance(result, str) else len(json.dumps(result, ensure_ascii=False))
                elif "failed" in said:
                    self._failed(said["failed"])
                else:
                    self.failures = 0
                    self._answered(str((said.get("done") or {}).get("text") or ""))
            return self.reply
        finally:
            self._stop()

    # ------------------------------------------------------- the conversation

    def _begin(self) -> None:
        params: dict[str, Any] = {"system": self._instructions(), "text": self.task}
        if self.tools and not self.agent._in_words:
            params["tools"] = [t.spec() for t in self.tools.values()]
        self.told = len(json.dumps(params, ensure_ascii=False))
        self._turned(int(self.agent._host("ai.start", params)["turn"]))

    def _again(self, text: str) -> None:
        """Another message to the model in the same conversation (empty: the last request once more)."""
        self.told += len(text)
        self._turned(int(self.agent._host("ai.start", {"follow": self.turn, "text": text})["turn"]))

    def _turned(self, turn: int) -> None:
        with self.agent._guard:
            self.agent._open.discard(self.turn)
            self.agent._open.add(turn)
        self.turn = turn

    def _stop(self) -> None:
        with self.agent._guard:
            self.agent._open.discard(self.turn)
        if self.turn and not self.agent._link.stop.is_set():
            try:
                self.agent._link.ask("ai.stop", {"turn": self.turn})
            except _native.HostError:
                pass

    def _instructions(self) -> str:
        parts = [self.system] if self.system else []
        if self.finish is not None:
            parts.append(
                "Bilgiyi araçlardan al; bilmediğin değeri uydurma. İşin bitince yanıtını yazıyla değil, "
                f"{self.finish.name} aracını çağırarak ver."
            )
        if self.tools and self.agent._in_words:
            lines = [
                f"- {t.name}: {t.about} Girdi: "
                + "{" + ", ".join(f'"{n}": {f._words()}' for n, f in t.fields.items()) + "}"
                for t in self.tools.values()
            ]
            parts.append(
                "ARAÇLAR\nBir aracı çağırmak için yalnız şu biçimde tek bir JSON yaz, başka söz ekleme:\n"
                '{"arac": "<araç adı>", "girdi": {…}}\n' + "\n".join(lines) + "\nAracın sonucu sonraki iletide gelir."
            )
        return "\n\n".join(parts)

    def _usage(self, said: Mapping[str, Any]) -> None:
        spent = AgentUsage(int(said.get("input") or 0), int(said.get("cached") or 0), int(said.get("output") or 0))
        self.reply.usage += spent
        with self.agent._guard:
            self.agent.usage += spent
        # A count under a thousand is a server that counts only what it had not cached; one far under what was sent is a
        # context that dropped the question's beginning: the model judges without its text and nobody is told.
        if 1_000 <= spent.input < self.told / MOST_IN_A_TOKEN:
            raise AgentFailed("contextCut", f"Model sunucusu sorunun tamamını okumadı. {CONTEXT_WORDS}")

    def _failed(self, failed: Mapping[str, Any]) -> None:
        kind, words = str(failed.get("kind", "")), str(failed.get("message", ""))
        if (
            kind == "badRequest"
            and self.tools
            and not self.agent._in_words
            and re.search(r"\btools?\b|function|araç", words, re.IGNORECASE)
        ):
            # The model's template has no tools: the same question with the tools in words.
            self.agent._in_words = True
            self._begin()
            return
        most = len(RETRY_WAITS) if self.agent._reached else 1
        if kind not in _WAITS_FOR or self.failures >= most:
            raise AgentFailed(kind or "network", words)
        asked = failed.get("retryAfter")
        pause = float(asked) if isinstance(asked, (int, float)) and asked > 0 else RETRY_WAITS[self.failures]
        self.failures += 1
        self.agent._pause(min(pause, 90.0), _WAITS_FOR[kind])
        self._again("")

    # ---------------------------------------------------------- what it says

    def _called(self, name: str, raw: Any) -> tuple[Any, bool]:
        """A tool the model called: what it is given back, and whether that is an answer."""
        tool = self._tool(name)
        if tool is None:
            names = ", ".join(self.tools)
            return self._note(name, {}, f"“{name}” adlı araç yok. Araçlar: {names}.", False)
        try:
            given = tool.read(raw)
        except TryAgain as e:
            if tool is self.finish:
                self._refusal(str(e))
            return self._note(tool.name, raw if isinstance(raw, dict) else {}, str(e), False)
        if tool is self.finish:
            return self._finish(tool, given)
        if self.spent >= self.max_calls:
            self.over += 1
            if self.over > 2:
                self._end(f"Model {self.max_calls} araç çağrısında sonuca varamadı.")
            end = f"Şimdi yalnız {self.finish.name} aracını çağır." if self.finish else "Şimdi yanıtını yaz."
            return self._note(tool.name, given, f"Araç hakkın bitti ({self.max_calls} çağrı). {end}", False)
        self.spent += 1
        key = f"{tool.name} {json.dumps(given, ensure_ascii=False, sort_keys=True, default=str)}"
        if key in self.seen:
            before = self.seen[key]
            again = "Bu aracı aynı girdiyle daha önce çağırdın; sonuç değişmedi."
            return self._note(tool.name, given, {"not": again, "sonuc": before}, True)
        began = time.monotonic()
        try:
            result = _fit(_plain(tool.run(**given)))
        except TryAgain as e:
            return self._note(tool.name, given, str(e), False, time.monotonic() - began)
        self.seen[key] = result
        left = self.max_calls - self.spent
        if left == 1 and self.finish and isinstance(result, dict):
            result = {**result, "not": f"Bir araç hakkın kaldı; sonra {self.finish.name} aracını çağır."}
        return self._note(tool.name, given, result, True, time.monotonic() - began)

    def _finish(self, tool: Tool, given: dict[str, Any]) -> tuple[Any, bool]:
        try:
            value = tool.run(**given)
        except TryAgain as e:
            said = self._note(tool.name, given, str(e), False)
            self._refusal(str(e))
            return said
        self._note(tool.name, given, "kabul edildi", True)
        self.reply.value = value
        self.ended = True
        return "Kabul edildi.", True

    def _refusal(self, why: str) -> None:
        self.refused += 1
        if self.refused >= self.max_refusals:
            self._end(why)

    def _end(self, why: str) -> None:
        self.reply.why = why
        self.ended = True

    def _note(self, name: str, given: dict[str, Any], result: Any, ok: bool, seconds: float = 0.0) -> tuple[Any, bool]:
        call = AgentCall(name, dict(given), result, ok, seconds)
        self.reply.calls.append(call)
        if self.watch is not None:
            self.watch(call)
        return result, ok

    def _tool(self, name: str) -> Tool | None:
        if name in self.tools:
            return self.tools[name]
        folded = {_fold(n): t for n, t in self.tools.items()}
        near = difflib.get_close_matches(_fold(name), list(folded), n=1, cutoff=0.85)
        return folded[near[0]] if near else None

    def _answered(self, text: str) -> None:
        """The model wrote an answer instead of calling a tool: its calls read from the words, else asked again."""
        text = _without_thoughts(text)
        self.reply.text = text
        calls = _calls_in(text, self.tools, self.finish) if self.tools else []
        if calls:
            told = []
            for name, raw in calls:
                result, _ = self._called(name, raw)
                if self.ended:
                    return
                said = result if isinstance(result, str) else json.dumps(result, ensure_ascii=False)
                told.append(f"{name} aracının sonucu:\n{said}")
            self._again("\n\n".join(told))
            return
        if self.finish is None:
            self.ended = True
            return
        if self.nudged >= 2:
            self._end("Model sonucu bildirmedi; yazdığı: " + (text[:300] or "(boş)"))
            return
        self.nudged += 1
        form = json.dumps(self.finish.example(), ensure_ascii=False)
        # An empty answer is a model that thought until its room was full: asked to think less.
        how = "Yanıtını yazıyla değil," if text else "Yanıtın boş geldi. Uzun düşünmeden"
        self._again(f"{how} {self.finish.name} aracını çağırarak ver. Girdinin biçimi: {form}")


# ------------------------------------------------------------ reading a call


def _fold(text: str) -> str:
    """For matching: small letters, Turkish letters as their Latin bases, letters and digits alone."""
    text = text.replace("İ", "i").replace("I", "ı").lower().replace("i\u0307", "i")
    text = text.translate(str.maketrans("ışğüöçâîû", "isguocaiu"))
    return re.sub(r"[^a-z0-9]+", "", text)


_WRAPPERS = ("input", "arguments", "parameters", "args", "girdi", "parametreler")


def _read_object(raw: Any, fields: Mapping[str, Field], tool: str, where: str = "") -> dict[str, Any]:
    form = json.dumps({n: f._example() for n, f in fields.items() if f.required}, ensure_ascii=False)
    right = f" Doğru biçim: {tool} {form}" if not where else ""
    if isinstance(raw, str):
        found = _json_in(raw)
        if found is None:
            needed = [n for n, f in fields.items() if f.required]
            if len(needed) == 1 and fields[needed[0]].kind in ("text", "choice") and raw.strip():
                found = {needed[0]: raw.strip()}
            elif not raw.strip():
                found = {}
            else:
                raise TryAgain(f"Girdi JSON olarak okunamadı.{right}")
        raw = found
    if raw is None:
        raw = {}
    if not isinstance(raw, dict):
        raise TryAgain(f"Girdi bir nesne olmalı.{right}")
    if len(raw) == 1:
        (key, inner), = raw.items()
        if key not in fields and _fold(str(key)) in _WRAPPERS and isinstance(inner, (dict, str)):
            return _read_object(inner, fields, tool, where)
    out: dict[str, Any] = {}
    folded = {_fold(n): n for n in fields}
    for key, value in raw.items():
        name = key if key in fields else folded.get(_fold(str(key)))
        if name is None:
            near = difflib.get_close_matches(_fold(str(key)), list(folded), n=1, cutoff=0.8)
            name = folded[near[0]] if near else None
        if name is None or name in out:
            continue
        spec = fields[name]
        if value is None or (isinstance(value, str) and not value.strip()):
            continue
        out[name] = _read_value(value, spec, f"{where}{name}", tool)
    missing = [n for n, f in fields.items() if f.required and n not in out]
    if missing:
        raise TryAgain(f"Eksik alan: {', '.join(where + n for n in missing)}.{right}")
    return out


def _read_value(value: Any, spec: Field, name: str, tool: str) -> Any:
    if spec.kind in ("number", "integer"):
        number = _number(value, spec.unit)
        if number is None:
            raise TryAgain(f"“{name}” bir sayı olmalı (ör. 3.5); “{str(value)[:40]}” yazdın.")
        if spec.kind == "integer":
            if number != int(number):
                raise TryAgain(f"“{name}” bir tam sayı olmalı; {number} yazdın.")
            return int(number)
        return number
    if spec.kind == "flag":
        if isinstance(value, bool):
            return value
        word = _fold(str(value))
        if word in ("true", "evet", "1", "var", "yes", "dogru"):
            return True
        if word in ("false", "hayir", "0", "yok", "no", "yanlis"):
            return False
        raise TryAgain(f"“{name}” true ya da false olmalı.")
    if spec.kind == "choice":
        return _choice(value, spec, name)
    if spec.kind == "texts":
        items = value if isinstance(value, list) else re.split(r"[,;\n]+", str(value))
        texts = [str(i).strip() for i in items if str(i).strip()]
        return [_choice(t, spec, name) for t in texts] if spec.options else texts
    if spec.kind == "rows":
        if isinstance(value, str):
            value = _json_in(value)
        if isinstance(value, dict):
            value = [value]
        if not isinstance(value, list):
            raise TryAgain(f"“{name}” bir liste olmalı: {json.dumps(spec._example(), ensure_ascii=False)}")
        return [_read_object(v, spec.fields or {}, tool, f"{name}[{i}].") for i, v in enumerate(value)]
    return value.strip() if isinstance(value, str) else json.dumps(value, ensure_ascii=False)


def _choice(value: Any, spec: Field, name: str) -> str:
    said = str(value).strip()
    if said in spec.options:
        return said
    # The options over the other words for them; a sign (≤) has no letters and stands as it is.
    known = {_fold(w) or w: o for w, o in [*(spec.also or {}).items(), *((o, o) for o in spec.options)]}
    word = _fold(said) or said
    if word in known:
        return known[word]
    near = difflib.get_close_matches(word, list(known), n=1, cutoff=0.8)
    if near:
        return known[near[0]]
    raise TryAgain(f"“{name}” şunlardan biri olmalı: {', '.join(spec.options)}. “{said[:40]}” yazdın.")


#: Metres in a unit of length, square metres in one of area: a number written in another unit than its field's.
_LENGTHS = {"mm": 0.001, "cm": 0.01, "dm": 0.1, "m": 1.0, "metre": 1.0, "km": 1000.0}
_AREAS = {"cm²": 0.0001, "cm2": 0.0001, "m²": 1.0, "m2": 1.0, "ha": 10_000.0}


def _number(value: Any, unit: str | None = None) -> float | None:
    """A number, or one written as text: ``3.5``, ``"3,50 m"``, ``"1.234,5"``; ``"350 cm"`` is 3.5 for a field in
    ``m``."""
    if isinstance(value, bool):
        return None
    if isinstance(value, (int, float)):
        return float(value) if math.isfinite(value) else None
    found = re.match(r"\s*[≥≤<>=~]*\s*([-+]?\d[\d.,]*)", str(value))
    if not found:
        return None
    text = found.group(1).rstrip(".,")
    if "," in text and "." in text:
        text = text.replace(".", "").replace(",", ".") if text.rfind(",") > text.rfind(".") else text.replace(",", "")
    elif "," in text:
        text = text.replace(",", ".")
    try:
        number = float(text)
    except ValueError:
        return None
    if not math.isfinite(number):
        return None
    written = re.match(r"\s*([a-zA-Z²]+2?)", str(value)[found.end() :])
    for family in (_LENGTHS, _AREAS):
        if written and unit in family and written.group(1).lower() in family:
            said = family[written.group(1).lower()]
            if said != family[unit]:
                return round(number * said / family[unit], 9)
    return number


def _objects_in(text: str) -> Iterator[Any]:
    """Every JSON object written in ``text``, whatever surrounds it."""
    decoder = json.JSONDecoder()
    at = text.find("{")
    while at >= 0:
        try:
            value, end = decoder.raw_decode(text, at)
        except ValueError:
            at = text.find("{", at + 1)
            continue
        yield value
        at = text.find("{", end)


def _json_in(text: str) -> Any:
    try:
        return json.loads(text)
    except ValueError:
        return next(_objects_in(text), None)


def _without_thoughts(text: str) -> str:
    """The answer without what a model writes of its thinking (``<think>…</think>``)."""
    return re.sub(r"<think(?:ing)?>.*?(?:</think(?:ing)?>|\Z)", "", text, flags=re.DOTALL | re.IGNORECASE).strip()


_NAMED = ("arac", "tool", "name", "toolname", "function", "fonksiyon")


def _calls_in(text: str, tools: Mapping[str, Tool], finish: Tool | None) -> list[tuple[str, Any]]:
    """The tool calls a model wrote as text: ``{"arac": …, "girdi": {…}}`` and the forms models were taught, or the
    last tool's input alone."""
    names = {_fold(n): n for n in tools}
    out: list[tuple[str, Any]] = []
    for value in _objects_in(text):
        if not isinstance(value, dict):
            continue
        fields = {_fold(str(k)): v for k, v in value.items()}
        for key in _NAMED:
            said = fields.get(key)
            if isinstance(said, dict):
                inner = {_fold(str(k)): v for k, v in said.items()}
                fields = {**fields, **inner}
                said = inner.get("name")
            if isinstance(said, str) and _fold(said) in names:
                given = next((fields[w] for w in _WRAPPERS if w in fields), {})
                out.append((names[_fold(said)], given))
                break
        else:
            if finish is not None:
                needed = {_fold(n) for n, f in finish.fields.items() if f.required}
                if needed and len(needed & set(fields)) * 2 >= len(needed):
                    out.append((finish.name, value))
    return out


# ----------------------------------------------------- what a tool gives back


def _plain(value: Any) -> Any:
    """What JSON can hold, short: a long number to four decimals, a NaN as nothing."""
    if value is None or isinstance(value, (bool, int, str)):
        return value
    if isinstance(value, float):
        return round(value, 4) if math.isfinite(value) else None
    if isinstance(value, Mapping):
        return {str(k): _plain(v) for k, v in value.items() if v is not None}
    if isinstance(value, (list, tuple, set)):
        return [_plain(v) for v in value]
    item = getattr(value, "item", None)
    return _plain(item()) if callable(item) else str(value)


def _fit(value: Any, most: int = MOST_RESULT) -> Any:
    """``value`` within ``most`` characters: its longest list cut, saying so, for the model to narrow its call."""

    def length(v: Any) -> int:
        return len(json.dumps(v, ensure_ascii=False, separators=(",", ":")))

    if length(value) <= most:
        return value
    if isinstance(value, list):
        value = {"satirlar": value}
    if isinstance(value, dict):
        lists = [k for k, v in value.items() if isinstance(v, list) and len(v) > 1]
        if lists:
            key = max(lists, key=lambda k: length(value[k]))
            rows, low, high = value[key], 1, len(value[key])
            while low < high:
                middle = (low + high + 1) // 2
                if length({**value, key: rows[:middle]}) + 90 <= most:
                    low = middle
                else:
                    high = middle - 1
            cut = {**value, key: rows[:low]}
            cut["kesildi"] = f"{len(rows)} satırın ilk {low}'i; kalanı için aracı daraltarak çağır."
            if length(cut) <= most * 2:
                return cut
    text = value if isinstance(value, str) else json.dumps(value, ensure_ascii=False)
    return text[:most] + " … (kesildi)"


# The agent of a run is made once (kentos.ext): questions may be asked from several threads.
_lock = threading.Lock()


def agent_of(link: Any) -> Agent:
    """The run's agent, the same for every thread that asks."""
    with _lock:
        agent = getattr(link, "agent", None)
        if agent is None:
            agent = Agent(link)
            link.agent = agent
        return agent  # type: ignore[no-any-return]
