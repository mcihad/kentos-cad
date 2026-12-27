"""The documents an audit is made by: the regulations that come with the extension and the ones a person adds (a plan
note, a municipality's own regulation), each read into short clauses that can be asked one by one."""

from __future__ import annotations

import hashlib
import json
import re
import shutil
import unicodedata
import zipfile
from dataclasses import dataclass, field, replace
from pathlib import Path
from typing import Any
from xml.etree import ElementTree

from .files import read_json, write_json
from .vocabulary import fold, sentence

#: What a document is, the one that goes first when two of them say different things.
KINDS = {
    "plan": "Plan ve plan notu",
    "yerel": "Belediyenin yönetmeliği",
    "idare": "İdarenin yazısı ya da kararı",
    "yonetmelik": "Yönetmelik",
    "diger": "Başka belge",
}

#: The document an institution's own rules are kept in; its rules go before the regulations.
RULES = "kurum-kurallari"

#: The documents that come with the extension.
SHIPPED = Path(__file__).parent / "belgeler"

#: A clause longer than this is asked item by item.
LONG = 1500


@dataclass
class Clause:
    document: str
    article: str
    paragraph: str = ""
    item: str = ""
    title: str = ""
    text: str = ""
    #: What its document calls it: “madde”, a control form's “soru”.
    word: str = "madde"

    @property
    def id(self) -> str:
        return "-".join(p for p in (self.article, self.paragraph, self.item) if p)

    @property
    def ref(self) -> str:
        """“madde 29 (1)”, “madde 41 (1) a”; of a form “soru 4.2”, and “bölüm 4” for the words a part of it begins with."""
        word = "bölüm" if self.word == "soru" and "." not in self.article else self.word
        name = f"{word} {self.article}" if self.article[:1].isdigit() else self.article
        return name + (f" ({self.paragraph})" if self.paragraph else "") + (f" {self.item}" if self.item else "")

    @property
    def digest(self) -> str:
        """The clause's words alone: what is learnt about it holds as long as they stay."""
        return hashlib.sha256(" ".join(self.text.split()).encode()).hexdigest()[:16]

    @property
    def plain(self) -> str:
        """The rule without the notes of its amendments and court decisions: what is asked, quoted and reported."""
        lines = (_unnoted(part) for part in self.text.split("\n"))
        return "\n".join(line for line in lines if line and not re.fullmatch(r"\(?\w{1,5}\)", line))

    @property
    def opening(self) -> str:
        """Its first words, for a list: “Kapalı çıkmalar 1.20 metreyi geçemez”. A form's question goes on to its mark."""
        first = " ".join(self.plain.split()) if self.word == "soru" else re.split(r"(?<!\bvb)[.;:](?=\s|$)", self.plain, maxsplit=1)[0]
        return first if len(first) <= 64 else first[:64].rsplit(" ", 1)[0] + "…"


@dataclass
class Document:
    id: str
    name: str
    short: str
    kind: str = "yonetmelik"
    source: str = ""
    date: str = ""
    #: The day it comes into force, where that is still to come (“2027-09-01”).
    since: str = ""
    #: What a reader has to know of it before its findings.
    note: str = ""
    #: The one place it binds (“Sivas”); it is used there, and elsewhere where a person switches it on.
    place: str = ""
    #: The projects the whole of it is asked of, as an expression, and in words the ones it is not.
    when: str = ""
    unless: str = ""
    #: A control form: it asks again what the regulations set, and a measure one of them limits as tightly is told there.
    repeats: bool = False
    clauses: list[Clause] = field(default_factory=list)
    #: What is known of its clauses: subject, measures and ready conditions, by the clause's id.
    checks: dict[str, dict[str, Any]] = field(default_factory=dict)
    folder: Path | None = None

    def clause(self, id: str) -> Clause | None:
        return next((c for c in self.clauses if c.id == id), None)

    @property
    def own(self) -> bool:
        """Whether the person added it; the others come with the extension."""
        return self.folder is not None and self.folder.parent != SHIPPED

    @property
    def label(self) -> str:
        return self.short or self.name

    @property
    def sort(self) -> str:
        """What kind of document it is, in words."""
        return "Kontrol formu" if self.repeats else KINDS.get(self.kind, KINDS["diger"])

    def called(self, clause: Clause) -> str:
        """The clause in a list: a regulation's by its article's name; a plan note's, whose headings stand over many, by
        its first words; a form's by the part it is in."""
        if self.repeats:
            return sentence(clause.title).removesuffix(" kontrol formu")
        return clause.title if clause.title and self.kind in ("yonetmelik", "yerel") else clause.opening

    def text(self, clause: Clause) -> str:
        """The clause with the ones its check rests on as well, each under its number; “Ek-5/B#Apartman” is one row of
        a table."""
        out = [clause.plain]
        for id in self.checks.get(clause.id, {}).get("with", []):
            name, _, row = id.partition("#")
            if more := self.clause(name):
                out.append(f"{more.ref}: " + "\n".join(line for line in more.plain.split("\n") if not row or line.startswith(row)))
        return "\n".join(out)


