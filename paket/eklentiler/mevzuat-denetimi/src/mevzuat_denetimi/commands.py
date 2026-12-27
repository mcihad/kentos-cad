"""The extension's commands: what the ribbon's buttons and the panels' controls run. Each takes what was pressed, has
it done, and shows it."""

from __future__ import annotations

from itertools import count
from pathlib import Path
from typing import Any

from kentos import ext

from . import report_pdf, screens
from .answer import answer
from .conduct import NothingToAudit, conduct
from .documents import add
from .forms import CHOSEN, NONE, REPORT, TYPED
from .institution import Institution, add_rule, drop_rule, emblem_of, institution, own_rules, read_pack, roles_of, save_institution, write_pack
from .report import About as ReportAbout
from .result import STATES, Result
from .rules import BROKEN, KEPT, REVIEW
from .sorting import sort
from .stages import WHOLE, scope, scopes
from .store import Kept, Store
from .vocabulary import listed, within

AUDIT, DOCUMENTS, INSTITUTION = "denetim", "belgeler", "kurum"

#: What a person may say of a finding.
DECISIONS = {"ayni": "", "aykiri": BROKEN, "uygun": KEPT, "inceleme": REVIEW}


class Told(Exception):
    """What keeps a command from its work, for the person: said, and nothing done."""


def told(work: Any) -> Any:
    """A command that says why it did nothing instead of failing."""

    def run(ctx: ext.CommandContext) -> ext.CommandResult | None:
        try:
            return work(ctx)
        except (Told, NothingToAudit) as why:
            if ctx.panel is not None:
                ctx.panel.say(str(why), "warning")
            return ctx.message(str(why))

    run.__name__, run.__doc__ = work.__name__, work.__doc__
    return run


def store_of(ctx: ext.CommandContext) -> Store:
    return Store(ctx.data)


def drawing(ctx: ext.CommandContext) -> Any:
    if ctx.doc is None:
        raise Told("Önce denetlenecek çizimi açın.")
    return ctx.doc


# ---------------------------------------------------------------- the audit panel and the drawing it shows
def _of_another(ctx: ext.CommandContext, store: Store) -> bool:
    """Whether the panel was filled for another drawing than the one in front."""
    shown = ctx.params.get("cizim")
    return bool(shown) and ctx.doc is not None and shown != store.opening(ctx.doc)


def _fill(ctx: ext.CommandContext, store: Store, panel: Any, id: str | None = None) -> Result | None:
    """The audit panel for the drawing in front, with its audit ``id`` or the one shown; that audit. What is written in
    the panel is kept first, for the drawing it was written for."""
    _keep_written(ctx, store)
    p = {} if _of_another(ctx, store) else ctx.params
    screens.show_audit_page(panel, store, ctx.doc)
    if id is not None:
        return screens.show_results(panel, store, ctx.doc, id)
    return screens.show_results(panel, store, ctx.doc, p.get("denetim_secimi"), p.get("goster"), p.get("bulgular"))


@ext.command("cizime-uy")
def follow_drawing(ctx: ext.CommandContext) -> None:
    """Another drawing came to the front, or this one was saved as another file: KentOS runs it by itself."""
    _fill(ctx, store_of(ctx), ctx.panel)


def _own_panel(ctx: ext.CommandContext, store: Store) -> None:
    """Keeps a drawing's facts, audits and report from being taken for another's: a panel still filled for the drawing
    that was in front before is filled for this one, and nothing else is done."""
    if _of_another(ctx, store):
        _fill(ctx, store, ctx.panel)
        raise Told("Panel önceki çizimi gösteriyordu; bu çizimin bilgileri ve denetimleri getirildi.")


def _keep_written(ctx: ext.CommandContext, store: Store) -> None:
    """What is written in the panel, kept for the drawing it was written for, whichever is in front now. A panel the
    extension never filled does not show what was kept before, so what is written there comes beside it."""
    p = {k: v for k, v in ctx.params.items() if k not in (ctx.given or {})}
    if shown := p.get("cizim"):
        key = store.key_shown(shown)
    elif ctx.doc is not None:
        key, p = store.key(ctx.doc), {k: v for k, v in p.items() if v not in (None, "", NONE)}
    else:
        return
    _keep_facts(store, key, p)
    _keep_report(store, key, p)


