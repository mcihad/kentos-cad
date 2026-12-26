#!/usr/bin/env python3
"""A paper layout whose viewports freeze layers and draw them otherwise (docs/adr/9507 §8), written by ezdxf, not by
KentOS: `fixtures/exchange/v1/viewport-layers.dxf` and what each viewport says of each layer, `viewport-layers.json`.

    .run/fixtures-py/bin/python scripts/fixtures/viewport_layers_dxf.py [--check]

The test is `crates/native/headless/tests/headless/viewport_layers.rs`: the drawing opened, saved again as DXF and as
DWG and opened from the files' own records.
"""
import io
import json
import os
import sys
from pathlib import Path

import ezdxf
from ezdxf import units

ROOT = Path(__file__).resolve().parents[2]
DXF = ROOT / "fixtures" / "exchange" / "v1" / "viewport-layers.dxf"
EXPECTED = ROOT / "fixtures" / "exchange" / "v1" / "viewport-layers.json"
LAYERS = ["A-WALL", "A-DOOR", "A-NOTE", "A-GRID", "A-FURN"]
# Viewport by viewport: layer → what it draws there. `transparency` in percent, `lineWeight` in micrometres.
VIEWPORTS = [
    {"A-FURN": {"frozen": True}, "A-NOTE": {"frozen": True}},
    {"A-WALL": {"color": "aci:8"}, "A-DOOR": {"color": "#1E90FF", "lineWeight": 500},
     "A-GRID": {"linePattern": "DASHDOT"}, "A-FURN": {"transparency": 60}},
    {"A-WALL": {"frozen": True, "color": "aci:3", "lineWeight": 130, "transparency": 30}},
    {},
]


def build():
    ezdxf.options.write_fixed_meta_data_for_testing = True
    doc = ezdxf.new("R2018")
    doc.units = units.M
    doc.linetypes.add("DASHDOT", [6.0, 4.0, -1.0, 0.0, -1.0], description="__ . __")
    for i, name in enumerate(LAYERS):
        doc.layers.add(name, color=i + 1, lineweight=25)
        doc.modelspace().add_line((0, i), (10, i), dxfattribs={"layer": name})
    # The number the test changes, as another program would.
    doc.modelspace().add_point((12.25, 3.5), dxfattribs={"layer": "A-WALL"})
    paper = doc.paperspace("Layout1")
    paper.page_setup(size=(420, 297), margins=(0, 0, 0, 0), units="mm")
    for i, looks in enumerate(VIEWPORTS):
        view = paper.add_viewport(center=(60 + 100 * i, 100), size=(90, 80), view_center_point=(5, 2), view_height=8)
        view.frozen_layers = [name for name in LAYERS if looks.get(name, {}).get("frozen")]
        for name, look in looks.items():
            overrides = doc.layers.get(name).get_vp_overrides()
            handle = view.dxf.handle
            color = look.get("color")
            if color and color.startswith("aci:"):
                overrides.set_color(handle, int(color[4:]))
            elif color:
                overrides.set_rgb(handle, tuple(int(color[k:k + 2], 16) for k in (1, 3, 5)))
            # The file defines the type itself, so its own pattern is what is read, as a layer's is.
            if "linePattern" in look:
                overrides.set_linetype(handle, look["linePattern"])
            if "lineWeight" in look:
                overrides.set_lineweight(handle, look["lineWeight"] // 10)
            if "transparency" in look:
                overrides.set_transparency(handle, look["transparency"] / 100)
            overrides.commit()
    assert not doc.audit().errors
    text = io.StringIO()
    doc.write(text)
    return text.getvalue(), json.dumps({"layers": LAYERS, "viewports": VIEWPORTS}, ensure_ascii=False, indent=1) + "\n"


def main():
    dxf, expected = build()
    if "--check" in sys.argv:
        same = DXF.read_text("utf-8") == dxf and EXPECTED.read_text("utf-8") == expected
        print("viewport-layers:", "same" if same else "DIFFERS")
        sys.exit(0 if same else 1)
    DXF.write_text(dxf, "utf-8", newline="\n")
    EXPECTED.write_text(expected, "utf-8")
    print("wrote", DXF.relative_to(ROOT), EXPECTED.relative_to(ROOT))


if __name__ == "__main__":
    # ezdxf walks sets of names: their order, and the handles with it, is the same only with a fixed seed.
    if os.environ.get("PYTHONHASHSEED") != "0":
        os.execve(sys.executable, [sys.executable, *sys.argv], {**os.environ, "PYTHONHASHSEED": "0"})
    main()
