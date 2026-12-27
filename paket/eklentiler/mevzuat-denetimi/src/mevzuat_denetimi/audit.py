"""An audit from its beginning to its end: which clauses, judged by whom (the ready checks, what was learnt before, the
office's language model), and which document goes first where two of them speak of the same thing."""

from __future__ import annotations

import time
from collections import Counter
from collections.abc import Callable
from dataclasses import dataclass, field, replace
from typing import Any

from kentos import ext

from . import digital, escape, needs  # noqa: F401 — each puts its checks among the known ones
from .approving import waits
from .auditor import Desk, Verdict, audit
from .coded import CHECKS
from .documents import KINDS, RULES, Clause, Document
from .expression import Unknown, names_read, reckoned, work_out
from .learned import Learned, signature
from .project import MEASURES, Project
from .rules import AT_LEAST_OP, AT_MOST_OP, BROKEN, KEPT, LACKING, OUTSIDE, PRESENT, REVIEW, SLACK, Condition, Outcome, check, kinds_of, measured, metres, settle, told_as, wanted
from .stages import Scope, asks, binds, order, subject
from .vocabulary import fold, listed, number, within

#: How an audit is made.
METHODS = {
    "ikisi": "Dil modeli denetler, hazır kurallar doğrular",
    "once-kural": "Önce hazır kurallar, kalanını dil modeli",
    "kural": "Yalnız hazır kurallar (dil modeli yok)",
}

#: PAİY 69: these articles are the same everywhere; no plan and no municipality goes before them.
FIXED = {"1", "2", "3", "4", "5", "19", "20"} | {str(n) for n in range(54, 73)}

#: Why a clause is left to a person where nothing was written of it.
_PAPER, _NO_RULE = "çizimden değil, belgesinden denetlenir", "hazır kuralı yok; dil modeli açıkken denetlenir"
_RULE_WAITS = "önerilen kuralı onay bekliyor"

_PLAN = (
    ("TAKS", "taks", AT_MOST_OP, "Taban alanı kat sayısı", "Taban alanını küçültün."),
    ("KAKS", "emsal", AT_MOST_OP, "Emsal", "Emsal dışı alanları düşerek hesaplayın; yine aşıyorsa katlar alanını küçültün."),
    ("Kat adedi", "kat_adedi", AT_MOST_OP, "Kat adedi", "Kat adedini imar durumundaki sayıya indirin."),
    ("Yençok", "bina_yuksekligi", AT_MOST_OP, "Bina yüksekliği", "Bina yüksekliğini düşürün."),
    ("Ön bahçe", "cekme_mesafesi", AT_LEAST_OP, "Ön bahçe mesafesi", "Yapıyı yoldan geri çekin."),
    ("Yan bahçe", "cekme_mesafesi", AT_LEAST_OP, "Yan bahçe mesafesi", "Yapıyı yan sınırdan geri çekin."),
    ("Arka bahçe", "cekme_mesafesi", AT_LEAST_OP, "Arka bahçe mesafesi", "Yapıyı arka sınırdan geri çekin."),
)


def zoning(project: Project) -> Document:
    """The parcel's own zoning values, written on the sheet or typed by the person, as a document that goes first."""
    out = Document("imar-durumu", "İmar durumu", "İmar durumu", kind="plan", source="çizimdeki tablo ve girilen bilgiler")
    for name, measure, op, title, advice in _PLAN:
        value = number(project.facts.get(name, ""))
        if value is None:
            continue
        roles = [within(name.split()[0])] if measure == "cekme_mesafesi" else []
        out.clauses.append(Clause(out.id, name, title=title, text=f"{name}: {project.facts[name]}"))
        out.checks[name] = {"topic": "bahçe" if roles else "imar", "measures": [measure], "conditions": [{"title": title, "measure": measure, "roles": roles, "op": op, "limit": value, "advice": advice}]}
    return out


@dataclass
class Job:
    document: Document
    clause: Clause
    topic: str
    ready: Verdict | None = None
    #: Judged by the ready check alone: the zoning table's own values, and what is read from the file itself.
    own: bool = False


