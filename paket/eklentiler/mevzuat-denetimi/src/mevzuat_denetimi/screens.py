"""What the panels show of the extension's state: the documents in use, the audits kept, a finding with its picture, its
article and its places. Nothing is worked out here."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from .approving import waits
from .coded import MARK
from .documents import KINDS, RULES, Document
from .forms import CHOSEN, NONE, REPORT, SHOWN, TYPED
from .institution import institution
from .project import MEASURES
from .report import decided, headline, nothing_measured, since_words
from .result import STATES, Finding, Left, Result, kept_words
from .rules import BROKEN, KEPT, LACKING, OUTSIDE, REVIEW
from .stages import STAGES, stage_of
from .store import About, Kept, Store, slug
from .vocabulary import opening, within
from .wording import roles_of


# ---------------------------------------------------------------- the audit's own page
def facts_of(params: dict[str, Any]) -> dict[str, str]:
    """What the person wrote about the project in the panel; what they left empty is the drawing's to say."""
    out = {name: str(value) for id, (name, _) in CHOSEN.items() if (value := params.get(id)) not in (None, "", NONE)}
    out.update({name: f"{value:g}" for id, (name, _) in TYPED.items() if isinstance(value := params.get(id), int | float)})
    return out


def show_audit_page(panel: Any, store: Store, doc: Any) -> None:
    """The panel's first page as the person left it."""
    s = store.settings
    panel.set("cizim", value=store.opening(doc))
    panel.set("kapsam", value=s.scope)
    panel.set("yontem", value=s.method)
    panel.set("derin", value=s.deep)
    panel.set("belge_sozu", text=documents_words(store))
    about = store.about(store.key(doc)) if doc is not None else About()
    for id, (name, _) in CHOSEN.items():
        panel.set(id, value=about.facts.get(name, NONE))
    for id, (name, _) in TYPED.items():
        written = about.facts.get(name)
        panel.set(id, value=float(written) if written else None)
    panel.set("okunan", text=read_words(about))


def documents_words(store: Store) -> str:
    used = store.used()
    if not used:
        return "Kullanılan belge yok: Belgeler'den en az birini açın."
    names = list(dict.fromkeys(d.label.split(" EK-")[0] for d in used))
    return f"Belgeler: {', '.join(names).rstrip('.')}. Kendi yönetmeliğinizi ve plan notunuzu Belgeler'den ekleyin."


def read_words(about: About) -> str:
    if not about.read:
        return "Çizimde yazanlar denetlenirken okunur. Buraya yazdığınız, çizimde yazandan önce gelir."
    return "Çizimde yazan: " + ", ".join(f"{k} {v}" for k, v in about.read.items()) + ". Buraya yazdığınız önce gelir."


# ---------------------------------------------------------------- the results
def show_results(panel: Any, store: Store, doc: Any, id: str | None = None, show: str | None = None, finding: str | None = None) -> Result | None:
    """The results' page with the audit ``id``, or with the newest of the drawing's; the audit shown. Without a word
    of what to show it is what is wrong, or, where nothing is, all that was looked at; ``finding`` stays opened when it
    is among them."""
    key = store.key(doc)
    audits, about = store.audits_of(key), store.about(key) if key else About()
    if not audits:
        # What an audit would fill is shown only with one (the panel's own rule).
        panel.set("denetim_secimi", options=[{"value": NONE, "label": "Henüz denetim yapılmadı"}], value=NONE)
        _empty(panel, "Bu çizimi denetlemek için şeritteki bir denetime ya da Denetim sekmesinde Denetle'ye basın.")
        _no_report(panel, about)
        return None
    chosen = store.audit(key, id) or audits[0]
    panel.set("denetim_secimi", options=[{"value": k.id, "label": audit_words(k)} for k in audits], value=chosen.id)
    result = store.result(chosen.id)
    if result is None:
        _empty(panel, "Bu denetimin dosyaları silinmiş; yeniden denetleyin.")
        _no_report(panel, about)
        return None
    show = show or ("sorun" if _count(result, "sorun") else "hepsi")
    panel.set("goster", options=[{"value": v, "label": f"{label} ({_count(result, v)})"} for v, (label, _) in SHOWN.items()], value=show)
    since = since_words(result)[:1]
    panel.set("sonuc_sozu", text="".join(since), visible=bool(since))
    list_findings(panel, result, show, finding)
    show_report_page(panel, store, about, chosen, result)
    return result


def audit_words(kept: Kept) -> str:
    return f"{kept.subject}, {kept.date}: {f'{kept.broken} aykırı' if kept.broken else 'aykırılık yok'}"


def _count(result: Result, show: str) -> int:
    return len(result.papers) if show == "belge" else len(result.of(*SHOWN[show][1]))