def _keep_facts(store: Store, key: str, p: dict[str, Any]) -> None:
    """The project's facts in ``p`` kept for the drawing ``key``: one left empty is the drawing's to say again, one that
    is not in ``p`` stays."""
    here = {name for id, (name, _) in (*CHOSEN.items(), *TYPED.items()) if id in p}
    if here:
        about = store.about(key)
        about.facts = {k: v for k, v in about.facts.items() if k not in here} | screens.facts_of(p)
        store.save_about(key, about)


def _keep_report(store: Store, key: str, p: dict[str, Any]) -> None:
    """What is written on the report's page, kept for the drawing ``key`` whichever audit is shown next; what was left as
    the drawing says it stays the drawing's to say."""
    kept = store.audit(key, p.get("denetim_secimi"))
    result = store.result(kept.id) if kept else None
    own = screens.suggested(kept, result) if kept and result else {}
    said = {k: str(p[k] or "").strip() for k in REPORT if k in p}
    if "dosya" in p:
        path = Path(str(p["dosya"] or ""))
        said["klasor"] = str(path.parent) if path.is_absolute() else ""
    if said:
        about = store.about(key)
        about.report = {k: v for k, v in (about.report | said).items() if v and v != own.get(k)}
        store.save_about(key, about)
    if "denetleyen" in p and (name := str(p["denetleyen"] or "").strip()) != (office := institution(store)).inspector:
        office.inspector = name
        save_institution(store, office)


# ---------------------------------------------------------------- auditing
def pressed(ctx: ext.CommandContext, id: str) -> ext.CommandResult:
    """A button of the ribbon, or an agent's run of it: its subject audited, and the results' page of the panel opened
    with it."""
    try:
        return _audit(ctx, id)
    except (Told, NothingToAudit) as why:
        return ctx.message(str(why))


@ext.command("denetle")
@told
def run_audit(ctx: ext.CommandContext) -> ext.CommandResult:
    """The panel's Denetle: what it names is audited."""
    return _audit(ctx, ctx.params.get("kapsam") or WHOLE.id)


def _by_agent(ctx: ext.CommandContext) -> tuple[dict[str, Any], list[str]]:
    """What an agent gave of the project's facts, and the ones not taken: a small model writes 0 for what it does not
    know, and a side garden of 0 m would let any distance through. A plan that says 0 is the person's to write."""
    given = ctx.given or {}
    zero = [id for id in TYPED if given.get(id) == 0]
    return {k: v for k, v in given.items() if k not in zero}, zero


def _audit(ctx: ext.CommandContext, id: str) -> ext.CommandResult:
    """What is written in the panel is kept for its drawing, then ``id`` is audited in the one in front, whose facts are
    those written for it and what an agent gave now."""
    doc = drawing(ctx)
    store, panel = store_of(ctx), ctx.panel or ctx.open_panel(AUDIT)
    store.settings.scope = id
    if ctx.params.get("cizim"):
        _method(ctx, store)
    store.save_settings()
    _keep_written(ctx, store)
    given, zero = _by_agent(ctx)
    _keep_facts(store, store.key(doc), given)
    screens.show_audit_page(panel, store, doc)
    said = _audited(ctx, panel, store)
    if zero and isinstance(said.data, dict):
        names = ", ".join(TYPED[id][0] for id in zero)
        said.data["notTaken"] = f"0 yazılan bilgi alınmadı ({names}): bilmediğinizi yazmayın. Plan gerçekten 0 diyorsa kullanıcı panele yazar."
    return said


def _audited(ctx: ext.CommandContext, panel: Any, store: Store) -> ext.CommandResult:
    result = conduct(ctx, store, scope(store.settings.scope))
    key = store.key(ctx.doc)
    about = store.about(key)
    about.read = {k: v for k, v in result.facts.items() if k not in about.facts}
    store.save_about(key, about)
    panel.set("okunan", text=screens.read_words(about))
    screens.show_results(panel, store, ctx.doc, store.place(key, result.scope))
    panel.show("bulgular")
    words = f"{result.subject}: {screens.outcome_words(result)}."
    stopped = result.cost.get("stopped")
    if stopped:
        words += f" Yapay zekâ yarıda kaldı: {stopped}"
    panel.say(words, "warning" if stopped or result.of(BROKEN) else "success")
    return ctx.message(words, data=answer(result))


