"""An audit from a pressed button to a kept result: the drawing read, the clauses judged, the places marked, and what
changed since the same drawing was audited last."""

from __future__ import annotations

from typing import Any

from kentos import ext

from .audit import Count, Job, Paper, jobs_of, run, zoning
from .auditor import Verdict
from .reader import read_project
from .result import Result, make
from .rules import BROKEN
from .stages import STAGES, WHOLE, Scope, stage_of
from .store import Store

#: The stage a whole audit may stop after.
GATE = STAGES[0].id


class NothingToAudit(Exception):
    """No document in use speaks of what was asked for; the words say what to do about it."""


def conduct(ctx: Any, store: Store, scope: Scope) -> Result:
    """Audits the drawing that is open. Nothing is written into it."""
    doc = ctx.doc
    settings, about = store.settings, store.about(doc)

    def tell(words: str) -> None:
        ctx.progress(0, None, words)

    tell("Çizim okunuyor")
    project = read_project(doc, tell, scope.topics, about.facts)
    method, model, missing = _agent(ctx, settings.method)
    documents = [zoning(project), *store.used()]
    jobs, papers = jobs_of(project, documents, scope, method, settings.deep)
    if not jobs and not papers:
        raise NothingToAudit(
            f"{scope.title}: kullanılan belgelerde bu konuda hüküm yok. Belgeler'den yönetmeliğini ya da plan notunu ekleyin."
        )
    if missing:
        project.notes.append(f"Yapay zekâ ajanı kullanılamadı, yalnız hazır kurallarla denetlendi: {missing}")
    count, jobs, papers = _judge(ctx, store, project, jobs, papers, method, gate=settings.gate and scope == WHOLE)
    id = store.place(doc, scope.id)
    before = store.result(id)
    result = make(doc, project, jobs, papers, count, documents, store.fresh(id), scope=scope, title=_title(doc), method=method, model=model, say=tell)
    if before is not None:
        result.follow(before)
    return store.keep(id, result)


def _agent(ctx: Any, method: str) -> tuple[str, str, str]:
    """How the audit can go with the agent there is, the agent's model, and why there is none: without one the ready
    checks judge alone."""
    if method == "kural":
        return method, "", ""
    try:
        return method, ctx.ai.info().model, ""
    except ext.AgentFailed as missing:
        return "kural", "", str(missing)


def _judge(ctx: Any, store: Store, project: Any, jobs: list[Job], papers: list[Paper], method: str, gate: bool) -> tuple[Count, list[Job], list[Paper]]:
    learned = store.learned()

    def heard(done: int, total: int, verdict: Verdict) -> None:
        ctx.progress(done, total, f"{verdict.document.label} {verdict.clause.ref}")

    if not gate:
        return run(ctx, project, jobs, method, learned, heard), jobs, papers
    first = [j for j in jobs if stage_of(j.topic).id == GATE]
    count = run(ctx, project, first, method, learned, heard)
    if any(v.state == BROKEN for v in count.verdicts):
        project.notes.append("İmar aşamasında aykırılık bulunduğundan sonraki aşamalara geçilmedi (kurum ayarı).")
        return count, first, [p for p in papers if stage_of(p.topic).id == GATE]
    rest = [j for j in jobs if stage_of(j.topic).id != GATE]
    return count.joined(run(ctx, project, rest, method, learned, heard)), jobs, papers


def _title(doc: Any) -> str:
    """The project's name until the person writes one: the file's."""
    name = str(doc.path or doc.name or "Adsız çizim").replace("\\", "/").rsplit("/", 1)[-1]
    return name.rsplit(".", 1)[0] or name
