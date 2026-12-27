"""What an audit found, ready to be shown and written: every finding with its article, its places, its pictures. It is
kept on the disk, so that the report can be written after KentOS was closed."""

from __future__ import annotations

import datetime
import json
from collections import defaultdict
from collections.abc import Callable
from dataclasses import asdict, dataclass, field
from itertools import groupby
from pathlib import Path
from typing import Any

from . import __version__
from .audit import METHODS, Count, Job, Paper
from .auditor import Verdict
from .documents import Document
from .geometry import box_of
from .marks import Mark, Picture, marks_of, pictures
from .project import MEASURES, Project
from .rules import BROKEN, KEPT, LACKING, OUTSIDE, REVIEW, Outcome, asked_of, measured, metres, told_as, wanted
from .stages import STAGES, TOPICS, WHOLE, Scope, order, stage_of, topic
from .vocabulary import listed, within

#: What KentOS calls a project nobody named.
UNNAMED = "Yeni proje"

#: The states as a person reads them, the most pressing first.
STATES = {
    BROKEN: "Aykırı",
    REVIEW: "Uzman incelemesi",
    LACKING: "Bilgi eksik",
    KEPT: "Uygun",
    OUTSIDE: "Bu projede uygulanmaz",
}

#: Who judged a clause; where a ready check and the model both did, the two are joined.
BY = {
    "kural": "hazır kural",
    "kural:kurum": "kurumun kuralı",
    "model": "dil modeli",
    "öğrenilen": "öğrenilen denetim",
    "yok": "denetlenemedi",
}


@dataclass
class Row:
    """One measured place of a finding; ``mark`` is its number on the finding's pictures."""

    state: str
    label: str
    storey: str
    unit: str
    measured: str
    wanted: str
    note: str = ""
    mark: int = 0
    #: Which of the finding's pictures shows it, from 1.
    shot: int = 0
    #: Where it is in the drawing (x0, y0, x1, y1); empty when it has no place there.
    box: list[float] = field(default_factory=list)
    #: Its row where the finding has columns of its own.
    cells: list[str] = field(default_factory=list)

    @property
    def place(self) -> str:
        return ", ".join(p for p in (self.storey, self.unit) if p)


@dataclass
class Shot:
    title: str
    file: str


@dataclass
class Finding:
    state: str
    document: str
    ref: str
    title: str
    topic: str
    text: str
    number: int = 0
    kind: str = ""
    #: The clause as the kept readings know it: its document's id and its own.
    clause: tuple[str, str] = ("", "")
    #: The clause's words the judgement rests on.
    quotes: list[str] = field(default_factory=list)
    reason: str = ""
    advice: str = ""
    lacking: str = ""
    by: str = ""
    agree: bool | None = None
    note: str = ""
    rows: list[Row] = field(default_factory=list)
    kept: str = ""
    shots: list[Shot] = field(default_factory=list)
    stage: str = ""
    #: The day its document comes into force, where that is still to come: until then the finding is a preparation.
    since: str = ""
    heads: list[str] = field(default_factory=list)
    widths: list[float] = field(default_factory=list)
    #: What the audit had found, where the person who reviews it had a word of their own, and that word.
    audited: str = ""
    remark: str = ""

    @property
    def article(self) -> str:
        """“PAİY madde 23 (1) b”, “İmar durumu: TAKS”."""
        return _article(self.document, self.ref)

    @property
    def measured(self) -> list[tuple[str, ...]]:
        """What was found and where: two audits' findings are the same when this is."""
        return [(self.reason,), *((r.state, r.label, r.storey, r.unit, r.measured) for r in self.rows)]

    def decide(self, state: str, remark: str = "") -> None:
        """The person's own word on the finding; giving the audit's own state back without a remark takes it away."""
        found = self.audited or self.state
        self.audited = "" if state == found and not remark else found
        self.state, self.remark = state, remark


@dataclass
class Left:
    """A clause the drawing does not answer: what a person is to look at besides the audit."""

    stage: str
    article: str
    title: str
    text: str
    why: str