@ext.command("panel-ac")
def open_audit_panel(ctx: ext.CommandContext) -> ext.CommandResult | None:
    """The audit panel as the person left it, with the drawing's last audit; an agent reads what it found."""
    store, panel = store_of(ctx), ctx.open_panel(AUDIT)
    if ctx.given and ctx.doc is not None:
        _keep_facts(store, store.key(ctx.doc), _by_agent(ctx)[0])
    result = _fill(ctx, store, panel)
    words = f"Son denetim: {result.subject}, {result.date}." if result else "Bu çizim henüz denetlenmedi."
    if ctx.given is not None:
        return ctx.message(words, data=answer(result) if result else None)
    panel.say(words)
    return None


@ext.command("bilgileri-kaydet")
@told
def save_facts(ctx: ext.CommandContext) -> ext.CommandResult:
    """What the person wrote about the project, kept for this drawing: the ribbon's buttons go by it too."""
    drawing(ctx)
    store = store_of(ctx)
    _own_panel(ctx, store)
    _keep_written(ctx, store)
    return ctx.message("Proje bilgileri bu çizim için kaydedildi; bundan sonraki denetimler bunlara göre yapılır.")


@ext.command("ayar-kaydet")
def save_method(ctx: ext.CommandContext) -> ext.CommandResult:
    """How the audits are made, kept as soon as it is changed."""
    store = store_of(ctx)
    _method(ctx, store)
    store.save_settings()
    return ctx.message("Ayar kaydedildi.")


def _method(ctx: ext.CommandContext, store: Store) -> None:
    store.settings.method = ctx.params.get("yontem") or store.settings.method
    store.settings.deep = bool(ctx.params.get("derin"))


@ext.command("ajani-dene")
def try_agent(ctx: ext.CommandContext) -> ext.CommandResult:
    """Whether the language model chosen in KentOS can do this work, asked one small question."""
    ctx.progress(0, None, "Yapay zekâ ajanına bir soru soruluyor")
    try:
        tried = ctx.ai.check()
    except ext.AgentFailed as failed:
        return ctx.message(f"Yapay zekâ ajanı kullanılamıyor: {failed} Hazır kurallar ajansız da çalışır.")
    return ctx.message(f"{tried.words} ({tried.seconds:.0f} sn)")


# ---------------------------------------------------------------- the results
def _chosen(ctx: ext.CommandContext) -> tuple[Store, str, Result]:
    """The audit the panel shows."""
    store = store_of(ctx)
    _own_panel(ctx, store)
    kept = store.audit(store.key(ctx.doc), ctx.params.get("denetim_secimi"))
    result = store.result(kept.id) if kept else None
    if kept is None or result is None:
        raise Told("Önce bir denetim yapın ya da Sonuçlar'dan bir denetim seçin.")
    return store, kept.id, result


@ext.command("sonuc-ac")
@told
def open_result(ctx: ext.CommandContext) -> ext.CommandResult:
    store, id, result = _chosen(ctx)
    _keep_written(ctx, store)
    screens.show_results(ctx.panel, store, ctx.doc, id)
    return ctx.message(f"{result.subject}: {screens.outcome_words(result)}.")


@ext.command("bulgu-suz")
@told
def filter_findings(ctx: ext.CommandContext) -> None:
    _, _, result = _chosen(ctx)
    screens.list_findings(ctx.panel, result, ctx.params.get("goster") or "sorun")


@ext.command("bulgu-ac")
@told
def open_finding(ctx: ext.CommandContext) -> None:
    _, _, result = _chosen(ctx)
    screens.show_finding(ctx.panel, result, ctx.params.get("bulgular"))


@ext.command("yer-ac")
@told
def open_place(ctx: ext.CommandContext) -> None:
    """A place pressed in the table: the picture it is marked on comes up."""
    _, _, result = _chosen(ctx)
    finding = screens.finding_of(result, ctx.params.get("bulgular"))
    place = str(ctx.params.get("yerler") or "")
    if finding and place.isdigit() and int(place) < len(finding.rows):
        screens.show_shot(ctx.panel, result, finding, finding.rows[int(place)].shot or 1)


