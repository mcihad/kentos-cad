"""What the report says: its words, tables and order, apart from how the file draws them."""

from __future__ import annotations

import re
from collections import defaultdict
from dataclasses import dataclass, field

from .coded import MARK
from .result import STATES, Finding, Result, Row, kept_words
from .rules import BROKEN, KEPT, LACKING, OUTSIDE, REVIEW
from .stages import WHOLE
from .vocabulary import listed, opening, shortened, within

NOTICE = (
    "Bu rapor bir ön denetimdir: çizimden okunabilen hükümleri inceler, ruhsat onayı ya da idarenin kararı yerine "
    "geçmez. Son karar projeyi inceleyen uzmanındır."
)
OVERVIEW = "Kırmızı numaralar yukarıdaki tablonun numaralarıdır. Çizime hiçbir işaret eklenmedi."
DOUBTFUL = "Bu hükümlerde ölçü sınırda kaldı ya da çizim kesin bir sonuç vermeye yetmedi."
HEADING = "Mimari proje mevzuat ön denetimi"
#: A cell a person ticks by hand.
TICK = "☐"
PAPERS = "Bu hükümler çizime bakılarak yanıtlanmaz. İlgili belgeyi ya da projeyi inceleyerek işaretleyin."
#: How a control form is told, whose name goes in.
FORM = (
    "{} yönetmeliklerin istediği ölçülerin çoğunu yeniden sorar: aynı ölçüyü en az o kadar sıkı isteyen bir hüküm varsa "
    "ölçü yalnız o hükümde yazılır."
)
FORM_PARTS = "{} burada bölüm bölüm yazıldı; sorularının tek tek listesi, konunun kendi denetiminin raporunda çıkar."
RESULTS = {BROKEN: "Aykırı", REVIEW: "İncelenmeli"}
#: A state's colour in the report, as red, green, blue.
COLORS = {BROKEN: "C81820", REVIEW: "B06400", LACKING: "5B6472", KEPT: "2C7A3F", OUTSIDE: "8A919C"}


@dataclass
class About:
    """What the person writes about the project and themselves."""

    project: str = ""
    place: str = ""
    parcel: str = ""
    architect: str = ""
    inspector: str = ""
    office: str = ""
    remark: str = ""
    #: The institution that makes the audit, at the head of the report.
    institution: str = ""
    unit: str = ""
    #: Its emblem, a picture's path.
    emblem: str = ""


@dataclass
class Table:
    head: list[str]
    rows: list[list[str]]
    #: The columns' shares of the width.
    widths: list[float]
    #: The state of each row, which colours its first column.
    states: list[str] = field(default_factory=list)


def about_rows(result: Result, about: About) -> list[tuple[str, str]]:
    parcel = about.parcel or result.facts.get("Ada / parsel", "")
    pairs = [
        ("Proje", about.project or result.title),
        ("Yer", about.place),
        ("Ada / parsel", parcel),
        ("Kullanım", result.facts.get("Kullanım", "")),
        ("Proje müellifi", about.architect),
        ("Denetleyen", ", ".join(p for p in (about.inspector, about.office) if p)),
        ("Çizim dosyası", result.drawing),
        ("Denetim tarihi", result.date),
    ]
    return [(k, v) for k, v in pairs if v]


def counts(result: Result) -> list[tuple[str, int]]:
    return [(state, len(result.of(state))) for state in (BROKEN, REVIEW, LACKING, KEPT)]


def headline(result: Result) -> str:
    """The outcome in two sentences, before any table. What is not in force yet is told apart from what is."""
    if not result.findings:
        return f"{opening(nothing_measured(result))}."
    now = [f for f in result.findings if not f.since]
    later = [f for f in result.findings if f.since]
    said = [_told(now)] if now else []
    if later:
        broken = [f for f in later if f.state == BROKEN]
        day = _day(max(f.since for f in later))
        if broken:
            said.append(f"{day} gününde yürürlüğe girecek kurallardan denetlenen {len(_judged(later))} hükmün {len(broken)} tanesine {'de ' if now else ''}henüz uyulmuyor.")
        else:
            said.append(f"{day} gününde yürürlüğe girecek kurallarda aykırılık bulunmadı.")
    return " ".join(said)


