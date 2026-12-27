"""The page where a person approves the rules the language model made of a document's clauses: the list, the card of the
one chosen, and what its buttons do. An audit goes by a rule only from then on."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

from kentos import ext

from .approving import WrongField, against, decided, forget, is_left_out, is_left_to_person, keep, leave_out, leave_to_person, take_back, waits, written
from .documents import RULES, Clause, Document
from .forms import APPROVED, BY_HAND, DOUBTED, LEFT, NO_RULE, NONE, PROPOSALS_SHOWN, RULE_LIMITS, RULE_SCOPES, WAITS
from .project import MEASURES
from .proposing import measures_for, propose, to_ask
from .rules import AT_LEAST_OP, metres
from .sorting import sort, unsorted
from .store import Store
from .telling import Told, store_of, told
from .tried import agreed, examples
from .vocabulary import listed, opening, shortened
from .wording import figure_words, limit_words, only_words, roles_of, rule_words

#: The most of a clause a card shows, and the most rows a panel's list holds: the ones that wait move up as they go.
CLAUSE_WORDS, MOST_ROWS = 900, 500


@dataclass(frozen=True)
class Line:
    clause: Clause
    #: Its place among the clause's rules; none of them where no rule came of the clause.
    number: int
    rule: dict[str, Any] | None
    state: str
    #: Another clause's rule that cannot be right beside this one, and what the clause's second reading made of it.
    conflict: str = ""
    second: str = ""

    @property
    def key(self) -> str:
        return f"{self.clause.id}#{self.number}"


def lines_of(document: Document) -> list[Line]:
    """The rules made of the document so far, in its own order."""
    out = []
    odd = against(document)
    for clause in document.clauses:
        known = document.checks.get(clause.id, {})
        rules = known.get("rules")
        without = LEFT if is_left_out(known) else BY_HAND if is_left_to_person(known) else NO_RULE if rules == [] else ""
        if without or not rules:
            out += [Line(clause, 0, None, without)] if without else []
            continue
        parted, second = _parted(rules, known.get("second"))
        for n, rule in enumerate(rules):
            other, read = odd.get((clause.id, n), ""), second if n in parted else ""
            out.append(Line(clause, n, rule, APPROVED if rule.get("ok") else DOUBTED if other or read else WAITS, other, read))
    return out


def _parted(rules: list[dict[str, Any]], second: list[dict[str, Any]] | None) -> tuple[list[int], str]:
    """The rules a second reading of their clause did not read so, all of them where it only read more; and what it
    made of the clause instead."""
    if second is None:
        return [], ""
    apart = [n for n, rule in enumerate(rules) if not agreed(rule, second)]
    other = "; ".join(f"{r['title']}: {rule_words(r)}" for r in second if not agreed(r, rules))
    return apart or list(range(len(rules))), f"Yapay zekâ ikinci okumada başka anladı: {other or 'bu kuralı çıkarmadı'}."


# ---------------------------------------------------------------- the page
def show(panel: Any, store: Store, id: str | None = None, shown: str | None = None, chosen: str | None = None) -> None:
    """The rules of the document ``id``, or of the first that has some waiting, with the one ``chosen`` on its card."""
    own = [d for d in store.documents() if d.own and d.id != RULES]
    document = next((d for d in own if d.id == id), None) or next((d for d in own if any(waits(k) for k in d.checks.values())), None) or next(iter(own), None)
    # Nothing is left to be read, or no document to read: the button that has it read is not shown.
    panel.set("cikar", visible=document is not None and bool(unsorted(document) or to_ask(document)))
    if document is None:
        panel.set("oneri_belgesi", options=[{"value": NONE, "label": "Belge yok"}], value=NONE)
        panel.set("oneri_sozu", text="Kendi belgeniz yok. “Belge ekle” sayfasından yönetmeliğinizi ya da plan notunuzu ekleyin; ölçülü hükümlerinden kural çıkarılır.")
        panel.rows("oneriler", [])
        panel.rows("oneri", [])
        return
    panel.set("oneri_belgesi", options=[{"value": d.id, "label": d.label} for d in own], value=document.id)
    every = lines_of(document)
    panel.set("oneri_sozu", text=words_of(document, every))
    shown = shown if shown in PROPOSALS_SHOWN else next(iter(PROPOSALS_SHOWN))
    panel.set("oneri_goster", value=shown)
    rows = [x for x in every if x.state in PROPOSALS_SHOWN[shown][1]]
    panel.rows("oneriler", [{"Madde": x.clause.ref.removeprefix("madde "), "Kural": _short(x), "Durum": x.state, "key": x.key} for x in rows[:MOST_ROWS]])
    line = next((x for x in rows if x.key == chosen), None) or next(iter(rows), None)
    if line is not None:
        panel.set("oneriler", value=line.key)
    panel.rows("oneri", [_card(document, line)] if line is not None else [])


def words_of(document: Document, every: list[Line]) -> str:
    """“Plan notu: 4 kural onayınızı bekliyor, 2 kural onaylı.” and what is still to be read."""
    if not document.checks:
        return f"{document.label} henüz okunmadı. “Kuralları çıkar” hükümleri konularına ayırır, ölçülü olanlardan kural önerir; yapay zekâya bir kez sorulur."
    count = {state: sum(1 for x in every if x.state == state) for state in (WAITS, DOUBTED, APPROVED, NO_RULE)}
    said = [
        f"{n} {words}"
        for n, words in ((count[WAITS] + count[DOUBTED], "kural onayınızı bekliyor"), (count[APPROVED], "kural onaylı"), (count[NO_RULE], "hükümden kural çıkmadı"))
        if n
    ]
    left = len(to_ask(document))
    if fresh := len(unsorted(document)):
        said.append(f"{fresh} hüküm yeni ya da değişti, okunmadı")
    words = f"{document.label}: {', '.join(said)}." if said else "" if left else f"{document.label}: kurala çevrilecek ölçülü hüküm yok."
    if left:
        words = f"{words} {left} ölçülü hüküm{' daha' if said else ''} okunacak: “Kuralları çıkar” yapay zekâya bir kez sorar.".strip()
    if count[WAITS] + count[DOUBTED]:
        words += " Onaylanan hüküm bundan sonra yapay zekâya sorulmadan, hep aynı kuralla denetlenir."
    return words


def _short(line: Line) -> str:
    if line.rule is None:
        return shortened(line.clause.plain, 60)
    return f"{line.rule['title']}: {limit_words(line.rule['tests'][0])}"


def _said(clause: Clause, most: int) -> str:
    """“Madde 2: Yan bahçe mesafesi …”"""
    return f"{opening(clause.ref)}: {shortened(clause.plain, most)}"


def _card(document: Document, line: Line) -> dict[str, str]:
    known, rule = document.checks[line.clause.id], line.rule
    row = {
        "ad": rule["title"] if rule else opening(line.clause.ref),
        "durum": line.state,
        "Kural": f"{opening(rule_words(rule))}." if rule else "",
        "Örnek": _examples(rule) if rule else "",
        "Çelişen hüküm": f"{opening(line.conflict)}. İkisi birlikte doğru olamaz; birini düzeltin." if line.conflict else "",
        "İkinci okuma": line.second if line.state != APPROVED else "",
        "Neden kural yok": known.get("none", "") if line.state == NO_RULE and not known.get("by_hand") else "",
        "Denetimde": _IN_AUDITS.get(line.state, ""),
        "Elle bakılacak": known.get("by_hand", "") if line.state != LEFT else "",
        "Hüküm": _said(line.clause, CLAUSE_WORDS),
        "Okuyan": f"{known['model']}, {known['date']}" if known.get("model") else "",
    }
    return {k: v for k, v in row.items() if v}


#: How an audit looks at a clause that has no rule.
_IN_AUDITS = {
    NO_RULE: "Her denetimde yapay zekâya sorulur. “Düzelt…” ile kuralını yazabilir, “Diğer…” ile elle bakılacaklara ayırabilirsiniz.",
    BY_HAND: "Raporda denetleyenin bakacağı hükümler arasında yazılır; yapay zekâya sorulmaz.",
    LEFT: "Bu hükme bakılmaz.",
}


def _examples(rule: dict[str, Any]) -> str:
    unit = MEASURES[rule["tests"][0]["measure"]].unit
    return "; ".join(f"{who} yapıda {metres(value, unit)}" for who, value in examples(rule))


# ---------------------------------------------------------------- its commands
def _document(ctx: ext.CommandContext) -> tuple[Store, Document]:
    store = store_of(ctx)
    found = next((d for d in store.documents() if d.own and d.id == ctx.params.get("oneri_belgesi")), None)
    if found is None:
        raise Told("Önce “Belge ekle” sayfasından kendi belgenizi ekleyin.")
    return store, found


def _chosen(ctx: ext.CommandContext) -> tuple[Store, Document, Line]:
    store, document = _document(ctx)
    line = next((x for x in lines_of(document) if x.key == ctx.params.get("oneriler")), None)
    if line is None:
        raise Told("Önce listeden bir kural seçin.")
    return store, document, line


def _show_again(ctx: ext.CommandContext, store: Store, document: Document, chosen: str | None) -> None:
    show(ctx.panel, store, document.id, ctx.params.get("oneri_goster"), chosen)


def _next(document: Document, line: Line) -> str | None:
    """The rule that is looked at after this one: the next that waits, from the top again after the last."""
    every = lines_of(document)
    place = next((n for n, x in enumerate(every) if x.key == line.key), 0)
    return next((x.key for x in every[place:] + every[:place] if x.state in (WAITS, DOUBTED)), line.key)


@ext.command("oneri-ac")
def open_page(ctx: ext.CommandContext) -> None:
    show(ctx.panel, store_of(ctx), ctx.params.get("oneri_belgesi"), ctx.params.get("oneri_goster"), ctx.params.get("oneriler"))


@ext.command("oneri-sec")
@told
def open_line(ctx: ext.CommandContext) -> None:
    _, document, line = _chosen(ctx)
    ctx.panel.rows("oneri", [_card(document, line)])


@ext.command("oneri-cikar")
@told
def make(ctx: ext.CommandContext) -> ext.CommandResult:
    """Has the language model read the document's measured clauses into rules; stopped, it goes on from there."""
    store, document = _document(ctx)
    words = read(ctx, document)
    show(ctx.panel, store, document.id)
    return ctx.message(words)


