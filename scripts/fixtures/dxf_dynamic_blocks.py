#!/usr/bin/env python3
"""Dynamic blocks' copies and arrays of inserts (docs/adr/9518): a drawing ezdxf writes and where its blocks stand.

    .run/py/bin/python scripts/fixtures/dxf_dynamic_blocks.py            # writes fixtures/exchange/v1/dynamic-blocks.dxf, .json
    .run/py/bin/python scripts/fixtures/dxf_dynamic_blocks.py --check    # writes nothing; compares what they say

A dynamic block changed from its definition is placed as an anonymous copy (*U1) whose record names the definition
(AcDbBlockRepBTag). The drawing has two copies of KAPI (one with an attribute), a copy placed inside the named block
DAIRE, a copy nothing places, and MASA in an array of 3 columns and 2 rows turned 30 degrees, with an attribute. The
placements are worked out here: a column step turns with the array and is not scaled.
"""
import json
import math
import pathlib
import sys

import ezdxf

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/exchange/v1/dynamic-blocks.dxf"
WANT = OUT.with_suffix(".json")


def build():
    ezdxf.options.write_fixed_meta_data_for_testing = True
    doc = ezdxf.new("R2010")
    doc.units = ezdxf.units.M
    doc.appids.add("AcDbBlockRepBTag")
    model = doc.modelspace()
    door = doc.blocks.new("KAPI")
    door.add_line((0, 0), (0.9, 0))
    door.add_attdef("NO", (0.1, 0.1), dxfattribs={"height": 0.1})

    def copy(width):
        block = doc.blocks.new_anonymous_block()
        block.add_line((0, 0), (width, 0))
        block.add_arc((0, 0), width, 0, 90)
        block.add_attdef("NO", (0.1, 0.1), dxfattribs={"height": 0.1})
        block.block_record.set_xdata("AcDbBlockRepBTag", [(1070, 1), (1005, door.block_record.dxf.handle)])
        return block.name

    wide, narrow, inner, _unplaced = copy(1.2), copy(0.7), copy(0.8), copy(2.0)
    table = doc.blocks.new("MASA")
    table.add_circle((0, 0), 0.4)
    table.add_attdef("SIRA", (0.0, 0.5), dxfattribs={"height": 0.1})
    flat = doc.blocks.new("DAIRE")
    flat.add_line((0, 0), (10, 0))
    flat.add_blockref(inner, (4, 0))

    placed = []
    first = model.add_blockref(wide, (5, 5), dxfattribs={"rotation": 90})
    first.add_attrib("NO", "K1", (4.9, 5.1), dxfattribs={"height": 0.1, "rotation": 90})
    placed.append(("KAPI U1", 5, 5, 90, 1, {"NO": "K1"}))
    model.add_blockref(narrow, (8, 5), dxfattribs={"xscale": 2, "yscale": 2, "zscale": 2})
    placed.append(("KAPI U2", 8, 5, 0, 2, {}))
    model.add_blockref("DAIRE", (20, 0))
    placed.append(("DAIRE", 20, 0, 0, 1, {}))
    turn = math.radians(30)
    array = model.add_blockref("MASA", (100, 50), dxfattribs={
        "rotation": 30, "xscale": 2, "yscale": 2, "zscale": 2, "column_count": 3, "row_count": 2, "column_spacing": 4,
        "row_spacing": 3})
    array.add_attrib("SIRA", "A", (100 - math.sin(turn), 50 + math.cos(turn)), dxfattribs={"height": 0.2, "rotation": 30})
    for row in range(2):
        for col in range(3):
            x, y = 4 * col, 3 * row
            placed.append(("MASA", 100 + x * math.cos(turn) - y * math.sin(turn),
                           50 + x * math.sin(turn) + y * math.cos(turn), 30, 2, {"SIRA": "A"}))
    want = {"note": "ADR 9518. scripts/fixtures/dxf_dynamic_blocks.py, ezdxf ile yazar.",
            "blocks": {"KAPI": 1, "KAPI U1": 2, "KAPI U2": 2, "KAPI U3": 2, "MASA": 1, "DAIRE": 2},
            "inserts": [dict(zip(("block", "x", "y", "degrees", "scale", "attributes"), p)) for p in placed],
            "source": {"KAPI U1": wide, "KAPI U2": narrow, "KAPI U3": inner}}
    return doc, want


def said(doc):
    return (sorted((b.name, [e.dxftype() for e in b]) for b in doc.blocks),
            [(e.dxf.name, tuple(round(x, 9) for x in e.dxf.insert), e.dxf.rotation, e.dxf.column_count, e.dxf.row_count)
             for e in doc.modelspace().query("INSERT")])


def main():
    doc, want = build()
    problems = doc.audit()
    assert not problems.errors, problems.errors
    text = json.dumps(want, ensure_ascii=False, indent=1) + "\n"
    if "--check" not in sys.argv[1:]:
        doc.saveas(OUT)
        WANT.write_text(text, "utf-8")
        print(f"yazıldı: {OUT.relative_to(ROOT)}, {WANT.relative_to(ROOT)}")
        return 0
    if WANT.read_text("utf-8") != text or said(ezdxf.readfile(OUT)) != said(doc):
        print(f"güncel değil: {OUT.relative_to(ROOT)}", file=sys.stderr)
        return 1
    print("dinamik blok çizimi güncel")
    return 0


if __name__ == "__main__":
    sys.exit(main())
