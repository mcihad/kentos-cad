#!/usr/bin/env python3
"""The .kcad document schema stopped at 257 (docs/adr/9404, plan/bakim.md BK-60): a new field of the shared document
comes as a named required extension (spec §3.6.1), a module's new data with its module version (§6.1). This guard
fails when a reader or the independent tool names a newer schema.

    python3 scripts/dev/kcad_frozen.py
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FROZEN = 257
PLACES = {
    "crates/shared/kcad/src/schemas.rs": r"pub const (SCHEMA_\w+): u32 = (\d+);",
    "tools/kcad/kcad.py": r"^(SCHEMA_\w+) = (\d+)$",
}


def main() -> int:
    wrong = []
    for path, pattern in PLACES.items():
        text = (ROOT / path).read_text(encoding="utf-8")
        for name, number in re.findall(pattern, text, re.M):
            if int(number) > FROZEN:
                wrong.append(f"{path}: {name} = {number}")
    if wrong:
        print(f".kcad belge şeması {FROZEN}'de dondu (ADR 9404); yeni şema yazılmaz:", file=sys.stderr)
        for w in wrong:
            print(f"  {w}", file=sys.stderr)
        print("Paylaşılan belgenin yeni alanı adlı zorunlu uzantıyla (belirtim §3.6.1), bir modülün yeni verisi kendi "
              "modül sürümüyle (§6.1) gelir.", file=sys.stderr)
        return 1
    print(f".kcad belge şeması {FROZEN}'de: yeni şema yok.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