def list_findings(panel: Any, result: Result, show: str, chosen: str | None = None) -> None:
    """The findings of a kind by their stages; the one ``chosen`` before opened, else the first of them."""
    if show == "belge":
        rows = [{"Aşama": _stage(p.stage), "Bulgu": p.title, "key": f"b{n}"} for n, p in enumerate(result.papers)]
    else:
        rows = []
        for n, f in enumerate(result.findings):
            if f.state not in SHOWN[show][1]:
                continue
            row: dict[str, Any] = {"Aşama": _stage(f.stage), "Bulgu": f.title, "key": str(n)}
            if show in ("sorun", "hepsi"):
                row["Durum"] = _SHORT.get(f.state, STATES[f.state])
            if box := next((r.box for r in f.rows if r.box), None):
                row["bbox"] = box
            rows.append(row)
    panel.rows("bulgular", rows)
    if rows:
        key = chosen if chosen in [row["key"] for row in rows] else rows[0]["key"]
        panel.set("bulgular", value=key)
        show_finding(panel, result, key)
    else:
        _no_finding(panel)


#: The states that are too long for a column of the list.
_SHORT = {REVIEW: "İncelenecek", OUTSIDE: "Uygulanmaz"}


def _stage(id: str) -> str:
    return next(f"{n}. {s.title}" for n, s in enumerate(STAGES, start=1) if s.id == id)


def show_finding(panel: Any, result: Result, key: str | None) -> None:
    """The row pressed in the results' list: a finding by its place among them, a paper by “b” and its place."""
    paper = _at(result.papers, (key or "").removeprefix("b")) if (key or "").startswith("b") else None
    if paper is not None:
        _show_paper(panel, paper)
        return
    finding = finding_of(result, key)
    if finding is None:
        _no_finding(panel)
        return
    show_shot(panel, result, finding, 1)
    panel.rows("hukum", [_card(finding)])
    places = _places(finding)
    panel.rows("yerler", places)
    panel.set("yerler", visible=bool(places))


def finding_of(result: Result, key: str | None) -> Finding | None:
    return _at(result.findings, key or "")


def _at(listed: list[Any], place: str) -> Any | None:
    return listed[int(place)] if place.isdigit() and int(place) < len(listed) else None


def show_shot(panel: Any, result: Result, finding: Finding, number: int) -> None:
    """One of the finding's pictures, by its number from 1."""
    shot = finding.shots[number - 1] if 0 < number <= len(finding.shots) else None
    path = result.image(shot) if shot else None
    panel.set("resim", image=path if path and Path(path).is_file() else None, visible=shot is not None)


def _card(f: Finding) -> dict[str, str]:
    row = {"hüküm": f.article, "durum": STATES[f.state], "Konu": f.title}
    if f.state == KEPT:
        row["Ölçülen"] = kept_words(f) or f.reason
    else:
        row |= {"Bulunan": f.reason, "Ne yapılmalı": f.advice, "Eksik olan": f.lacking, "Uygun ölçülen": f.kept}
    row["Karar"] = decided(f)
    row["Yürürlük"] = f"{f.since} gününde başlar" if f.since else ""
    row["Dayanak"] = " … ".join(f"“{q}”" for q in f.quotes)
    row["Madde metni"] = f.text
    row["Denetleyen"] = ". ".join(p for p in (f.by, f.note) if p)
    return {k: v for k, v in row.items() if v}


def _show_paper(panel: Any, paper: Left) -> None:
    panel.set("resim", image=None, visible=False)
    panel.rows("hukum", [{"hüküm": paper.article, "durum": "Belgesinden bakılacak", "Konu": paper.title, "Neden": paper.why, "Madde metni": paper.text}])
    panel.rows("yerler", [])
    panel.set("yerler", visible=False)


def _places(f: Finding) -> list[dict[str, Any]]:
    out = []
    for n, r in enumerate(f.rows):
        row: dict[str, Any] = {"No": r.mark or "–"} if not f.heads or f.heads[0] == MARK else {}
        if f.heads and r.cells:
            row |= {head: cell for head, cell in zip(f.heads, r.cells, strict=False) if head != MARK}
        else:
            row |= {"Yer": ", ".join(dict.fromkeys(p for p in (r.label, r.storey, r.unit) if p)), "Ölçülen": r.measured, "İstenen": r.wanted}
        if r.note:
            row["Not"] = r.note
        if r.box:
            row["bbox"] = r.box
        row["key"] = str(n)
        out.append(row)
    return out


def _empty(panel: Any, words: str) -> None:
    panel.set("sonuc_sozu", text=words, visible=True)
    panel.rows("bulgular", [])
    _no_finding(panel)


def _no_finding(panel: Any) -> None:
    panel.set("resim", image=None, visible=False)
    panel.rows("hukum", [])
    panel.rows("yerler", [])
    panel.set("yerler", visible=False)


