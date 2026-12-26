"""A drawing from Python end to end (docs/adr/0131):
polygon oluştur → ölç → katmana ata → kaydet, and what goes wrong on the way."""

from __future__ import annotations

import json
import tempfile
import unittest
import warnings
from pathlib import Path

import kentos.cad as cad
from drawing_files import kcad, read_file

SQUARE = [(423500, 4512300), (423520, 4512300), (423520, 4512312.5), (423500, 4512312.5)]
ROOT = Path(__file__).resolve().parents[2]
# A drawing with a hidden layer (gizli) and a locked one (kilitli), the shared command cases' own.
FIXTURE = json.loads((ROOT / "fixtures/commands/v1/cad.circle.create.json").read_text(encoding="utf-8"))


def fixture_drawing() -> cad.Document:
    return cad.Document.from_bytes(json.dumps(FIXTURE["setup"]).encode())


def new() -> cad.Document:
    # A project's file keeps its objects.
    return cad.Document.new("Ada 101", srid=5256)


def other_layer(doc: cad.Document) -> cad.LayerNode:
    return next(n for n in doc.all_layers() if n.id != doc.active_layer and not n.locked and n.visible)


class Acceptance(unittest.TestCase):
    def test_polygon_measured_moved_saved_and_read_back(self) -> None:
        doc = new()
        info = doc.info()
        self.assertEqual(info.settings.srid, 5256)
        self.assertEqual(info.objects, 0)
        layer = doc.active_layer

        plan = cad.polygon.create.plan(doc, layer_id=layer, pts=SQUARE)
        self.assertIsInstance(plan, cad.PolygonPlan)
        self.assertIsInstance(plan.entity, cad.PolygonEntity)
        self.assertEqual(plan.entity.kind, "polygon")
        self.assertEqual(len(doc), 0, "a plan writes nothing")

        made = cad.polygon.create(doc, layer_id=layer, pts=SQUARE, expected_revision=plan.revision)
        self.assertIsInstance(made, cad.PolygonCreated)
        m = doc.measure(made.uid)
        self.assertEqual((m.kind, m.area, m.length), ("polygon", 250.0, 65.0))
        self.assertEqual(m.bounds, cad.Bounds(min_x=423500, min_y=4512300, max_x=423520, max_y=4512312.5))

        target = other_layer(doc)
        moved = cad.entities.set(doc, uids=[made.uid], operation=cad.PropertiesOperation.LAYER, layer_id=target.id)
        self.assertEqual(moved.changed, [made.uid])
        self.assertEqual(doc.entity(made.uid).entity.layer_id, target.id)

        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "ada.dxf"
            saved = doc.save(path)
            self.assertEqual(saved.path, path)
            self.assertGreater(saved.bytes, 0)
            self.assertFalse(doc.dirty)
            back = cad.Document.open(path)
            self.assertEqual(len(back), 1)
            self.assertEqual(back.measure(made.uid).area, 250.0)
            record = back.entity(made.uid)
            self.assertIsInstance(record.entity, cad.PolygonEntity)
            self.assertEqual(record.entity.layer_id, target.id)
            self.assertEqual(cad.Document.from_bytes(back.to_bytes()).measure(made.uid).area, 250.0)

    def test_the_sheet_book_is_kept_by_open_and_save(self) -> None:
        """The project's sheet book (docs/adr/0251) goes with the drawing: opened, edited and saved, the file still
        holds it bit for bit, as the independent reader (tools/kcad/kcad.py) reads it."""
        sample = ROOT / "fixtures/kcad/v2/sheets.kcad"
        want = kcad.read(sample.read_bytes())[1]["sheets"]
        doc = cad.Document.from_bytes(sample.read_bytes())
        cad.point.create(doc, layer_id=doc.active_layer, p=(500010, 4400010))
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "paftali.dxf"
            doc.save(path)
            got = read_file(path)[1]
        self.assertEqual(got["sheets"], want)
        self.assertEqual(len(got["entities"]), 2)

    def test_a_plan_written_later_is_a_conflict(self) -> None:
        doc = new()
        plan = cad.polygon.create.plan(doc, layer_id=doc.active_layer, pts=SQUARE)
        cad.point.create(doc, layer_id=doc.active_layer, p=(1, 2))
        with self.assertRaises(cad.RevisionConflict) as caught:
            cad.polygon.create(doc, layer_id=doc.active_layer, pts=SQUARE, expected_revision=plan.revision)
        self.assertEqual(caught.exception.revision, doc.revision)
        self.assertEqual(len(doc), 1)