@dataclass
class Result:
    title: str = ""
    #: What was audited: every stage, one of them, or one subject.
    scope: str = WHOLE.id
    subject: str = WHOLE.title
    #: What the drawing calls its project; empty for one that was never named.
    named: str = ""
    drawing: str = ""
    date: str = ""
    version: str = __version__
    facts: dict[str, str] = field(default_factory=dict)
    measures: list[tuple[str, str, str]] = field(default_factory=list)
    findings: list[Finding] = field(default_factory=list)
    papers: list[Left] = field(default_factory=list)
    notes: list[str] = field(default_factory=list)
    documents: list[dict[str, str]] = field(default_factory=list)
    method: str = ""
    model: str = ""
    cost: dict[str, Any] = field(default_factory=dict)
    overview: list[Shot] = field(default_factory=list)
    folder: str = ""
    #: What changed since the same was audited before: its “date”, what is “mended”, what is “new”, how many are “left”.
    since: dict[str, Any] = field(default_factory=dict)

    def of(self, *states: str) -> list[Finding]:
        return [f for f in self.findings if f.state in states]

    def follow(self, before: Result) -> None:
        """Holds the audit against the one before it. What the person had decided on a finding stays as long as the
        same is found; a clause that was not audited now is not told as mended."""
        old, all_now = ({f.clause: f for f in r.findings} for r in (before, self))
        for f in self.findings:
            was = old.get(f.clause)
            if was is not None and was.audited == f.state and was.measured == f.measured:
                f.decide(was.state, was.remark)
        then, now = ({f.clause: f for f in r.of(BROKEN)} for r in (before, self))
        self.since = {
            "date": before.date,
            "mended": [f"{f.article}: {f.title}" for c, f in then.items() if c in all_now and c not in now],
            "new": [f"{f.article}: {f.title}" for c, f in now.items() if c not in then],
            "left": len(then.keys() & now.keys()),
        }

    def stages(self) -> list[tuple[str, str, str]]:
        """The stages the audit went through, in their order: id, name, what each looks at."""
        have = {f.stage for f in self.findings} | {p.stage for p in self.papers}
        return [(s.id, s.title, s.about) for s in STAGES if s.id in have]

    def image(self, shot: Shot) -> Path:
        return Path(self.folder) / shot.file

    def save(self, folder: Path) -> None:
        self.folder = str(folder)
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "sonuc.json").write_text(json.dumps(asdict(self), ensure_ascii=False, indent=1), encoding="utf-8")

    @classmethod
    def load(cls, folder: Path) -> Result | None:
        try:
            raw = json.loads((folder / "sonuc.json").read_text(encoding="utf-8"))
            findings = [Finding(**{**f, "clause": tuple(f["clause"]), "rows": [Row(**r) for r in f["rows"]], "shots": [Shot(**s) for s in f["shots"]]}) for f in raw.pop("findings")]
            overview = [Shot(**s) for s in raw.pop("overview")]
            measures = [tuple(m) for m in raw.pop("measures")]
            papers = [Left(**p) for p in raw.pop("papers")]
            return cls(**{**raw, "findings": findings, "overview": overview, "measures": measures, "papers": papers, "folder": str(folder)})
        except (OSError, ValueError, TypeError, KeyError):
            return None


def title_of(info: Any) -> str:
    """What an open drawing is called until the person names it: its file."""
    return info.file.stem if info.file else str(info.name or "Adsız çizim")


def drawing_of(info: Any) -> str:
    return str(info.file or info.name)


