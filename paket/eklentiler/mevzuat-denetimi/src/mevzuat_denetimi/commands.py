"""The extension's commands: what the ribbon's buttons and the panels' controls run. Each takes what was pressed, has
it done, and shows it."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from kentos import ext

from . import report_pdf, screens
from .conduct import NothingToAudit, conduct
from .documents import add
from .forms import CHOSEN, NONE, SHOWN, TYPED
from .institution import Institution, add_rule, drop_rule, emblem_of, institution, own_rules, read_pack, roles_of, save_institution, write_pack
from .report import About as ReportAbout
from .result import STATES, Result
from .rules import BROKEN, KEPT, REVIEW
from .sorting import sort
from .stages import WHOLE, scope
from .store import Kept, Store, drawing_key
from .vocabulary import listed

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


def _of_another(ctx: ext.CommandContext) -> bool:
    """Whether the panel was filled for another drawing than the one in front."""
    return ctx.doc is not None and (ctx.params.get("cizim") or drawing_key(ctx.doc)) != drawing_key(ctx.doc)


def _own_panel(ctx: ext.CommandContext, store: Store) -> None:
    """Keeps a drawing's facts, audits and report from being taken for another's: a panel filled for the drawing that
    was in front before is filled for this one, and nothing else is done."""
    if _of_another(ctx):
        screens.show_audit_page(ctx.panel, store, ctx.doc)
        screens.show_results(ctx.panel, store, ctx.doc)
        raise Told("Panel önceki çizimi gösteriyordu; bu çizimin bilgileri ve denetimleri getirildi.")


# ---------------------------------------------------------------- auditing
def pressed(ctx: ext.CommandContext, id: str) -> ext.CommandResult:
    """A button of the ribbon: its subject audited, and the results' page of the panel opened with it."""
    try:
        doc = drawing(ctx)
        panel = ctx.open_panel(AUDIT)
        store = store_of(ctx)
        store.settings.scope = id
        store.save_settings()
        screens.show_audit_page(panel, store, doc)
        return _audited(ctx, panel, store)
    except (Told, NothingToAudit) as why:
        return ctx.message(str(why))


def _audited(ctx: ext.CommandContext, panel: Any, store: Store) -> ext.CommandResult:
    result = conduct(ctx, store, scope(store.settings.scope))
    about = store.about(ctx.doc)
    about.read = {k: v for k, v in result.facts.items() if k not in about.facts}
    store.save_about(ctx.doc, about)
    panel.set("okunan", text=screens.read_words(about))
    screens.show_results(panel, store, ctx.doc, store.place(ctx.doc, result.scope))
    panel.show("bulgular")
    words = f"{result.subject}: {screens.outcome_words(result)}."
    stopped = result.cost.get("stopped")
    if stopped:
        words += f" Yapay zekâ yarıda kaldı: {stopped}"
    panel.say(words, "warning" if stopped or result.of(BROKEN) else "success")
    return ctx.message(words)


@ext.command("denetle")
@told
def run_audit(ctx: ext.CommandContext) -> ext.CommandResult:
    """The panel's Denetle: what is written in it is kept, then what it names is audited. A panel filled for another
    drawing says only what to audit and how; the facts are this drawing's own."""
    doc = drawing(ctx)
    store, panel = store_of(ctx), ctx.panel or ctx.open_panel(AUDIT)
    store.settings.scope = ctx.params.get("kapsam") or WHOLE.id
    _method(ctx, store)
    store.save_settings()
    if _of_another(ctx):
        screens.show_audit_page(panel, store, doc)
    else:
        _keep_facts(ctx, store)
        _keep_report(ctx, store)
    return _audited(ctx, panel, store)


@ext.command("panel-ac")
def open_audit_panel(ctx: ext.CommandContext) -> ext.CommandResult:
    """The audit panel as the person left it, with the drawing's last audit."""
    store, panel = store_of(ctx), ctx.open_panel(AUDIT)
    screens.show_audit_page(panel, store, ctx.doc)
    result = screens.show_results(panel, store, ctx.doc)
    return ctx.message(f"Son denetim: {result.subject}, {result.date}." if result else "Neyin denetleneceğini seçip Denetle'ye basın.")


@ext.command("bilgileri-kaydet")
@told
def save_facts(ctx: ext.CommandContext) -> ext.CommandResult:
    """What the person wrote about the project, kept for this drawing: the ribbon's buttons go by it too."""
    drawing(ctx)
    store = store_of(ctx)
    _own_panel(ctx, store)
    _keep_facts(ctx, store)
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


def _keep_facts(ctx: ext.CommandContext, store: Store) -> None:
    """What is written about the project in the panel, kept for the drawing; without a panel there is nothing new."""
    if not ctx.params.keys() & (CHOSEN.keys() | TYPED.keys()):
        return
    about = store.about(ctx.doc)
    about.facts = screens.facts_of(ctx.params)
    store.save_about(ctx.doc, about)


