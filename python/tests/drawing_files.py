"""The tests' drawings as the files KentOS opens, and what a saved file holds (docs/adr/9502). A sample kept as a KentOS
document (fixtures/**/*.kcad, a project's JSON) or a document in memory is written as the DXF or DWG a user has. What a
saved DXF holds is taken out of it (scripts/fixtures/dxf_document.py) and read (tools/kcad/kcad.py) without KentOS code; a
DWG is opened first."""

from __future__ import annotations

import sys
from pathlib import Path
from typing import Any

import kentos.cad as cad

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/kcad"))
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import dxf_document  # noqa: E402  (the independent readers)
import kcad  # noqa: E402


def write_drawing(path: Path, document: bytes) -> Path:
    """`document` (a sample's bytes, or `Document.to_bytes()`) written to `path` as the DXF or DWG its name says."""
    cad.Document.from_bytes(document).save(path)
    return path


def kept_bytes(path: Path) -> bytes:
    """The document the drawing file at `path` keeps, as bytes."""
    if path.suffix == ".dwg":
        return cad.Document.open(path).to_bytes()
    return dxf_document.document(path.read_bytes())


def read_file(path: Path) -> tuple[dict[str, Any], dict[str, Any]]:
    """The header and the content of the document the drawing file at `path` keeps, by the independent reader."""
    return kcad.read(kept_bytes(path))
