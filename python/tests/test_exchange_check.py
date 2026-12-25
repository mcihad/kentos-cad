"""`file.exchange.check` (Dışa aktarma kaybı denetimi, docs/adr/1660) against an independent reader.

The drawing is fixtures/exchange/v1/devir.json (scripts/fixtures/exchange_drawing.py). Its DXF is written by KentOS
(`file.export.dxf`) and read by ezdxf, no KentOS code; what the file holds, by that reader, is held against the check's
report, which is KentOS's writer and reader together: the kinds that change, the curves kept, the measures lost, the
objects not written. Skipped where ezdxf is not installed.
"""

from __future__ import annotations

import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))

from kentos import cad  # noqa: E402

import kcad_v2_reference as kr  # noqa: E402

DRAWING = json.loads((ROOT / "fixtures/exchange/v1/devir.json").read_text("utf-8"))


def opened() -> cad.Document:
    return cad.Document.from_bytes(kr.container(kr.document(DRAWING)))


class ExchangeAgainstEzdxf(unittest.TestCase):
    def report(self, fmt: str) -> dict:
        w = cad.command("file.exchange.check")
        out = w.run(opened(), w.input_type.from_json({"format": fmt}), op="execute")
        self.assertIsNone(out.error, out.error and out.error.message)
        return out.output.to_json()

    def test_dxf_by_ezdxf(self) -> None:
        try:
            import ezdxf
        except ImportError:
            self.skipTest("ezdxf yok")
        folder = Path(tempfile.mkdtemp())
        try:
            w = cad.command("file.export.dxf")
            path = folder / "devir.dxf"
            out = w.run(opened(), w.input_type.from_json({"path": str(path)}), op="execute")
            self.assertIsNone(out.error, out.error and out.error.message)
            msp = ezdxf.readfile(str(path)).modelspace()
            kinds = sorted(e.dxftype() for e in msp)
            report = self.report("dxf")
            losses = {(l["kind"], l.get("detail")): l["count"] for l in report["losses"]}
            # The parcel's hole is a closed polyline of its own: the polygon becomes a polyline and one is extra.
            self.assertEqual(kinds.count("LWPOLYLINE") + kinds.count("POLYLINE"), 4)
            self.assertEqual(losses.get(("kindChanged", "polygon → polyline")), 1)
            self.assertEqual(losses.get(("extra", "polyline")), 1)
            self.assertIn("CIRCLE", kinds)
            self.assertIn("TEXT", kinds + [k.replace("MTEXT", "TEXT") for k in kinds])
            self.assertNotIn(("chorded", "polyline"), losses, "DXF keeps bulges")
            bulged = [e for e in msp if e.dxftype() == "LWPOLYLINE" and any(b for *_, b in e.get_points("xyseb"))]
            self.assertEqual(len(bulged), 1)
            self.assertEqual(losses.get(("mLost", None)), 1, "DXF has no M")
            self.assertEqual(report["notWritten"], [])
        finally:
            shutil.rmtree(folder, ignore_errors=True)


BLOCK_DRAWING = json.loads((ROOT / "fixtures/exchange/v1/devir-blok.json").read_text("utf-8"))


def opened_block() -> cad.Document:
    return cad.Document.from_bytes(kr.container(kr.document(BLOCK_DRAWING)))


def run_command(name: str, doc: cad.Document, args: dict) -> dict:
    w = cad.command(name)
    out = w.run(doc, w.input_type.from_json(args), op="execute")
    if out.error is not None:
        raise AssertionError(out.error.message)
    return out.output.to_json() if out.output is not None else {}


class BlocksTablesRelations(unittest.TestCase):
    """docs/adr/2380 on fixtures/exchange/v1/devir-blok.json: a block, a table and a relation of the project. What the
    file holds is read by ezdxf (the block and the table's anonymous block), no KentOS code; the check's rows are held
    against it."""

    def matrix(self) -> dict:
        return run_command("file.exchange.matrix", opened_block(), {})

    def test_the_rows_say_what_the_files_hold(self) -> None:
        m = self.matrix()
        rows = {r["aspect"]: {c["format"]: c["state"] for c in r["cells"]} for r in m["rows"]}
        for aspect, state in (("blocks", "kept"), ("tables", "kept"), ("relations", "lost")):
            self.assertEqual(rows[aspect], {"dxf": state}, aspect)

    def test_the_dxf_holds_the_block_and_draws_the_table_by_ezdxf(self) -> None:
        try:
            import ezdxf
        except ImportError:
            self.skipTest("ezdxf yok")
        folder = Path(tempfile.mkdtemp())
        try:
            path = folder / "devir.dxf"
            run_command("file.export.dxf", opened_block(), {"path": str(path)})
            x = ezdxf.readfile(str(path))
            inserts = [e for e in x.modelspace() if e.dxftype() == "INSERT"]
            origin = BLOCK_DRAWING["origin"]
            original = {e["kind"]: e for e in BLOCK_DRAWING["entities"] if e["kind"] in ("insert", "table")}
            rogar = [e for e in inserts if e.dxf.name == "Rögar"]
            self.assertEqual(len(rogar), 1)
            p = original["insert"]["p"]
            self.assertAlmostEqual(rogar[0].dxf.insert.x, p["x"], delta=1e-9)
            self.assertAlmostEqual(rogar[0].dxf.insert.y, p["y"], delta=1e-9)
            block = [(e.dxftype(), round(getattr(e.dxf, "radius", 0.0), 9), getattr(e.dxf, "text", None))
                     for e in x.blocks.get("Rögar")]
            self.assertEqual(block, [("CIRCLE", 0.75, None), ("TEXT", 0.0, "R")])
            # The table: an anonymous block drawing its lines and cells, its cells also in KentOS's data; another
            # program sees lines and texts, KentOS reads a table back.
            drawn = [e for e in inserts if e.dxf.name.startswith("*U")]
            self.assertEqual(len(drawn), 1)
            texts = [e.dxf.text for e in x.blocks.get(drawn[0].dxf.name) if e.dxftype() == "TEXT"]
            cells = original["table"]["cells"]
            self.assertEqual(texts, [c for row in cells for c in row])
            lines = [e for e in x.blocks.get(drawn[0].dxf.name) if e.dxftype() == "LINE"]
            self.assertEqual(len(lines), (len(cells) + 1) + (len(cells[0]) + 1))
            data = [t.value for t in drawn[0].get_xdata("KENTOS") if t.code == 1000]
            self.assertEqual(json.loads(data[data.index("table") + 1])["cells"], cells)
            t = original["table"]["p"]
            self.assertAlmostEqual(drawn[0].dxf.insert.x, t["x"], delta=1e-9)
            self.assertAlmostEqual(drawn[0].dxf.insert.y, t["y"], delta=1e-9)
            self.assertEqual(origin, BLOCK_DRAWING["origin"])
        finally:
            shutil.rmtree(folder, ignore_errors=True)


