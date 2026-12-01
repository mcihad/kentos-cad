"""Writes the shared cases of PAT files and a project's hatch patterns (docs/adr/0331 §1): fixtures/hatch/v1/pat.json.

- `pat`: PAT files read as the format's documentation writes them ("About Hatch Pattern Definitions", without its files):
  a header `*NAME[,description]`, then one line a family: `angle, x-origin, y-origin, delta-x, delta-y [, dash-1,
  dash-2, …]` (a dash drawn when positive, a gap when negative, a dot when 0). A `;` starts a comment to the line's
  end; lines are trimmed; names are kept as written, compared without case, at most 64 letters and without a comma.
  A pattern takes at most 64 families, a family at most 16 dashes, every number finite and at most 10⁶ in size, the
  lines' distance (delta-y) not 0. The file says no unit: the reader is told it (`mm`, `inch` on paper, or `drawing`)
  and keeps the numbers as written. What does not read is said with its line, the rest is read; a pattern with a
  wrong family is left out whole.
- `written`: the patterns written back as PAT, numbers in the shortest form that reads back (`.5`, no trailing zeros).
- `scale`: a hatch's metres per unit of its pattern's definition: millimetres on paper times the drawing's scale over
  1000, inches 25.4 times that, the drawing's own units the project unit's ratio to the metre; times the hatch's
  scale factor.

Written from the rules above, without KentOS code. The formats core (`formats::pat`) and the contracts run them.

    python3 scripts/fixtures/hatch_pattern_file_cases.py           # writes the file
    python3 scripts/fixtures/hatch_pattern_file_cases.py --check   # compares it with the one on disk
"""
import copy
import json
import re
import sys
from decimal import Decimal
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/hatch/v1/pat.json"
MAX_LINES = 64
MAX_DASHES = 16
MAX_NAME = 64
MAX_SIZE = 1.0e6
UNIT_M = {"mm": (1.0, 1000.0), "cm": (1.0, 100.0), "m": (1.0, 1.0), "in": (254.0, 10000.0), "ft": (3048.0, 10000.0)}


def number(text):
    """A PAT number: `.5`, `-0.25`, `1e-2`; none for anything else."""
    t = text.strip()
    if not re.fullmatch(r"[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?", t):
        return None
    return float(t)


def family(parts):
    """A family's numbers, or why they do not read."""
    if len(parts) < 5:
        return None, f"bir aile en az beş sayıdır (açı, x, y, dx, dy), {len(parts)} var"
    values = []
    for p in parts:
        v = number(p)
        if v is None:
            return None, f"“{p.strip()}” bir sayı değil"
        if not (abs(v) <= MAX_SIZE):
            return None, f"“{p.strip()}” çok büyük; en çok {int(MAX_SIZE)} olur"
        values.append(v)
    if len(values) - 5 > MAX_DASHES:
        return None, f"bir ailenin en çok {MAX_DASHES} kesiği olur, {len(values) - 5} var"
    if values[4] == 0:
        return None, "çizgiler arası (dy) 0 olamaz"
    if len(values) > 5 and all(v == 0 for v in values[5:]):
        return None, "kesiklerin hepsi 0 olamaz; en az birinin uzunluğu olmalı"
    line = {"angle": values[0], "origin": [values[1], values[2]], "offset": [values[3], values[4]]}
    if len(values) > 5:
        line["dashes"] = values[5:]
    return line, None


def read_pat(text, unit, source):
    patterns, problems = [], []
    current = None  # {"name", "desc", "line", "lines", "bad"}

    def finish():
        if current is None:
            return
        name = current["name"]
        if current["bad"]:
            return
        if not current["lines"]:
            problems.append({"line": current["line"], "message": f"“{name}” deseninin ailesi yok"})
            return
        if len(current["lines"]) > MAX_LINES:
            problems.append({"line": current["line"],
                             "message": f"“{name}”: bir desen en çok {MAX_LINES} ailedir, {len(current['lines'])} var"})
            return
        if any(p["name"].lower() == name.lower() for p in patterns):
            problems.append({"line": current["line"], "message": f"“{name}” dosyada iki kez var; ilki alındı"})
            return
        p = {"name": name, "unit": unit, "lines": current["lines"], "source": source}
        if current["desc"]:
            p["description"] = current["desc"]
        patterns.append(p)

    for i, raw in enumerate(text.splitlines(), start=1):
        line = raw.split(";", 1)[0].strip()
        if not line:
            continue
        if line.startswith("*"):
            finish()
            current = None
            name, _, desc = line[1:].partition(",")
            name = name.strip()
            if not name:
                problems.append({"line": i, "message": "desenin adı boş"})
                current = {"name": "", "desc": "", "line": i, "lines": [], "bad": True}
                continue
            if len(name) > MAX_NAME:
                problems.append({"line": i, "message": f"“{name[:16]}…”: desenin adı en çok {MAX_NAME} harf olur"})
                current = {"name": name, "desc": "", "line": i, "lines": [], "bad": True}
                continue
            current = {"name": name, "desc": desc.strip(), "line": i, "lines": [], "bad": False}
            continue
        if current is None:
            problems.append({"line": i, "message": "aile bir *AD satırının altında olmalı"})
            continue
        if current["bad"]:
            continue
        fam, why = family(line.split(","))
        if fam is None:
            problems.append({"line": i, "message": f"“{current['name']}”: {why}; desen alınmadı"})
            current["bad"] = True
            continue
        current["lines"].append(fam)
    finish()
    return {"patterns": patterns, "problems": problems}


def pat_case(name, text, unit="mm", source="deneme.pat"):
    return {"name": name, "text": text, "unit": unit, "source": source, "expect": read_pat(text, unit, source)}