@ext.command("karar-ver")
@told
def decide(ctx: ext.CommandContext) -> ext.CommandResult:
    """The person's own word on the finding shown: written into the report beside what the audit found."""
    store, id, result = _chosen(ctx)
    key = ctx.params.get("bulgular")
    finding = screens.finding_of(result, key)
    if finding is None:
        raise Told("Önce listeden bir bulgu seçin.")
    found = finding.audited or finding.state
    now = next((k for k, state in DECISIONS.items() if finding.audited and state == finding.state), "ayni")
    answer = ctx.dialog(
        "Bulguya karar ver",
        [
            {"type": "text", "text": f"{finding.article}: {finding.title}. Denetimin bulduğu: {STATES[found]}."},
            {
                "type": "select",
                "id": "karar",
                "label": "Kararınız",
                "options": [
                    {"value": "ayni", "label": f"Denetimin bulduğu gibi ({STATES[found]})"},
                    {"value": "aykiri", "label": "Aykırı"},
                    {"value": "uygun", "label": "Aykırı değil, uygun"},
                    {"value": "inceleme", "label": "Daha incelenecek"},
                ],
                "value": now,
            },
            {"type": "textField", "id": "aciklama", "label": "Gerekçeniz (rapora yazılır)", "value": finding.remark},
        ],
        ok="Kaydet",
    )
    if answer is None:
        return ctx.cancelled()
    finding.decide(DECISIONS[answer.get("karar") or "ayni"] or found, str(answer.get("aciklama") or "").strip())
    store.note(id, result)
    if finding.audited and found == BROKEN and finding.state == KEPT and "kural" not in finding.by:
        # The model's reading of the clause was wrong: it is asked again in the next audit.
        learned = store.learned()
        if learned.forget(*finding.clause):
            learned.save()
    _keep_written(ctx, store)
    screens.show_results(ctx.panel, store, ctx.doc, id, ctx.params.get("goster"), key)
    return ctx.message(f"{finding.article}: {within(STATES[finding.state])} olarak kaydedildi.")


# ---------------------------------------------------------------- the report
@ext.command("rapor-ac")
@told
def open_report_page(ctx: ext.CommandContext) -> None:
    """The report's page, filled for the audit that is shown, or for the drawing's last one."""
    store, doc = store_of(ctx), drawing(ctx)
    kept = _to_report(ctx, store)
    panel = ctx.open_panel(AUDIT)
    if ctx.given:
        _keep_report(store, store.key(doc), {**ctx.given, "denetim_secimi": kept.id})
    _fill(ctx, store, panel, None if kept.id == ctx.params.get("denetim_secimi") else kept.id)
    panel.show("dosya")
    panel.say("Raporun yerini ve bilgilerini denetleyip PDF raporu yaz'a basın.")


def _to_report(ctx: ext.CommandContext, store: Store) -> Kept:
    """The audit a report is of: the one an agent names by what it audits, else the one shown, else the last."""
    key = store.key(ctx.doc)
    audits = store.audits_of(key)
    if not audits:
        raise Told("Bu çizimde denetim yapılmadı: önce denetleyin, sonra rapor alın.")
    if named := (ctx.given or {}).get("kapsam"):
        kept = store.audit(key, store.place(key, named))
        if kept is None:
            raise Told(f"{scope(named).title}: bu çizimde denetlenmedi. Denetlenenler: {', '.join(k.subject for k in audits)}.")
        return kept
    # An agent that names none means the last one: it does not see which one the panel shows.
    shown = ctx.given is None and not _of_another(ctx, store)
    return (store.audit(key, ctx.params.get("denetim_secimi")) if shown else None) or audits[0]


