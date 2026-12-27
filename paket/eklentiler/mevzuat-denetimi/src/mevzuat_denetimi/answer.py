"""What an audit answers the agent that had it made (KentOS's assistant, one on its link), beside the line the person
reads: every finding with its article, its measures and its places, and what has to be known to judge the rest. It is
kept short, a small model reads all of it and has nothing to ask for again; nothing is worked out here."""

from __future__ import annotations

from typing import Any

from .forms import CHOSEN, TYPED, WANTED
from .report import since_words, what, where
from .result import STATES, Finding, Result, Row
from .rules import BROKEN, KEPT, LACKING, REVIEW
from .stages import STAGES, scope
from .vocabulary import within

#: How many findings are told (of a project with more, those of the first stages), how many rows of one the digital
#: project rules found, and how many clauses that could not be judged; the panel and the report have them all.
MOST, ROWS, UNKNOWN = 30, 3, 8

#: The extension's commands as an agent names them: the one that writes the report, and what a stage's audit begins with.
COMMANDS = "ext.tr.kentos.mevzuat-denetimi."
WRITES_REPORT = f"{COMMANDS}rapor-yaz"

NEXT = (
    "Bulguların hepsi buradadır; kullanıcı onları Mevzuat denetimi panelinin Sonuçlar sayfasında, planın üstünde "
    f"işaretli resimleriyle görür. PDF raporunu {WRITES_REPORT} yazar. Bu bir ön denetimdir, idarenin kararının yerine "
    "geçmez."
)


def answer(result: Result) -> dict[str, Any]:
    pressing = [*result.of(BROKEN), *result.of(REVIEW)]
    out: dict[str, Any] = {
        "audit": result.subject,
        "documents": [d["label"] for d in result.documents],
        "counts": {STATES[state]: n for state in (BROKEN, REVIEW, LACKING, KEPT) if (n := len(result.of(state)))},
        "findings": [_finding(f) for f in pressing[:MOST]],
    }
    if rest := [f.stage for f in pressing[MOST:]]:
        # A stage audited alone tells its own.
        out["moreFindings"] = {f"{COMMANDS}denetle-{s.id}": rest.count(s.id) for s in STAGES if s.id in rest}
    if unknown := [f"{f.article}, {f.title}: {f.lacking or f.reason}" for f in result.of(LACKING)]:
        out["notJudged"] = unknown[:UNKNOWN]
    if asked := wanted(result):
        out["askUser"] = asked
        out["askUserNote"] = (
            "Çizimde yazmayan imar bilgileri. Kullanıcı söylerse aynı komutu params ile bu adlarla yeniden çalıştırın; "
            "uydurmayın."
        )
    if result.facts:
        out["facts"] = dict(result.facts)
    if since := since_words(result)[:1]:
        out["since"] = since[0]
    out["next"] = NEXT
    return out


def wanted(result: Result) -> dict[str, str]:
    """The facts of the form that bear on what was audited and that neither the drawing nor the person has given: the
    field's id and what it is."""
    topics = scope(result.scope).topics
    fields = {id: name for id, (name, _) in CHOSEN.items()} | {id: f"{name} ({unit})" if unit else name for id, (name, unit) in TYPED.items()}
    names = {id: name for id, (name, _) in (CHOSEN | TYPED).items()}
    return {id: said for id, said in fields.items() if WANTED[id] & topics and names[id] not in result.facts}


def _finding(f: Finding) -> dict[str, Any]:
    told: dict[str, Any] = {"state": STATES[f.state], "article": f.article, "title": f.title}
    if f.reason:
        told["found"] = f.reason.removeprefix(f"{f.title}: ")
    if f.advice:
        told["todo"] = f.advice
    if f.heads:
        rows = [", ".join(cell for cell in r.cells if cell) for r in f.rows if r.cells]
        told["rows"] = rows[:ROWS]
        if len(rows) > ROWS:
            told["moreRows"] = len(rows) - ROWS
    elif places := _places(f):
        told["where"] = places
    if f.since:
        told["inForceFrom"] = f.since
    if f.remark:
        told["reviewer"] = f.remark
    return told


def _places(f: Finding) -> str:
    """“BANYO kapısı, WC kapısı (Zemin kat: Daire 1, Daire 2)”: what the reason has measured, and where it stands."""
    own: list[Row] = [r for r in f.rows if r.state == f.state] or f.rows
    if all(r.label[:1].isdigit() for r in own):
        # “20 mahal”: a plan's rooms told together, on each storey its own number.
        return "; ".join(": ".join(p for p in (r.storey, r.label) if p) for r in own)
    things = "" if all(within(r.label) in within(f.title) for r in own) else what(own)
    there = where(own)
    return f"{things} ({there})" if things and there and there != things else things or there