@dataclass
class Paper:
    """A clause the drawing alone cannot answer: what a person looks at, and why."""

    document: Document
    clause: Clause
    topic: str
    why: str


@dataclass
class Count:
    """What the audit cost: clauses asked, answered from what was learnt, tokens, seconds."""

    asked: int = 0
    learned: int = 0
    calls: int = 0
    tokens: tuple[int, int, int] = (0, 0, 0)
    seconds: float = 0.0
    stopped: str = ""
    verdicts: list[Verdict] = field(default_factory=list)

    def joined(self, later: Count) -> Count:
        """The two parts of an audit made in two goes."""
        tokens = tuple(a + b for a, b in zip(self.tokens, later.tokens, strict=True))
        return Count(self.asked + later.asked, self.learned + later.learned, self.calls + later.calls, tokens, self.seconds + later.seconds, self.stopped or later.stopped, self.verdicts + later.verdicts)  # type: ignore[arg-type]


def by_rules(project: Project, document: Document, clause: Clause) -> Verdict | None:
    """The clause judged by its ready checks; None when it has none."""
    known = document.checks.get(clause.id, {})
    if code := known.get("code"):
        return _coded(project, document, clause, code, known.get("advice", ""))
    raw = known.get("conditions")
    return _judged(project, document, clause, [Condition.of(r) for r in raw], "kural:kurum" if document.own else "kural") if raw else None


def _coded(project: Project, document: Document, clause: Clause, code: str, advice: str) -> Verdict:
    """The clause judged by a check written in Python."""
    spec = CHECKS[code]
    found = spec.judge(project)
    state = settle(found.outcomes)
    lacking = "; ".join(dict.fromkeys(o.note for o in found.outcomes if o.state == LACKING and o.note))
    outcomes = [o for o in found.outcomes if o.state in (KEPT, BROKEN, REVIEW)]
    clause = replace(clause, title=clause.title or spec.title)
    return Verdict(document, clause, state, outcomes, reason=found.reason, advice=advice if state == BROKEN else "", lacking=lacking, heads=spec.heads, widths=spec.widths)


def _judged(project: Project, document: Document, clause: Clause, conditions: list[Condition], by: str) -> Verdict:
    out = Verdict(document, clause, OUTSIDE, [o for c in conditions for o in check(project, c)], conditions, by=by)
    _tell(project, out)
    return out


def _tell(project: Project, verdict: Verdict) -> None:
    """What the verdict's outcomes come to, and the words for it."""
    outcomes = verdict.outcomes
    verdict.state = state = settle(outcomes)
    verdict.lacking = "; ".join(dict.fromkeys(o.note for o in outcomes if o.state == LACKING and o.note))
    if state in (KEPT, BROKEN, REVIEW):
        outcomes = [o for o in outcomes if o.state in (KEPT, BROKEN, REVIEW)]
    verdict.advice = " ".join(dict.fromkeys(o.condition.advice for o in outcomes if o.state == BROKEN and o.condition.advice))
    verdict.quotes = list(dict.fromkeys(o.condition.quote for o in outcomes if o.state == state and o.condition.quote))
    verdict.reason = told(outcomes, state) + _because(project, outcomes, state)
    verdict.outcomes = outcomes


def _because(project: Project, outcomes: list[Outcome], state: str) -> str:
    """Why it is this limit here: the sum it came from, and the sizes in it with how they were found."""
    said: dict[str, None] = {}
    sums: dict[str, None] = {}
    sizes = project.sizes()
    for o in outcomes if state in (BROKEN, REVIEW) else []:
        if o.state != state or o.test is None or o.by_plan:
            continue
        own = sizes | (o.item.values if o.item else {})
        names = kinds_of(project) | {n: v.amount for n, v in own.items()}
        if o.limit is not None and (how := reckoned(o.test.limit, names, _figure)):
            sums[f"{how} = {told_as(o.test.measure, o.limit)}"] = None
        for name in names_read(o.test.limit, names):
            if name in own and name != o.test.measure and own[name].amount:
                value = own[name]
                said[f"{within(MEASURES[name].title)} {told_as(name, value.amount)}" + (f" ({value.note})" if value.note else "")] = None
    return (f" Sınırın hesabı: {'; '.join(list(sums)[:3])}." if sums else "") + (f" Sınırı belirleyen: {listed(list(said)[:3])}." if said else "")


