"""The shared cases' source drawings as a user has them (docs/adr/9502): the generators write each source as a KentOS
document (`<name>.kcad`) with the independent encoder; `ornek_dxf` (crates/native/headless/examples) writes the DXF
that keeps it beside it. The cases name and digest the DXF.
"""

from __future__ import annotations

import hashlib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def _pairs() -> list[tuple[bytes, bytes]]:
    pairs = []
    for source in sorted((ROOT / "fixtures").rglob("*.kcad")):
        made = source.with_suffix(".dxf")
        if made.exists():
            pairs.append((source.read_bytes(), made.read_bytes()))
    return pairs


def as_dxf(text: str) -> str:
    """The cases' `text` with every source drawing named, digested and measured as its DXF."""
    text = text.replace("/klasör/ad.kcad", "/klasör/ad.dwg")
    # A broken document stays itself: a file that is no drawing.
    text = re.sub(r"(kcad/v2/broken/[\w-]+)\.kcad|\.kcad", lambda m: m[0] if m[1] else ".dxf", text)
    for old, new in _pairs():
        digest = hashlib.sha256(old).hexdigest()
        made = hashlib.sha256(new).hexdigest()
        # A file's size stands beside its digest.
        text = re.sub(rf'("{digest}",\s*"bytes": ){len(old)}\b', rf"\g<1>{len(new)}", text)
        text = re.sub(rf'("bytes": ){len(old)}(,\s*"(?:sha256|digest)": "{digest}")', rf"\g<1>{len(new)}\g<2>", text)
        text = text.replace(digest, made)
    return text