class Groups(unittest.TestCase):
    def test_a_failed_script_leaves_nothing_and_a_whole_one_is_one_step(self) -> None:
        doc = new()
        with self.assertRaises(ZeroDivisionError):
            with doc.group("Betik"):
                for _ in range(3):
                    cad.polygon.create(doc, layer_id=doc.active_layer, pts=SQUARE)
                1 / 0  # noqa: B018
        self.assertEqual(len(doc), 0)
        with doc.group("Betik"):
            for _ in range(3):
                cad.polygon.create(doc, layer_id=doc.active_layer, pts=SQUARE)
        self.assertEqual(len(doc), 3)
        self.assertEqual(doc.undo(), "Betik")
        self.assertEqual(len(doc), 0)
        self.assertEqual(doc.redo(), "Betik")
        self.assertEqual(len(doc), 3)

    def test_no_group_in_a_group_and_no_save_in_one(self) -> None:
        doc = new()
        with doc.group("Dış"):
            with self.assertRaises(cad.Busy):
                with doc.group("İç"):
                    pass
            with self.assertRaises(cad.Busy):
                doc.save(Path(tempfile.gettempdir()) / "kentos-hic-yazilmaz.dxf")


class Refusals(unittest.TestCase):
    def test_the_commands_refusal_raises_with_its_code_and_field(self) -> None:
        doc = new()
        with self.assertRaises(cad.CommandFailed) as caught:
            cad.polygon.create(doc, layer_id="yok-boyle-katman", pts=SQUARE)
        self.assertEqual(caught.exception.code, "layer_not_found")
        with self.assertRaises(cad.CommandFailed) as caught:
            cad.polygon.create(doc, layer_id=doc.active_layer, pts=SQUARE[:2])
        self.assertEqual(caught.exception.code, "too_few_corners")
        self.assertEqual(caught.exception.path, "pts")

    def test_run_gives_the_whole_answer_without_raising(self) -> None:
        doc = new()
        out = cad.polygon.create.run(doc, cad.PolygonCreate(layer_id="yok", pts=[cad.Vec2(0, 0)]))
        self.assertFalse(out.ok)
        self.assertEqual(out.status, "failed")
        self.assertIsInstance(out.error, cad.CommandFailed)

    def test_a_hidden_layer_is_written_with_a_warning_and_a_locked_one_not_at_all(self) -> None:
        doc = fixture_drawing()
        with warnings.catch_warnings(record=True) as seen:
            warnings.simplefilter("always")
            cad.circle.create(doc, layer_id="gizli", c=(487020, 4420015), r=7.5)
        notes = [w.message for w in seen if isinstance(w.message, cad.CommandWarning)]
        self.assertEqual([(n.code, n.command) for n in notes], [("layer_hidden", "cad.circle.create")])
        self.assertEqual(seen[0].filename, __file__, "the warning points at the caller")
        checked = cad.circle.create.validate(doc, layer_id="gizli", c=(0, 0), r=1)
        self.assertEqual([(n.code, n.path) for n in checked], [("layer_hidden", "layerId")])
        before = doc.revision
        with self.assertRaises(cad.CommandFailed) as caught:
            cad.circle.create(doc, layer_id="kilitli", c=(0, 0), r=1)
        self.assertEqual(caught.exception.code, "layer_locked")
        self.assertEqual(doc.revision, before)

    def test_a_kcad_file_is_neither_opened_nor_written(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "eski.kcad"
            path.write_bytes(new().to_bytes())
            held = path.read_bytes()
            with self.assertRaises(cad.FileError) as opened:
                cad.Document.open(path)
            self.assertEqual(opened.exception.code, "file_unreadable")
            self.assertIn("DWG, DXF ve NCZ", str(opened.exception))
            doc = new()
            for target in (path, Path(tmp) / "yeni.kcad"):
                with self.subTest(target=target.name), self.assertRaises(cad.FileError) as saved:
                    doc.save(target)
                self.assertEqual(saved.exception.code, "invalid_file_path")
                self.assertIn("DWG ya da DXF", str(saved.exception))
            self.assertIsNone(doc.info().path, "a refused save gives the drawing no file")
            self.assertEqual(path.read_bytes(), held)
            self.assertEqual([p.name for p in Path(tmp).iterdir()], ["eski.kcad"])

    def test_the_hosts_refusals_are_typed(self) -> None:
        doc = new()
        with self.assertRaises(cad.NotRunHere) as unknown:
            doc.run("cad.yok", {})
        self.assertEqual(unknown.exception.code, "unknown_command")
        with self.assertRaises(cad.InvalidInput):
            doc.run("cad.polygon.create", {"layerId": 3})
        with self.assertRaises(cad.InvalidInput) as nan:
            cad.polygon.create(doc, layer_id=doc.active_layer, pts=[(0, 0), (float("nan"), 1), (2, 2)])
        self.assertEqual(nan.exception.code, "not_finite")
        with self.assertRaises(cad.UnknownObject):
            doc.measure("01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f")
        with self.assertRaises(cad.InvalidInput):
            doc.measure("bir-kimlik-degil")
        with self.assertRaises(cad.UnknownSystem):
            cad.Document.new(srid=4)
        with self.assertRaises(cad.FileError):
            cad.Document.open("/yok/boyle/bir/dosya.dxf")
        with self.assertRaises(cad.FileError):
            cad.Document.from_bytes(b"bu bir cizim degil")

    def test_a_new_drawing_has_nowhere_to_save_until_told(self) -> None:
        with self.assertRaises(cad.FileError) as caught:
            new().save()
        self.assertEqual(caught.exception.code, "no_path")

    def test_a_dwg_and_a_dxf_keep_the_drawing_and_save_over_themselves(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            for name in ("plan.dwg", "plan.dxf"):
                path = Path(tmp) / name
                doc = new()
                shape = cad.polygon.create(doc, layer_id=doc.active_layer, pts=SQUARE).uid
                saved = doc.save(path)
                self.assertEqual(saved.path, path)
                self.assertIsNotNone(saved.report)
                first = path.read_bytes()
                again = cad.Document.open(path)
                self.assertEqual(again.to_bytes(), doc.to_bytes(), "the same drawing")
                self.assertEqual([r.uid for r in again.page().items], [shape])
                cad.line.create(again, layer_id=again.active_layer, a=(0, 0), b=(10, 0))
                again.save()
                self.assertEqual((Path(tmp) / f"{name}.bak").read_bytes(), first)
                self.assertEqual(len(cad.Document.open(path).page().items), 2)

    def test_another_programs_drawing_and_an_ncz_are_not_written_over(self) -> None:
        source = Path(__file__).parents[2] / "fixtures/formats/v1/dxf-units/mm.dxf"
        with tempfile.TemporaryDirectory() as tmp:
            office = Path(tmp) / "ofis.dxf"
            office.write_bytes(source.read_bytes())
            for path, code in ((office, "source_overwrite"), (Path(tmp) / "x.ncz", "invalid_file_path")):
                with self.assertRaises(cad.FileError) as caught:
                    new().save(path)
                self.assertEqual(caught.exception.code, code)
            self.assertEqual(office.read_bytes(), source.read_bytes())

    def test_another_programs_drawing_opened_here_is_saved_into_its_file(self) -> None:
        source = Path(__file__).parents[2] / "fixtures/exchange/v1/set.dxf"
        with tempfile.TemporaryDirectory() as tmp:
            office = Path(tmp) / "ofis.dxf"
            office.write_bytes(source.read_bytes())
            doc = cad.Document.open(office)
            count = len(doc.page().items)
            cad.line.create(doc, layer_id=doc.active_layer, a=(0, 0), b=(10, 0))
            self.assertEqual(doc.save().path, office)
            self.assertEqual((Path(tmp) / "ofis.dxf.bak").read_bytes(), source.read_bytes())
            self.assertEqual(len(cad.Document.open(office).page().items), count + 1)


class Reading(unittest.TestCase):
    def test_pages_kinds_boxes_and_layers(self) -> None:
        doc = new()
        layer = doc.active_layer
        uids = [cad.polygon.create(doc, layer_id=layer, pts=SQUARE).uid for _ in range(5)]
        line = cad.line.create(doc, layer_id=layer, a=(0, 0), b=(10, 0))
        first = doc.page(limit=2)
        self.assertEqual([r.uid for r in first.items], uids[:2])
        self.assertIsNotNone(first.next)
        self.assertEqual([r.uid for r in doc.entities(page_size=2)], [*uids, line.uid])
        self.assertEqual([r.uid for r in doc.entities(kinds="line")], [line.uid])
        self.assertEqual([r.uid for r in doc.entities(bbox=(-1, -1, 11, 1))], [line.uid])
        self.assertEqual(len(list(doc.entities(layer=other_layer(doc)))), 0)
        self.assertEqual(doc.layer(layer).id, layer)
        with self.assertRaises(cad.UnknownObject):
            doc.layer("yok-boyle-katman")

    def test_every_kind_of_object_reads_as_its_class(self) -> None:
        doc = new()
        layer = doc.active_layer
        cad.point.create(doc, layer_id=layer, p=(1, 2))
        cad.circle.create(doc, layer_id=layer, c=(0, 0), r=5)
        cad.polyline.create(doc, layer_id=layer, pts=[(0, 0), (1, 1), (2, 0)])
        kinds = {type(r.entity).__name__: r.entity.kind for r in doc.entities()}
        self.assertEqual(kinds, {"PointEntity": "point", "CircleEntity": "circle", "PolylineEntity": "polyline"})


if __name__ == "__main__":
    unittest.main()
