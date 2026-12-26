"""Cases of the drawing printed on one page without a sheet (docs/adr/9508), worked out here by hand's arithmetic in
decimals, not by KentOS: which way the paper lies, the scale a part fits at, and where a line of the drawing ends up
on the page. Written to fixtures/sheet/v1/model-plot.json; `--check` compares instead of writing.

The rule: the part printed stands in the middle of the paper less its margin; at `scale` 1/n a metre is 1000/n mm;
without a scale n is the smallest at which the part's width and height both fit; without a side given the paper lies
the way n comes out smaller (upright when equal).
"""

import json
import sys
from decimal import Decimal as D
from decimal import getcontext
from pathlib import Path

getcontext().prec = 40
OUT = Path(__file__).resolve().parents[2] / "fixtures/sheet/v1/model-plot.json"
# ISO 216, portrait, millimetres.
PAPER = {
    "a0": (841, 1189),
    "a1": (594, 841),
    "a2": (420, 594),
    "a3": (297, 420),
    "a4": (210, 297),
    "a5": (148, 210),
    "b1": (707, 1000),
    "b3": (353, 500),
}


def case(name, line, plot):
    """`line` is the drawing's one object: [x1, y1, x2, y2] metres."""
    x1, y1, x2, y2 = (D(str(v)) for v in line)
    if "window" in plot:
        w = plot["window"]
        xs = sorted(D(str(w[k]["x"])) for k in "ab")
        ys = sorted(D(str(w[k]["y"])) for k in "ab")
    else:
        xs, ys = sorted([x1, x2]), sorted([y1, y2])
    width = max(xs[1] - xs[0], D("0.001"))
    height = max(ys[1] - ys[0], D("0.001"))
    margin = D(str(plot.get("margin", 10)))
    short, long = PAPER[plot.get("paper", "a4")]

    def fit(page):
        return max(width * 1000 / (page[0] - 2 * margin), height * 1000 / (page[1] - 2 * margin))

    upright, side = (D(short), D(long)), (D(long), D(short))
    landscape = plot.get("landscape", fit(side) < fit(upright))
    page = side if landscape else upright
    scale = D(str(plot["scale"])) if "scale" in plot else fit(page)
    cx, cy = (xs[0] + xs[1]) / 2, (ys[0] + ys[1]) / 2

    def at(x, y):
        return [float(page[0] / 2 + (x - cx) * 1000 / scale), float(page[1] / 2 + (y - cy) * 1000 / scale)]

    return {
        "name": name,
        "line": line,
        "plot": plot,
        "expected": {
            "landscape": landscape,
            "scale": float(scale),
            "fits": fit(page) <= scale,
            "page": [float(page[0]), float(page[1])],
            "segment": at(x1, y1) + at(x2, y2),
        },
    }


def window(ax, ay, bx, by):
    return {"a": {"x": ax, "y": ay}, "b": {"x": bx, "y": by}}


CASES = [
    case("the whole drawing on A4, as large as it fits", [0, 0, 10, 8], {}),
    case("a tall drawing keeps the paper upright", [0, 0, 8, 10], {}),
    case("a wide drawing kept upright on purpose", [0, 0, 10, 8], {"landscape": False}),
    case("a tall drawing laid on its side on purpose", [0, 0, 3, 9], {"landscape": True}),
    case("a scale of its own", [2, 3, 7, 5], {"scale": 100}),
    case("the same on A3", [2, 3, 7, 5], {"scale": 50, "paper": "a3"}),
    case("on A0 at 1/20", [2, 3, 7, 5], {"scale": 20, "paper": "a0"}),
    case("on A1", [-4, -3, 6, 9], {"paper": "a1"}),
    case("on A2, side given", [-4, -3, 6, 9], {"paper": "a2", "landscape": True}),
    case("on A5", [1, 1, 2, 3], {"paper": "a5"}),
    case("on B1", [1, 1, 20, 9], {"paper": "b1"}),
    case("on B3 at a scale between the standard ones", [1, 1, 20, 9], {"paper": "b3", "scale": 62.5}),
    case("a wider margin", [0, 0, 10, 8], {"margin": 25}),
    case("no margin", [0, 0, 10, 8], {"margin": 0}),
    case("a window around the line", [2, 2, 4, 3], {"window": window(0, 0, 10, 6)}),
    case("a window by its other corners", [2, 2, 4, 3], {"window": window(10, 0, 0, 6)}),
    case("a window at a scale", [2, 2, 4, 3], {"window": window(1, 1, 6, 5), "scale": 50}),
    case("a window at a scale, black", [2, 2, 4, 3], {"window": window(1, 1, 6, 5), "scale": 50, "monochrome": True}),
    case("far from the origin", [456780.25, 4412340.5, 456790.25, 4412346.5], {"scale": 100}),
    case("far from the origin, fitted", [456780.25, 4412340.5, 456790.25, 4412346.5], {}),
    case("one horizontal line", [0, 5, 12, 5], {}),
    case("one vertical line", [3, 0, 3, 7], {}),
    case("enlarged ten times", [0, 0, 0.012, 0.009], {"scale": 0.1}),
    case("a scale too large for the paper is said", [0, 0, 10, 0.05], {"scale": 20}),
]

# A part larger than the paper is cut at the page's printable area.
for c in CASES:
    if not c["expected"]["fits"]:
        c["expected"].pop("segment")


def main():
    text = json.dumps({"format": "kentos.model-plot-cases/1", "cases": CASES}, ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv:
        if OUT.read_text(encoding="utf-8") != text:
            sys.exit(f"{OUT} is not what this script writes; run it without --check")
        return
    OUT.write_text(text, encoding="utf-8")


main()
