"""Writes the shared cases of CSS's hsl() colours (plan/bakim.md BK-52, docs/adr/9401 §15): fixtures/style/v1/css-colour.json.

Each case is a colour text and its colour as `#rrggbb`. The colour is CSS Color 4's HSL to RGB (§7.1):
k = (n + h/30) mod 12, a = s · min(l, 1 − l), f(n) = l − a · max(−1, min(k − 3, 9 − k, 1)), red f(0), green f(8),
blue f(4); each channel times 255 rounded half up. Computed here in exact fractions from the decimals as written,
without KentOS code: a channel that falls on a half is a half, whatever a floating-point product says. The style
reader (kentos-services) and the MapLibre reader run them.

    python3 scripts/fixtures/css_colour_cases.py           # writes the file
    python3 scripts/fixtures/css_colour_cases.py --check   # compares it with the one on disk
"""
import json
import sys
from fractions import Fraction as F
from math import floor
from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "fixtures/style/v1/css-colour.json"


def hsl(h, s, l):
    h = F(h) % 360
    s = min(max(F(s) / 100, F(0)), F(1))
    l = min(max(F(l) / 100, F(0)), F(1))
    a = s * min(l, 1 - l)

    def f(n):
        k = (n + h / 30) % 12
        v = l - a * max(F(-1), min(k - 3, 9 - k, F(1)))
        return floor(min(max(v, F(0)), F(1)) * 255 + F(1, 2))

    return "#%02x%02x%02x" % (f(0), f(8), f(4))


def cases():
    out = []
    for h in [str(x) for x in range(-360, 721, 45)] + ["-357.5", "6", "12.25", "359.999999", "1080.5"]:
        for s in [str(x) for x in range(0, 101, 10)] + ["50.5", "33.333333"]:
            for l in [str(x) for x in range(0, 101, 10)] + ["20", "25", "62.5"]:
                out.append({"text": f"hsl({h}, {s}%, {l}%)", "hex": hsl(h, s, l)})
    # The other spellings: degrees, spaces and a slash, hsla.
    out.append({"text": "hsla(6deg 50% 50% / 40%)", "hex": hsl("6", "50", "50"), "alpha": 0.4})
    out.append({"text": "hsl(0 50% 20%)", "hex": hsl("0", "50", "20")})
    return out


def main():
    data = {
        "source": "CSS Color Module Level 4 §7.1 (HSL to RGB), in exact fractions; scripts/fixtures/css_colour_cases.py",
        "rounding": "each channel times 255, a half up",
        "cases": cases(),
    }
    # One case a line: the file stays readable and its differences small.
    head = {k: v for k, v in data.items() if k != "cases"}
    text = json.dumps(head, ensure_ascii=False)[:-1] + ', "cases": [\n'
    text += ",\n".join(json.dumps(c, ensure_ascii=False) for c in data["cases"]) + "\n]}\n"
    if "--check" in sys.argv:
        if OUT.read_text() != text:
            print(f"{OUT} differs from what the rule gives", file=sys.stderr)
            return 1
        print(f"{OUT}: {len(data['cases'])} cases, the same")
        return 0
    OUT.write_text(text)
    print(f"{OUT}: {len(data['cases'])} cases")
    return 0


if __name__ == "__main__":
    sys.exit(main())