def pat_cases():
    many = "*COK\n" + "".join(f"{k},0,0,0,1\n" for k in range(MAX_LINES + 1))
    dashes17 = "*KESIK17\n0,0,0,0,1," + ",".join(["1", "-1"] * 8) + ",1\n"
    dashes16 = "*KESIK16\n0,0,0,0,1," + ",".join(["1", "-1"] * 8) + "\n"
    return [
        pat_case("ANSI31 gibi tek aile", "*ANSI31, ANSI Iron, Brick, Stone masonry\n45, 0,0, 0,3.175\n"),
        pat_case("Kesikli ve noktalı aileler", "*DASHDOT, Dashes and dots\n0, 0,0, 0,6.35, 6.35,-3.175, 0,-3.175\n"),
        pat_case("Birden çok aile ve açıklamasız", "*KARE\n0, 0,0, 0,5\n90, 0,0, 0,5\n"),
        pat_case("Yorumlar, boş satırlar ve satır sonu yorumu",
                 ";%TYPE=PAT\n;; KentOS deneme\n\n*TUGLA, Tuğla ; örgü\n0, 0,0, 0,6.35 ; yatay\n90, 0,0, 6.35,6.35, 6.35,-6.35\n"),
        pat_case("İnç dosyası olduğu gibi tutulur", "*ANSI32, ANSI Steel\n45, 0,0, 0,.375\n45, .176776695,0, 0,.375, 0,-.375\n", unit="inch"),
        pat_case("Çizim birimli dosya", "*PARKE, Parke\n0, 0,0, .2,.1, .3,-.1\n", unit="drawing"),
        pat_case("Üstel ve işaretli sayılar", "*US\n+45, 1e-1,-2, 0,2.5E0, 1.5,-.5\n"),
        pat_case("Birden çok desen, sırasıyla", "*A1, Birinci\n0,0,0,0,1\n*B2, İkinci\n45,0,0,0,2\n"),
        pat_case("16 kesik sınırda", dashes16),
        pat_case("17 kesik reddedilir", dashes17),
        pat_case("65 aile reddedilir", many),
        pat_case("dy 0 reddedilir", "*SIFIR\n0, 0,0, 1,0\n*IYI\n0,0,0,0,1\n"),
        pat_case("Eksik sayı", "*EKSIK\n45, 0,0, 0\n"),
        pat_case("Sayı olmayan değer", "*HARF\n45, 0,0, 0,bir\n"),
        pat_case("Çok büyük sayı", "*BUYUK\n0, 0,0, 0,2000000\n"),
        pat_case("Ailesiz başlık", "*BOS, Ailesiz\n*DOLU\n0,0,0,0,1\n"),
        pat_case("Başlıksız aile", "0,0,0,0,1\n*SONRA\n0,0,0,0,1\n"),
        pat_case("Boş ad", "*, adsız\n0,0,0,0,1\n"),
        pat_case("Çok uzun ad", "*" + "U" * 65 + "\n0,0,0,0,1\n"),
        pat_case("Aynı ad iki kez (harf büyüklüğü sayılmaz)", "*Tugla\n0,0,0,0,1\n*TUGLA\n0,0,0,0,2\n"),
        pat_case("Türkçe ad ve açıklama", "*ÇİM_ALAN, Çim alan · yeşil\n60, 0,0, 2,4, 1,-3\n120, 0,0, 2,4, 1,-3\n"),
        pat_case("Pencere satır sonları ve kenar boşlukları", "  *KESIK , Kesikli  \r\n  0 , 0 , 0 , 0 , 1 , 2 , -1  \r\n"),
        pat_case("Kesiklerin hepsi 0 olamaz", "*SIFIRLAR\n0,0,0,0,1,0,0\n"),
        pat_case("Bozuk aile bütün deseni düşürür", "*YARIM\n0,0,0,0,1\n90,0,0,0,x\n*SAGLAM\n0,0,0,0,1\n"),
    ]


def short(x):
    """The shortest PAT form that reads back: no trailing zeros, `.5` not `0.5`, no exponent."""
    if x == int(x) and abs(x) < 1e15:
        return str(int(x))
    t = format(Decimal(repr(x)), "f")
    if t.startswith("0."):
        t = t[1:]
    elif t.startswith("-0."):
        t = "-" + t[2:]
    return t


def write_pat(patterns):
    out = []
    # A tile pattern (docs/adr/9388) has no line families a PAT file holds: left out.
    for p in [p for p in patterns if "tile" not in p]:
        out.append("*" + p["name"] + ("," + p["description"] if p.get("description") else ""))
        for l in p["lines"]:
            values = [l["angle"], l["origin"][0], l["origin"][1], l["offset"][0], l["offset"][1]] + l.get("dashes", [])
            out.append(",".join(short(v) for v in values))
    return "".join(line + "\n" for line in out)


def written_cases():
    cases = []
    for c in pat_cases():
        if c["expect"]["patterns"]:
            text = write_pat(c["expect"]["patterns"])
            again = read_pat(text, c["unit"], c["source"])
            assert again["patterns"] == c["expect"]["patterns"] and not again["problems"], c["name"]
            cases.append({"name": c["name"], "patterns": c["expect"]["patterns"], "pat": text})
    small = [{"name": "KUCUK", "unit": "mm", "lines": [
        {"angle": 0.1, "origin": [1e-7, -0.5], "offset": [0.0, 1.0 / 3.0], "dashes": [2.5, -1e-6, 0.0]}]}]
    cases.append({"name": "Küçük ve uzun kesirli sayılar", "patterns": small, "pat": write_pat(small)})
    return cases


def metres(unit, plot_scale, drawing_unit, factor):
    if unit == "mm":
        base = plot_scale / 1000.0
    elif unit == "inch":
        base = 25.4 * plot_scale / 1000.0
    else:
        mul, div = UNIT_M[drawing_unit]
        base = mul / div
    return base * factor


def scale_case(name, unit, plot_scale=100.0, drawing_unit="m", factor=1.0):
    return {"name": name, "unit": unit, "plotScale": plot_scale, "drawingUnit": drawing_unit, "factor": factor,
            "metres": metres(unit, plot_scale, drawing_unit, factor)}


def scale_cases():
    return [
        scale_case("Kâğıtta mm, 1:100", "mm"),
        scale_case("Kâğıtta mm, 1:500, ölçek 2", "mm", 500.0, factor=2.0),
        scale_case("Kâğıtta inç, 1:100", "inch"),
        scale_case("Kâğıtta inç, 1:1, ölçek 0.5", "inch", 1.0, factor=0.5),
        scale_case("Çizim birimi metre", "drawing"),
        scale_case("Çizim birimi milimetre", "drawing", drawing_unit="mm"),
        scale_case("Çizim birimi santimetre, ölçek 10", "drawing", drawing_unit="cm", factor=10.0),
        scale_case("Çizim birimi inç", "drawing", drawing_unit="in"),
        scale_case("Çizim birimi ayak", "drawing", drawing_unit="ft"),
    ]


def main() -> int:
    doc = {"format": "kentos.hatch-pattern-file-cases", "version": 1,
           "note": "Written by scripts/fixtures/hatch_pattern_file_cases.py from the PAT format's documentation and docs/adr/0331; do not edit by hand.",
           "maxLines": MAX_LINES, "maxDashes": MAX_DASHES, "pat": pat_cases(), "written": written_cases(),
           "scale": scale_cases()}
    text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)", file=sys.stderr)
            return 1
        print(f"{OUT.name} güncel: {len(doc['pat'])} PAT, {len(doc['written'])} yazım, {len(doc['scale'])} ölçek durumu.")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8")
    print(f"yazıldı: {OUT.relative_to(ROOT)}")
    return 0


