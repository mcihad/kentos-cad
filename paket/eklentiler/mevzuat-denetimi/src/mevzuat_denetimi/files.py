"""The files the extension keeps for itself: read as far as they can be, written whole or not at all."""

from __future__ import annotations

import json
from dataclasses import fields
from pathlib import Path
from typing import Any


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