@ext.command("rapor-yaz")
@told
def write_report(ctx: ext.CommandContext) -> ext.CommandResult:
    """The audit as a PDF where the person said; opened when they asked for it. An agent's goes where the report's page
    says, beside the files that are there: nothing is written over that the person did not name."""
    store, doc = store_of(ctx), drawing(ctx)
    if ctx.given is None:
        _own_panel(ctx, store)
    kept = _to_report(ctx, store)
    result = store.result(kept.id)
    if result is None:
        raise Told("Bu denetimin dosyaları silinmiş; yeniden denetleyin.")
    p, key = {**ctx.params, "denetim_secimi": kept.id}, store.key(doc)
    shown = ctx.params.get("cizim") == store.opening(doc) and ctx.params.get("denetim_secimi") == kept.id
    if ctx.given is not None and not shown:
        # The page is filled for the audit the report is of: its file's name is that audit's too.
        _fill(ctx, store, ctx.panel or ctx.open_panel(AUDIT), kept.id)
        p |= screens.report_values(store, store.about(key), kept, result) | ctx.given
    path = str(p.get("dosya") or "")
    if not path:
        raise Told("Raporun yazılacağı dosyayı seçin.")
    if ctx.given is not None:
        path = _free(path)
    _keep_report(store, key, p)
    said = {k: str(p.get(k) or "").strip() for k in REPORT}
    office, emblem = institution(store), emblem_of(store)
    ctx.progress(0, None, "Rapor yazılıyor")
    head = ReportAbout(
        project=said["proje"],
        place=said["yer"],
        parcel=said["parsel"],
        architect=said["muellif"],
        inspector=office.inspector,
        remark=said["aciklama"],
        institution=office.name,
        unit=office.unit,
        emblem=str(emblem) if emblem.is_file() else "",
    )
    try:
        report_pdf.write(result, head, path)
    except OSError as failed:
        raise Told(f"Rapor yazılamadı: {failed.strerror or failed}. Dosya başka bir programda açıksa kapatın.") from failed
    if p.get("yazinca_ac"):
        ctx.open_file(path)
    return ctx.message(f"Rapor yazıldı: {path}", data={"file": path, "audit": result.subject, "date": kept.date, **_others(store, key, kept)})


def _others(store: Store, key: str, reported: Kept) -> dict[str, Any]:
    """The drawing's other audits as an agent names them to have their reports written too."""
    named = {store.place(key, s.id): s.id for s in scopes()}
    others = [{"kapsam": named[k.id], "audit": k.subject, "date": k.date} for k in store.audits_of(key) if k.id != reported.id and k.id in named]
    note = "Her denetimin raporu ayrıdır: kullanıcı bunları da istediyse rapor-yaz'ı params içinde kapsam ile yeniden çalıştırın."
    return {"others": others, "othersNote": note} if others else {}


def _free(path: str) -> str:
    """``path``, or the first name after it no file has: ``rapor.pdf``, ``rapor-2.pdf`` …"""
    named = Path(path)
    names = (named if n == 1 else named.with_stem(f"{named.stem}-{n}") for n in count(1))
    return str(next(p for p in names if not p.exists()))


# ---------------------------------------------------------------- the documents
@ext.command("belgeler-ac")
def open_documents(ctx: ext.CommandContext) -> None:
    store, panel = store_of(ctx), ctx.open_panel(DOCUMENTS)
    screens.show_documents(panel, store)
    screens.show_rules(panel, store)
    screens.show_roles(panel, "cekme_mesafesi")
    panel.say(screens.documents_words(store))


def _document(ctx: ext.CommandContext) -> tuple[Store, Any]:
    store = store_of(ctx)
    found = next((d for d in store.documents() if d.id == ctx.params.get("belgeler")), None)
    if found is None:
        raise Told("Önce listeden bir belge seçin.")
    return store, found


@ext.command("belge-sec")
@told
def open_document(ctx: ext.CommandContext) -> None:
    store, document = _document(ctx)
    screens.show_document(ctx.panel, store, document)


@ext.command("belge-kullan")
@told
def switch_document(ctx: ext.CommandContext) -> ext.CommandResult:
    store, document = _document(ctx)
    store.switch(document, not store.uses(document))
    screens.show_documents(ctx.panel, store, document.id)
    return ctx.message(f"{document.label} {'bundan sonraki denetimlerde kullanılacak' if store.uses(document) else 'denetimlerde kullanılmayacak'}.")