# ── cad.hatchpatterns.edit (docs/adr/0331 §1) ────────────────────────────
#
# Written to fixtures/commands/v1/cad.hatchpatterns.edit.json by `commands()`; the tree, the objects and the steps' form
# are layer_tree_command_cases.py's.

import importlib.util as _ilu


def _tree_module():
    spec = _ilu.spec_from_file_location("layer_tree_command_cases", Path(__file__).with_name("layer_tree_command_cases.py"))
    module = _ilu.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def same_name(a, b):
    return a.strip().lower() == b.strip().lower()


def patterns_problem(defs):
    """The contract's rule for a project's patterns, said so a reader can fix it; none: they hold."""
    for i, d in enumerate(defs):
        name = d["name"].strip()
        if not name:
            return "bir tarama deseninin adı boş"
        if name != d["name"]:
            return f"“{d['name']}” tarama deseninin adının başında ya da sonunda boşluk var"
        if "," in name or len(name) > MAX_NAME:
            return f"“{name}” tarama deseninin adı virgül içeremez ve en çok {MAX_NAME} harf olur"
        if any(same_name(o["name"], name) for o in defs[:i]):
            return f"“{name}” tarama deseni iki kez var"
        # A category (docs/adr/9389): parts by /, each trimmed and not empty, at most 100 letters in all.
        c = d.get("category")
        if c is not None:
            if len(c) > 100:
                return f"“{name}” tarama deseninin kategorisi en çok 100 harf olur"
            if any(not p or p.strip() != p for p in c.split("/")):
                return (f"“{name}” tarama deseninin kategorisinin her parçası (/ ile ayrılır) boş olmamalı, başında ve "
                        "sonunda boşluk olmamalı")
        if "tile" in d:
            if d.get("lines"):
                return f"“{name}” karolu tarama deseninin çizgi ailesi olmaz"
            why = tile_problem(d["tile"])
            if why:
                return f"“{name}” tarama deseninin {why}"
            continue
        n = len(d["lines"])
        if n == 0 or n > MAX_LINES:
            return f"“{name}” tarama deseninin ailesi en az 1, en çok {MAX_LINES} olur, {n} var"
        for l in d["lines"]:
            if len(l.get("dashes", [])) > MAX_DASHES:
                return f"“{name}” tarama deseninin bir ailesinde en çok {MAX_DASHES} kesik olur"
            values = [l["angle"], *l["origin"], *l["offset"], *l.get("dashes", [])]
            if not all(abs(v) <= MAX_SIZE for v in values):
                return f"“{name}” tarama deseninin bir sayısı geçersiz"
            if l["offset"][1] == 0:
                return f"“{name}” tarama deseninin bir ailesinde çizgiler arası (dy) 0"
            if l.get("dashes") and all(v == 0 for v in l["dashes"]):
                return f"“{name}” tarama deseninin bir ailesinin kesiklerinin hepsi 0"
    return None


def tile_problem(t):
    """A tile's rule (docs/adr/9388): an asset id trimmed, not empty, at most 200 letters; a size above 0 and at most
    10⁶; a raster image edge to edge (no spacing, no stagger); an SVG's spacing each above 0 and at most 10⁶."""
    a = t["asset"]
    if not a.strip() or a != a.strip() or len(a) > 200:
        return "karonun çizimi kitaplıkta bir öğenin kimliği olmalı (boş değil, en çok 200 harf)"
    if not 0.0 < t["size"] <= MAX_SIZE:
        return "karonun boyu sıfırdan büyük ve sonlu olmalı"
    if t["kind"] == "raster":
        if t.get("stagger"):
            return "görüntü karosu kenar kenara dizilir; kaydırması olmaz"
        if "spacing" in t:
            return "görüntü karosu kenar kenara dizilir; aralığı olmaz"
        return None
    if "spacing" in t and not all(0.0 < v <= MAX_SIZE for v in t["spacing"]):
        return "karoların aralığı sıfırdan büyük ve sonlu olmalı"
    return None


def system_assets():
    """The style library KentOS ships: its assets' ids and formats, read from its files."""
    out = {}
    for f in sorted((ROOT / "crates/native/style/assets").glob("*.kstil")):
        for item in json.loads(f.read_text(encoding="utf-8"))["items"]:
            if item.get("kind") == "asset":
                out[item["id"]] = item.get("format")
    return out


PROJECT_PATTERNS = [
    {"name": "TUGLA", "description": "Tuğla örgü", "unit": "mm",
     "lines": [{"angle": 0.0, "origin": [0.0, 0.0], "offset": [0.0, 6.35]},
               {"angle": 90.0, "origin": [0.0, 0.0], "offset": [6.35, 6.35], "dashes": [6.35, -6.35]}]},
    {"name": "PARKE", "unit": "drawing", "source": "ofis.pat",
     "lines": [{"angle": 0.0, "origin": [0.0, 0.0], "offset": [0.2, 0.1], "dashes": [0.3, -0.1]}]},
    {"name": "ESKI", "unit": "inch", "lines": [{"angle": 45.0, "origin": [0.0, 0.0], "offset": [0.0, 0.125]}]},
]
FILE = ("*TUGLA, Tuğla (dosyadan)\n0, 0,0, 0,10\n"
        "*CIM, Çim\n60, 0,0, 2,4, 1,-3\n120, 0,0, 2,4, 1,-3\n"
        "*NOKTA\n0, 0,0, 1,1, 0,-1\n")
BAD_FILE = "*IYI\n0,0,0,0,1\n*KOTU\n0,0,0,0,x\n*SIFIR\n0,0,0,1,0\n"


