"""The report as a PDF, to be sent or printed as it is."""

from __future__ import annotations

import re
from pathlib import Path
from typing import Any
from xml.sax.saxutils import escape

from . import report
from .marks import font_file
from .report import COLORS, About, Table
from .result import Finding, Result, Shot
from .rules import BROKEN, KEPT, LACKING, REVIEW
from .stages import WHOLE

INK, SOFT, LINE, HEAD = "#1F2937", "#6B7280", "#D9DDE3", "#F3F4F6"


def write(result: Result, about: About, path: Path) -> None:
    from reportlab.lib.pagesizes import A4
    from reportlab.lib.units import cm
    from reportlab.platypus import BaseDocTemplate, Frame, PageTemplate

    face, bold = _faces()
    page = _Page(result, face, bold)
    width = A4[0] - 4 * cm
    title = f"{report.HEADING}: {about.project or result.title}"
    if result.scope != WHOLE.id:
        title = f"{result.subject}: {about.project or result.title}"

    def foot(canvas: Any, doc: Any) -> None:
        canvas.saveState()
        canvas.setFont(face, 7.5)
        canvas.setFillColor(SOFT)
        canvas.drawString(2 * cm, 1.15 * cm, title[:110])
        canvas.drawRightString(A4[0] - 2 * cm, 1.15 * cm, f"{doc.page}")
        canvas.setStrokeColor(LINE)
        canvas.setLineWidth(0.5)
        canvas.line(2 * cm, 1.55 * cm, A4[0] - 2 * cm, 1.55 * cm)
        canvas.restoreState()

    out = _Template(str(path), pagesize=A4, title=title, author=about.inspector or about.office or "KentOS CAD", subject="Mevzuat ön denetimi", lang="tr-TR")
    frame = Frame(2 * cm, 1.9 * cm, width, A4[1] - 3.9 * cm, leftPadding=0, rightPadding=0, topPadding=0, bottomPadding=0)
    assert isinstance(out, BaseDocTemplate)
    out.addPageTemplates([PageTemplate(id="sayfa", frames=[frame], onPage=foot)])
    page.width = width
    out.build(page.story(about))


def _faces() -> tuple[str, str]:
    """The faces with every Turkish letter: the interface's own, else the ones that come with the PDF library."""
    from reportlab.pdfbase import pdfmetrics
    from reportlab.pdfbase.ttfonts import TTFont

    plain, strong = font_file(), font_file(bold=True)
    names = ("Rapor", "RaporKalin")
    pdfmetrics.registerFont(TTFont(names[0], str(plain) if plain else "Vera.ttf"))
    pdfmetrics.registerFont(TTFont(names[1], str(strong) if strong else "VeraBd.ttf"))
    pdfmetrics.registerFontFamily(names[0], normal=names[0], bold=names[1], italic=names[0], boldItalic=names[1])
    return names


def _Template(*args: Any, **kwargs: Any) -> Any:
    """A document whose headings are its bookmarks too."""
    from reportlab.platypus import BaseDocTemplate

    class Template(BaseDocTemplate):
        def afterFlowable(self, flowable: Any) -> None:  # noqa: N802 — the library's name
            level = getattr(flowable, "outline", None)
            if level is None:
                return
            key = f"b{id(flowable)}"
            self.canv.bookmarkPage(key)
            self.canv.addOutlineEntry(flowable.getPlainText(), key, level, closed=level == 0)

    return Template(*args, **kwargs)