def _figure(name: str, value: float) -> str:
    """A project's value inside a sum: a count as it is, a size with its decimals and without its unit."""
    measure = MEASURES.get(name.removeprefix("plan_"))
    return metres(value, "adet" if measure and measure.unit == "adet" else "")


def told(outcomes: list[Outcome], state: str) -> str:
    """The judgement in a sentence, from the measures alone."""
    if state == OUTSIDE:
        absent = list(dict.fromkeys(o.note for o in outcomes if o.note))
        return f"{'; '.join(absent)}." if absent else "Hükmün koşulu bu projede yok."
    by: dict[str, list[Outcome]] = {}
    for o in outcomes:
        if o.state in (BROKEN, REVIEW) and o.value and o.test and o.limit is not None:
            by.setdefault(o.condition.title, []).append(o)
    said = []
    # What surely breaks the rule is told first.
    for title, group in sorted(by.items(), key=lambda t: all(o.state != BROKEN for o in t[1])):
        sure = [o for o in group if o.state == BROKEN] or group
        asked = "; ".join(dict.fromkeys(wanted(o.test, o.limit, o.high) for o in sure))  # type: ignore[arg-type]
        found = ", ".join(dict.fromkeys(measured(o) for o in sure))
        places = f"{len({(o.item.id, o.item.label) for o in sure if o.item})} yerde " if len(sure) > 1 else ""
        if all(o.test.op == PRESENT for o in sure):  # type: ignore[union-attr]
            said.append(f"{title}: {places}bulunamadı")
            continue
        counted = all(MEASURES[o.test.measure].unit == "adet" for o in sure)  # type: ignore[union-attr]
        what = "bulunamadı" if found == "yok" else f"{found} bulundu" if counted else f"{found} ölçüldü"
        rule = asked if asked == "olmamalı" else f"{asked} istenir"
        said.append(f"{title}: {rule}, {places}{what}" + ("" if sure[0].state == BROKEN else " (kesin değil)"))
    if said:
        return ". ".join(said) + "."
    if state == KEPT:
        return "Ölçülen değerler hükmün sınırları içinde."
    # Nothing was measured: what the rule is of was not found.
    missing = Counter((o.condition.title, o.note) for o in outcomes if o.note)
    return " ".join(f"{title}: {f'{n} yerde ' if n > 1 else ''}{note}." for (title, note), n in missing.items())


#: The articles that only name things.
_WORDS = {"tanimlar", "kisaltmalar", "tanimlar ve kisaltmalar"}


def _applies(when: str, names: dict[str, Any]) -> bool:
    """Whether a paper, or a whole document, is asked for in this project; where that is not known it is."""
    try:
        return not when or bool(work_out(when, names))
    except Unknown:
        return True


def jobs_of(project: Project, documents: list[Document], scope: Scope, method: str, deep: bool = False) -> tuple[list[Job], list[Paper]]:
    """The clauses of a stage or a subject in the order they are audited, and the ones that need a paper or a person.
    Of a document whose clauses were sorted, the ones a check is known of (``deep``: the others that bind as well); of
    a person's own, every rule in it."""
    jobs: list[Job] = []
    papers: list[Paper] = []
    names = kinds_of(project)
    for document in documents:
        if not _applies(document.when, names):
            continue
        for clause in document.clauses:
            known = document.checks.get(clause.id)
            asked = binds(clause.plain) if document.checks else asks(clause.plain)
            if known is None and (document.checks and not deep or fold(clause.title) in _WORDS or not asked):
                continue
            topic = (known or {}).get("topic") or subject(clause.title, clause.plain)
            if topic not in scope.topics or (known or {}).get("how") == "ilgisiz":
                continue
            if (known or {}).get("how") == "belge":
                if _applies((known or {}).get("when", ""), names):
                    papers.append(Paper(document, clause, topic, (known or {}).get("why") or _PAPER))
                continue
            if (paper := (known or {}).get("paper")) and _applies(paper.get("when", ""), names):
                # The drawing answers one part of the clause, a paper or the person the other.
                papers.append(Paper(document, clause, topic, paper["why"]))
            ready = by_rules(project, document, clause)
            if ready is None and method == "kural":
                papers.append(Paper(document, clause, topic, _RULE_WAITS if waits(known or {}) else _NO_RULE))
                continue
            own = document.id == "imar-durumu" or "code" in (known or {})
            jobs.append(Job(document, clause, topic, ready, own))
    place = {id(d): n for n, d in enumerate(documents)}
    # Python's sort keeps the clauses of one document in their own order.
    jobs.sort(key=lambda j: (order(j.topic), place[id(j.document)]))
    papers.sort(key=lambda p: (order(p.topic), place[id(p.document)]))
    return jobs, [p for p in papers if not _asked_before(papers, p)]