def commands():
    T = _tree_module()
    node, step, completed, failed, VALID = T.node, T.step, T.completed, T.failed, T.VALID
    layers = [node("tarama", "Tarama")]
    entities = [{"kind": "hatch", "id": 1, "layerId": "tarama", "attrs": {},
                 "ring": [{"x": T.X, "y": T.Y}, {"x": T.X + 10, "y": T.Y}, {"x": T.X + 10, "y": T.Y + 8}, {"x": T.X, "y": T.Y + 8}],
                 "pattern": {"type": "pattern", "angle": 0.0, "spacing": 1.0, "name": "TUGLA", "scale": 0.1,
                             "lines": PROJECT_PATTERNS[0]["lines"]}}]
    ids = [e["id"] for e in entities]

    def setup(patterns=PROJECT_PATTERNS, **more):
        return T.setup(layers, entities, "tarama", hatchPatterns=patterns, **more)

    def done(**kw):
        out = {"changed": False, "added": [], "replaced": [], "skipped": [], "removed": [], "problems": []}
        out.update(kw)
        out["revision"] = "$current"
        return out

    def wrote(name, input_, output, patterns, setup_doc=None):
        d = setup_doc or setup()
        return {"name": name, "setup": d, "steps": [
            step("plan", input_, completed(output), {"revision": "same"}),
            step("execute", input_, completed(output),
                 {"ids": [e["id"] for e in d["entities"]], "settings": {"hatchPatterns": patterns or None},
                  "dirty": output["changed"], "canUndo": False})]}

    def refused(name, input_, code, message, path, setup_doc=None):
        d = setup_doc or setup()
        return {"name": name, "setup": d, "steps": [step("execute", input_, failed(code, message, path), T.unchanged(d["layers"], ids))]}

    read = read_pat(FILE, "mm", "kentos.pat")
    tugla_file, cim, nokta = read["patterns"]
    out = []
    out.append(wrote("Yükle: dosyanın yeni desenleri eklenir, projede aynı adlı olan kalır",
                     {"operation": "load", "pat": FILE, "source": "kentos.pat"},
                     done(changed=True, added=["CIM", "NOKTA"], skipped=["TUGLA"]), PROJECT_PATTERNS + [cim, nokta]))
    out.append(wrote("Yükle: replace ile aynı adlı olan yerinde değişir",
                     {"operation": "load", "pat": FILE, "source": "kentos.pat", "replace": True},
                     done(changed=True, added=["CIM", "NOKTA"], replaced=["TUGLA"]), [tugla_file] + PROJECT_PATTERNS[1:] + [cim, nokta]))
    out.append(wrote("Yükle: yalnız adı verilenler (harf büyüklüğüne bakılmaz)",
                     {"operation": "load", "pat": FILE, "source": "kentos.pat", "names": ["cim"]},
                     done(changed=True, added=["CIM"]), PROJECT_PATTERNS + [cim]))
    out.append(wrote("Yükle: dosyada olmayan ad söylenir",
                     {"operation": "load", "pat": FILE, "source": "kentos.pat", "names": ["CIM", "YOK"]},
                     done(changed=True, added=["CIM"], problems=[{"line": 0, "message": "“YOK” dosyada yok"}]), PROJECT_PATTERNS + [cim]))
    inch = read_pat(FILE, "inch", "kentos.pat")["patterns"]
    out.append(wrote("Yükle: inç birimiyle; sayılar yazıldığı gibi",
                     {"operation": "load", "pat": FILE, "source": "kentos.pat", "unit": "inch", "names": ["NOKTA"]},
                     done(changed=True, added=["NOKTA"]), PROJECT_PATTERNS + [inch[2]]))
    drawing = read_pat(FILE, "drawing", "kentos.pat")["patterns"]
    out.append(wrote("Yükle: çizim birimiyle",
                     {"operation": "load", "pat": FILE, "source": "kentos.pat", "unit": "drawing", "names": ["CIM"]},
                     done(changed=True, added=["CIM"]), PROJECT_PATTERNS + [drawing[1]]))
    bad = read_pat(BAD_FILE, "mm", "bozuk.pat")
    out.append(wrote("Yükle: okunmayan satırlar söylenir, okunanlar alınır",
                     {"operation": "load", "pat": BAD_FILE, "source": "bozuk.pat"},
                     done(changed=True, added=["IYI"], problems=bad["problems"]), PROJECT_PATTERNS + bad["patterns"]))
    tek = read_pat("*TEK\n0,0,0,0,2\n", "mm", "dosya.pat")["patterns"][0]
    out.append(wrote("Yükle: kaynak verilmezse dosya.pat, birim verilmezse mm",
                     {"operation": "load", "pat": "*TEK\n0,0,0,0,2\n"}, done(changed=True, added=["TEK"]), PROJECT_PATTERNS + [tek]))
    out.append(wrote("Yükle: hiçbiri okunmazsa değişen yok",
                     {"operation": "load", "pat": "*KOTU\n0,0\n"},
                     done(problems=read_pat("*KOTU\n0,0\n", "mm", "dosya.pat")["problems"]), PROJECT_PATTERNS))
    out.append(wrote("Yükle: deseni olmayan projeye",
                     {"operation": "load", "pat": FILE, "source": "kentos.pat"},
                     done(changed=True, added=["TUGLA", "CIM", "NOKTA"]), [tugla_file, cim, nokta], setup_doc=setup([])))
    yeni = {"name": "ZIKZAK", "unit": "mm", "lines": [{"angle": 45.0, "origin": [0.0, 0.0], "offset": [0.0, 4.0], "dashes": [2.0, -1.0, 0.0, -1.0]}]}
    out.append(wrote("Ekle: yeni desen sona", {"operation": "add", "pattern": yeni}, done(changed=True, added=["ZIKZAK"]),
                     PROJECT_PATTERNS + [yeni]))
    tugla2 = {"name": "Tugla", "unit": "mm", "lines": [{"angle": 0.0, "origin": [0.0, 0.0], "offset": [0.0, 8.0]}]}
    out.append(wrote("Ekle: replace ile aynı adlı yerinde değişir", {"operation": "add", "pattern": tugla2, "replace": True},
                     done(changed=True, replaced=["Tugla"]), [tugla2] + PROJECT_PATTERNS[1:]))
    out.append(wrote("Sil: taramalar kendi tanımlarını taşır; kullanılan desen de silinir",
                     {"operation": "remove", "name": "tugla"}, done(changed=True, removed=["tugla"]), PROJECT_PATTERNS[1:]))
    out.append(wrote("Sil: son desen kalkınca liste yazılmaz", {"operation": "remove", "name": "ESKI"},
                     done(changed=True, removed=["ESKI"]), [], setup_doc=setup([PROJECT_PATTERNS[2]])))
    out.append(wrote("Dışa aktar: bütün desenler PAT metni olarak; çizim değişmez", {"operation": "export"},
                     done(pat=write_pat(PROJECT_PATTERNS)), PROJECT_PATTERNS))
    out.append(wrote("Dışa aktar: yalnız adı verilenler, projenin sırasıyla", {"operation": "export", "names": ["eski", "PARKE"]},
                     done(pat=write_pat(PROJECT_PATTERNS[1:])), PROJECT_PATTERNS))
    out.append({"name": "Doğrula: yazmaz", "setup": setup(),
                "steps": [step("validate", {"operation": "remove", "name": "PARKE"}, VALID, T.unchanged(layers, ids))]})
    out.append(refused("yükle: metin yok", {"operation": "load"}, "no_pat", "Yüklenecek PAT dosyasının metnini verin (pat).", "pat"))
    out.append(refused("yükle: boş metin", {"operation": "load", "pat": " \n"}, "no_pat", "Yüklenecek PAT dosyasının metnini verin (pat).", "pat"))
    out.append(refused("ekle: desen yok", {"operation": "add"}, "no_definition", "Eklenecek tarama desenini verin (pattern).", "pattern"))
    out.append(refused("ekle: aynı adlı var", {"operation": "add", "pattern": tugla2}, "invalid_hatch_pattern",
                       "“Tugla” adlı tarama deseni projede var. Değiştirmek için replace verin ya da başka bir ad seçin.", "pattern"))
    zero = {"name": "SIFIR", "unit": "mm", "lines": [{"angle": 0.0, "origin": [0.0, 0.0], "offset": [1.0, 0.0]}]}
    out.append(refused("ekle: dy 0", {"operation": "add", "pattern": zero}, "invalid_hatch_pattern",
                       "Tarama deseni geçersiz: " + patterns_problem([zero]) + ".", "pattern"))
    empty = {"name": "BOS", "unit": "mm", "lines": []}
    out.append(refused("ekle: ailesiz", {"operation": "add", "pattern": empty}, "invalid_hatch_pattern",
                       "Tarama deseni geçersiz: " + patterns_problem([empty]) + ".", "pattern"))
    comma = {"name": "A,B", "unit": "mm", "lines": [{"angle": 0.0, "origin": [0.0, 0.0], "offset": [0.0, 1.0]}]}
    out.append(refused("ekle: adında virgül", {"operation": "add", "pattern": comma}, "invalid_hatch_pattern",
                       "Tarama deseni geçersiz: " + patterns_problem([comma]) + ".", "pattern"))
    many = {"name": "COK", "unit": "mm", "lines": [{"angle": 0.0, "origin": [0.0, 0.0], "offset": [0.0, 1.0],
                                                     "dashes": [1.0, -1.0] * 9}]}
    out.append(refused("ekle: 18 kesik", {"operation": "add", "pattern": many}, "invalid_hatch_pattern",
                       "Tarama deseni geçersiz: " + patterns_problem([many]) + ".", "pattern"))
    out.append(refused("sil: ad yok", {"operation": "remove"}, "empty_name", "Silinecek tarama deseninin adını verin (name).", "name"))
    out.append(refused("sil: projede yok", {"operation": "remove", "name": "YOK"}, "hatch_pattern_not_found",
                       "“YOK” adlı tarama deseni projede yok.", "name"))
    out.append(refused("dışa aktar: projede olmayan ad", {"operation": "export", "names": ["YOK"]}, "hatch_pattern_not_found",
                       "“YOK” adlı tarama deseni projede yok.", "names"))
    out.append(refused("geçersiz beklenen sürüm", {"operation": "remove", "name": "PARKE", "expectedRevision": "on iki"},
                       "invalid_revision", T.INVALID_REVISION, "expectedRevision"))
    out.append({**T.conflict_case("sürüm çakışması: hiçbir şey yazılmaz",
                                  step("execute", {"operation": "remove", "name": "PARKE"},
                                       completed(done(changed=True, removed=["PARKE"])), {"revision": "changed"}),
                                  {"operation": "remove", "name": "ESKI"}, {}), "setup": setup()})
    out += tile_cases(T, layers, entities, setup, done, refused)
    out += tile_pattern_cases(T, setup, done, refused)
    # Categories (docs/adr/9389): a pattern added in a category of two parts; an empty part and spaces refused.
    sorted_ = {"name": "SAZLIK", "unit": "mm", "category": "Arazi/Sulak alan",
               "lines": [{"angle": 0.0, "origin": [0.0, 0.0], "offset": [0.0, 3.0], "dashes": [2.0, -1.0]}]}
    out.append(wrote("Ekle: kategorili desen", {"operation": "add", "pattern": sorted_},
                     done(changed=True, added=["SAZLIK"]), PROJECT_PATTERNS + [sorted_]))
    for title, category in (("ekle: kategorinin boş parçası", "Arazi//Sulak alan"),
                            ("ekle: kategorinin parçasında boşluk", "Arazi / Sulak alan")):
        bad = {**sorted_, "category": category}
        out.append(refused(title, {"operation": "add", "pattern": bad}, "invalid_hatch_pattern",
                           "Tarama deseni geçersiz: " + patterns_problem([bad]) + ".", "pattern"))
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.hatchpatterns.edit", "commandVersion": 1,
            "title": "Tarama desenleri",
            "note": "Written by scripts/fixtures/hatch_pattern_file_cases.py from the PAT format's documentation, the contract's rules and docs/adr/0331 and 9387; do not edit by hand.",
            "setup": setup(), "cases": out}


