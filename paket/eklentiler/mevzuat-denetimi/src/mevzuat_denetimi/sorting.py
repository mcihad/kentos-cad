"""A person's own document sorted once by the language model: each clause's subject, and whether the drawing answers it.
What it says is kept beside the document, so that an audit asks only the clauses it can judge."""

from __future__ import annotations

from typing import Any

from kentos import ext

from .approving import is_left_out, is_left_to_person, keep
from .documents import Clause, Document
from .project import MEASURES
from .stages import TOPICS, asks, subject
from .vocabulary import shortened

#: How many clauses one question holds: few enough for a small model to keep apart.
BATCH = 10
#: The most of a clause the model reads to sort it.
MOST_WORDS = 700

#: How a clause is looked at, as the model says it → as the document's checks keep it.
WAYS = {
    "olculur": "",
    "cizimde_aranir": "",
    "belge_ister": "belge",
    "ilgisiz": "ilgisiz",
}

SYSTEM = """Türk imar mevzuatını bilen bir uzmansın. Sana bir yönetmeliğin ya da plan notunun hükümleri verilir; mimari projenin
denetimi için onları sınıflandırırsın. Her hüküm için bir satır yaz:
- konu: verilen konulardan hükme en yakın olan.
- bakis: olculur (projede ölçülen bir değere sınır koyar), cizimde_aranir (ölçü değil ama çizime bakılarak görülür),
  belge_ister (rapor, yazı, onay ister ya da malzeme ve tesisatı anlatır; çizimden görülmez),
  ilgisiz (tanım, usul, yetki, yürürlük; ya da bina projesiyle ilgisi yok).
- olculer: yalnız olculur için, sınırlanan ölçülerin adları.
Hükümde yazmayanı ekleme. Emin değilsen bakis için cizimde_aranir yaz. Bütün hükümleri siniflandir aracıyla tek seferde bildir."""


def unsorted(document: Document) -> list[Clause]:
    """The clauses nothing is known of yet: all of a new document's, the changed ones of a renewed one's."""
    return [c for c in document.clauses if c.id not in document.checks]


def sort(ctx: Any, document: Document) -> str:
    """Has the model sort the document's clauses, the new ones alone where the others are sorted, and keeps what it
    says; what was done, in words. A clause nobody answered for keeps the subject its words give."""
    if document.folder is None:
        raise ValueError("Bu belge sınıflandırılmaz.")
    mine = unsorted(document) or document.clauses
    asked = [c for c in mine if asks(c.plain)]
    checks: dict[str, dict[str, Any]] = {
        c.id: {"topic": subject(c.title, c.plain), "how": "ilgisiz", "why": "bir şey istemiyor"} for c in mine if not asks(c.plain)
    }
    groups = [asked[i : i + BATCH] for i in range(0, len(asked), BATCH)]
    agent = ctx.ai
    done = 0
    ctx.progress(0, len(asked), f"{document.label} sınıflandırılıyor")
    for group, found in agent.each(groups, lambda g: _ask(agent, document, g)):
        for clause in group:
            checks[clause.id] = found.get(clause.id) or {"topic": subject(clause.title, clause.plain)}
        done += len(group)
        ctx.progress(done, len(asked), f"{document.label} sınıflandırılıyor")
    # A clause that has its rules, whoever wrote them, stays as it is; so does one the person said how to look at.
    for id, known in document.checks.items():
        if id not in checks or known.get("conditions") or known.get("code") or known.get("rules") is not None or is_left_out(known) or is_left_to_person(known):
            checks[id] = known
    document.checks = checks
    keep(document)
    papers = sum(1 for c in checks.values() if c.get("how") == "belge")
    idle = sum(1 for c in checks.values() if c.get("how") == "ilgisiz")
    return f"{len(checks) - papers - idle} hüküm çizimde denetlenecek, {papers} hüküm belgesinden bakılacak, {idle} hükmün bu denetimle ilgisi yok."


def _ask(agent: Any, document: Document, clauses: list[Clause]) -> dict[str, dict[str, Any]]:
    by_number = {str(n): c for n, c in enumerate(clauses, start=1)}

    def take(satirlar: list[dict[str, Any]]) -> dict[str, dict[str, Any]]:
        out: dict[str, dict[str, Any]] = {}
        for row in satirlar:
            clause = by_number.get(str(row["no"]))
            if clause is None:
                continue
            kept: dict[str, Any] = {"topic": row["konu"]}
            if how := WAYS[row["bakis"]]:
                kept["how"] = how
            measures = [m for m in row.get("olculer") or [] if m in MEASURES]
            if measures and not how:
                kept["measures"] = measures
            out[clause.id] = kept
        missing = [n for n, c in by_number.items() if c.id not in out]
        if missing:
            raise ext.TryAgain(f"Şu numaralar eksik: {', '.join(missing)}. {len(by_number)} hükmün hepsini tek çağrıda bildir.")
        return out

    rows = ext.Field(
        "rows",
        "Her hüküm için bir satır",
        fields={
            "no": ext.Field("integer", "Hükmün listedeki numarası"),
            "konu": ext.Field("choice", "Hükmün konusu", options=[t.id for t in TOPICS]),
            "bakis": ext.Field("choice", "Hükme nasıl bakılır", options=list(WAYS)),
            "olculer": ext.Field("texts", "Sınırlanan ölçülerin adları", required=False),
        },
    )
    finish = ext.Tool("siniflandir", "Hükümlerin konusunu ve nasıl bakılacağını bildirir, işi bitirir.", take, satirlar=rows)
    task = "\n".join(
        [
            f"BELGE: {document.name}",
            "",
            "KONULAR: " + "; ".join(f"{t.id} ({t.title})" for t in TOPICS),
            "",
            "ÖLÇÜLER: " + "; ".join(f"{m.name} ({m.title})" for m in MEASURES.values()),
            "",
            "HÜKÜMLER:",
            *(f"{n}) [{c.ref}{f', {c.title}' if c.title else ''}] {shortened(c.plain, MOST_WORDS)}" for n, c in by_number.items()),
        ]
    )
    reply = agent.ask(task, system=SYSTEM, finish=finish, max_calls=4)
    return reply.value or {}