# ---------------------------------------------------------------- reading a text
_ARTICLE = re.compile(r"^\s*((?:GEÇİCİ|EK)\s+)?MADDE\s+(\d+(?:\s?/\s?[A-ZÇĞİÖŞÜ])?)\s*[-–—.:]?\s*", re.IGNORECASE)
#: “(1) …”, not a line that happens to begin with “(1) ve (2) numaralı bentlerdeki”.
_PARAGRAPH = re.compile(r"^\s*\((\d+)\)(?!\s*(?:ve|veya|ile|ila|numaralı|nolu|no’lu|sayılı)\b|\s*[,;.])\s*")
_ITEM = re.compile(r"^\s*([a-zçğıöşü]{1,5})\)\s+")
_POINT = re.compile(r"^\s*(\d+)\)\s+")
_NUMBERED = re.compile(r"^\s*(\d+(?:\.\d+)*)\s*[.)\-–]\s+(?=\S)")
#: An annex's own heading, not a line that speaks of one (“Ek-5/B’de belirtilen”).
_ANNEX = re.compile(r"^\s*EK\s*[-–]?\s*(\d+(?:\s?/\s?[A-ZÇĞİÖŞÜ])?)(?:\s*[-–.:)]\s*|\s+)(?=[A-ZÇĞİÖŞÜ(])", re.IGNORECASE)
_SECTION = re.compile(r"^[A-ZÇĞİÖŞÜ ]+ (BÖLÜM|KISIM|KİTAP)$")
_NOTE = re.compile(r"\((?:Değişik|Ek|Mülga|İptal|Danıştay|…|\.\.\.)[^()]*\)(?:\s*\(\d\)(?=\s|$))?")


def _unnoted(line: str) -> str:
    return re.sub(r"\s+([,.;:])", r"\1", " ".join(_NOTE.sub(" ", line).split()))


def clean(text: str) -> str:
    """The text a file gives, in lines: joined where a line only ran out of width."""
    text = unicodedata.normalize("NFC", text).replace("\r", "").replace("\u00a0", " ").replace("\u00ad", "")
    out: list[str] = []
    for line in text.split("\n"):
        line = " ".join(line.split())
        if not line or re.fullmatch(r"\d{1,4}", line):
            continue
        starts = any(mark.match(line) for mark in (_ARTICLE, _PARAGRAPH, _ITEM, _NUMBERED, _POINT, _SECTION)) or _annex(line) or re.match(r"[-•*]\s", line)
        if not out or starts:
            out.append(line)
        elif re.search(r"\d-$", out[-1]):
            # A date or a gazette's number cut in two.
            out[-1] += line
        elif line[0].islower() or not _is_row(line) and not _ends(out[-1]):
            out[-1] += " " + line
        else:
            out.append(line)
    return "\n".join(out)


def _ends(line: str) -> bool:
    # The notes of an amendment end no sentence, and a paragraph of nothing else is a whole one; a sentence may end
    # within its own brackets.
    said = _PARAGRAPH.sub("", _ARTICLE.sub("", _unnoted(line)))
    if not said or said.rstrip(")”\"")[-1:] in tuple(".:;!?"):
        return True
    # An article's first words, cut only by the page's width, are no heading.
    return _is_heading(line) and not (_ARTICLE.match(line) and _ARTICLE.sub("", line))


def _annex(line: str) -> re.Match[str] | None:
    """The annex a line begins; the words after its number are its name, so that they start with a capital."""
    found = _ANNEX.match(line)
    return found if found and line[found.end()].isupper() and not _ARTICLE.match(line) else None


def _is_heading(line: str) -> bool:
    return len(line) < 90 and line[-1] not in ".,;" and not _PARAGRAPH.match(line) and not _ITEM.match(line)


def _is_row(line: str) -> bool:
    """A table's row: numbers with their units and little else."""
    return len(re.findall(r"\d+[.,]?\d*\s*(?:m2|m²|metre|cm|%)", line)) >= 2


def parse(text: str, document: str) -> list[Clause]:
    """A text's clauses: a regulation's by its articles and paragraphs, a note's by its numbers, else by its lines."""
    lines = [line for line in clean(text).split("\n") if line]
    if sum(1 for line in lines if _ARTICLE.match(line)) >= 2:
        return _regulation(lines, document)
    return _notes(lines, document)