# ── fromObjects: a pattern from a tile (docs/adr/9387, Seçimden desen oluştur) ──────────────────────────────────
#
# The rule, written from the ADR: the box repeats by the lattice (i·w, j·h). A segment, turned to run east (north when
# straight up), repeats along its line only when its direction is a lattice vector D = (p·w, q·h) of coprime p ≥ 0 and
# q (p = 0 only with q = 1). With r, s from the extended Euclid's x·p + y·q = 1 (s = x, r = −y, the iteration below),
# v = (r·w, s·h): the family's offset along is v·D/|D| taken modulo |D| upward, across w·h/|D|; it is drawn its length
# and left the rest of |D| (a whole line when as long). A dot is a family at 0°, offset (0, h), dashes (0, −w). Lengths
# are rounded once from 60 digits. Every number of a case here is reached with the operations the rule names, in its
# order; the angles are those whose degrees are exact (0, 90, ±45 on a square box).

import math as _math
from decimal import Decimal as _D, getcontext as _getcontext


def _hypot(x, y):
    _getcontext().prec = 60
    return float((_D(x) ** 2 + _D(y) ** 2).sqrt())


def _div_euclid(a, b):
    q = int(a / b) if a * b >= 0 else -(abs(a) // abs(b))
    r = a - q * b
    if r < 0:
        q = q - 1 if b > 0 else q + 1
    return q


def _partner(p, q):
    old_r, r = p, q
    old_x, x = 1, 0
    old_y, y = 0, 1
    while r != 0:
        k = _div_euclid(old_r, r)
        old_r, r = r, old_r - k * r
        old_x, x = x, old_x - k * x
        old_y, y = y, old_y - k * y
    sign = 1 if old_r > 0 else -1
    return -old_y * sign, old_x * sign


EXACT_DEGREES = {0.0, 90.0, 45.0, -45.0}


def tile_line(w, h, a, b):
    """The family of the segment a→b in a w × h box (coordinates from its corner), as the rule above; none when it does
    not repeat."""
    length = _hypot(b[0] - a[0], b[1] - a[1])
    if b[0] < a[0] or (b[0] == a[0] and b[1] < a[1]):
        a, b = b, a
    dx, dy = b[0] - a[0], b[1] - a[1]
    found = None
    for p in range(0, 65):
        for q in range(-64, 65):
            if (p == 0 and q != 1) or _math.gcd(p, abs(q)) != 1:
                continue
            # Exactly parallel (the cases' numbers are exact): p·w·dy == q·h·dx, the same way round.
            if p * w * dy == q * h * dx and p * w * dx + q * h * dy > 0:
                found = (p, q)
                break
        if found:
            break
    if not found:
        return None
    p, q = found
    big = [float(p) * w, float(q) * h]
    period = _hypot(big[0], big[1])
    r, s_ = _partner(p, q)
    v = [float(r) * w, float(s_) * h]
    along = _math.fmod((v[0] * big[0] + v[1] * big[1]) / period, period)
    if along < 0.0:
        along = along + period
    across = w * h / period
    angle = _math.degrees(_math.atan2(big[1], big[0]))
    assert angle in EXACT_DEGREES, angle
    line = {"angle": angle, "origin": [a[0], a[1]], "offset": [along, across]}
    if length < period * (1.0 - 1.0e-12):
        line["dashes"] = [length, -(period - length)]
    return line


def tile_dot(w, h, p):
    return {"angle": 0.0, "origin": [p[0], p[1]], "offset": [0.0, h], "dashes": [0.0, -w]}


def tile_clip(a, b, r):
    """The part of a→b in the box r = (x0, y0, x1, y1), and whether some was cut; none when all outside."""
    d = [b[0] - a[0], b[1] - a[1]]
    t0, t1 = 0.0, 1.0
    for pp, qq in ((-d[0], a[0] - r[0]), (d[0], r[2] - a[0]), (-d[1], a[1] - r[1]), (d[1], r[3] - a[1])):
        if pp == 0.0:
            if qq < 0.0:
                return None
        else:
            t = qq / pp
            if pp < 0.0:
                t0 = max(t0, t)
            else:
                t1 = min(t1, t)
    if t0 >= t1:
        return None
    at = lambda t: a if t == 0.0 else b if t == 1.0 else [a[0] + t * d[0], a[1] + t * d[1]]  # noqa: E731
    return at(t0), at(t1), t0 > 0.0 or t1 < 1.0


def tile_pattern(name, objects, box, k=1.0, unit="drawing"):
    """The pattern of `objects` (segments a→b and points, absolute) in `box` (absolute x0, y0, x1, y1) and the count cut
    away; numbers times `k`."""
    local = lambda q: [(q[0] - box[0]) * k, (q[1] - box[1]) * k]  # noqa: E731
    lines, outside = [], 0
    segments = [o for o in objects if o[0] == "segment"]
    dots = [o for o in objects if o[0] == "dot"]
    w, h = (box[2] - box[0]) * k, (box[3] - box[1]) * k
    for _, a, b in segments:
        cut = tile_clip(a, b, box)
        if cut is None:
            outside += 1
            continue
        ca, cb, was_cut = cut
        outside += 1 if was_cut else 0
        line = tile_line(w, h, local(ca), local(cb))
        assert line is not None
        if line not in lines:
            lines.append(line)
    for _, q in dots:
        if box[0] <= q[0] <= box[2] and box[1] <= q[1] <= box[3]:
            line = tile_dot(w, h, local(q))
            if line not in lines:
                lines.append(line)
        else:
            outside += 1
    return {"name": name, "unit": unit, "lines": lines}, outside


def tile_cases(T, layers, entities, setup, done, refused):
    step, completed, failed = T.step, T.completed, T.failed
    X, Y = T.X, T.Y
    B, Q, F = (X + 100, Y + 100), (X + 200, Y + 100), (X + 300, Y + 100)

    def P(o, x, y):
        return {"x": o[0] + x, "y": o[1] + y}

    def line(id_, o, a, b):
        return {"kind": "line", "id": id_, "layerId": "karo", "attrs": {}, "a": P(o, *a), "b": P(o, *b)}

    tile = [
        {"kind": "polyline", "id": 2, "layerId": "karo", "attrs": {}, "closed": True,
         "pts": [P(B, 0, 0), P(B, 20, 0), P(B, 20, 10), P(B, 0, 10)]},
        line(3, B, (0, 5), (20, 5)),
        line(4, B, (10, 0), (10, 5)),
        line(5, B, (0, 5), (0, 10)),
        {"kind": "point", "id": 6, "layerId": "karo", "attrs": {}, "p": P(B, 5, 2.5)},
        line(8, Q, (0, 0), (10, 10)),
        line(9, Q, (10, 0), (0, 10)),
        {"kind": "arc", "id": 10, "layerId": "karo", "attrs": {}, "c": P(Q, 5, 5), "r": 2.0, "a0": 0.0, "a1": 1.0},
        line(11, Q, (0, 0), (10, 3.7)),
        line(12, Q, (-5, 3), (15, 3)),
        line(13, F, (0, 0), (10, 0)),
    ]
    names = {2: "kutu", 3: "yatay", 4: "dikey", 5: "dikey2", 6: "nokta", 8: "capraz", 9: "capraz2", 10: "yay",
             11: "egri", 12: "tasan", 13: "tek"}
    karo_layers = layers + [T.node("karo", "Karo")]
    all_entities = entities + tile

    def tsetup(**more):
        return T.setup(karo_layers, all_entities, "tarama", hatchPatterns=PROJECT_PATTERNS, **more)

    def seg(id_):
        e = next(e for e in tile if e["id"] == id_)
        return ("segment", [e["a"]["x"], e["a"]["y"]], [e["b"]["x"], e["b"]["y"]])

    def captures(ids):
        return [step("captureUid", id=i, **{"as": names[i]}) for i in ids]

    def uids(ids):
        return [f"$uid:{names[i]}" for i in ids]

    ids_all = [e["id"] for e in all_entities]

    def wrote(name, input_, output, patterns, objects, warnings=(), d=None):
        d = d or tsetup()
        return {"name": name, "setup": d, "steps": captures(objects) + [
            step("plan", input_, completed(output, warnings), {"revision": "same"}),
            step("execute", input_, completed(output, warnings),
                 {"ids": ids_all, "settings": {"hatchPatterns": patterns}, "dirty": True, "canUndo": False})]}

    def stopped(name, input_, code, message, path, objects=()):
        d = tsetup()
        return {"name": name, "setup": d, "steps": captures(objects) + [
            step("execute", input_, failed(code, message, path), T.unchanged(d["layers"], ids_all))]}

    out = []
    brick_box = (B[0], B[1], B[0] + 20, B[1] + 10)
    brick, _ = tile_pattern("TUGLA2", [seg(3), seg(4), seg(5), ("dot", [B[0] + 5, B[1] + 2.5])], brick_box)
    out.append(wrote("Seçimden: kapalı dikdörtgen karonun kutusu; yatay ve dikey çizgiler, nokta",
                     {"operation": "fromObjects", "name": "TUGLA2", "uids": uids([2, 3, 4, 5, 6])},
                     done(changed=True, added=["TUGLA2"]), PROJECT_PATTERNS + [brick], [2, 3, 4, 5, 6]))
    square = (Q[0], Q[1], Q[0] + 10, Q[1] + 10)
    cross, cut = tile_pattern("CAPRAZ", [seg(8), seg(9), seg(12)], square)
    assert cut == 1
    outside = {"code": "tile_outside", "path": "uids",
               "message": "Karonun kutusunun dışında kalan 1 çizgi ya da nokta (ya da parçası) desene alınmadı."}
    tile_input = {"operation": "fromObjects", "name": "CAPRAZ", "uids": uids([8, 9, 12]),
                  "tile": {"min": P(Q, 0, 0), "max": P(Q, 10, 10)}}
    out.append(wrote("Seçimden: verilen kutuda iki köşegen; kutudan taşan çizgi kesilir ve söylenir", tile_input,
                     done(changed=True, added=["CAPRAZ"]), PROJECT_PATTERNS + [cross], [8, 9, 12], [outside]))
    diagonal, _ = tile_pattern("KOSEGEN", [seg(8)], square)
    out.append(wrote("Seçimden: kutu verilmez ve dikdörtgen yoksa nesnelerin kutusu",
                     {"operation": "fromObjects", "name": "KOSEGEN", "uids": uids([8])},
                     done(changed=True, added=["KOSEGEN"]), PROJECT_PATTERNS + [diagonal], [8]))
    paper_doc = T.setup(karo_layers, all_entities, "tarama", hatchPatterns=PROJECT_PATTERNS, plotScale=200)
    paper, _ = tile_pattern("YATAY", [seg(3)], brick_box, k=1.0 / (200 / 1000.0), unit="mm")
    out.append(wrote("Seçimden: kâğıtta mm; karo çizim ölçeğiyle okunur (1:200'de 1 m 5 mm)",
                     {"operation": "fromObjects", "name": "YATAY", "unit": "mm", "uids": uids([2, 3])},
                     done(changed=True, added=["YATAY"]), PROJECT_PATTERNS + [paper], [2, 3], d=paper_doc))
    replaced, _ = tile_pattern("Tugla", [seg(3)], brick_box)
    out.append(wrote("Seçimden: replace ile aynı adlı desen yerinde değişir",
                     {"operation": "fromObjects", "name": "Tugla", "replace": True, "uids": uids([2, 3])},
                     done(changed=True, replaced=["Tugla"]), [replaced] + PROJECT_PATTERNS[1:], [2, 3]))
    out.append({"name": "Seçimden: doğrula yazmaz, uyarıyı söyler", "setup": tsetup(), "steps": captures([8, 9, 12]) + [
        step("validate", tile_input, {"status": "completed", "output": None, "warnings": [outside]},
             T.unchanged(karo_layers, ids_all))]})
    out.append(stopped("seçimden: ad yok", {"operation": "fromObjects", "uids": uids([3])}, "empty_name",
                       "Yeni desenin adını verin (name).", "name", [3]))
    out.append(stopped("seçimden: aynı adlı var", {"operation": "fromObjects", "name": " parke ", "uids": uids([3])},
                       "invalid_hatch_pattern",
                       "“parke” adlı tarama deseni projede var. Değiştirmek için replace verin ya da başka bir ad seçin.",
                       "name", [3]))
    out.append(stopped("seçimden: nesne yok", {"operation": "fromObjects", "name": "X"}, "no_entities",
                       "Desen olacak nesne verilmedi. En az bir nesnenin kalıcı kimliğini verin.", "uids"))
    out.append(stopped("seçimden: kimlik değil", {"operation": "fromObjects", "name": "X", "uids": ["abc"]}, "invalid_uid",
                       "“abc” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir "
                       "(01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da "
                       "çizimden alın.", "uids[0]"))
    gone = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e99"
    out.append(stopped("seçimden: çizimde olmayan nesne", {"operation": "fromObjects", "name": "X", "uids": [gone]},
                       "entity_not_found", f"“{gone}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin "
                       "olabilir. Var olan bir nesnenin kimliğini verin.", "uids[0]"))
    out.append(stopped("seçimden: yay desen olmaz", {"operation": "fromObjects", "name": "X", "uids": uids([3, 10])},
                       "tile_not_linework", "“$uid:yay” bir yay; desen yalnız doğru çizgilerden ve noktalardan olur. "
                       "Onu kısa doğrulara bölün ya da seçimden çıkarın.", "uids[1]", [3, 10]))
    out.append(stopped("seçimden: tek yatay çizginin kutusu düz", {"operation": "fromObjects", "name": "X",
                                                                   "uids": uids([13])},
                       "invalid_tile", "Seçimin kutusu bir doğrultuda sıfır. Karonun kutusunu bir dikdörtgenle çizip "
                       "seçime katın ya da tile verin.", "tile", [13]))
    out.append(stopped("seçimden: kutunun min'i max'ın sağ üstünde",
                       {"operation": "fromObjects", "name": "X", "uids": uids([3]),
                        "tile": {"min": P(B, 10, 10), "max": P(B, 0, 0)}},
                       "invalid_tile", "Karonun kutusu (tile) sonlu sayılarla, min'i max'ın sol altında verilmeli.",
                       "tile", [3]))
    out.append(stopped("seçimden: kutuda bir şey yok",
                       {"operation": "fromObjects", "name": "X", "uids": uids([3]),
                        "tile": {"min": P(B, 500, 500), "max": P(B, 510, 510)}},
                       "tile_empty", "Karonun kutusunun içinde desen olacak çizgi ya da nokta yok. Kutunun içine çizin "
                       "ya da kutuyu büyütün.", "uids", [3]))
    out.append(stopped("seçimden: karonun tekrarlamadığı yönde çizgi",
                       {"operation": "fromObjects", "name": "X", "uids": uids([11]),
                        "tile": {"min": P(Q, 0, 0), "max": P(Q, 10, 10)}},
                       "tile_not_repeating", "“$uid:egri” nesnesinin bir çizgisi karonun kendini tekrarladığı bir yönde "
                       "değil: bir sonraki karoda sürmez. Çizginin uçlarını karonun köşelerine ya da kenarlarını eşit "
                       "bölen noktalara koyun.", "uids[0]", [11]))
    return out


# ── Tile patterns (docs/adr/9388): a drawing of the style library laid out in rows instead of line families ─────────

PNG = ("data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEklEQVR4nGP4z8DwHxkzEC4AAAzu"
       "D/H9QpdjAAAAAElFTkSuQmCC")


def tile_pattern_cases(T, setup, done, refused):
    step, completed = T.step, T.completed
    assets = system_assets()
    tree = "genel.svg.agac"
    assert assets.get(tree) == "svg", "the general library's tree pictogram"
    own = {"kind": "asset", "id": "proje.tugla", "name": "Tuğla dokusu", "path": ["Görüntüler"], "format": "png",
           "data": PNG, "width": 2, "height": 2}

    def tsetup():
        d = setup()
        d["styles"]["items"] = [copy.deepcopy(own)]
        return d

    def with_tile(name, tile, unit="mm"):
        return {"name": name, "unit": unit, "tile": tile}

    def found(asset, d):
        return any(i["id"] == asset for i in d["styles"]["items"]) or asset in assets

    def wrote(name, pattern, output, patterns, warnings=()):
        d = tsetup()
        input_ = {"operation": "add", "pattern": pattern}
        return {"name": name, "setup": d, "steps": [
            step("plan", input_, completed(output, warnings), {"revision": "same"}),
            step("execute", input_, completed(output, warnings),
                 {"ids": [e["id"] for e in d["entities"]], "settings": {"hatchPatterns": patterns}, "dirty": True,
                  "canUndo": False})]}

    def stopped(name, pattern, code, message, path):
        d = tsetup()
        return {"name": name, "setup": d, "steps": [
            step("execute", {"operation": "add", "pattern": pattern}, T.failed(code, message, path),
                 T.unchanged(d["layers"], [e["id"] for e in d["entities"]]))]}

    out = []
    trees = with_tile("AGACLIK", {"kind": "svg", "asset": tree, "size": 4.0, "spacing": [8.0, 7.0], "stagger": True})
    out.append(wrote("Ekle: SVG karolu desen; kitaplığın ağaç çizimi sıra sıra, kaydırmalı", trees,
                     done(changed=True, added=["AGACLIK"]), PROJECT_PATTERNS + [trees]))
    bricks = with_tile("TUGLA-DOKU", {"kind": "raster", "asset": "proje.tugla", "size": 2.0}, unit="drawing")
    out.append(wrote("Ekle: görüntü karolu desen; projenin kitaplığındaki PNG kenar kenara", bricks,
                     done(changed=True, added=["TUGLA-DOKU"]), PROJECT_PATTERNS + [bricks]))
    lost = with_tile("YOK-KARO", {"kind": "svg", "asset": "kullanici.svg.cicek", "size": 3.0})
    assert not found("kullanici.svg.cicek", tsetup())
    out.append(wrote("Ekle: çizimi kitaplıklarda olmayan karo kimliğiyle yazılır, söylenir", lost,
                     done(changed=True, added=["YOK-KARO"]), PROJECT_PATTERNS + [lost],
                     [{"code": "tile_asset_not_found", "path": "pattern.tile.asset",
                       "message": "Karonun çizimi “kullanici.svg.cicek” projenin ve KentOS'un kitaplığında "
                                  "bulunamadı; kimliğiyle yazıldı, bulunana kadar tarama boş çizilir."}]))
    # Export: PAT holds families only; the tile pattern is left out.
    d = tsetup()
    d["settings"]["hatchPatterns"] = PROJECT_PATTERNS + [trees]
    ids = [e["id"] for e in d["entities"]]
    out.append({"name": "Dışa aktar: karolu desen PAT'a yazılmaz", "setup": d, "steps": [
        step("execute", {"operation": "export"}, completed(done(pat=write_pat(PROJECT_PATTERNS + [trees]))),
             {"ids": ids, "settings": {"hatchPatterns": PROJECT_PATTERNS + [trees]}, "dirty": False})]})
    wrong = with_tile("YANLIS", {"kind": "raster", "asset": tree, "size": 2.0})
    out.append(stopped("ekle: görüntü karosunun çizimi SVG", wrong, "tile_asset_kind",
                       f"“{tree}” karonun türüne uymuyor: SVG karonun çizimi kitaplığın bir SVG çizimi, görüntü "
                       "karonunki bir PNG ya da JPEG görüntüsü olmalı.", "pattern.tile.asset"))
    for title, tile in [
        ("ekle: karonun boyu 0", {"kind": "svg", "asset": tree, "size": 0.0}),
        ("ekle: görüntü karosunun aralığı olmaz", {"kind": "raster", "asset": "proje.tugla", "size": 2.0,
                                                   "spacing": [3.0, 3.0]}),
        ("ekle: görüntü karosu kaydırılmaz", {"kind": "raster", "asset": "proje.tugla", "size": 2.0, "stagger": True}),
        ("ekle: SVG karoların aralığı 0", {"kind": "svg", "asset": tree, "size": 2.0, "spacing": [0.0, 3.0]}),
    ]:
        bad = with_tile("BOZUK", tile)
        out.append(stopped(title, bad, "invalid_hatch_pattern",
                           "Tarama deseni geçersiz: " + patterns_problem([bad]) + ".", "pattern"))
    both = {"name": "IKISI", "unit": "mm", "lines": [{"angle": 0.0, "origin": [0.0, 0.0], "offset": [0.0, 1.0]}],
            "tile": {"kind": "svg", "asset": tree, "size": 2.0}}
    out.append(stopped("ekle: karolu desenin ailesi olmaz", both, "invalid_hatch_pattern",
                       "Tarama deseni geçersiz: " + patterns_problem([both]) + ".", "pattern"))
    return out


def write_commands(check):
    path = ROOT / "fixtures/commands/v1/cad.hatchpatterns.edit.json"
    doc = commands()
    text = json.dumps(doc, ensure_ascii=False, indent=2) + "\n"
    if check:
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            print(f"{path.relative_to(ROOT)} yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)", file=sys.stderr)
            return 1
        print(f"{path.name} güncel: {len(doc['cases'])} durum.")
        return 0
    path.write_text(text, encoding="utf-8")
    print(f"yazıldı: {path.relative_to(ROOT)} ({len(doc['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main() | write_commands("--check" in sys.argv[1:]))
