"""What the extension keeps on this computer, in the folder KentOS gives it: how the person audits, their own
documents, what was learnt, what they typed about each drawing, and the audits made with their pictures."""

from __future__ import annotations

import hashlib
import json
import shutil
from dataclasses import asdict, dataclass, field, fields, replace
from pathlib import Path
from typing import Any

from .documents import Document, load_all
from .learned import Learned
from .result import Result, drawing_of, title_of
from .rules import BROKEN
from .stages import WHOLE
from .vocabulary import fold

#: The documents that come with the extension.
SHIPPED = Path(__file__).parent / "belgeler"
#: How many audits are kept; the oldest go first.
KEPT_AUDITS = 40
#: How many of the drawings opened last are remembered by their openings.
OPENINGS = 200
#: What the name of a drawing without a file begins with.
UNSAVED = "yeni"


def read_json(path: Path) -> dict[str, Any]:
    """A file's object; empty when it is missing or broken: the audit goes on with what it was made with."""
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}
    return raw if isinstance(raw, dict) else {}


def write_json(path: Path, value: dict[str, Any]) -> None:
    """Writes the whole file or leaves the old one: KentOS may be closed in the middle."""
    path.parent.mkdir(parents=True, exist_ok=True)
    fresh = path.with_name(f"{path.name}.yeni")
    fresh.write_text(json.dumps(value, ensure_ascii=False, indent=1), encoding="utf-8")
    fresh.replace(path)


def known(kind: type, raw: dict[str, Any]) -> Any:
    """A dataclass from what was written, by an older or a newer version too: a key it does not have is left out."""
    names = {f.name for f in fields(kind)}
    return kind(**{k: v for k, v in raw.items() if k in names})


@dataclass
class Settings:
    """How the person audits; a button of the ribbon goes by these."""

    method: str = "once-kural"
    #: Ask the language model the clauses that bind and have no ready check as well.
    deep: bool = False
    scope: str = WHOLE.id
    #: The documents switched away from what they come with: used or not.
    switched: dict[str, bool] = field(default_factory=dict)
    #: A whole audit stops after the zoning stage when something is broken there.
    gate: bool = False


@dataclass
class About:
    """What the person typed about one drawing, for its audits and its reports."""

    #: The project's facts the person gave; they go before what the drawing writes.
    facts: dict[str, str] = field(default_factory=dict)
    #: What the drawing itself wrote when it was read last.
    read: dict[str, str] = field(default_factory=dict)
    #: The report's own fields where the person wrote other than the drawing says, and the folder they put it in.
    report: dict[str, str] = field(default_factory=dict)


@dataclass
class Kept:
    """An audit that was made, as the list shows it: named after its drawing and what was audited (:meth:`Store.place`)."""

    id: str
    subject: str
    title: str
    #: The drawing's file now, whatever it was called when it was audited.
    drawing: str
    date: str
    broken: int = 0

    @property
    def of(self) -> str:
        """The drawing's name among the kept things."""
        return self.id.partition("-")[0]