def read(ctx: ext.CommandContext, document: Document) -> str:
    """A person's document sorted, as far as it is not yet, and its measured clauses made into rules; in words."""
    said = []
    try:
        if unsorted(document):
            said.append(sort(ctx, document))
        said.append(propose(ctx, document))
    except ext.NoAgent as why:
        said.append(f"Yapay zekâ okumadı: {why} Belge yine kullanılır; ajanı ayarlayınca Öneriler sayfasından “Kuralları çıkar”a basın.")
    except ext.AgentFailed as failed:
        said.append(f"Yapay zekâ yarıda kaldı: {failed} Okunanlar duruyor; “Kuralları çıkar” kaldığı yerden sürer.")
    return " ".join(said)


@ext.command("oneri-onayla")
@told
def approve(ctx: ext.CommandContext) -> ext.CommandResult:
    store, document, line = _chosen(ctx)
    if line.rule is None:
        raise Told("Bu hükmün kuralı yok: “Düzelt…” ile yazın ya da olduğu gibi bırakın.")
    if line.state == APPROVED:
        raise Told("Bu kural zaten onaylı.")
    known = document.checks[line.clause.id]
    known["rules"][line.number]["ok"] = True
    return _settle(ctx, store, document, line, f"{line.rule['title']} onaylandı.")