@ext.command("belge-ekle")
@told
def add_document(ctx: ext.CommandContext) -> ext.CommandResult:
    """A person's own regulation or plan note, read into its clauses."""
    store, p = store_of(ctx), ctx.params
    if not p.get("dosya"):
        raise Told("Eklenecek belgeyi seçin: PDF, Word (docx) ya da düz metin.")
    ctx.progress(0, None, "Belge okunuyor")
    try:
        made = add(store.own_documents, Path(str(p["dosya"])), str(p.get("ad") or "").strip(), p.get("belge_turu") or "yerel", short=str(p.get("kisa") or "").strip(), date=str(p.get("tarih") or ""))
    except ValueError as why:
        raise Told(str(why)) from why
    words = f"{made.label} eklendi: {len(made.clauses)} hüküm."
    if p.get("siniflandir"):
        words += f" {_sorted(ctx, store, made)}"
    screens.show_documents(ctx.panel, store, made.id)
    ctx.panel.show("belgeler")
    return ctx.message(words)


@ext.command("belge-ayir")
@told
def sort_document(ctx: ext.CommandContext) -> ext.CommandResult:
    store, document = _document(ctx)
    if not store.is_own(document):
        raise Told("Eklentiyle gelen belgeler sınıflandırılmış gelir; bu iş sizin eklediğiniz belgeler içindir.")
    words = _sorted(ctx, store, document)
    screens.show_documents(ctx.panel, store, document.id)
    return ctx.message(words)


def _sorted(ctx: ext.CommandContext, store: Store, document: Any) -> str:
    try:
        return sort(ctx, document)
    except ext.AgentFailed as failed:
        return f"Sınıflandırılamadı: {failed} Belge yine kullanılır; konuları sözcüklerinden bulunur."


@ext.command("belge-sil")
@told
def remove_document(ctx: ext.CommandContext) -> ext.CommandResult:
    store, document = _document(ctx)
    if not store.is_own(document):
        raise Told("Eklentiyle gelen belge silinmez; Kullan / kapat ile denetimden çıkarabilirsiniz.")
    if not ctx.confirm(f"“{document.name}” ve ondan öğrenilenler silinsin mi? Belgenin kendi dosyasına dokunulmaz.", "Belgeyi sil", "Sil", "Vazgeç"):
        return ctx.cancelled()
    store.remove(document)
    screens.show_documents(ctx.panel, store)
    screens.show_rules(ctx.panel, store)
    return ctx.message(f"{document.label} silindi.")


# ---------------------------------------------------------------- the institution's own rules
@ext.command("kural-olcusu")
def choose_measure(ctx: ext.CommandContext) -> None:
    screens.show_roles(ctx.panel, ctx.params.get("olcu") or "cekme_mesafesi")


@ext.command("kural-ekle")
@told
def add_own_rule(ctx: ext.CommandContext) -> ext.CommandResult:
    store, p = store_of(ctx), ctx.params
    if p.get("sinir") is None:
        raise Told("Kuralın sınırını yazın.")
    measure = p.get("olcu") or "cekme_mesafesi"
    role = p.get("tur") or ""
    try:
        add_rule(
            store,
            title=str(p.get("kural_adi") or ""),
            subject=p.get("konu") or "diğer",
            measure=measure,
            op=p.get("kosul") or "en az",
            limit=float(p["sinir"]),
            high=p.get("ust_sinir"),
            role=role if role in roles_of(measure) else "",
            when="" if p.get("ne_zaman") in (None, NONE) else str(p["ne_zaman"]),
            basis=str(p.get("dayanak") or ""),
        )
    except ValueError as why:
        raise Told(str(why)) from why
    screens.show_rules(ctx.panel, store)
    screens.show_documents(ctx.panel, store)
    return ctx.message("Kural eklendi; bundan sonraki denetimlerde yönetmeliklerden önce gelir.")


@ext.command("kural-sil")
@told
def remove_own_rule(ctx: ext.CommandContext) -> ext.CommandResult:
    store, number = store_of(ctx), str(ctx.params.get("kurallar") or "")
    own = own_rules(store)
    if own is None or own.clause(number) is None:
        raise Told("Önce listeden bir kural seçin.")
    drop_rule(store, number)
    screens.show_rules(ctx.panel, store)
    screens.show_documents(ctx.panel, store)
    return ctx.message("Kural silindi.")