def left_out(project: Project, documents: list[Document], scope: Scope) -> list[str]:
    """What is said of the documents that speak of the subject and are not asked of such a project at all."""
    names = kinds_of(project)
    return [f"{d.label} aranmadı: {d.unless}." for d in documents if not _applies(d.when, names) and any(known.get("topic") in scope.topics for known in d.checks.values())]


def waiting(jobs: list[Job], papers: list[Paper], method: str) -> list[str]:
    """What is said of the clauses that have rules nobody approved yet: they are not judged by them."""
    found = {(x.document.label, x.clause.id) for x in (*jobs, *papers) if waits(x.document.checks.get(x.clause.id, {}))}
    return [
        f"{label}: {n} hükmün önerilen kuralı onayınızı bekliyor; {'bu denetimde uygulanmadı' if method == 'kural' else 'o zamana kadar yapay zekâya sorulur'}. Belgeler'in Öneriler sayfasından onaylanır."
        for label, n in sorted(Counter(label for label, _ in found).items())
    ]


def _asked_before(papers: list[Paper], low: Paper) -> bool:
    """Whether a document that goes before this one asks for the same: a person looks at it once, by that one."""
    if low.why in (_PAPER, _NO_RULE, _RULE_WAITS):
        return False
    title = fold(low.clause.title)
    return any(_goes_first(p.document, low.document, low.clause) and p.why == low.why and fold(p.clause.title) == title for p in papers)


def run(
    ctx: Any,
    project: Project,
    jobs: list[Job],
    method: str,
    learned: Learned,
    heard: Callable[[int, int, Verdict], None] = lambda *_: None,
    stopped: str = "",
) -> Count:
    """Judges every job. What the ready checks and the kept readings answer costs nothing and comes first; the rest is
    asked, several at a time. An agent that stops answering stops the asking, not the audit: it is not asked again
    (``stopped``: why it was already given up)."""
    count = Count(stopped=stopped)
    began = time.monotonic()
    asks: list[tuple[Job, str, str]] = []
    done = 0

    def take(verdict: Verdict) -> None:
        nonlocal done
        done += 1
        count.verdicts.append(verdict)
        heard(done, len(jobs), verdict)

    for job in jobs:
        ctx.check()
        if job.own and method != "kural":
            _ask_first(ctx, project, job, learned, count)
        if job.ready is not None and (method != "ikisi" or job.own):
            take(job.ready)
            continue
        measures = Desk(project, job.document, job.clause).measures
        key, own = (signature(project, job.clause, measures, exact) for exact in (False, True))
        kept = learned.get(key) or learned.get(own)
        if kept is not None:
            count.learned += 1
            take(_settled(job.ready, _from_learned(project, job, kept)))
        else:
            asks.append((job, key, own))
    unasked = {id(job): job for job, *_ in asks}
    if asks and not count.stopped:
        agent = ctx.ai
        try:
            for (job, key, own), verdict in agent.each(asks, lambda a: audit(agent, project, a[0].document, a[0].clause)):
                count.asked += 1
                count.calls += verdict.calls
                count.tokens = tuple(a + b for a, b in zip(count.tokens, verdict.tokens, strict=True))  # type: ignore[assignment]
                final = _settled(job.ready, verdict)
                if _worth_keeping(verdict, final):
                    words = {"reason": verdict.reason, "quotes": verdict.quotes, "advice": verdict.advice, "lacking": verdict.lacking}
                    learned.keep(own if verdict.exact else key, job.document.id, job.clause, verdict.state, verdict.conditions, words, agent.info().model)
                del unasked[id(job)]
                take(final)
        except ext.AgentFailed as failed:
            count.stopped = str(failed)
        finally:
            learned.save()
    for job in unasked.values():
        left = job.ready or Verdict(job.document, job.clause, REVIEW, by="yok")
        left.note = "Dil modeline sorulamadı."
        take(left)
    order = {(j.document.id, j.clause.id): n for n, j in enumerate(jobs)}
    count.verdicts.sort(key=lambda v: order.get((v.document.id, v.clause.id), 0))
    precede(project, count.verdicts)
    count.seconds = time.monotonic() - began
    return count


