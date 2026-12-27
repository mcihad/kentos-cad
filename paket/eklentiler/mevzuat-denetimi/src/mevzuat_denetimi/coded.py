"""The checks no condition can tell, written in Python and known by a name: a document's ``denetimler.json`` says
``"code": "katman-adi"`` for a clause and the check of that name judges it. What it finds is told in words, in columns
of its own."""

from __future__ import annotations

from collections.abc import Callable, Sequence
from dataclasses import dataclass, field
from typing import Any

from .project import Item, Project
from .rules import Condition, Outcome


#: The column that holds a place's number on the pictures; a check leaves its cell empty.
MARK = "İşaret"


@dataclass
class Found:
    """What a check came to: its places, and the whole of it in a sentence."""

    outcomes: list[Outcome] = field(default_factory=list)
    reason: str = ""


@dataclass(frozen=True)
class Check:
    id: str
    title: str
    judge: Callable[[Project], Found]
    #: The columns its places are told in, with their shares of the width; none: the usual ones.
    heads: tuple[str, ...] = ()
    widths: tuple[float, ...] = ()
    #: One question it may put to the language model before it judges; what it hears is kept in the dictionary it is
    #: given, so that it is asked once.
    ask: Callable[[Any, Project, dict[str, str]], None] | None = None


CHECKS: dict[str, Check] = {}


def check(
    id: str, title: str, heads: Sequence[str] = (), widths: Sequence[float] = (), ask: Callable[[Any, Project, dict[str, str]], None] | None = None
) -> Callable[[Callable[[Project], Found]], Callable[[Project], Found]]:
    """Puts a check among the known ones."""

    def put(judge: Callable[[Project], Found]) -> Callable[[Project], Found]:
        CHECKS[id] = Check(id, title, judge, tuple(heads), tuple(widths), ask)
        return judge

    return put


def place(state: str, title: str, item: Item | None = None, said: str = "", asked: str = "", note: str = "", cells: Sequence[str] = ()) -> Outcome:
    """One place a check speaks of."""
    return Outcome(state, Condition(title, []), item, note=note, said=said, asked=asked, cells=list(cells))