def make(
    doc: Any,
    project: Project,
    jobs: list[Job],
    papers: list[Paper],
    count: Count,
    documents: list[Document],
    folder: Path,
    *,
    scope: Scope,
    method: str,
    model: str,
    say: Callable[[str], None] = lambda _: None,
) -> Result:
    """The audit's result with its pictures drawn into ``folder``."""
    topics = {(j.document.id, j.clause.id): j.topic for j in jobs}
    now = datetime.datetime.now()
    info = doc.info()
    named = info.name if info.name != UNNAMED else ""
    result = Result(title=title_of(info), named=named, scope=scope.id, subject=scope.title, drawing=drawing_of(info), date=now.strftime("%d.%m.%Y %H:%M"))
    folder.mkdir(parents=True, exist_ok=True)
    for old in folder.glob("*.png"):
        old.unlink()
    states = list(STATES)
    # Stage by stage, in each the most pressing first, and within it in the order the subjects and documents go.
    ranked = sorted(count.verdicts, key=lambda v: _rank(topics.get((v.document.id, v.clause.id), "diğer"), states.index(v.state)))
    everything: list[tuple[int, list[Outcome]]] = []
    number = 0
    for verdict in ranked:
        finding = _finding(project, verdict, topics.get((verdict.document.id, verdict.clause.id), "diğer"), now.date().isoformat())
        result.findings.append(finding)
        if verdict.state not in (BROKEN, REVIEW):
            continue
        # The places and the pictures speak of a finding by its number; what is kept or missing needs none.
        number += 1
        finding.number = number
        shown = [o for o in verdict.outcomes if o.state in (BROKEN, REVIEW) and o.item and o.item.shapes]
        if verdict.state == BROKEN:
            # Surely broken places are the finding's picture; the doubtful ones are in its table.
            shown = [o for o in shown if o.state == BROKEN]
            if shown and finding.stage != "dijital":
                everything.append((number, shown))
        if not shown:
            continue
        say(f"{finding.article}: resmi işaretleniyor")
        marks = marks_of(shown)
        numbers = {(m.item.part, m.item.id, m.item.label): m.number for m in marks}
        on: dict[int, int] = {}
        for i, shot in enumerate(pictures(doc, project, marks), start=1):
            finding.shots.append(_write(folder, f"bulgu-{number:02d}-{i}.png", shot))
            on.update({m.number: i for m in shot.marks})
        for row, o in zip(finding.rows, [o for o in verdict.outcomes if o.state in (BROKEN, REVIEW)], strict=True):
            row.mark = numbers.get((o.item.part, o.item.id, o.item.label), 0) if o.item else 0
            row.shot = on.get(row.mark, 0)
    if len(everything) > 1:
        say("Genel görünüm işaretleniyor")
        for i, shot in enumerate(pictures(doc, project, _overview(everything), whole=True, side=1900), start=1):
            result.overview.append(_write(folder, f"genel-{i}.png", shot))
    result.papers = _left(papers, whole=scope.id == WHOLE.id)
    result.facts = dict(project.facts)
    if scope.topics & _MEASURED:
        result.measures = _measures(project, scope.topics)
        result.notes = list(project.notes)
    used = {v.document.id for v in count.verdicts} | {p.document.id for p in papers}
    result.documents = [{"label": d.label, "name": d.name, "kind": d.sort, "source": d.source, "date": d.date, "since": d.since, "note": d.note} | ({"form": "evet"} if d.repeats else {}) for d in documents if d.id in used]
    result.method, result.model = METHODS[method], model
    result.cost = {"asked": count.asked, "learned": count.learned, "calls": count.calls, "input": count.tokens[0], "cached": count.tokens[1], "output": count.tokens[2], "seconds": round(count.seconds, 1), "stopped": count.stopped}
    result.save(folder)
    return result


def _rank(topic_id: str, state: int) -> tuple[int, int, int]:
    stage = stage_of(topic_id)
    return next(n for n, s in enumerate(STAGES) if s.id == stage.id), state, order(topic_id)


def _article(label: str, ref: str) -> str:
    return f"{label} {ref}" if ref.startswith(("madde", "soru", "bölüm")) else f"{label}: {ref}"


def _left(papers: list[Paper], whole: bool) -> list[Left]:
    """The clauses a person looks at. A control form's questions stand one by one in the audit of their own stage; among
    everything else they are told by its parts, those that are looked at in one place together."""
    out: list[Left] = []
    groups: dict[tuple[str, str, str], tuple[Left, list[str]]] = {}
    for p in papers:
        own = Left(stage_of(p.topic).id, _article(p.document.label, p.clause.ref), p.document.called(p.clause), p.clause.plain, p.why)
        if not (whole and p.document.repeats):
            out.append(own)
            continue
        key = (p.document.id, own.title, p.why)
        if key not in groups:
            groups[key] = (own, [])
            own.text = ""
            out.append(own)
        left, numbers = groups[key]
        numbers.append(p.clause.article)
        left.article = _article(p.document.label, f"{p.clause.word} {numbered(numbers)}")
        left.text += ("\n" if left.text else "") + f"{p.clause.article} {p.clause.opening}"
    return out


