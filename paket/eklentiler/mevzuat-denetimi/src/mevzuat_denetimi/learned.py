"""What the language model worked out of a clause is kept: which measures it limits, and how, for a project of this
kind. The next project alike is audited by it without a question, at no cost."""

from __future__ import annotations

import datetime
import hashlib
import json
import re
from collections.abc import Sequence
from pathlib import Path
from typing import Any

from .documents import Clause
from .project import MEASURES, Project
from .rules import Condition, names_of
from .vocabulary import fold

#: Raised when the questions change so much that what was learnt by the older ones is to be asked again.
VERSION = 1

_WORDS = {w: n for n, w in enumerate(("sifir", "bir", "iki", "uc", "dort", "bes", "alti", "yedi", "sekiz", "dokuz", "on"))} | {"yirmi": 20, "otuz": 30}
#: The project's own sizes: any of them may decide whether a clause holds.
_SIZES = tuple(m.name for m in MEASURES.values() if m.kind == "proje")
_KINDS = ("Kullanım", "Yapı nizamı", "Ön bahçe", "Yan bahçe", "Arka bahçe", "TAKS", "KAKS", "Kat adedi", "Yençok")


def signature(project: Project, clause: Clause, measures: Sequence[str], exact: bool = False) -> str:
    """The same for two projects a clause cannot tell apart: their use, what is measured in them, and each of their
    sizes on the same side of every number the clause writes (“10 kat ve üzeri”, “20’den fazla”). ``exact``: only for
    one with the same sizes, where a limit was worked out from them."""
    words = fold(clause.plain)
    numbers = sorted({float(n.replace(",", ".")) for n in re.findall(r"\d+(?:[.,]\d+)?", clause.plain)} | {float(_WORDS[w]) for w in re.findall(r"[a-z]+", words) if w in _WORDS})
    names = names_of(project)
    said = [str(VERSION), clause.digest]
    for size in _SIZES:
        value = names.get(size)
        said.append(size + ("" if value is None else f"={value:g}" if exact else "".join("<" if value < n else "=" if value == n else ">" for n in numbers)))
    said += [f"{k}={fold(project.facts.get(k, ''))}" for k in _KINDS]
    said += sorted({f"{m}:{i.role}" for m in measures for i in project.having(m)})
    return hashlib.sha256("|".join(said).encode()).hexdigest()[:24]


class Learned:
    """The kept readings, in one file of the extension's own folder."""

    def __init__(self, path: Path) -> None:
        self.path = path
        self.entries: dict[str, dict[str, Any]] = {}
        #: What the coded checks asked, by the check's name: “mobilya” → “MM-TEFR-GENEL”.
        self.words: dict[str, dict[str, str]] = {}
        try:
            raw = json.loads(path.read_text(encoding="utf-8"))
            self.entries, self.words = raw["entries"], raw.get("words", {})
        except (OSError, ValueError, KeyError):
            pass

    def get(self, key: str) -> dict[str, Any] | None:
        return self.entries.get(key)

    def keep(self, key: str, document: str, clause: Clause, state: str, conditions: list[Condition], words: dict[str, Any], model: str) -> None:
        self.entries[key] = {
            "document": document,
            "clause": clause.id,
            "state": state,
            "conditions": [c.raw() for c in conditions],
            **{k: v for k, v in words.items() if v},
            "model": model,
            "date": datetime.date.today().isoformat(),
        }

    def forget(self, document: str | None = None, clause: str | None = None) -> int:
        """Forgets a clause's readings, a document's, or all of them; how many they were."""
        gone = [k for k, e in self.entries.items() if document in (None, e.get("document")) and clause in (None, e.get("clause"))]
        for k in gone:
            del self.entries[k]
        return len(gone)

    def save(self) -> None:
        self.path.parent.mkdir(parents=True, exist_ok=True)
        fresh = self.path.with_suffix(".yeni")
        fresh.write_text(json.dumps({"version": VERSION, "entries": self.entries, "words": self.words}, ensure_ascii=False, indent=1), encoding="utf-8")
        fresh.replace(self.path)
