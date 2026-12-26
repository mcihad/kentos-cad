#!/usr/bin/env python3
"""A drawing with one object of every kind a DXF knows (docs/adr/9510), written by ezdxf: what a save keeps, kind by
kind, those KentOS does not read too.

    python3 scripts/fixtures/dxf_kinds_drawing.py                    # writes fixtures/exchange/v1/kinds.dxf (2018)
    python3 scripts/fixtures/dxf_kinds_drawing.py --version R2004 --out FILE
    python3 scripts/fixtures/dxf_kinds_drawing.py --check            # writes nothing; reads the file and compares

Every object is at its own x = 0, 20, 40 ...; every third one carries extended data of an application (BASKA_PROGRAM)
and the line an extension dictionary with a record in it. Two objects are in a block, two on a sheet.
ezdxf's object order is not stable between runs, so --check compares the kinds and their number, not the bytes.
"""

import argparse
import collections
import io
import pathlib

import ezdxf
from ezdxf.acis import api as acis
from ezdxf.render import forms

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/exchange/v1/kinds.dxf"
SQUARE = [(0, 0), (6, 0), (6, 4), (0, 4)]


def solid(entity):
    """A cube's modeler data."""
    cube = acis.body_from_mesh(forms.cube())
    acis.export_dxf(entity, [cube])
    return entity


def objects(doc, version):
    """Each object made at the origin, one after another."""
    model = doc.modelspace()
    yield model.add_line((0, 0), (5, 3))
    yield model.add_circle((0, 0), 2)
    yield model.add_arc((0, 0), 2, 20, 200)
    yield model.add_ellipse((0, 0), (4, 1), 0.4, 0, 5)
    yield model.add_point((1, 1))
    yield model.add_lwpolyline([(0, 0, 0, 0, 0.5), (5, 0), (5, 5)], format="xyseb", close=True)
    yield model.add_lwpolyline([(0, 0), (5, 0), (5, 5)], dxfattribs={"const_width": 0.25})
    yield model.add_polyline2d([(0, 0), (5, 0), (5, 5)], close=True)
    yield model.add_polyline3d([(0, 0, 0), (5, 0, 1), (5, 5, 2)])
    mesh = model.add_polymesh((3, 3))
    for m in range(3):
        for n in range(3):
            mesh.set_mesh_vertex((m, n), (m, n, m * n))
    yield mesh
    yield forms.cube().render_polyface(model)
    yield model.add_spline([(0, 0), (2, 3), (5, 1), (7, 4)])
    yield model.add_open_spline([(0, 0), (2, 3), (5, 1), (7, 4)])
    yield model.add_helix(2, 1, 3)
    yield model.add_ray((0, 0), (1, 1))
    yield model.add_xline((0, 0), (1, 0.5))
    yield model.add_mline(SQUARE[:3])
    yield model.add_text("Tek satır", height=0.5)
    yield model.add_mtext("Çok\\Psatır", dxfattribs={"char_height": 0.5})
    yield model.add_solid(SQUARE)
    yield model.add_trace(SQUARE)
    yield model.add_3dface(SQUARE)
    hatch = model.add_hatch(color=2)
    hatch.paths.add_polyline_path(SQUARE)
    yield hatch
    pattern = model.add_hatch(color=3)
    pattern.set_pattern_fill("ANSI31", scale=0.2)
    pattern.paths.add_polyline_path(SQUARE)
    yield pattern
    gradient = model.add_hatch()
    gradient.paths.add_polyline_path(SQUARE)
    if version != "R2000":
        gradient.set_gradient((10, 20, 200), (240, 240, 10), name="LINEAR")
    yield gradient
    polygon = model.add_mpolygon(color=4, fill_color=5)
    polygon.paths.add_polyline_path(SQUARE)
    yield polygon
    block = doc.blocks.new("PARCA")
    block.add_line((0, 0), (3, 0))
    block.add_mline(SQUARE)
    block.add_attdef("NO", (0, 1), "0", height=0.4, dxfattribs={"prompt": "Numara"})
    insert = model.add_blockref("PARCA", (0, 0))
    insert.add_auto_attribs({"NO": "12"})
    yield insert
    yield model.add_blockref("PARCA", (0, 0), dxfattribs={"column_count": 3, "column_spacing": 5})
    for dimension in (
        model.add_linear_dim(base=(0, 3), p1=(0, 0), p2=(5, 0)),
        model.add_aligned_dim(p1=(0, 0), p2=(5, 2), distance=1),
        model.add_radius_dim(center=(0, 0), radius=2, angle=30),
        model.add_diameter_dim(center=(0, 0), radius=2, angle=30),
        model.add_angular_dim_3p(base=(4, 4), center=(0, 0), p1=(5, 0), p2=(0, 5)),
        model.add_angular_dim_2l(base=(4, 4), line1=((0, 0), (5, 0)), line2=((0, 0), (0, 5))),
        model.add_arc_dim_cra(center=(0, 0), radius=3, start_angle=10, end_angle=80, distance=1),
        model.add_ordinate_x_dim(feature_location=(2, 2), offset=(1, 3)),
    ):
        dimension.render()
        yield dimension.dimension
    yield model.add_leader([(0, 0), (2, 2), (4, 2)])
    leader = model.add_multileader_mtext("Standard")
    leader.set_content("Not")
    leader.add_leader_line(ezdxf.render.mleader.ConnectionSide.left, [ezdxf.math.Vec2(-4, -3)])
    leader.build(insert=ezdxf.math.Vec2(3, 2))
    yield leader.multileader
    yield model.new_entity("TOLERANCE", {"insert": (0, 0), "content": "{\\Fgdt;j}%%v0.1%%v%%v%%v%%v"})
    yield model.add_shape("CIRC1", (0, 0), size=1)
    picture = doc.add_image_def("resim.png", (100, 50))
    yield model.add_image(picture, (0, 0), (4, 2))
    yield model.add_wipeout(SQUARE)
    for kind in ("pdf", "dwf", "dgn"):
        yield model.add_underlay(doc.add_underlay_def(f"altlik.{kind}", fmt=kind), (0, 0))
    with model.add_mesh().edit_data() as data:
        cube = forms.cube()
        data.vertices, data.faces = list(cube.vertices), [list(f) for f in cube.faces]
    yield model[-1]
    yield solid(model.add_3dsolid())
    yield solid(model.add_body())
    yield model.new_entity("LIGHT", {"name": "Lamba", "location": (0, 0, 3), "target": (0, 0, 0)})