def nothing_measured(result: Result) -> str:
    """What is said of a subject whose clauses ask for papers rather than for anything a drawing shows."""
    papers = len(result.papers)
    return f"bu konuda çizimden ölçülecek hüküm yok, {papers} hüküm belgesinden bakılacak" if papers else "bu konuda denetlenecek hüküm bulunamadı"


def since_words(result: Result) -> list[str]:
    """What changed since the audit before this one, in a sentence, then the clauses mended and newly broken."""
    since = result.since
    if not since:
        return []
    mended, new, left = since["mended"], since["new"], since["left"]
    if not mended and not new:
        return [f"{since['date']} tarihli önceki denetimden bu yana değişen bulgu yok."]
    told = [f"{len(mended)} aykırılık giderilmiş" if mended else "", f"{len(new)} yeni aykırılık var" if new else "", f"{left} aykırılık sürüyor" if left else ""]
    out = [f"{since['date']} tarihli önceki denetimden bu yana {', '.join(t for t in told if t)}."]
    out += [f"{name}: {'; '.join(rows)}." for name, rows in (("Giderilen", mended), ("Yeni", new)) if rows]
    return out


def decided(finding: Finding) -> str:
    """The reviewer's own word on a finding; empty when they had none."""
    if not finding.audited:
        return ""
    if finding.state == finding.audited:
        return f"İnceleyenin notu: {finding.remark}"
    remark = f" {finding.remark}" if finding.remark else ""
    return f"İnceleyenin kararı: {within(STATES[finding.state])} (denetim: {within(STATES[finding.audited])}).{remark}"


def _judged(findings: list[Finding]) -> list[Finding]:
    return [f for f in findings if f.state != OUTSIDE]


def _told(findings: list[Finding]) -> str:
    broken = [f for f in findings if f.state == BROKEN]
    judged = len(_judged(findings))
    if not broken:
        rest = sum(f.state in (REVIEW, LACKING) for f in findings)
        more = f" {rest} hüküm uzman incelemesi ya da ek bilgi istiyor." if rest else ""
        return f"Denetlenen {judged} hükümde aykırılık bulunmadı.{more}"
    named = list(dict.fromkeys(within(f.topic) for f in broken))
    where = f" Aykırılıklar şu konularda: {listed(named)}." if len(named) > 1 else f" Konu: {named[0]}." if judged > len(broken) else ""
    if judged == 1:
        return "Denetlenen hüküm projede sağlanmıyor."
    return f"Denetlenen {judged} hükmün {len(broken)} tanesi projede sağlanmıyor.{where}"


def stage_table(result: Result) -> Table:
    """Each stage with what it came to: the audit's own order at a glance."""
    rows, states = [], []
    for n, (id, title, _) in enumerate(result.stages(), start=1):
        mine = [f for f in result.findings if f.stage == id]
        by = [sum(f.state == state for f in mine) for state in (BROKEN, REVIEW, LACKING, KEPT)]
        if not any(by):
            continue
        rows.append([f"{n}. {title}", str(len(_judged(mine))), *(str(c) if c else "–" for c in by)])
        states.append(next((s for s, c in zip((BROKEN, REVIEW, LACKING, KEPT), by, strict=True) if c), OUTSIDE))
    return Table(["Aşama", "Denetlenen", "Aykırı", "İncelenecek", "Bilgi eksik", "Uygun"], rows, [0.4, 0.13, 0.11, 0.13, 0.12, 0.11], states)


def stage_notes(result: Result, stage: str) -> list[str]:
    """What a reader has to know before the stage's findings: that a document is not in force yet, whom it binds."""
    labels = {f.document for f in result.findings if f.stage == stage}
    return list(dict.fromkeys(d["note"] for d in result.documents if d["note"] and d["label"] in labels))