# ---------------------------------------------------------------- the institution
@ext.command("kurum-ac")
def open_institution(ctx: ext.CommandContext) -> None:
    store, panel = store_of(ctx), ctx.open_panel(INSTITUTION)
    _show_institution(panel, store)
    name = institution(store).name
    panel.say(f"Kurum: {name}." if name else "Kurumun adını yazıp kaydedin: raporun başında görünür, belediyenin yönetmeliği de ona göre kullanılır.")


def _show_institution(panel: Any, store: Store) -> None:
    office = institution(store)
    panel.set("kurum_adi", value=office.name)
    panel.set("birim", value=office.unit)
    panel.set("kapi", value=store.settings.gate)
    emblem = emblem_of(store)
    panel.set("amblem", image=emblem if emblem.is_file() else None)
    count = len(store.learned().entries)
    panel.set("ogrenilen_sozu", text=f"Yapay zekânın yorumladığı {count} hüküm saklı: benzer projede yeniden sorulmaz, ücret çıkmaz." if count else "Yapay zekânın yorumladığı hükümler burada saklanır; benzer projede yeniden sorulmaz.")


@ext.command("kurum-kaydet")
@told
def save_office(ctx: ext.CommandContext) -> ext.CommandResult:
    store, p = store_of(ctx), ctx.params
    before = {d.id for d in store.used()}
    made = Institution(str(p.get("kurum_adi") or "").strip(), str(p.get("birim") or "").strip(), institution(store).inspector)
    try:
        save_institution(store, made, str(p.get("amblem_dosyasi") or ""))
    except OSError as failed:
        raise Told("Amblem okunamadı: PNG ya da JPEG bir resim seçin.") from failed
    store.settings.gate = bool(p.get("kapi"))
    store.save_settings()
    _show_institution(ctx.panel, store)
    joined = [d.name for d in store.used() if d.id not in before]
    return ctx.message("Kurum ayarları kaydedildi; raporların başında görünür." + (f" {listed(joined)} bundan sonra denetimde kullanılır." if joined else ""))


@ext.command("paket-yaz")
@told
def write_setup(ctx: ext.CommandContext) -> ext.CommandResult:
    if not ctx.params.get("paket_yeri"):
        raise Told("Paketin yazılacağı dosyayı seçin.")
    path = Path(str(ctx.params["paket_yeri"]))
    try:
        count = write_pack(store_of(ctx), path)
    except OSError as failed:
        raise Told(f"Paket yazılamadı: {failed.strerror or failed}.") from failed
    return ctx.message(f"Kurum paketi yazıldı ({count} belge): {path}")


@ext.command("paket-al")
@told
def read_setup(ctx: ext.CommandContext) -> ext.CommandResult:
    if not ctx.params.get("paket_dosyasi"):
        raise Told("Alınacak kurum paketini seçin.")
    if not ctx.confirm("Paketteki belgeler, kurallar ve kurum bilgileri bu bilgisayardakilerin yerine geçsin mi? Kendi eklediğiniz öbür belgeler kalır.", "Kurum paketini al", "Al", "Vazgeç"):
        return ctx.cancelled()
    store = store_of(ctx)
    try:
        name, count = read_pack(store, Path(str(ctx.params["paket_dosyasi"])))
    except ValueError as why:
        raise Told(str(why)) from why
    _show_institution(ctx.panel, store_of(ctx))
    return ctx.message(f"{name or 'Kurum'} paketi alındı: {count} belge.")


@ext.command("ogrenilen-sil")
@told
def forget_learned(ctx: ext.CommandContext) -> ext.CommandResult:
    store = store_of(ctx)
    learned = store.learned()
    if not learned.entries:
        raise Told("Saklanan yorum yok.")
    if not ctx.confirm(f"Saklanan {len(learned.entries)} yorum silinsin mi? Sonraki denetim bu hükümleri yapay zekâya yeniden sorar.", "Öğrenilenleri sil", "Sil", "Vazgeç"):
        return ctx.cancelled()
    count = learned.forget()
    learned.save()
    _show_institution(ctx.panel, store)
    return ctx.message(f"{count} yorum silindi.")