# ---------------------------------------------------------------- the report's page
def suggested(kept: Kept, result: Result) -> dict[str, str]:
    """What the drawing itself says for the report's fields, and the folder it is in."""
    file = Path(kept.drawing)
    folder = file.resolve().parent if file.is_absolute() else Path.home()
    return {"proje": result.named or kept.title, "parsel": result.facts.get("Ada / parsel", ""), "klasor": str(folder)}


def report_values(store: Store, about: About, kept: Kept, result: Result) -> dict[str, str]:
    """The report's fields for an audit: what the person wrote for its drawing, else what the drawing says, and the
    file it goes to."""
    said = suggested(kept, result) | about.report
    file = Path(said["klasor"]) / f"{slug(kept.title) or 'proje'}-{slug(kept.subject)}.pdf"
    return {**{id: said.get(id, "") for id in REPORT}, "denetleyen": institution(store).inspector, "dosya": str(file)}


def show_report_page(panel: Any, store: Store, about: About, kept: Kept, result: Result) -> None:
    """The report of the audit that is shown."""
    panel.set("rapor_sozu", text=f"Rapor edilecek denetim: {audit_words(kept)}. Başkasını Sonuçlar'dan seçin.")
    panel.set("rapor_ozeti", text=headline(result), visible=True)
    for id, value in report_values(store, about, kept, result).items():
        panel.set(id, value=value)


def _no_report(panel: Any, about: About) -> None:
    panel.set("rapor_sozu", text="Bu çizimde rapor edilecek denetim yok: önce denetleyin.")
    panel.set("rapor_ozeti", text="", visible=False)
    for id in REPORT:
        panel.set(id, value=about.report.get(id, ""))
    panel.set("dosya", value="")


# ---------------------------------------------------------------- the documents
def show_documents(panel: Any, store: Store, chosen: str | None = None) -> None:
    documents = store.documents()
    rows = [
        {"Belge": d.label, "Hüküm": len(d.clauses), "Kullanım": "Kullanılıyor" if store.uses(d) else "Kapalı", "key": d.id}
        for d in documents
    ]
    panel.rows("belgeler", rows)
    own = [d for d in documents if d.own and d.id != RULES]
    panel.set("yerine", options=[{"value": NONE, "label": "Yeni belge"}, *({"value": d.id, "label": f"{d.label} belgesinin yeni metni"} for d in own)], value=NONE)
    found = next((d for d in documents if d.id == chosen), None)
    if found:
        panel.set("belgeler", value=found.id)
    show_document(panel, store, found)


def show_document(panel: Any, store: Store, document: Document | None) -> None:
    if document is None:
        panel.rows("belge", [])
        return
    checks = document.checks.values()
    ready = sum(1 for c in checks if c.get("conditions") or c.get("code"))
    waiting = sum(1 for c in checks if waits(c))
    row = {
        "ad": document.name,
        "kullanım": "Kullanılıyor" if store.uses(document) else "Kapalı",
        "Tür": KINDS[document.kind],
        "Kaynak": document.source,
        "Yürürlük": f"{document.since} gününde başlar" if document.since else "",
        "Hüküm": f"{len(document.clauses)} hüküm, {ready} tanesinin {'onaylı' if document.own else 'hazır'} kuralı var" if ready else f"{len(document.clauses)} hüküm",
        "Öneri": f"{waiting} hükmün önerilen kuralı onayınızı bekliyor: Öneriler sayfası" if waiting else "",
        "Yapay zekâ": "" if document.checks else "henüz okumadı: konular sözcüklerden bulunur, denetim bütün hükümleri sorar; “Kuralları…” ile okutun",
        "Not": document.note,
        "Geldiği yer": "sizin belgeniz" if document.own else "eklentiyle gelir",
    }
    panel.rows("belge", [{k: v for k, v in row.items() if v}])


def show_rules(panel: Any, store: Store) -> None:
    """The institution's own rules, and the kinds the measure chosen in the form tells apart."""
    own = next((d for d in store.documents() if d.id == RULES), None)
    panel.rows("kurallar", [{"Kural": c.plain, "Konu": stage_of(own.checks[c.id]["topic"]).title, "key": c.id} for c in own.clauses] if own else [])


def show_roles(panel: Any, measure: str) -> None:
    unit = MEASURES[measure].unit
    panel.set("tur", options=[{"value": NONE, "label": "Hepsi"}, *({"value": r, "label": r} for r in roles_of(measure))], value=NONE)
    panel.set("olcu_sozu", text=f"{opening(MEASURES[measure].about)}{f' ({unit})' if unit and unit != 'adet' else ''}.")


def outcome_words(result: Result) -> str:
    """“3 aykırı, 1 uzman incelemesi, 12 uygun”: what an audit's end says."""
    said = [f"{n} {within(STATES[state])}" for state in (BROKEN, REVIEW, LACKING, KEPT) if (n := len(result.of(state)))]
    return ", ".join(said) or nothing_measured(result)