@ext.command("oneri-duzelt")
@told
def correct(ctx: ext.CommandContext) -> ext.CommandResult:
    """The rule in a form, an empty one where the clause has none; what the person writes is approved."""
    store, document, line = _chosen(ctx)
    if line.rule is None:
        return _write(ctx, store, document, line)
    made = _form(ctx, document, line.clause, line.rule, "Kuralı düzelt")
    if made is None:
        return ctx.cancelled()
    known = document.checks[line.clause.id]
    known["rules"][line.number : line.number + 1] = [r | {"ok": True} for r in made]
    return _settle(ctx, store, document, line, f"{made[0]['title']} düzeltildi ve onaylandı.")


def _write(ctx: ext.CommandContext, store: Store, document: Document, line: Line) -> ext.CommandResult:
    """One more rule of the clause, written by the person."""
    made = _form(ctx, document, line.clause, None, "Hükme kural yaz")
    if made is None:
        return ctx.cancelled()
    known = document.checks[line.clause.id]
    take_back(known)
    known["rules"] = [*(known.get("rules") or []), *(r | {"ok": True} for r in made)]
    known.pop("none", None)
    return _settle(ctx, store, document, line, f"{made[0]['title']} eklendi ve onaylandı.")


@ext.command("oneri-diger")
@told
def else_with(ctx: ext.CommandContext) -> ext.CommandResult:
    """What else can be done with a rule or its clause."""
    store, document, line = _chosen(ctx)
    known = document.checks[line.clause.id]
    ways = {
        "onay": "Onayını geri al" if line.state == APPROVED else "",
        "yaz": "Bu hükme bir kural daha yaz" if line.rule else "",
        "kural": "Bu kuralı sil; hükmün öbür kuralları kalır" if line.rule else "",
        "al": "Yeniden denetime al" if line.state in (BY_HAND, LEFT) else "",
        "elle": "Elle bakılsın; yapay zekâya sorulmaz, raporda denetleyene yazılır" if line.state != BY_HAND else "",
        "disi": "Hükmü denetimden çıkar; hiç bakılmaz" if line.state != LEFT else "",
        "yeniden": "Baştan okut; kuralları silinir, “Kuralları çıkar” yeniden sorar" if line.state not in (BY_HAND, LEFT) else "",
    }
    name = opening(line.clause.ref)
    answer = ctx.dialog(
        "Hükümle ne yapılsın?",
        [
            {"type": "text", "text": _said(line.clause, 220)},
            {"type": "select", "id": "ne", "label": "Yapılacak", "options": [{"value": k, "label": v} for k, v in ways.items() if v], "value": next(k for k, v in ways.items() if v)},
        ],
        ok="Uygula",
        cancel="Vazgeç",
    )
    if answer is None:
        return ctx.cancelled()
    match answer.get("ne"):
        case "yaz":
            return _write(ctx, store, document, line)
        case "onay":
            known["rules"][line.number].pop("ok", None)
            words = "Kuralın onayı geri alındı."
        case "kural":
            del known["rules"][line.number]
            if not known["rules"]:
                known["none"] = "Kuralı silindi"
            words = "Kural silindi."
        case "elle":
            leave_to_person(known)
            words = f"{name} raporda denetleyenin bakacağı hükümler arasında yazılacak."
        case "disi":
            leave_out(known)
            words = f"{name} denetimden çıkarıldı."
        case "yeniden":
            forget(known)
            words = f"{name} hükmünün kuralları silindi."
        case _:
            take_back(known)
            words = f"{name} yeniden denetime alındı."
    return _settle(ctx, store, document, line, words)


