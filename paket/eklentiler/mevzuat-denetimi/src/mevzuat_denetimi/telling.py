"""How a command says why it did nothing: in its panel and in KentOS's own message, as words and not as a failure."""

from __future__ import annotations

from typing import Any

from kentos import ext

from .conduct import NothingToAudit
from .store import Store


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