def _regulation(lines: list[str], document: str) -> list[Clause]:
    out: list[Clause] = []
    title = before = ""
    current: Clause | None = None
    # A part's heading and its name belong to no article.
    lines = [line for i, line in enumerate(lines) if not _SECTION.match(line) and not (i and _SECTION.match(lines[i - 1]))]

    def close() -> None:
        if current is not None and current.text.strip():
            out.extend(_short(current))

    for line in lines:
        head = _ARTICLE.match(line)
        if head:
            # An article's name is the line before it; it had been taken for the last article's end.
            title = before if before and _is_heading(before) else ""
            if current is not None and title and current.text.endswith(title):
                current.text = current.text[: -len(title)].rstrip()
            close()
            kind = (head[1] or "").strip()
            number = re.sub(r"\s", "", head[2])
            number = f"{sentence(kind)} {number}" if kind else number
            line = line[head.end() :]
            current = Clause(document, number, title=re.sub(r"^(\([^)]*\)\s*)+", "", title))
        elif current is not None and (annex := _annex(line)):
            close()
            current = Clause(document, f"Ek-{re.sub(r'\s', '', annex[1])}", title=line[annex.end() :])
            before = line
            continue
        if current is None:
            before = line
            continue
        found = None if current.article.startswith("Ek-") else _PARAGRAPH.match(line)
        if found and current.paragraph and int(found[1]) <= int(current.paragraph):
            # The numbers begin again: the notes under the text, not the article's.
            close()
            current = None
            continue
        if found:
            if current.text.strip():
                close()
            current = Clause(document, current.article, found[1], title=current.title)
            line = line[found.end() :]
        current.text = f"{current.text}\n{line}".strip()
        before = line
    close()
    return out


def _notes(lines: list[str], document: str) -> list[Clause]:
    """Plan notes: “3.2. Ön bahçe mesafesi en az 5 m’dir.” is clause 3.2; a line without a number its own."""
    out: list[Clause] = []
    title = ""
    loose = 0
    for line in lines:
        found = _NUMBERED.match(line)
        if found:
            out.append(Clause(document, found[1], title=title, text=line[found.end() :]))
        elif _is_heading(line) and line.upper() == line and len(line) > 3:
            title = line
        elif out and out[-1].text[-1:] not in ".;!" or out and (_ITEM.match(line) or re.match(r"[-•*]\s|\d+\)\s", line)):
            out[-1].text += "\n" + line
        else:
            loose += 1
            out.append(Clause(document, f"not {loose}", title=title, text=line))
    return [s for c in out for s in _short(c)]


def _short(clause: Clause) -> list[Clause]:
    """A long clause in its items, each with the words they all hang on."""
    clause.text = clause.text.strip()
    out = [clause]
    for mark in (_ITEM, _POINT):
        out = [part for whole in out for part in _parted(whole, mark)]
    return out