def _measure_words(name: str) -> str:
    """“Bahçe (çekme) mesafesi, m”: a limit is written in the measure's unit."""
    measure = MEASURES[name]
    return f"{measure.title}, {measure.unit}" if measure.unit else measure.title


def _settle(ctx: ext.CommandContext, store: Store, document: Document, line: Line, words: str) -> ext.CommandResult:
    """After a person's word: the clause goes by its rules when all of them are approved, and the next one is shown."""
    known, name = document.checks[line.clause.id], opening(line.clause.ref)
    decided(known)
    keep(document)
    audited = not known.get("how")
    if audited and (left := sum(1 for r in known.get("rules") or [] if not r.get("ok"))):
        words += f" {name} hükmünün {left} kuralı daha bekliyor."
    elif audited and known.get("conditions"):
        words += f" {name} bundan sonra yapay zekâya sorulmadan denetlenir."
    _show_again(ctx, store, document, _next(document, line))
    return ctx.message(words)


#: A rule's part by the field of the form it is written in, for those a person can write wrong.
_FIELDS = {"title": "ad", "roles": "tur", "limit": "sinir", "high": "ust_sinir", "when": "yalniz"}


def _form(ctx: ext.CommandContext, document: Document, clause: Clause, rule: dict[str, Any] | None, title: str) -> list[dict[str, Any]] | None:
    """The rule as the person writes it in a window; asked again, with what is wrong, until it is right or given up."""
    likely = measures_for(document.checks.get(clause.id, {}))
    names = [*likely, *(n for n in MEASURES if n not in likely)]
    test = rule["tests"][0] if rule else {"measure": names[0], "op": AT_LEAST_OP}
    said: dict[str, Any] = {
        "ad": rule["title"] if rule else "",
        "olcu": test["measure"],
        "tur": ", ".join(rule.get("roles", [])) if rule else "",
        "kosul": test["op"],
        "sinir": figure_words(test["limit"]) if "limit" in test else "",
        "ust_sinir": figure_words(test["high"]) if test.get("high") is not None else "",
        "kapsam": rule.get("scope", "her") if rule else "her",
        "yalniz": only_words(rule.get("when", "")) if rule else "",
        "istisna": rule.get("doubt", "") if rule else "",
    }
    wrong: tuple[str, str] | None = None
    while True:
        kinds = shortened(listed(roles_of(said["olcu"])), 90)
        body = [
            {"type": "text", "text": _said(clause, 400)},
            {"type": "textField", "id": "ad", "label": "Kuralın adı", "value": said["ad"], "placeholder": "Yan bahçe mesafesi"},
            {"type": "select", "id": "olcu", "label": "Ölçüsü", "options": [{"value": n, "label": _measure_words(n)} for n in names], "value": said["olcu"]},
            {"type": "textField", "id": "tur", "label": "Neyin (boşsa hepsi)", "value": said["tur"], "placeholder": kinds or "bu ölçünün türü yok"},
            {"type": "select", "id": "kosul", "label": "Koşul", "options": [{"value": k, "label": v} for k, v in RULE_LIMITS.items()], "value": said["kosul"]},
            {"type": "textField", "id": "sinir", "label": "Sınır", "value": said["sinir"], "placeholder": "3,00 ya da 3,00 + 0,50 × (kat adedi − 4)"},
            {"type": "textField", "id": "ust_sinir", "label": "Üst sınır", "value": said["ust_sinir"], "visibleWhen": "kosul = 'arasında'"},
            {"type": "select", "id": "kapsam", "label": "Kimin sağlaması gerekir", "options": [{"value": k, "label": v} for k, v in RULE_SCOPES.items()], "value": said["kapsam"]},
            {"type": "textField", "id": "yalniz", "label": "Hangi yapıda (boşsa hepsinde)", "value": said["yalniz"], "placeholder": "kat adedi > 4, konut, ayrık nizam"},
            {"type": "textField", "id": "istisna", "label": "İstisnası (çizimden görülmeyen)", "value": said["istisna"], "placeholder": "varsa aykırılık yerine “incelenecek” denir"},
        ]
        answer = ctx.dialog(title, body, ok="Kaydet ve onayla", cancel="Vazgeç", wrong=wrong)
        if answer is None:
            return None
        said |= {k: str(answer.get(k) or "").strip() for k in said}
        try:
            return written(
                clause,
                rule,
                title=said["ad"],
                measure=said["olcu"],
                roles=said["tur"],
                op=said["kosul"],
                limit=said["sinir"],
                high=said["ust_sinir"],
                scope=said["kapsam"],
                when=said["yalniz"],
                doubt=said["istisna"],
            )
        except WrongField as why:
            wrong = _FIELDS[why.field], str(why)
