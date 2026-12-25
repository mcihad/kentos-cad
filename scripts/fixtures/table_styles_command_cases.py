"""Writes fixtures/table-styles/v1/looks.json: what a table's conditional rules give a cell (docs/adr/0413 §1: a field's
rules before the row's, the first that holds gives each of background, colour and bold), without KentOS code; the
contracts' test reads it.

    python3 scripts/fixtures/table_styles_command_cases.py           # writes the file
    python3 scripts/fixtures/table_styles_command_cases.py --check   # compares it with the one on disk
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LOOKS = ROOT / "fixtures/table-styles/v1/looks.json"

HASAR = {"condition": "Durum = 'kotu'", "background": "#FFE4E1", "color": "#B91C1C"}
YUKSEK = {"field": "Kat", "condition": "Kat > 5", "bold": True}
NOTLU = {"field": "Açıklama", "condition": "Açıklama <> ''", "color": "#1D4ED8"}


def look(styles, holds, field):
    """What the rules give `field`'s cell (none: the row's own), `holds[i]` whether rule i holds (§1)."""
    out = {"background": None, "color": None, "bold": False}
    order = [i for i, s in enumerate(styles) if field is not None and s.get("field") == field] + \
            [i for i, s in enumerate(styles) if "field" not in s]
    bold_given = False
    for i in order:
        if not holds[i]:
            continue
        s = styles[i]
        if out["background"] is None and "background" in s:
            out["background"] = s["background"]
        if out["color"] is None and "color" in s:
            out["color"] = s["color"]
        if not bold_given and s.get("bold"):
            out["bold"] = True
            bold_given = True
    return out


def looks():
    rules = [HASAR, YUKSEK, {"field": "Kat", "condition": "Kat > 9", "background": "#00FF00", "color": "#0000FF"}, NOTLU,
             {"condition": "Kat > 0", "background": "#EEEEEE", "bold": True}]
    out = []
    for holds in ([True] * 5, [False, True, True, False, True], [True, False, False, False, False], [False] * 5,
                  [False, False, True, True, False]):
        for field in (None, "Kat", "Açıklama", "Durum"):
            out.append({"holds": holds, "field": field, "want": look(rules, holds, field)})
    return {"format": "kentos.table-style-looks", "version": 1,
            "note": "Written by scripts/fixtures/table_styles_command_cases.py from docs/adr/0413 §1; do not edit by hand.",
            "styles": rules, "cases": out}


def main() -> int:
    outputs = {LOOKS: looks()}
    bad = 0
    for path, data in outputs.items():
        text = json.dumps(data, ensure_ascii=False, indent=2) + "\n"
        if "--check" in sys.argv[1:]:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(f"{path.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)", file=sys.stderr)
                bad = 1
            else:
                print(f"{path.relative_to(ROOT)} güncel")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
            print(f"{path.relative_to(ROOT)} yazıldı")
    return bad


if __name__ == "__main__":
    sys.exit(main())