def numbered(numbers: list[str]) -> str:
    """A form's question numbers, those in a row together: “8.3, 8.4, 8.8–8.14”."""
    runs: list[list[str]] = []
    for number in numbers:
        head, _, last = number.rpartition(".")
        before, _, end = runs[-1][-1].rpartition(".") if runs else ("", "", "")
        if runs and head == before and int(last) == int(end) + 1:
            runs[-1].append(number)
        else:
            runs.append([number])
    return ", ".join(r[0] if len(r) == 1 else f"{r[0]}{'–' if len(r) > 2 else ', '}{r[-1]}" for r in runs)


def _write(folder: Path, name: str, shot: Picture) -> Shot:
    (folder / name).write_bytes(shot.png)
    return Shot(shot.title, name)


def _finding(project: Project, v: Verdict, topic_id: str, today: str) -> Finding:
    rows = [_row(project, o) for o in v.outcomes if o.state in (BROKEN, REVIEW)]
    kept = [o for o in v.outcomes if o.state == KEPT]
    return Finding(
        state=v.state,
        document=v.document.label,
        ref=v.clause.ref,
        title=_title(v),
        topic=topic(topic_id).title,
        text=v.document.text(v.clause),
        clause=(v.document.id, v.clause.id),
        kind=v.document.sort,
        quotes=v.quotes,
        reason=v.reason,
        advice=v.advice,
        lacking=v.lacking,
        by=listed([BY.get(who, who) for who in v.by.split("+")]),
        agree=v.agree,
        note=v.note,
        rows=rows,
        kept=_kept(kept),
        stage=stage_of(topic_id).id,
        since=v.document.since if v.document.since > today else "",
        heads=list(v.heads),
        widths=list(v.widths),
    )


def _title(v: Verdict) -> str:
    """What the finding is about: what its rules measure, else what the clause is called."""
    names = list(dict.fromkeys(o.condition.title for o in v.outcomes if o.state == v.state))
    if v.by.startswith("kural") and 0 < len(names) <= 3:
        return listed([names[0], *(within(n) for n in names[1:])])
    return v.document.called(v.clause)


def kept_words(finding: Finding) -> str:
    """What was measured and is kept, without the finding's own name said again."""
    return finding.kept.removeprefix(f"{finding.title}: ")


#: Where a thing stands that is on no storey.
_GARDENS = {"ön": "Ön bahçe", "yan": "Yan bahçe", "arka": "Arka bahçe"}


def _row(project: Project, o: Outcome) -> Row:
    item = o.item
    # What is measured, not the boundary it is measured from.
    box = box_of(p for s in item.shapes if s.kind != "edge" for p in s.points) if item else None
    # A size of the project itself is known by its own name, and stands on the storey whose plan shows it.
    whole = item is None or item.kind == "proje" and o.test is not None
    on = project.parts[item.part].storey if item and item.kind == "proje" and 0 <= item.part < len(project.parts) else ""
    return Row(
        o.state,
        o.condition.title if whole or item is None else item.label,
        (item.storey or _GARDENS.get(item.side, "") or on) if item else "",
        item.unit if item else "",
        measured(o) or "—",
        asked_of(o),
        o.note,
        box=[round(v, 3) for v in box] if box else [],
        cells=o.cells,
    )


def _kept(outcomes: list[Outcome]) -> str:
    """“4 yer uygun: 2,40 m – 3,30 m (en az 2,50 m)”, one for each thing measured."""
    by: dict[tuple[str, str], list[Outcome]] = defaultdict(list)
    for o in outcomes:
        if o.test and o.value and o.limit is not None:
            by[o.condition.title, o.test.measure].append(o)
    said = []
    for (title, measure), group in by.items():
        values = [o.value.amount for o in group if o.value]
        span = told_as(measure, min(values)) + (f" – {told_as(measure, max(values))}" if max(values) > min(values) else "")
        first = group[0]
        assert first.test is not None and first.limit is not None
        said.append(f"{title}: {span} ({wanted(first.test, first.limit, first.high)})")
    return "; ".join(said)


def _overview(everything: list[tuple[int, list[Outcome]]]) -> list[Mark]:
    """Every breach on its whole plan, each place with the numbers of its findings."""
    out: dict[tuple[int, str], Mark] = {}
    for number, outcomes in everything:
        for mark in marks_of(outcomes):
            key = (mark.item.part, mark.item.id)
            known = out.get(key)
            if known is None:
                mark.number, mark.label, mark.wanted = number, "", ""
                out[key] = mark
            elif number not in (known.number, *known.also):
                known.also.append(number)
                known.shapes += [s for s in mark.shapes if s not in known.shapes]
    return list(out.values())


