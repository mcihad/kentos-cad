"""What the extension keeps on this computer, in the folder KentOS gives it: how the person audits, their own
documents, what was learnt, what they typed about each drawing, and the audits made with their pictures."""

from __future__ import annotations

import hashlib
import json
import shutil
from dataclasses import asdict, dataclass, field, fields
from pathlib import Path
from typing import Any

from .documents import Document, load_all
from .learned import Learned
from .result import Result
from .rules import BROKEN
from .stages import WHOLE
from .vocabulary import fold

#: The documents that come with the extension.
SHIPPED = Path(__file__).parent / "belgeler"
#: How many audits are kept; the oldest go first.
KEPT_AUDITS = 40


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
    """An audit that was made, as the list shows it."""

    id: str
    subject: str
    title: str
    drawing: str
    date: str
    broken: int = 0


class Store:
    def __init__(self, root: Path) -> None:
        self.root = root
        self.settings: Settings = known(Settings, read_json(root / "ayarlar.json"))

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
    def about(self, doc: Any) -> About:
        return known(About, read_json(self.root / "projeler" / f"{drawing_key(doc)}.json"))

    def save_about(self, doc: Any, about: About) -> None:
        write_json(self.root / "projeler" / f"{drawing_key(doc)}.json", asdict(about))

    # ---------------------------------------------------------------- audits
    @property
    def _audits(self) -> Path:
        return self.root / "denetimler"

    def audits(self) -> list[Kept]:
        """The audits kept, the newest first."""
        return [known(Kept, raw) for raw in read_json(self._audits / "liste.json").get("audits", [])]

    def audits_of(self, doc: Any) -> list[Kept]:
        """The audits of the drawing that is open; all of them when none is."""
        key = drawing_key(doc) if doc is not None else ""
        return [k for k in self.audits() if k.id.startswith(key)]

    def place(self, doc: Any, scope: str) -> str:
        """An audit's name among the kept ones: one for each drawing and each thing audited in it."""
        return f"{drawing_key(doc)}-{slug(scope)}"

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
        others = [k for k in self.audits() if k.id != id]
        for old in others[KEPT_AUDITS - 1 :]:
            shutil.rmtree(self._audits / old.id, ignore_errors=True)
        write_json(self._audits / "liste.json", {"audits": [asdict(k) for k in [mine, *others[: KEPT_AUDITS - 1]]]})


def drawing_key(doc: Any) -> str:
    """A drawing by its file: the same one opened again has the same audits."""
    return hashlib.sha256(str(doc.path or doc.name or "").encode()).hexdigest()[:12]


def slug(text: str) -> str:
    """“konu:kat yüksekliği” → “konu-kat-yuksekligi”."""
    return "-".join("".join(c if c.isalnum() else " " for c in fold(text)).split())
