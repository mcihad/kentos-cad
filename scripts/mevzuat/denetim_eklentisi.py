#!/usr/bin/env python3
"""The files of the audit extension that are made from others (paket/eklentiler/mevzuat-denetimi, docs/adr/9522):

- the clauses of the digital project regulation's EK-2, EK-3 and EK-4 from mevzuat/bim, and the tables' codes with
  their names from KentOS's rule catalog (crates/shared/digital-project/data/temel-2026.json);
- the manifest, the ribbon's tab, the panels and the buttons' commands from the stages it audits (denetim_arayuzu.py).

These files are never edited by hand.

    python3 scripts/mevzuat/denetim_eklentisi.py          # writes them
    python3 scripts/mevzuat/denetim_eklentisi.py --check  # fails when a file is not what the sources give
"""

import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import denetim_arayuzu  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / "crates" / "shared" / "digital-project" / "data" / "temel-2026.json"
SOURCES = ROOT / "mevzuat" / "bim"
OUT = ROOT / "paket" / "eklentiler" / "mevzuat-denetimi" / "src" / "mevzuat_denetimi"
ANNEXES = {"dijital-ek2": "ek-2-dosya-isimlendirme.md", "dijital-ek3": "ek-3-mahal-isimlendirme.md", "dijital-ek4": "ek-4-cad-cizim-hazirlama.md"}
#: Which table a discipline's second field comes from (EK-4 4.14–4.16): items, sub-disciplines, or landscape's both.
TEMPLATES = {"oge": ["MM", "IM", "HR", "ZE"], "alt": ["ST", "MK", "EE", "AL"], "peyzaj": ["PY"]}


def clauses(text: str) -> str:
    """The numbered clauses alone, one to a line; the tables are in the codes, the page marks are the scan's."""
    text = re.sub(r"<!--.*?-->|\n\*\[PDF sayfa \d+\]\*\n|\n\*\(Tablo .*?\)\*\n", "\n", text, flags=re.DOTALL)
    out: list[str] = []
    for line in (" ".join(raw.split()) for raw in text.split("\n")):
        if line.startswith("## "):
            break
        if not line or line.startswith(("#", "|", "\\*", "!")):
            continue
        head = re.match(r"\*\*(\d+(?:\.\d+)+)\s*[.\-]*\*\*\s*", line)
        if head:
            out.append(f"{head[1]}- {line[head.end():]}")
        elif out:
            # A clause that goes on over the page.
            out[-1] += " " + line
    return "\n".join(re.sub(r"\\([_*])", r"\1", line) for line in out) + "\n"


def codes(catalog: dict) -> dict:
    lists: dict[str, dict[str, str]] = {}
    for c in catalog["codes"]:
        lists.setdefault(c["list"], {})[c["code"]] = c["name"]
    fonts = re.findall(r'"([^"]+)"', next(c for c in catalog["clauses"] if c["id"] == "M4.21.2")["text"])
    fields = next(t for t in catalog["templates"] if t["id"] == "T2.1")["fields"]
    return {
        "from": "crates/shared/digital-project/data/temel-2026.json",
        "disciplines": lists["discipline"],
        "templates": {d: t for t, ds in TEMPLATES.items() for d in ds},
        "items": {k.split(":")[1]: v for k, v in sorted(lists.items()) if k.startswith("item:")},
        "subdisciplines": {k.split(":")[1]: v for k, v in sorted(lists.items()) if k.startswith("subdiscipline:")},
        "rooms": lists["room"],
        "storeys": lists["storey"],
        "fonts": fonts,
        "file": {
            "fields": [[f["name"], int(f["length"]), f["kind"]] for f in fields],
            "kinds": lists["fileKind"],
            "types": lists["fileType"],
        },
    }


def files() -> dict[Path, str]:
    out = {OUT / "belgeler" / name / "metin.txt": clauses((SOURCES / source).read_text(encoding="utf-8")) for name, source in ANNEXES.items()}
    catalog = json.loads(CATALOG.read_text(encoding="utf-8"))
    out[OUT / "veri" / "ek-kodlari.json"] = json.dumps(codes(catalog), ensure_ascii=False, indent=1) + "\n"
    return out | denetim_arayuzu.files()


def main() -> None:
    stale = []
    for path, text in files().items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                stale.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
            print(f"wrote {path.relative_to(ROOT)}")
    if stale:
        sys.exit(f"{', '.join(stale)}: not what the sources give; run python3 scripts/mevzuat/denetim_eklentisi.py")


if __name__ == "__main__":
    main()