class _Page:
    """The report's flowing pieces."""

    def __init__(self, result: Result, face: str, bold: str) -> None:
        self.result, self.face, self.bold = result, face, bold
        self.width = 0.0

    # ------------------------------------------------------------ the text
    def style(self, size: float = 9.5, color: str = INK, bold: bool = False, before: float = 0, after: float = 5, **more: Any) -> Any:
        from reportlab.lib.styles import ParagraphStyle

        return ParagraphStyle("s", fontName=self.bold if bold else self.face, fontSize=size, leading=size * 1.42, textColor=color, spaceBefore=before, spaceAfter=after, **more)

    def text(self, words: str, raw: bool = False, **style: Any) -> Any:
        from reportlab.platypus import Paragraph

        words = _whole(words)
        return Paragraph(words if raw else escape(words).replace("\n", "<br/>"), self.style(**style))

    def heading(self, words: str, level: int = 0) -> Any:
        size, before = ((14, 16), (11.5, 12))[level]
        out = self.text(words, size=size, bold=True, before=before, after=5, color="#111827")
        out.outline = level
        return out

    def opening(self, words: str, room: float = 120) -> list[Any]:
        """A part's heading, on the next page when too little of this one is left for what follows it."""
        from reportlab.platypus import CondPageBreak

        return [CondPageBreak(room), self.heading(words)]

    def small(self, words: str) -> list[Any]:
        """The name of a chapter's lesser table, never alone at a page's foot."""
        from reportlab.platypus import CondPageBreak

        return [CondPageBreak(85), self.text(words, size=10, bold=True, before=6, after=4)]

    def story(self, about: About) -> list[Any]:
        r = self.result
        whole = r.scope == WHOLE.id
        stages = r.stages()
        out: list[Any] = [
            *self.institution(about),
            self.text("MİMARİ PROJE MEVZUAT ÖN DENETİMİ" + ("" if whole else " · TEK KONU" if r.scope.startswith("konu:") else " · TEK AŞAMA"), size=8.5, bold=True, color=SOFT, after=2),
            self.text(about.project or r.title if whole else r.subject, size=20, bold=True, color="#111827", after=8),
            self.pairs(report.about_rows(r, about)),
            self.gap(9),
            self.figures(report.counts(r)),
            self.gap(9),
            self.text(report.headline(r), size=11, after=5),
            *(self.text(line, size=9 if n else 9.5, color=SOFT if n else INK, after=3) for n, line in enumerate(report.since_words(r))),
            self.text(report.NOTICE, size=8.5, color=SOFT, after=6),
        ]
        if about.remark:
            out.append(self.text(about.remark))
        if len(stages) > 1:
            out += [*self.opening("Aşamalar"), self.table(report.stage_table(r))]
        measured, told = report.summary(r), report.drawing_summary(r)
        if len(measured.rows) > 1:
            out += [*self.opening("Aykırılıkların özeti"), self.table(measured)]
        if len(told.rows) > 1:
            out += [*self.opening("Dijital proje kurallarına uymayanlar"), self.table(told)]
        if r.overview:
            out += self.opening("Genel görünüm", 380)
            out.append(self.text(report.OVERVIEW, size=8.5, color=SOFT))
            for shot in r.overview:
                out += self.picture(shot, most=0.44)
        for n, (id, title, words) in enumerate(stages, start=1):
            out += self.stage(id, f"{n}. {title}" if len(stages) > 1 else "Bulgular", words)
        if r.papers:
            out += [*self.opening("Belgesinden bakılacak hükümler", 200), self.text(report.papers_note(r), size=8.5, color=SOFT), self.table(report.papers_table(r))]
        if r.measures:
            out += [*self.opening("Çizimden okunanlar"), self.table(report.measured_table(r))]
        out += [self.text(f"• {note}", size=8.5, color=SOFT, before=3, after=2) for note in r.notes]
        out += [*self.opening("Yöntem ve dayanaklar", 170), self.table(report.document_rows(r)), self.gap(6)]
        out += [self.text(line, size=8.8, after=4) for line in report.method_words(r)]
        if about.inspector or about.institution:
            out += self.signature(about)
        return out

    def institution(self, about: About) -> list[Any]:
        """The institution's emblem and name over everything."""
        from reportlab.platypus import Table as Grid
        from reportlab.platypus import TableStyle

        if not about.institution:
            return []
        names = [self.text(about.institution, size=11.5, bold=True, after=0)]
        if about.unit:
            names.append(self.text(about.unit, size=9, color=SOFT, after=0))
        emblem = _emblem(about.emblem)
        row = [emblem, names] if emblem else [names]
        widths = [54, self.width - 54] if emblem else [self.width]
        style = TableStyle([("VALIGN", (0, 0), (-1, -1), "MIDDLE"), ("LEFTPADDING", (0, 0), (-1, -1), 0), ("LINEBELOW", (0, 0), (-1, -1), 0.8, LINE), ("BOTTOMPADDING", (0, 0), (-1, -1), 7)])
        return [Grid([row], colWidths=widths, style=style), self.gap(12)]

    def signature(self, about: About) -> list[Any]:
        from reportlab.platypus import KeepTogether
        from reportlab.platypus import Table as Grid

        who = [about.inspector or "Denetleyen", about.unit or about.office or ""]
        cells = [self.text("Tarih ve imza", size=8.5, color=SOFT, after=26), *(self.text(w, size=9, after=0) for w in who if w)]
        return [self.gap(16), KeepTogether([Grid([["", cells]], colWidths=[self.width * 0.62, self.width * 0.38])])]

    def stage(self, id: str, title: str, words: str) -> list[Any]:
        """One stage's chapter: what breaks a rule, what is to be looked at, then what is missing and what is kept."""
        mine = [f for f in self.result.findings if f.stage == id]
        if not mine:
            return []
        broken, doubt, lacking, kept = ([f for f in mine if f.state == state] for state in (BROKEN, REVIEW, LACKING, KEPT))
        notes = report.stage_notes(self.result, id)
        # What stands under the title and the first rows of its first table go with it.
        out = self.opening(title, 260 if broken or doubt else 150 + 30 * len(notes))
        out.append(self.text(f"{words}.", size=8.8, color=SOFT))
        out += [self.text(note, size=8.8, color="#92400E", after=5) for note in notes]
        for finding in broken:
            out += self.finding(finding)
        if doubt:
            out.append(self.text(report.DOUBTFUL, size=8.5, color=SOFT, before=4))
        for finding in doubt:
            out += self.finding(finding)
        if lacking:
            out += [*self.small("Çizimde bilgi eksik"), self.table(report.lacking_table(lacking)), self.gap(8)]
        if kept:
            out += [*self.small("Uygun bulunanlar"), self.table(report.kept_table(kept)), self.gap(8)]
        return out

    # ------------------------------------------------------------ a finding
    def finding(self, f: Finding) -> list[Any]:
        from reportlab.platypus import KeepTogether

        color = f"#{COLORS[f.state]}"
        kind = f" · {f.kind}" if f.kind else ""
        head = [
            self.heading(f"{f.number}. {f.title}", 1),
            self.text(f'<font name="{self.bold}" color="{color}">{escape(report.state_name(f.state))}</font>&nbsp;&nbsp;&nbsp;{escape(f.article + kind)}', raw=True, size=8.8, color=SOFT, after=4),
            self.quote(f, color),
            self.gap(5),
        ]
        if f.reason:
            head.append(self.text(f.reason, after=5))
        if word := report.decided(f):
            head.append(self.text(word, bold=True, after=5))
        out: list[Any] = [KeepTogether(head)]
        if f.rows:
            out += [self.table(report.places_table(f)), self.gap(6)]
        for shot in f.shots:
            out += self.picture(shot)
        if f.advice:
            out.append(self.text(f'<font name="{self.bold}">Öneri:</font> {escape(f.advice)}', raw=True, after=4))
        out += [self.text(note, size=8.2, color=SOFT, after=2) for note in report.notes_of(f)]
        if by := report.judged_by(f):
            out.append(self.text(by, size=8.2, color=SOFT, after=2))
        return [*out, self.gap(8)]

    def quote(self, f: Finding, color: str) -> Any:
        """The clause's own words beside a rule in the state's colour; what the judgement rests on in bold."""
        from reportlab.platypus import Table as Grid
        from reportlab.platypus import TableStyle

        lines = ["".join(f'<font name="{self.bold}">{escape(part)}</font>' if strong else escape(part) for part, strong in line) for line in report.quoted(f)]
        rows = [[self.text(line, raw=True, size=8.8, color="#374151", after=1)] for line in lines]
        return Grid(rows, colWidths=[self.width], style=TableStyle([("LINEBEFORE", (0, 0), (0, -1), 2.2, color), ("LEFTPADDING", (0, 0), (-1, -1), 9), ("TOPPADDING", (0, 0), (-1, -1), 0.6), ("BOTTOMPADDING", (0, 0), (-1, -1), 0.6)]))

    # ------------------------------------------------------------ pieces
    def gap(self, points: float) -> Any:
        from reportlab.platypus import Spacer

        return Spacer(1, points)

    def pairs(self, pairs: list[tuple[str, str]]) -> Any:
        from reportlab.platypus import Table as Grid
        from reportlab.platypus import TableStyle

        rows = [[self.text(k, size=8.8, color=SOFT, after=0), self.text(v, size=8.8, after=0)] for k, v in pairs]
        return Grid(rows, colWidths=[self.width * 0.22, self.width * 0.78], style=TableStyle([*self.rules(), ("VALIGN", (0, 0), (-1, -1), "TOP")]))

    def rules(self) -> list[Any]:
        return [
            ("LINEABOVE", (0, 0), (-1, 0), 0.6, LINE),
            ("LINEBELOW", (0, 0), (-1, -1), 0.4, LINE),
            ("TOPPADDING", (0, 0), (-1, -1), 2.6),
            ("BOTTOMPADDING", (0, 0), (-1, -1), 3.4),
            ("LEFTPADDING", (0, 0), (-1, -1), 5),
            ("RIGHTPADDING", (0, 0), (-1, -1), 5),
        ]

    def figures(self, counts: list[tuple[str, int]]) -> Any:
        from reportlab.platypus import Table as Grid
        from reportlab.platypus import TableStyle

        numbers = [self.text(str(n), size=19, bold=True, color=f"#{COLORS[state]}", after=0, alignment=1) for state, n in counts]
        names = [self.text(report.state_name(state), size=8.5, color=SOFT, after=0, alignment=1) for state, _ in counts]
        style = [("BOX", (0, 0), (-1, -1), 0.6, LINE), ("LINEBEFORE", (1, 0), (-1, -1), 0.6, LINE), ("TOPPADDING", (0, 0), (-1, 0), 5), ("BOTTOMPADDING", (0, 0), (-1, 0), 3), ("TOPPADDING", (0, 1), (-1, 1), 0), ("BOTTOMPADDING", (0, 1), (-1, 1), 6)]
        return Grid([numbers, names], colWidths=[self.width / len(counts)] * len(counts), style=TableStyle(style))

    def table(self, table: Table) -> Any:
        from reportlab.platypus import LongTable, TableStyle

        rows = [[self.text(h, size=8, bold=True, color="#374151", after=0) for h in table.head]]
        last = len(table.head) - 1
        for n, row in enumerate(table.rows):
            state = table.states[n] if n < len(table.states) else ""
            cells = []
            for i, words in enumerate(row):
                if words == report.TICK:
                    cells.append(_box())
                    continue
                marked = bool(state) and (i == 0 or i == last and words in ("Aykırı", "İncelenmeli"))
                cells.append(self.text(words, size=8.4, bold=marked, color=f"#{COLORS[state]}" if marked else INK, after=0))
            rows.append(cells)
        style = TableStyle([*self.rules(), ("BACKGROUND", (0, 0), (-1, 0), HEAD), ("VALIGN", (0, 0), (-1, -1), "MIDDLE")])
        return LongTable(rows, colWidths=[self.width * w for w in table.widths], repeatRows=1, style=style)

    def picture(self, shot: Shot, most: float = 0.42) -> list[Any]:
        file = self.result.image(shot)
        return [_photo(file, self.text(shot.title, size=8, color=SOFT, after=0, alignment=1), most * 700)] if file.exists() else []