def spans(finding: Finding) -> list[tuple[str, bool]]:
    """The clause's text in pieces, the words the judgement rests on told apart."""
    text = finding.text
    marks = [False] * len(text)
    for quote in finding.quotes:
        words = quote.split()
        for found in re.finditer(r"\s+".join(map(re.escape, words)), text) if words else ():
            marks[found.start() : found.end()] = [True] * (found.end() - found.start())
    out: list[tuple[str, bool]] = []
    for letter, strong in zip(text, marks, strict=True):
        if out and out[-1][1] == strong:
            out[-1] = (out[-1][0] + letter, strong)
        else:
            out.append((letter, strong))
    return out


#: A clause longer than this is told by the lines the judgement rests on.
LONG_CLAUSE = 1300
_LEFT_OUT = [("…", False)]


def quoted(finding: Finding) -> list[list[tuple[str, bool]]]:
    """The clause line by line as the report shows it, the words the judgement rests on told apart. Of a long one only
    the lines that hold them, each under the line it belongs to; its first ones where nothing in it was named."""
    lines: list[list[tuple[str, bool]]] = [[]]
    for piece, strong in spans(finding):
        for n, part in enumerate(piece.split("\n")):
            if n:
                lines.append([])
            if part:
                lines[-1].append((part, strong))
    if len(finding.text) <= LONG_CLAUSE:
        return lines
    told = ["".join(words for words, _ in line) for line in lines]
    kept = {n for n, line in enumerate(lines) if any(strong for _, strong in line)}
    if kept:
        # “… aşağıdaki şekildedir:” is what a line under it is read with.
        kept |= {next((m for m in range(n - 1, -1, -1) if told[m].endswith(":")), n) for n in kept}
    else:
        kept = {n for n in range(len(told)) if not n or sum(map(len, told[: n + 1])) <= LONG_CLAUSE}
    out: list[list[tuple[str, bool]]] = []
    for n, line in enumerate(lines):
        if n in kept:
            out.append(line)
        elif not out or out[-1] is not _LEFT_OUT:
            out.append(_LEFT_OUT)
    return out


def where(rows: list[Row]) -> str:
    """The places in words, each storey once: “Zemin kat: Daire 1, Daire 2; 1. kat – 3. kat: Daire 3-5-7”."""
    by: dict[str, list[str]] = defaultdict(list)
    for r in rows:
        if r.unit not in by[r.storey]:
            by[r.storey].append(r.unit)
    told = []
    for storey, units in by.items():
        named = ", ".join(u for u in units if u)
        told.append(": ".join(p for p in (storey, named) if p))
    return "; ".join(t for t in told if t)


def what(rows: list[Row], most: int = 3) -> str:
    """What the places are: “BANYO kapısı, WC kapısı”, “16 yer: KİLER kapısı, …”, “Otopark yeri 1–5”."""
    names = _named([r.label for r in rows])
    if len(names) <= most:
        return ", ".join(names)
    return f"{len(rows)} yer: {', '.join(names[: most + 1])} …"


def _named(labels: list[str]) -> list[str]:
    """Each name once, the numbers of things of one kind together."""
    by: dict[str, list[int]] = {}
    for label in labels:
        found = re.fullmatch(r"(.*\D) (\d+)", label)
        numbers = by.setdefault(found[1] if found else label, [])
        if found and int(found[2]) not in numbers:
            numbers.append(int(found[2]))
    out = []
    for name, numbers in by.items():
        runs: list[list[int]] = []
        for n in sorted(numbers):
            if runs and n == runs[-1][-1] + 1:
                runs[-1].append(n)
            else:
                runs.append([n])
        told = ", ".join(str(r[0]) if len(r) == 1 else f"{r[0]}{'–' if len(r) > 2 else ', '}{r[-1]}" for r in runs)
        out.append(f"{name} {told}".strip())
    return out