def _ask_first(ctx: Any, project: Project, job: Job, learned: Learned, count: Count) -> None:
    """The one question a coded check may have; without an answer it judges as well as it can."""
    code = job.document.checks.get(job.clause.id, {}).get("code")
    spec = CHECKS.get(code or "")
    if spec is None or spec.ask is None or count.stopped:
        return
    try:
        spec.ask(ctx.ai, project, learned.words.setdefault(spec.id, {}))
    except ext.AgentFailed as failed:
        count.stopped = str(failed)
        return
    learned.save()
    job.ready = by_rules(project, job.document, job.clause)


def _worth_keeping(verdict: Verdict, final: Verdict) -> bool:
    """A reading the ready checks did not contradict, that came to an end of its own and used no exception."""
    return final.agree is not False and not verdict.note and (bool(verdict.conditions) or verdict.state in (OUTSIDE, LACKING))


def _from_learned(project: Project, job: Job, kept: dict[str, Any]) -> Verdict:
    conditions = [Condition.of(c) for c in kept["conditions"]]
    if conditions:
        verdict = _judged(project, job.document, job.clause, conditions, "öğrenilen")
    else:
        verdict = Verdict(job.document, job.clause, kept["state"], reason=kept.get("reason", ""), by="öğrenilen")
    verdict.quotes = list(kept.get("quotes", []))
    if verdict.state in (BROKEN, REVIEW):
        verdict.advice = kept.get("advice", "")
    verdict.lacking = verdict.lacking or kept.get("lacking", "")
    return verdict


def _breaches(verdict: Verdict) -> set[tuple[str, str, str]]:
    return {(o.item.id, o.item.label, o.test.measure) for o in verdict.outcomes if o.state == BROKEN and o.item and o.test}


def _settled(ready: Verdict | None, asked: Verdict) -> Verdict:
    """The ready check and the model together. Checked by hand, the ready one stands where they differ; what the model
    alone pointed at is not lost, a person looks at it."""
    if ready is None:
        return asked
    ready.calls, ready.tokens, ready.trail = asked.calls, asked.tokens, asked.trail
    ready.by = f"kural+{asked.by}"
    mine, theirs = _breaches(ready), _breaches(asked)
    ready.agree = mine == theirs and (ready.state == asked.state or {ready.state, asked.state} <= {KEPT, REVIEW} or {ready.state, asked.state} <= {LACKING, OUTSIDE})
    if ready.agree:
        ready.reason, ready.quotes = asked.reason or ready.reason, ready.quotes or asked.quotes
        ready.advice = asked.advice or ready.advice
        ready.lacking = asked.lacking or ready.lacking
        return ready
    more = [o for o in asked.outcomes if o.state == BROKEN and o.item and o.test and (o.item.id, o.item.label, o.test.measure) not in mine]
    for o in more:
        o.state, o.read, o.note = REVIEW, True, "yalnız dil modeli bu hükme bağladı"
    ready.outcomes += more
    if more and ready.state in (KEPT, LACKING, OUTSIDE):
        ready.state = REVIEW
    ready.quotes = ready.quotes or asked.quotes
    ready.note = f"Dil modeli bu hükmü başka okudu ({asked.state}): {asked.reason or asked.note}"
    return ready


