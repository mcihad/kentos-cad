"""Checks fixtures/services/v1/rules.json with tools/kcad/kcad.py's own copy of the rules (docs/adr/0208 §2): the KCAD
reader written from the specification refuses exactly the cases the contract gives words for. The words themselves are
the contract's; this checks the verdicts.

    python3 scripts/fixtures/service_rules_cases.py --check
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "tools/kcad"))
import kcad  # noqa: E402


def main():
    cases = json.loads((ROOT / "fixtures/services/v1/rules.json").read_text(encoding="utf-8"))
    wrong = []
    for group, problem in (("services", kcad.service_problem), ("feeds", kcad.feed_problem), ("connections", kcad.connections_problem)):
        for c in cases[group]:
            refused = problem(c["value"]) is not None
            if refused != (c["problem"] is not None):
                wrong.append(f"{group}/{c['name']}: okuyucu {'reddediyor' if refused else 'kabul ediyor'}")
    if wrong:
        print("\n".join(wrong))
        return 1
    n = sum(len(cases[g]) for g in ("services", "feeds", "connections"))
    print(f"Servis kuralları tutarlı: {n} durum, okuyucu sözleşmeyle aynı karar veriyor.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