def build(version="R2018"):
    ezdxf.options.write_fixed_meta_data_for_testing = True
    doc = ezdxf.new(version, setup=True)
    doc.units = ezdxf.units.M
    doc.appids.add("BASKA_PROGRAM")
    doc.styles.add_shx("ltypeshp.shx")
    doc.layers.add("KATMAN", color=3)
    for i, e in enumerate(objects(doc, version)):
        e.dxf.layer = "KATMAN"
        if e.dxftype() not in ("3DSOLID", "BODY", "SHAPE"):
            e.translate(20 * i, 0, 0)
        if i % 3 == 0:
            e.set_xdata("BASKA_PROGRAM", [(1000, "veri"), (1040, 1.5), (1070, i)])
    line = doc.modelspace()[0]
    line.new_extension_dict().add_xrecord("BASKA_KAYIT").reset([(1, "içerik"), (40, 2.5), (290, 1)])
    doc.layers.get("KATMAN").set_xdata("BASKA_PROGRAM", [(1000, "katman")])
    model = doc.modelspace()
    if version not in ("R2000", "R2004", "R2007"):
        model.new_geodata()
    group = doc.groups.new("TAKIM", description="İki nesne")
    group.extend(model[:2])
    model.set_redraw_order([(e.dxf.handle, e.dxf.handle) for e in list(model)[:4]])
    doc.materials.new("Ahşap")
    doc.mline_styles.new("DUVAR").elements.append(0.2, 1)
    doc.ucs.new("EGIK", dxfattribs={"origin": (5, 5, 0)})
    doc.views.new("GORUNUM", dxfattribs={"center": (5, 5), "height": 20, "width": 30})
    doc.rootdict.add_dict_var("BASKA_DEGISKEN", "1")
    sheet = doc.layout("Layout1")
    sheet.add_viewport((100, 100), (150, 100), (50, 0), 80)
    sheet.add_line((0, 0), (200, 0))
    doc.header["$LTSCALE"] = 2.5
    doc.header["$PDMODE"] = 34
    return doc


def said(doc):
    kinds = collections.Counter(f"ENTITIES {e.dxftype()}" for layout in doc.layouts for e in layout)
    kinds.update(f"BLOCKS {e.dxftype()}" for block in doc.blocks for e in block if not block.is_any_layout)
    kinds.update(f"OBJECTS {e.dxftype()}" for e in doc.objects)
    return dict(sorted(kinds.items()))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--version", default="R2018")
    parser.add_argument("--out", type=pathlib.Path, default=OUT)
    args = parser.parse_args()
    doc = build(args.version)
    problems = doc.audit()
    assert not problems.errors and not problems.fixes, (problems.errors, problems.fixes)
    if args.check:
        text = io.StringIO()
        doc.write(text)
        again = ezdxf.read(io.StringIO(text.getvalue()))
        assert said(ezdxf.readfile(OUT)) == said(again), "run it without --check"
        print(f"✓ {OUT.relative_to(ROOT)}")
        return
    doc.saveas(args.out)
    print(f"{args.out}: {sum(said(doc).values())} objects of {len(said(doc))} kinds")


if __name__ == "__main__":
    main()