#: A figure with its unit, a storey's number with its name, a limit with its figure, and what a sum multiplies or takes
#: away with its two sides.
_FIGURES = re.compile(r" (?=[×÷−])|(?<=[×÷−]) |(?<=\d) (?=(?:m²|m|cm|mm)\b)|(?<=\d\.) (?=kat\b)|(?<=\ben) (?=(?:az|çok) [%\d])|(?<=\ben az) (?=[%\d])|(?<=\ben çok) (?=[%\d])")


def _whole(words: str) -> str:
    """The words with “en az 1,20 m” never broken over two lines."""
    return _FIGURES.sub("\u00a0", words)


def _box() -> Any:
    """An empty box to be ticked by hand: the faces have no letter for it."""
    from reportlab.platypus import Flowable

    class Box(Flowable):
        def wrap(self, *_: float) -> tuple[float, float]:
            return 9, 9

        def draw(self) -> None:
            self.canv.setStrokeColor(SOFT)
            self.canv.setLineWidth(0.8)
            self.canv.rect(0.5, 0.5, 8, 8)

    return Box()


def _emblem(path: str) -> Any:
    """The institution's emblem at the head's height; nothing when the file is gone or no picture."""
    from PIL import Image, UnidentifiedImageError
    from reportlab.platypus import Image as Photo

    try:
        with Image.open(path) as image:
            wide, high = image.size
    except (OSError, UnidentifiedImageError):
        return None
    size = 42 / max(wide, high)
    return Photo(path, width=wide * size, height=high * size)


def _photo(file: Path, caption: Any, most: float) -> Any:
    """A picture over its caption, as wide as the text and at most ``most`` high; a little smaller where that saves it
    from the next page."""
    from PIL import Image
    from reportlab.platypus import Flowable

    with Image.open(file) as image:
        wide, high = image.size

    class Photo(Flowable):
        def wrap(self, width: float, room: float) -> tuple[float, float]:
            self.under = caption.wrap(width, room)[1] + 12
            full = min(most, width * high / wide)
            self.high = room - self.under if 0.62 * full <= room - self.under < full else full
            self.wide = self.high * wide / high
            self.whole = width
            return width, self.high + self.under

        def draw(self) -> None:
            left = (self.whole - self.wide) / 2
            self.canv.drawImage(str(file), left, self.under, self.wide, self.high)
            # Its edge: a part of the plan ends where the picture does.
            self.canv.setStrokeColor(LINE)
            self.canv.setLineWidth(0.5)
            self.canv.rect(left, self.under, self.wide, self.high)
            caption.drawOn(self.canv, 0, 9)

    return Photo()