def _parted(clause: Clause, mark: re.Pattern[str]) -> list[Clause]:
    lines = clause.text.split("\n")
    starts = [i for i, line in enumerate(lines) if mark.match(line)]
    if len(clause.text) <= LONG or len(starts) < 2:
        return [clause]
    # The items hang on the last sentence before them; the ones before it are a clause of their own.
    intro = "\n".join(lines[: starts[0]])
    lead = intro[max((m.end() for m in re.finditer(r"[.!?]\s+(?=[A-ZÇĞİÖŞÜ(])", intro)), default=0) :]
    out = [replace(clause, text=intro)] if len(intro) > len(lead) + 40 else []
    if len(lead) > LONG // 2:
        lead = "… " + lead[-LONG // 2 :].split(" ", 1)[-1]
    for start, end in zip(starts, [*starts[1:], len(lines)], strict=True):
        name = mark.match(lines[start])[1]  # type: ignore[index]
        item = f"{clause.item}-{name}" if clause.item else name
        out.append(replace(clause, item=item, text=f"{lead}\n" + "\n".join(lines[start:end]) if lead else "\n".join(lines[start:end])))
    return out


# ---------------------------------------------------------------- files
_WORD = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"


def text_of(path: Path) -> str:
    """The words of a PDF, a Word document or a text file."""
    kind = path.suffix.lower()
    if kind == ".pdf":
        from pypdf import PdfReader

        text = "\n".join(page.extract_text() or "" for page in PdfReader(str(path)).pages)
        if len(text.split()) < 20:
            raise ValueError("Bu PDF taranmış bir resim: içinde yazı yok. Metnini Word ya da metin dosyası olarak ekleyin.")
        return text
    if kind == ".docx":
        return _word_text(path)
    data = path.read_bytes()
    for code in ("utf-8-sig", "cp1254"):
        try:
            return data.decode(code)
        except UnicodeDecodeError:
            continue
    raise ValueError("Metin dosyasının yazımı tanınmadı: UTF-8 olarak kaydedip yeniden ekleyin.")


def _word_text(path: Path) -> str:
    """A Word document's words in their order, a table's row in one line."""
    try:
        with zipfile.ZipFile(path) as box:
            body = ElementTree.fromstring(box.read("word/document.xml")).find(f"{_WORD}body")
    except (zipfile.BadZipFile, KeyError, ElementTree.ParseError):
        raise ValueError("Word belgesi açılamadı: dosya bozuk ya da eski “.doc” biçiminde. “.docx” olarak kaydedip yeniden ekleyin.") from None

    def words(part: ElementTree.Element) -> str:
        marks = {f"{_WORD}tab": " ", f"{_WORD}br": "\n"}
        return "".join(e.text or "" if e.tag == f"{_WORD}t" else marks.get(e.tag, "") for e in part.iter())

    out = []
    for part in body if body is not None else ():
        if part.tag == f"{_WORD}tbl":
            out += [" ".join(words(cell).strip() for cell in row.iter(f"{_WORD}tc")) for row in part.iter(f"{_WORD}tr")]
        else:
            out.append(words(part))
    return "\n".join(out)


def load(folder: Path) -> Document:
    """A document's folder: ``belge.json`` tells what it is, ``metin.txt`` holds its words, ``denetimler.json`` what is
    known of its clauses."""
    about = json.loads((folder / "belge.json").read_text(encoding="utf-8"))
    checks = folder / "denetimler.json"
    out = Document(
        id=folder.name,
        name=about["name"],
        short=about.get("short", ""),
        kind=about["kind"] if about.get("kind") in KINDS else "diger",
        source=about.get("source", ""),
        date=about.get("date", ""),
        since=about.get("since", ""),
        note=about.get("note", ""),
        place=about.get("place", ""),
        when=about.get("when", ""),
        unless=about.get("unless", ""),
        repeats=about.get("repeats", False),
        checks=json.loads(checks.read_text(encoding="utf-8"))["clauses"] if checks.exists() else {},
        folder=folder,
    )
    word = about.get("unit", Clause.word)
    out.clauses = [replace(c, word=word) for c in parse((folder / "metin.txt").read_text(encoding="utf-8"), out.id)]
    return out


def load_all(*folders: Path) -> list[Document]:
    """Every document of the given folders, the one that goes first before the others. A folder that cannot be read is
    left out: one broken document does not stop the audit by the others."""
    found = []
    for folder in (f for root in folders if root.is_dir() for f in sorted(root.iterdir())):
        try:
            found.append(load(folder))
        except (OSError, ValueError, KeyError):
            continue
    order = list(KINDS)
    return sorted(found, key=lambda d: (order.index(d.kind), d.repeats, fold(d.name)))


def add(folder: Path, path: Path, name: str, kind: str, *, short: str = "", date: str = "") -> Document:
    """Takes a person's own document into ``folder``; refused when no clause can be read from it."""
    text = _clauses_of(path)
    stem = re.sub(r"[^a-z0-9]+", "-", fold(name or path.stem)).strip("-")[:40] or "belge"
    home = folder / stem
    count = 2
    while home.exists():
        home = folder / f"{stem}-{count}"
        count += 1
    home.mkdir(parents=True)
    about = {"name": name or path.stem, "short": short, "kind": kind, "source": path.name, "date": date}
    (home / "belge.json").write_text(json.dumps(about, ensure_ascii=False, indent=2), encoding="utf-8")
    (home / "metin.txt").write_text(text, encoding="utf-8")
    return load(home)


def renew(old: Document, path: Path, date: str = "") -> tuple[Document, int]:
    """The new text of a person's own document, in its place: what is known of the clauses that stayed word for word,
    their rules among it, stays with them. The document, and how many of its clauses those are."""
    assert old.folder is not None
    text = _clauses_of(path)
    known = {c.plain: old.checks[c.id] for c in reversed(old.clauses) if c.id in old.checks}
    fresh = old.folder.with_name(f"{old.folder.name}.yeni")
    shutil.rmtree(fresh, ignore_errors=True)
    shutil.copytree(old.folder, fresh)
    (fresh / "metin.txt").write_text(text, encoding="utf-8")
    write_json(fresh / "belge.json", read_json(old.folder / "belge.json") | {"source": path.name, "date": date or old.date})
    kept = {c.id: known[c.plain] for c in parse(text, old.id) if c.plain in known}
    write_json(fresh / "denetimler.json", {"about": "Hükümlerin konusu ve kuralları.", "clauses": kept})
    shutil.rmtree(old.folder)
    fresh.rename(old.folder)
    made = load(old.folder)
    same = {c.plain for c in old.clauses}
    return made, sum(1 for c in made.clauses if c.plain in same)


def _clauses_of(path: Path) -> str:
    """A file's words, in which at least one clause is found."""
    text = text_of(path)
    if not parse(text, "yeni"):
        raise ValueError("Belgede okunacak bir hüküm bulunamadı.")
    return text
