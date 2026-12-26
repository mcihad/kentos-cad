"""The KentOS document a DXF keeps, taken out of the file without KentOS code (docs/adr/9501), for the independent
reader of the document itself (tools/kcad/kcad.py).

The file's root dictionary names a dictionary `KENTOS`; in it the record `BELGE` says the format, the size and the
number of the parts, and `BELGE_0001` … hold the bytes as hexadecimal 310 groups. Any difference is an error: a document
that is not whole is never given.
"""

from __future__ import annotations

from collections.abc import Iterator

FORMAT = "KENTOS.BELGE/1"


def _objects(data: bytes) -> Iterator[list[tuple[int, str]]]:
    """Each object of the file as its groups, the first one its kind (code 0)."""
    lines = data.decode("utf-8", "surrogateescape").split("\n")
    held: list[tuple[int, str]] = []
    for i in range(0, len(lines) - 1, 2):
        code, value = int(lines[i]), lines[i + 1].rstrip("\r")
        if code == 0 and held:
            yield held
            held = []
        held.append((code, value))
    if held:
        yield held


def document(data: bytes) -> bytes:
    """The document's bytes in the DXF `data`; ValueError when it keeps none or not a whole one."""
    dictionaries: dict[str, dict[str, str]] = {}
    records: dict[str, list[tuple[int, str]]] = {}
    for groups in _objects(data):
        kind = groups[0][1]
        if kind not in ("DICTIONARY", "XRECORD"):
            continue
        handle = next(v for c, v in groups if c == 5)
        if kind == "XRECORD":
            records[handle] = groups
            continue
        names = [v for c, v in groups if c == 3]
        targets = [v for c, v in groups if c in (350, 360)]
        dictionaries[handle] = dict(zip(names, targets))
    kept = [d["KENTOS"] for d in dictionaries.values() if "KENTOS" in d]
    if len(kept) != 1:
        raise ValueError(f"the file keeps {len(kept)} KentOS documents")
    entries = dictionaries[kept[0]]
    head = records[entries["BELGE"]]
    texts = [v for c, v in head if c == 1]
    if texts[0] != FORMAT:
        raise ValueError(f"the kept document is {texts[0]}")
    size, parts = (int(next(v for c, v in head if c == code)) for code in (90, 91))
    out = b"".join(bytes.fromhex(v) for i in range(parts) for c, v in records[entries[f"BELGE_{i + 1:04}"]] if c == 310)
    if len(out) != size:
        raise ValueError(f"the kept document is {len(out)} bytes of {size}")
    return out
