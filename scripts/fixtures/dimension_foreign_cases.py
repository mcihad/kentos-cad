#!/usr/bin/env python3
"""Another program's dimensions (docs/adr/9517): drawings ezdxf writes, with what ezdxf wrote in each one's block.

    .run/py/bin/python scripts/fixtures/dimension_foreign_cases.py            # writes fixtures/formats/v1/dxf-dimension
    .run/py/bin/python scripts/fixtures/dimension_foreign_cases.py --check    # writes nothing; compares what they say

cm.dxf is a plan in centimetres, mm.dxf one in millimetres measured in metres (DIMLFAC 0.001). Every dimension is on a
layer of its own; cases.json says for each layer what must come of it, from this script's own numbers and the text
ezdxf put in the dimension's block, no KentOS code:

- `kind`, the points `a`, `b` (metres), an angle's vertex `c`, how far its line, arc or leader is (`offset`);
- `text`: the value as the file shows it, spaces left out;
- `value`: what is measured, metres or radians;
- `block`: the dimension stays its block's lines, for the reason named.
"""
import json
import math
import pathlib
import sys

import ezdxf

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/formats/v1/dxf-dimension"
COMMA = {"dimdsep": ord(","), "dimzin": 8, "dimdec": 2, "dimazin": 2, "dimadec": 1}
POINT = {"dimdsep": ord("."), "dimzin": 0, "dimdec": 2, "dimazin": 0, "dimadec": 0}


class Drawing:
    def __init__(self, unit, metres, vars):
        ezdxf.options.write_fixed_meta_data_for_testing = True
        self.doc = ezdxf.new("R2010", setup=False)
        self.doc.header["$INSUNITS"] = unit
        self.metres = metres
        self.model = self.doc.modelspace()
        self.cases = []
        style = self.doc.dimstyles.new("OLCU")
        for k, v in {"dimtxt": 0.25 / metres, "dimasz": 0.2 / metres, "dimexo": 0.1 / metres, "dimexe": 0.1 / metres,
                     "dimgap": 0.05 / metres, "dimtad": 1, "dimtih": 0, "dimtoh": 0, "dimscale": 1.0, "dimlfac": 1.0,
                     "dimtsz": 0.0, "dimblk": "ARCHTICK", **vars}.items():
            style.dxf.set(k, v)
        ezdxf.render.arrows.ARROWS.create_block(self.doc.blocks, "ARCHTICK")

    def add(self, name, made, expect):
        layer = f"D{len(self.cases) + 1:02}"
        self.doc.layers.add(layer)
        made.render()
        d = made.dimension
        d.dxf.layer = layer
        block = self.doc.blocks.get(d.dxf.geometry)
        texts = [e.plain_text() for e in block if e.dxftype() == "MTEXT"]
        assert len(texts) == 1, (name, texts)
        case = {"name": name, "layer": layer, "text": "".join(texts[0].split()), **expect}
        for key in ("a", "b", "c"):
            if key in case:
                case[key] = [x * self.metres for x in case[key]]
        if "offset" in case:
            case["offset"] *= self.metres
        self.cases.append(case)
        return d

    def length(self, name, kind, p1, p2, offset, expect=None, angle=0.0, text="<>", own=False, **override):
        """A linear or an aligned one (`own`: of the format's aligned type), its line `offset` left of p1 along its direction."""
        if kind == "aligned":
            u = math.atan2(p2[1] - p1[1], p2[0] - p1[0])
            # ezdxf writes it as a linear one turned along its points; `aligned` is the format's own type for it.
            made = self.model.add_aligned_dim(p1=p1, p2=p2, distance=offset, text=text, dimstyle="OLCU", override=override)
            if not own:
                kind = "linear"
        else:
            u = math.radians(angle)
            base = (p1[0] - math.sin(u) * offset, p1[1] + math.cos(u) * offset)
            made = self.model.add_linear_dim(base=base, p1=p1, p2=p2, angle=angle, text=text, dimstyle="OLCU",
                                             override=override)
        value = abs((p2[0] - p1[0]) * math.cos(u) + (p2[1] - p1[1]) * math.sin(u)) * self.metres
        d = self.add(name, made, expect or {"kind": kind, "a": p1, "b": p2, "offset": offset, "value": value})
        if own:
            d.dxf.dimtype = 33
            d.dxf.discard("angle")
        return d

    def round(self, name, kind, center, radius, angle, **override):
        add = self.model.add_radius_dim if kind == "radius" else self.model.add_diameter_dim
        made = add(center=center, radius=radius, angle=angle, dimstyle="OLCU", override=override)
        at = lambda r: (center[0] + r * math.cos(math.radians(angle)), center[1] + r * math.sin(math.radians(angle)))  # noqa: E731
        value = (radius if kind == "radius" else 2 * radius) * self.metres
        case = {"kind": kind, "a": center, "b": at(radius), "value": value}
        d = self.add(name, made, case)
        # A diameter's value beyond its other end: that end is the one its line is drawn past.
        t = d.dxf.text_midpoint
        if (t.x - center[0]) * (at(1)[0] - center[0]) + (t.y - center[1]) * (at(1)[1] - center[1]) < 0:
            self.cases[-1]["b"] = [x * self.metres for x in at(-radius)]
        return d

    def angle(self, name, c, first, second, radius, reach, three=False, **override):
        """The angle counter-clockwise from the direction `first` to `second`, degrees."""
        at = lambda t, r: (c[0] + r * math.cos(math.radians(t)), c[1] + r * math.sin(math.radians(t)))  # noqa: E731
        base = at((first + second) / 2, radius)
        a, b = at(first, reach), at(second, reach)
        if three:
            made = self.model.add_angular_dim_3p(base=base, center=c, p1=a, p2=b, dimstyle="OLCU", override=override)
        else:
            # ezdxf measures from its second line to its first.
            made = self.model.add_angular_dim_2l(base=base, line1=(at(second, reach / 4), b), line2=(at(first, reach / 4), a),
                                                 dimstyle="OLCU", override=override)
        return self.add(name, made, {"kind": "angular", "a": a, "b": b, "c": c, "offset": radius,
                                     "value": math.radians(second - first)})