def _keep_report(ctx: ext.CommandContext, store: Store) -> None:
    """What the person wrote on the report's page, kept for the drawing whichever audit is shown next; what they left
    as the drawing says it stays the drawing's to say."""
    p, kept = ctx.params, next((k for k in store.audits_of(ctx.doc) if k.id == ctx.params.get("denetim_secimi")), None)
    result = store.result(kept.id) if kept else None
    if kept is None or result is None:
        return
    said = {k: str(p.get(k) or "").strip() for k in screens.REPORT}
    path = Path(str(p.get("dosya") or ""))
    said["klasor"] = str(path.parent) if path.is_absolute() else ""
    own = screens.suggested(ctx.doc, kept, result)
    about = store.about(ctx.doc)
    about.report = {k: v for k, v in said.items() if v and v != own.get(k)}
    store.save_about(ctx.doc, about)
    office = institution(store)
    if (name := str(p.get("denetleyen") or "").strip()) != office.inspector:
        office.inspector = name
        save_institution(store, office)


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
    id = str(ctx.params.get("denetim_secimi") or "")
    result = store.result(id)
    if result is None:
        raise Told("Önce bir denetim yapın ya da Sonuçlar'dan bir denetim seçin.")
    return store, id, result


@ext.command("sonuc-ac")
@told
def open_result(ctx: ext.CommandContext) -> ext.CommandResult:
    store, id, result = _chosen(ctx)
    _keep_report(ctx, store)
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
    show = ctx.params.get("goster") or "sorun"
    _keep_report(ctx, store)
    screens.show_results(ctx.panel, store, ctx.doc, id, show)
    if finding.state in SHOWN[show][1]:
        ctx.panel.set("bulgular", value=key)
        screens.show_finding(ctx.panel, result, key)
    return ctx.message(f"{finding.article}: {STATES[finding.state].lower()} olarak kaydedildi.")


# ---------------------------------------------------------------- the report
@ext.command("rapor-ac")
@told
def open_report_page(ctx: ext.CommandContext) -> ext.CommandResult:
    """The report's page, filled for the audit that is shown, or for the drawing's last one."""
    store, doc = store_of(ctx), drawing(ctx)
    kept = _to_report(ctx, store)
    panel = ctx.panel
    if panel is None or panel.id != AUDIT or _of_another(ctx):
        panel = ctx.open_panel(AUDIT)
        screens.show_audit_page(panel, store, doc)
        screens.show_results(panel, store, doc, kept.id)
    panel.show("dosya")
    return ctx.message("Raporun yerini ve bilgilerini denetleyip PDF raporu yaz'a basın.")


def _to_report(ctx: ext.CommandContext, store: Store) -> Kept:
    audits = store.audits_of(ctx.doc)
    chosen = next((k for k in audits if k.id == ctx.params.get("denetim_secimi")), None)
    if not audits:
        raise Told("Bu çizimde denetim yapılmadı: önce denetleyin, sonra rapor alın.")
    return chosen or audits[0]


@ext.command("rapor-yaz")
@told
def write_report(ctx: ext.CommandContext) -> ext.CommandResult:
    """The audit as a PDF where the person said; opened when they asked for it."""
    store = store_of(ctx)
    drawing(ctx)
    _own_panel(ctx, store)
    p = ctx.params
    result = store.result(_to_report(ctx, store).id)
    if result is None:
        raise Told("Bu denetimin dosyaları silinmiş; yeniden denetleyin.")
    path = str(p.get("dosya") or "")
    if not path:
        raise Told("Raporun yazılacağı dosyayı seçin.")
    _keep_report(ctx, store)
    said = {k: str(p.get(k) or "").strip() for k in screens.REPORT}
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
    return ctx.message(f"Rapor yazıldı: {path}")


# ---------------------------------------------------------------- the documents
@ext.command("belgeler-ac")
def open_documents(ctx: ext.CommandContext) -> ext.CommandResult:
    store, panel = store_of(ctx), ctx.open_panel(DOCUMENTS)
    screens.show_documents(panel, store)
    screens.show_rules(panel, store)
    screens.show_roles(panel, "cekme_mesafesi")
    return ctx.message(screens.documents_words(store))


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
def open_institution(ctx: ext.CommandContext) -> ext.CommandResult:
    store, panel = store_of(ctx), ctx.open_panel(INSTITUTION)
    _show_institution(panel, store)
    name = institution(store).name
    return ctx.message(f"Kurum: {name}." if name else "Kurumun adını yazıp kaydedin: raporun başında görünür, belediyenin yönetmeliği de ona göre kullanılır.")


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