def spread(values: list[str]) -> str:
    """“0,80 m”, “0,80 m, 0,90 m”, “0,80 m … 1,20 m”."""
    distinct = list(dict.fromkeys(v for v in values if v))
    return ", ".join(distinct) if len(distinct) <= 3 else f"{distinct[0]} … {distinct[-1]}"


def summary(result: Result, state: str = BROKEN) -> Table:
    """The measured breaches: where, how much, and how much is asked."""
    rows = []
    found = [f for f in result.of(state) if f.stage != "dijital"]
    for f in found:
        own = [r for r in f.rows if r.state == state] or f.rows
        storeys = ", ".join(dict.fromkeys(r.storey for r in own if r.storey))
        there = what(own, 2) + (f" ({storeys})" if storeys and storeys not in what(own, 2).split(", ") else "")
        if all(within(r.label) in within(f.title) for r in own):
            there = storeys or "Proje geneli"
        rows.append([str(f.number), f.article, f.title, there, spread([r.measured for r in own]), spread([r.wanted for r in own])])
    return Table(["No", "Hüküm", "Konu", "Yer", "Ölçülen", "İstenen"], rows, [0.05, 0.18, 0.21, 0.27, 0.13, 0.16], [state] * len(rows))


def drawing_summary(result: Result) -> Table:
    """What the digital project rules found of the file: told in words, there is nothing to measure."""
    found = [f for f in result.of(BROKEN) if f.stage == "dijital"]
    rows = [[str(f.number), f.article, f.title, f.reason] for f in found]
    return Table(["No", "Hüküm", "Konu", "Bulunan"], rows, [0.05, 0.2, 0.2, 0.55], [BROKEN] * len(rows))


def places_table(finding: Finding) -> Table:
    """A finding's measured places, those alike in one row with their numbers on the picture; the ones a person is to
    look at come after the breaches, one row for each measure. A finding with columns of its own is told in them."""
    if finding.heads:
        told = sorted((r for r in finding.rows if r.cells), key=lambda r: r.state != BROKEN)
        if finding.heads[0] == MARK:
            for r in told:
                r.cells[0] = str(r.mark) if r.mark else "–"
        return Table([*finding.heads, "Sonuç"], [[*r.cells, RESULTS[r.state]] for r in told], [*finding.widths, round(1 - sum(finding.widths), 3)], [r.state for r in told])
    groups: dict[tuple[str, ...], list[Row]] = defaultdict(list)
    for r in finding.rows:
        # The places of one row in a car park are told together, as the rooms of one kind are not.
        name = re.sub(r" \d+$", "", r.label) if r.state == BROKEN or finding.state == REVIEW else ""
        groups[r.state, name, r.measured, r.wanted].append(r)
    rows, states = [], []
    for (state, _, value, asked), group in sorted(groups.items(), key=lambda g: g[0][0] != BROKEN):
        marks = ", ".join(str(n) for n in dict.fromkeys(r.mark for r in group) if n)
        rows.append([marks or "–", what(group), where(group) or "–", value, asked, RESULTS[state]])
        states.append(state)
    return Table([MARK, "Ne", "Yer", "Ölçülen", "İstenen", "Sonuç"], rows, [0.1, 0.23, 0.26, 0.12, 0.15, 0.14], states)


def notes_of(finding: Finding) -> list[str]:
    out = [f"{opening(n)}." for n in dict.fromkeys(r.note for r in finding.rows if r.note and r.note not in finding.reason)]
    if finding.kept:
        out.append(f"Uygun ölçülenler: {finding.kept}.")
    if finding.lacking and finding.state != LACKING:
        out.append(f"Çizimde bulunamayan: {finding.lacking}.")
    if finding.note:
        out.append(finding.note)
    return out


def judged_by(finding: Finding) -> str:
    """Who read the clause, where it was not a ready rule alone: that is said once, with the method."""
    if finding.by == "hazır kural":
        return ""
    agree = {True: "; ikisi aynı sonuca vardı", False: "; ikisi ayrıldı, hazır kuralın sonucu yazıldı"}
    return f"Değerlendiren: {finding.by}{agree.get(finding.agree, '') if finding.agree is not None else ''}."