def cm():
    d = Drawing(5, 0.01, {**COMMA})
    d.length("Yatay, ondalık virgül, sondaki sıfırlar yok", "linear", (0, 0), (345.5, 0), 50)
    d.length("Yatay, çizgisi altta", "linear", (0, 0), (345, 0), -50)
    d.length("Düşey", "linear", (0, 0), (0, 280), 60, angle=90)
    d.length("Eğik noktaların yatay uzaklığı", "linear", (0, 0), (300, 120), 200)
    d.length("30 derecede doğrusal", "linear", (0, 0), (300, 120), 90, angle=30)
    d.length("Hizalı 3-4-5", "aligned", (0, 0), (300, 400), 30, own=True)
    d.length("Sağdan sola", "linear", (300, 0), (0, 0), 50)
    d.length("Sağdan sola, 30 derecede", "linear", (300, 120), (0, 0), 90, angle=30)
    d.length("Büyük koordinatta", "aligned", (48650000, 437150000), (48650360, 437150000), 40)
    # KentOS rounds a half away from zero, this program to the even digit: 100,063 against 100,062.
    d.length("Yarımı çifte yuvarlanmış", "linear", (0, 0), (100.0625, 0), 50, {"block": "value"}, dimdec=3)
    d.length("Önü ve arkası", "linear", (0, 0), (120, 0), 50, dimpost="~<> cm")
    d.length("0,5 artışına yuvarlanan", "linear", (0, 0), (122.3, 0), 50, dimrnd=0.5)
    d.length("Bu ölçü noktayla ve sıfırlarıyla", "linear", (0, 0), (90, 0), 50, **{**POINT})
    d.length("Bir metreden kısa, baştaki sıfırsız metre", "linear", (0, 0), (85, 0), 50, dimlfac=0.01, dimzin=12)
    d.length("Elle yazılan", "linear", (0, 0), (90, 0), 50, text="KAPI")
    d.length("Elle yazılan, değeriyle", "linear", (0, 0), (90, 0), 50, text="<> (net)")
    d.round("Yarıçap", "radius", (0, 0), 125, 30)
    d.round("Yarıçap, sol altta", "radius", (500, 500), 80.5, 215)
    d.round("Çap", "diameter", (0, 0), 62.5, 45)
    d.angle("Üç noktayla dik açı", (0, 0), 0, 90, 100, 200, three=True)
    d.angle("Üç noktayla geniş açı", (0, 0), 20, 250, 100, 200, three=True)
    d.angle("Üç noktayla 22,5 derece", (700, 100), 30, 52.5, 300, 200, three=True)
    d.angle("İki çizgi arasında 60 derece", (0, 0), 15, 75, 150, 200)
    block = lambda why: {"block": why}  # noqa: E731
    d.length("Tolerans", "linear", (0, 0), (90, 0), 50, block("style"), dimtol=1, dimtp=0.5, dimtm=0.5)
    d.length("Bir uzatma çizgisi gizli", "linear", (0, 0), (90, 0), 50, block("style"), dimse1=1)
    d.length("Boyu sabit uzatma çizgisi", "linear", (0, 0), (90, 0), 50, block("style"), dimfxlon=1, dimfxl=20)
    d.length("Çarpanı birim olmayan ayrıntı", "linear", (0, 0), (90, 0), 50, block("value"), dimlfac=0.5)
    d.length("Boşluk ondalık işareti", "linear", (0, 0), (90.5, 0), 50, block("value"), dimdsep=ord("_"))
    # ezdxf turns the value with the points: from right to left it stands on its head, KentOS writes it readable.
    d.length("Değeri baş aşağı", "aligned", (1300, 400), (1000, 0), 30, block("direction"))
    d.length("Değeri hep yatay", "linear", (0, 0), (0, 280), 50, block("direction"), angle=90, dimtih=1)
    # A value another program wrote over: its block says one thing, its points another.
    wrong = d.length("Bloğu eski değeri söylüyor", "linear", (0, 0), (200, 0), 50, block("value"))
    wrong.dxf.defpoint3 = (210, 0, 0)
    return d