#: The subjects something is measured for; the others are read from the file itself.
_MEASURED = frozenset(t.id for t in TOPICS if t.stage != "dijital")
#: What decides which of a clause's limits is the project's: told in the report of a single subject too.
_DECIDING = frozenset({"kat_adedi", "toplam_kat", "bina_yuksekligi", "yapi_yuksekligi", "bagimsiz_bolum_sayisi", "asansor_sayisi"})
#: What one subject's limits are worked out from besides.
_BESIDE = {
    "çatı": ("cati_egimi", "mahya_yuksekligi"),
    "erişilebilirlik": ("engelli_erisimi", "asansorsuz_kat_sayisi", "engelli_tuvaleti_sayisi", "otopark_sayisi", "engelli_otopark"),
    "otopark": ("parsel_alani", "parsel_cephesi", "otopark_sayisi", "gereken_otopark", "gereken_otopark_ust", "on_bahce_otopark", "arka_bahce_otopark", "engelli_otopark", "sarjli_otopark", "kapali_otopark_sayisi", "kapali_otopark_alani"),
    "sığınak": ("siginak_alani", "siginak_kisi_sayisi", "gereken_siginak_alani", "gereken_siginak_ust", "kapali_otopark_alani"),
}
#: What few buildings have: told only where it is drawn.
_WHERE_FOUND = frozenset({"kapici_dairesi_sayisi", "bekci_odasi_sayisi", "kulube_sayisi", "yan_yol_sayisi"})
#: The other reading of a size: told only where the two differ.
_UPPER = {"gereken_otopark_ust": "gereken_otopark", "gereken_siginak_ust": "gereken_siginak_alani"}


def _measures(project: Project, topics: frozenset[str]) -> list[tuple[str, str, str]]:
    """What was read of the project: all of it where the zoning is audited, else what the subject's limits hang on."""
    wide = bool(topics & {"bahçe", "imar", "kat yüksekliği"})
    asked = _DECIDING.union(*(_BESIDE.get(t, ()) for t in topics))
    sizes = project.sizes()
    out = []
    for name, value in sizes.items():
        same = sizes.get(_UPPER.get(name, ""))
        if name in _WHERE_FOUND and not value.amount:
            continue
        if (wide or name in asked) and (same is None or same.amount != value.amount):
            out.append((MEASURES[name].title, told_as(name, value.amount), value.note))
    if wide or topics & {"otopark", "sığınak"}:
        out += _homes(project)
    if not wide:
        return out
    for item in project.of("bahçe"):
        out.append((item.label, metres(item.values["cekme_mesafesi"].amount, "m"), ""))
    for (told, both), alike in groupby(project.of("kat"), key=lambda k: (" / ".join(metres(v.amount, "m") for v in k.values.values()), len(k.values) > 1)):
        labels = [k.label for k in alike]
        name = labels[0] if len(labels) == 1 else f"{labels[0]} – {labels[-1]}"
        out.append((f"{name} (kat / iç yükseklik)" if both else f"{name} yüksekliği", told, ""))
    return out


def _homes(project: Project) -> list[tuple[str, str, str]]:
    """The flats and the shops with the areas and the rooms the parking and the shelter are counted by."""
    out = []
    for item in [*project.of("daire"), *project.of("dükkân")]:
        value = {n: v.amount for n, v in item.values.items()}
        gross = value.get("daire_brut_alani", value.get("dukkan_brut_alani"))
        if gross is None:
            continue
        name, net = ", ".join(p for p in (item.label, within(item.storey)) if p), value.get("daire_net_alani")
        rooms = f"{value['oda_sayisi']:.0f} oda, {value['yatak_odasi_sayisi']:.0f} tanesi yatak odası" if "oda_sayisi" in value else ""
        if net:
            out.append((f"{name} (brüt / net alan)", f"{metres(gross, 'm²')} / {metres(net, 'm²')}", rooms))
        else:
            out.append((f"{name} (brüt alan)", metres(gross, "m²"), rooms))
    return out