def kept_table(findings: list[Finding]) -> Table:
    rows = [[f.article, f.title, decided(f) or kept_words(f) or f.reason] for f in findings]
    return Table(["Hüküm", "Konu", "Ölçülen (istenen)"], rows, [0.22, 0.24, 0.54], [KEPT] * len(rows))


def lacking_table(findings: list[Finding]) -> Table:
    rows = [[f.article, f.title, decided(f) or f.lacking or f.reason] for f in findings]
    return Table(["Hüküm", "Konu", "Çizimde eksik olan"], rows, [0.22, 0.24, 0.54], [LACKING] * len(rows))


def papers_note(result: Result) -> str:
    """What stands before the list of papers."""
    forms = [d["label"] for d in result.documents if d.get("form")]
    return " ".join([PAPERS, *(FORM_PARTS.format(name) for name in forms if result.scope == WHOLE.id)])


def papers_table(result: Result) -> Table:
    """The list a person ticks: the clause in a few words, why the drawing does not answer it, and an empty box."""
    rows = [[p.article, p.title, shortened(p.text, 230), p.why, TICK] for p in result.papers]
    return Table(["Hüküm", "Konu", "İstenen", "Neden", ""], rows, [0.17, 0.15, 0.38, 0.25, 0.05])


def measured_table(result: Result) -> Table:
    rows = [[title, value, note] for title, value, note in result.measures]
    return Table(["Değer", "Ölçülen", "Açıklama"], rows, [0.38, 0.22, 0.4])


def method_words(result: Result) -> list[str]:
    cost = result.cost
    out = [f"Yöntem: {result.method}."]
    asked, learned = cost.get("asked"), cost.get("learned")
    kept = f"{learned} hüküm önceki denetimlerde öğrenilenden yanıtlandı"
    if result.model and asked:
        out.append(f"Dil modeli: {result.model}. {asked} hüküm soruldu" + (f", {kept}." if learned else "."))
    elif learned:
        out.append(f"Dil modeli: {kept}; yeni soru sorulmadı.")
    elif result.model and not cost.get("stopped"):
        out.append("Dil modeli: soru gerekmedi, bütün hükümleri hazır kurallar yanıtladı.")
    if cost.get("stopped"):
        out.append(f"Dil modeli denetim bitmeden yanıt vermez oldu: {cost['stopped']}")
    out += [
        "Ölçüler çizimden, çizim birimiyle okunur ve programla karşılaştırılır; dil modeli ölçmez, hükmün hangi ölçüyü "
        "hangi sınırla istediğini söyler. Bir milimetreye kadar fark aykırılık sayılmaz.",
        "Değerlendireni yazılmayan hükümler hazır kuralla, dil modeli olmadan değerlendirildi.",
        "Kapı genişliği çizilen açıklıktır. Net genişlik kasa ve kanat payı kadar daha az olduğundan sınırda kalan "
        "kapılar “uygun” değil, “incelenmeli” yazılır.",
        "Aynı konuyu birden çok belge düzenliyorsa önce plan ve plan notları, sonra belediyenin yönetmeliği, sonra Planlı "
        "Alanlar İmar Yönetmeliği uygulanır ve yalnız uygulanan hüküm yazılır. Yangın, otopark, sığınak ve dijital "
        "proje yönetmelikleri bunlarla değişmez.",
        *(FORM.format(d["label"]) for d in result.documents if d.get("form")),
    ]
    return out


def document_rows(result: Result) -> Table:
    rows = [[d["name"], d["kind"], ", ".join(p for p in (_day(d.get("date", "")), d.get("source", "")) if p)] for d in result.documents]
    return Table(["Belge", "Türü", "Sürümü ve kaynağı"], rows, [0.42, 0.2, 0.38])


def _day(date: str) -> str:
    """“2027-09-01” as the gazette writes it: 1.9.2027."""
    return ".".join(part.lstrip("0") for part in reversed(date.split("-")))


def state_name(state: str) -> str:
    return STATES[state]