def mm():
    d = Drawing(4, 0.001, {**POINT, "dimlfac": 0.001})
    d.length("Milimetre çizim, metre değer", "linear", (0, 0), (3455, 0), 500)
    d.length("Milimetre çizim, santimetre değer", "linear", (0, 0), (3455, 0), 500, dimlfac=0.1, dimdec=1)
    d.length("Milimetre çizim, milimetre değer", "aligned", (0, 0), (3000, 4000), 300, own=True, dimlfac=1.0, dimdec=0)
    d.round("Yarıçap metrede", "radius", (0, 0), 1250, 60)
    return d


def build():
    return {"cm.dxf": cm(), "mm.dxf": mm()}


def said(doc):
    """What the file says of its dimensions, without handles and order."""
    out = []
    for e in doc.modelspace().query("DIMENSION"):
        block = doc.blocks.get(e.dxf.geometry)
        texts = [t.plain_text() for t in block if t.dxftype() == "MTEXT"]
        points = {k: [round(x, 9) for x in e.dxf.get(k)] for k in ("defpoint", "defpoint2", "defpoint3", "defpoint4", "defpoint5",
                                                                    "text_midpoint") if e.dxf.hasattr(k)}
        out.append((e.dxf.layer, e.dxf.dimtype, points, texts))
    return sorted(out, key=lambda x: x[0])


def main():
    built = build()
    cases = {"format": "kentos.dxf-dimension-cases", "version": 1,
             "note": "ADR 9517. scripts/fixtures/dimension_foreign_cases.py, ezdxf ile yazar.",
             "files": {name: d.cases for name, d in built.items()}}
    text = json.dumps(cases, ensure_ascii=False, indent=1) + "\n"
    if "--check" not in sys.argv[1:]:
        OUT.mkdir(parents=True, exist_ok=True)
        for name, d in built.items():
            d.doc.saveas(OUT / name)
        (OUT / "cases.json").write_text(text, "utf-8")
        print(f"{sum(len(d.cases) for d in built.values())} durum yazıldı: {OUT.relative_to(ROOT)}")
        return 0
    wrong = [n for n, d in built.items() if said(d.doc) != said(ezdxf.readfile(OUT / n))]
    if (OUT / "cases.json").read_text("utf-8") != text:
        wrong.append("cases.json")
    if wrong:
        print("güncel değil: " + ", ".join(wrong), file=sys.stderr)
        return 1
    print("yabancı ölçü durumları güncel")
    return 0


if __name__ == "__main__":
    sys.exit(main())