def _goes_first(high: Document, low: Document, clause: Clause) -> bool:
    """PAİY 69: a plan goes before a municipality's own regulation, and that before PAİY, but for the articles of PAİY
    neither may change; a rule the institution wrote itself goes before the regulation it is about. No other regulation
    gives way to them. A control form gives way to all of them."""
    if low.repeats:
        return not high.repeats
    if low.id == "paiy":
        return high.kind in ("plan", "yerel") and clause.article not in FIXED
    return low.kind == "yerel" and (high.kind == "plan" or high.id == RULES != low.id)


def _same(verdict: Verdict, o: Outcome) -> Outcome | None:
    """The other document's judgement of the same measure of the same thing; of what the drawing lacks, of the same
    lack."""
    if o.test is None:
        return None
    asked = [h for h in verdict.outcomes if h.test and (h.test.measure, h.test.op) == (o.test.measure, o.test.op)]
    if o.item is None:
        return next((h for h in asked if h.item is None and h.condition.roles == o.condition.roles), None)
    key = (o.item.id, o.item.label, o.item.storey, o.item.part)
    return next((h for h in asked if h.item and (h.item.id, h.item.label, h.item.storey, h.item.part) == key), None)


def _answers(high: Outcome, low: Outcome) -> bool:
    """Whether a regulation's judgement tells all a control form's would: it asks for as much, and doubts no more."""
    if high.test is None or high.limit is None or low.limit is None:
        return False
    more = high.limit - low.limit if high.test.op == AT_LEAST_OP else low.limit - high.limit if high.test.op == AT_MOST_OP else -abs(high.limit - low.limit)
    return more >= -SLACK and (low.state != BROKEN or high.state == BROKEN)


def precede(project: Project, verdicts: list[Verdict]) -> None:
    """Where two documents limit the same thing, the one that goes first judges it alone: a fault is told once, by the
    limit that binds, and the other's limit is not told as kept beside it. What a language model alone read in that
    document clears no breach; a person confirms it. A control form keeps what it asks for more tightly than they do, and
    what two of its questions ask is judged by the first."""

    def ready(found: tuple[Verdict, Outcome]) -> bool:
        return found[0].by.startswith("kural") and not found[1].read

    rank = list(KINDS)
    for n, low in enumerate(verdicts):
        first = sorted((v for v in verdicts if _goes_first(v.document, low.document, low.clause)), key=lambda v: (rank.index(v.document.kind), v.document.id != RULES))
        if low.document.repeats:
            first += [v for v in verdicts[:n] if v.document is low.document]
        left: list[Outcome] = []
        over = ""
        doubted = False
        for o in low.outcomes:
            found = [(v, h) for v in first if (h := _same(v, o)) and (not low.document.repeats or _answers(h, o))]
            fault = o.state in (BROKEN, REVIEW)
            # The plan's own value, which this clause leaves the word to, stands above them all.
            if not found or fault and o.by_plan and any(h.state == KEPT for _, h in found):
                left.append(o)
                continue
            high, same = next(filter(ready, found), found[0])
            if ready((high, same)) or fault and same.state in (BROKEN, o.state):
                over = f"{high.document.label}, {high.clause.ref}"
                continue
            if fault and same.state == KEPT and same.test and same.limit is not None:
                o.state, doubted = REVIEW, True
                o.note = f"{high.document.label}, {high.clause.ref}: {wanted(same.test, same.limit, same.high)}; o belge önce gelir, dil modelinin okuduğunu doğrulayın"
            left.append(o)
        if not over and not doubted:
            continue
        low.outcomes = left
        _tell(project, low)
        if over:
            low.note = f"Aynı ölçüyü {over} istiyor; orada denetlendi." if low.document.repeats else f"Aynı ölçüyü {over} belirliyor; önce o uygulanır (PAİY madde 69)."
        if not left:
            low.reason, low.note = low.note, ""