class Store:
    def __init__(self, root: Path) -> None:
        self.root = root
        self.settings: Settings = known(Settings, read_json(root / "ayarlar.json"))
        self._open: tuple[Any, str, str] | None = None

    def save_settings(self) -> None:
        write_json(self.root / "ayarlar.json", asdict(self.settings))

    # ---------------------------------------------------------------- documents
    @property
    def own_documents(self) -> Path:
        return self.root / "belgeler"

    def documents(self) -> list[Document]:
        """Every document there is, the one that goes first before the others."""
        return load_all(SHIPPED, self.own_documents)

    def is_own(self, document: Document) -> bool:
        return document.folder is not None and document.folder.parent == self.own_documents

    def binds_here(self, document: Document) -> bool:
        """Whether a document is used without being switched on: a municipality's own only in that municipality."""
        return fold(document.place) in fold(str(read_json(self.root / "kurum.json").get("name", "")))

    def uses(self, document: Document) -> bool:
        return self.settings.switched.get(document.id, self.binds_here(document))

    def used(self) -> list[Document]:
        return [d for d in self.documents() if self.uses(d)]

    def switch(self, document: Document, use: bool) -> None:
        if use == self.binds_here(document):
            self.settings.switched.pop(document.id, None)
        else:
            self.settings.switched[document.id] = use
        self.save_settings()

    def remove(self, document: Document) -> None:
        """Takes the person's own document away with what was learnt of it; never one that comes with the extension."""
        if not self.is_own(document) or document.folder is None:
            raise ValueError("Eklentiyle gelen belge silinmez; kullanılmasını kapatabilirsiniz.")
        shutil.rmtree(document.folder)
        self.settings.switched.pop(document.id, None)
        self.save_settings()
        learned = self.learned()
        if learned.forget(document.id):
            learned.save()

    def learned(self) -> Learned:
        return Learned(self.root / "ogrenilen.json")

    # ---------------------------------------------------------------- a drawing
    def key(self, doc: Any) -> str:
        """The name the drawing that is open has among the kept things; empty when none is open."""
        return self._opened(doc)[1] if doc is not None else ""

    def opening(self, doc: Any) -> str:
        """What a panel remembers of the drawing it was filled for: the same as long as that is open, saved under another
        name or not."""
        return self._opened(doc)[0] if doc is not None else ""

    def key_shown(self, opening: str) -> str:
        """The name of the drawing a panel was filled for."""
        return read_json(self.root / "acik.json").get(opening, opening)

    def _opened(self, doc: Any) -> tuple[str, str]:
        if self._open is None or self._open[0] is not doc:
            info = doc.info()
            key = key_of(info)
            if info.opening:
                self._follow(info, key)
            self._open = doc, info.opening or key, key
        return self._open[1:]

    def _follow(self, info: Any, key: str) -> None:
        """A drawing saved since it was looked at last, for the first time or as another file, takes what is kept with
        it."""
        file = self.root / "acik.json"
        seen = read_json(file)
        before = seen.pop(info.opening, None)
        if before == key:
            return
        if before:
            self._carry(before, key, info)
        write_json(file, dict([*seen.items(), (info.opening, key)][-OPENINGS:]))

    def _carry(self, before: str, key: str, info: Any) -> None:
        """A drawing that had no file leaves nothing behind; one that had keeps its own beside the new file's. What was
        kept for a file written over goes with that file. Stopped in the middle it is done again."""
        moved, title, drawing = before.startswith(UNSAVED), title_of(info), drawing_of(info)
        there = [k for k in self.audits() if k.of != key]
        listed = []
        for old in there:
            if old.of == before and (self._audits / old.id).is_dir():
                new = replace(old, id=key + old.id.removeprefix(before), title=title, drawing=drawing)
                shutil.rmtree(self._audits / new.id, ignore_errors=True)
                shutil.copytree(self._audits / old.id, self._audits / new.id)
                if moved and (result := Result.load(self._audits / new.id)):
                    # It was audited as a drawing without a name: this is what it is called.
                    result.title, result.named, result.drawing = title, "", drawing
                    result.save(self._audits / new.id)
                listed.append(new)
            if old.of != before or not moved:
                listed.append(old)
        if self._about(before).is_file():
            shutil.copyfile(self._about(before), self._about(key))
        else:
            self._about(key).unlink(missing_ok=True)
        self._list(listed)
        if moved:
            self._about(before).unlink(missing_ok=True)

    def _about(self, key: str) -> Path:
        return self.root / "projeler" / f"{key}.json"

    def about(self, key: str) -> About:
        return known(About, read_json(self._about(key)))

    def save_about(self, key: str, about: About) -> None:
        write_json(self._about(key), asdict(about))

    # ---------------------------------------------------------------- audits
    @property
    def _audits(self) -> Path:
        return self.root / "denetimler"

    def audits(self) -> list[Kept]:
        """The audits kept, the newest first."""
        return [known(Kept, raw) for raw in read_json(self._audits / "liste.json").get("audits", [])]

    def _list(self, audits: list[Kept]) -> None:
        """Writes the list, the newest of them; the folder of one that is on it no more goes."""
        every = {k.id for k in [*self.audits(), *audits]}
        audits = audits[:KEPT_AUDITS]
        write_json(self._audits / "liste.json", {"audits": [asdict(k) for k in audits]})
        for id in every - {k.id for k in audits}:
            shutil.rmtree(self._audits / id, ignore_errors=True)

    def audits_of(self, key: str) -> list[Kept]:
        """The audits of a drawing; every one there is when no drawing is open."""
        return [k for k in self.audits() if not key or k.of == key]

    def audit(self, key: str, id: Any) -> Kept | None:
        """The audit a panel shows as ``id``: the same one when its drawing was saved as another file since."""
        named = str(id or "")
        return next((k for k in self.audits_of(key) if k.id == (f"{key}-{named.partition('-')[2]}" if key else named)), None)

    def place(self, key: str, scope: str) -> str:
        """An audit's name among the kept ones: one for each drawing and each thing audited in it."""
        return f"{key}-{slug(scope)}"

    def result(self, id: str | None) -> Result | None:
        """A kept audit by its name; none when it is gone."""
        return Result.load(self._audits / id) if id and any(k.id == id for k in self.audits()) else None

    def fresh(self, id: str) -> Path:
        """An empty folder the audit ``id`` is made in; :meth:`keep` puts it in the old one's place."""
        folder = self._audits / f"{id}.yeni"
        shutil.rmtree(folder, ignore_errors=True)
        folder.mkdir(parents=True)
        return folder

    def keep(self, id: str, result: Result) -> Result:
        """The audit just made, in its place: what an audit stopped in the middle leaves never is."""
        made, home = Path(result.folder), self._audits / id
        shutil.rmtree(home, ignore_errors=True)
        made.rename(home)
        result.folder = str(home)
        self.note(id, result)
        return result

    def note(self, id: str, result: Result) -> None:
        """Writes the audit and its line in the list."""
        result.save(self._audits / id)
        mine = Kept(id, result.subject, result.title, result.drawing, result.date, len(result.of(BROKEN)))
        self._list([mine, *(k for k in self.audits() if k.id != id)])


def key_of(info: Any) -> str:
    """A drawing by its file, so that opened again it has the same audits; one without a file by its opening."""
    if info.file:
        return _digest(str(info.file))
    return UNSAVED + _digest(info.opening or info.name or "")


def _digest(text: str) -> str:
    return hashlib.sha256(text.encode()).hexdigest()[:12]


def slug(text: str) -> str:
    """“konu:kat yüksekliği” → “konu-kat-yuksekligi”."""
    return "-".join("".join(c if c.isalnum() else " " for c in fold(text)).split())
