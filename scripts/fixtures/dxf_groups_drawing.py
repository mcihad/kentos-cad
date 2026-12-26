#!/usr/bin/env python3
"""A drawing with object groups another program made (docs/adr/9510), written by ezdxf: what a save keeps of its GROUP
objects.

    python3 scripts/fixtures/dxf_groups_drawing.py            # writes fixtures/exchange/v1/groups.dxf
    python3 scripts/fixtures/dxf_groups_drawing.py --check    # writes nothing; reads the file and compares

Four groups on eight lines at y = 1 ... 8 and two lights, an object KentOS does not read:

    KARMA   lines 1, 2 and a light, "Karma takım"
    SABIT   lines 3, 4, "Dokunulmayan", its objects are picked one by one
    ADSIZ   lines 5, 6 (*A1, made without a name)
    COZULEN lines 7, 8 and a light

Each object of a group names it among its reactors, as the program that made the file writes them.
ezdxf's object order is not stable between runs, so --check compares what the file says, not its bytes.
"""

import pathlib
import sys

import ezdxf

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/exchange/v1/groups.dxf"
GROUPS = [
    ("KARMA", [1, 2], True, "Karma takım", True),
    ("SABIT", [3, 4], False, "Dokunulmayan", False),
    (None, [5, 6], False, "", True),
    ("COZULEN", [7, 8], True, "", True),
]


def build():
    ezdxf.options.write_fixed_meta_data_for_testing = True
    doc = ezdxf.new("R2010")
    doc.units = ezdxf.units.M
    doc.layers.add("CIZGI", color=3)
    model = doc.modelspace()
    lines = {y: model.add_line((0, y), (5, y), dxfattribs={"layer": "CIZGI"}) for y in range(1, 9)}
    for name, heights, light, description, selectable in GROUPS:
        members = [lines[y] for y in heights]
        if light:
            at = (10 * heights[0], 0, 3)
            members.append(model.new_entity("LIGHT", {"name": f"I{heights[0]}", "location": at, "target": (0, 0, 0)}))
        group = doc.groups.new(name, description=description, selectable=int(selectable))
        group.extend(members)
        for m in members:
            m.append_reactor_handle(group.dxf.handle)
    return doc


def said(doc):
    problems = doc.audit()
    assert not problems.errors and not problems.fixes, (problems.errors, problems.fixes)
    out = {}
    for name, group in doc.groups:
        members = []
        for e in group:
            assert group.dxf.handle in e.get_reactors(), f"{name}: {e}"
            members.append((e.dxftype(), e.dxf.start.y if e.dxftype() == "LINE" else e.dxf.location.x))
        out[name] = (group.dxf.description, group.dxf.unnamed, group.dxf.selectable, sorted(members))
    return out


def main():
    doc = build()
    wanted = said(doc)
    assert len(wanted) == len(GROUPS)
    if "--check" not in sys.argv[1:]:
        doc.saveas(OUT)
    got = said(ezdxf.readfile(OUT))
    if got != wanted:
        sys.exit(f"{OUT.relative_to(ROOT)} is not what this script writes:\n{got}\n{wanted}")
    print(f"{OUT.relative_to(ROOT)}: {len(got)} groups")


if __name__ == "__main__":
    main()