# Docs/adr/1880: a matrix cell's rules, written here from the ADR, not from KentOS's code.
FIRST = {
    "kinds": [("kindChanged", "converted")],
    "curves": [("chorded", "approximated")],
    "z": [("zLost", "lost"), ("zAdded", "added")],
    "m": [("mLost", "lost")],
    "attributes": [("attrLost", "lost"), ("attrChanged", "converted"), ("attrAdded", "added")],
    "style": [("styleLost", "lost")],
    "identity": [("identityLost", "lost")],
    "extra": [("extra", "added")],
    "relations": [("relationLost", "lost")],
}
# Docs/adr/2380: an object kind's row (inserts, tables): lost when not written, else converted when read back as
# another kind or changed.
PARTS = {"blocks": ("insert", "blockChanged"), "tables": ("table", "tableChanged")}


def expected_cell(check: dict, aspect: str) -> tuple[str, int]:
    if aspect == "objects":
        n = sum(k["count"] for k in check["notWritten"])
        return ("lost" if n else "kept"), n
    if aspect == "position":
        above = check["numeric"]["above"]
        return ("approximated" if above else "kept"), above
    # GIS-039 (docs/adr/1096): the curves' shape, the length and the area beyond what the tolerance allows.
    if aspect in ("shape", "length", "area"):
        above = check["numeric"].get(f"{aspect}Above", 0)
        return ("converted" if above else "kept"), above
    if aspect in PARTS:
        kind, changed = PARTS[aspect]
        n = sum(k["count"] for k in check["notWritten"] if k["kind"] == kind)
        if n:
            return "lost", n
        n = sum(l["count"] for l in check["losses"] if l["kind"] == "kindChanged"
                and (l.get("detail") or "").startswith(f"{kind} → "))
        if n:
            return "converted", n
        n = sum(l["count"] for l in check["losses"] if l["kind"] == changed)
        return ("converted" if n else "kept"), n
    for kind, state in FIRST[aspect]:
        n = sum(l["count"] for l in check["losses"] if l["kind"] == kind)
        if n:
            return state, n
    return "kept", 0


class MatrixFromTheChecks(unittest.TestCase):
    """`file.exchange.matrix` (docs/adr/1880): its checks are `file.exchange.check`'s (which the
    tests above hold to the file), and every cell follows the ADR's rules from its format's check."""

    def test_the_matrix_reads_each_format_s_check_by_the_rules(self) -> None:
        for drawing in (opened, opened_block):
            w = cad.command("file.exchange.matrix")
            out = w.run(drawing(), w.input_type.from_json({}), op="execute")
            self.assertIsNone(out.error, out.error and out.error.message)
            m = out.output.to_json()
            formats = [c["format"] for c in m["checks"]]
            self.assertEqual(formats, ["dxf"])
            check = cad.command("file.exchange.check")
            for c in m["checks"]:
                alone = check.run(drawing(), check.input_type.from_json({"format": c["format"]}),
                                  op="execute").output.to_json()
                self.assertEqual(c, alone, c["format"])
            aspects = ["objects", "kinds", "curves", "z", "m", "attributes", "style", "identity", "position", "shape",
                       "length", "area", "extra", "blocks", "tables", "relations"]
            self.assertEqual([r["aspect"] for r in m["rows"]], aspects)
            for row in m["rows"]:
                for cell, c in zip(row["cells"], m["checks"]):
                    self.assertEqual(cell["format"], c["format"])
                    self.assertEqual((cell["state"], cell["count"]), expected_cell(c, row["aspect"]),
                                     f"{drawing.__name__} {row['aspect']} {c['format']}")


if __name__ == "__main__":
    unittest.main()
