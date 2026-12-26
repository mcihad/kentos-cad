"""An extension's layer schema (docs/adr/8057 §23): ``ctx.apply_declarative_schema("schema.json")`` sets up the
package's group and layers with their fields on the drawing, each layer by its schema name as its id; a value list's
values become the linked field's; what is there is kept and only what is missing is added, so a second run changes
nothing. A path outside the package and a run without a drawing are
refused."""

from __future__ import annotations

import copy
import json
import os
import tempfile
import threading
import unittest

import kentos.cad as cad
from kentos import ext

SCHEMA = {
    "format": "kentos.layerSchema",
    "version": 1,
    "group": {"id": "mahal", "name": "Mahal"},
    "domains": [
        {"id": "oda_durumu", "name": "Oda durumu", "kind": "text",
         "values": [{"code": "BOS", "label": "Boş"}, {"code": "DOLU", "label": "Dolu"}]},
    ],
    "layers": [
        {"name": "oda", "title": "Oda", "geometry": "area",
         "fields": [{"name": "oda_no", "kind": "text", "required": True, "alias": "Oda no"},
                    {"name": "durum", "kind": "text", "domain": "oda_durumu"}]},
        {"name": "teslim_kaydi", "title": "Teslim kaydı",
         "fields": [{"name": "oda_id", "kind": "text"}, {"name": "teslim_tarihi", "kind": "date"}]},
    ],
}


def context(doc: object, source: str | None) -> ext.CommandContext:
    return ext.CommandContext(ext._Link(lambda _m: None, 1, threading.Event()), doc, source=source)


def package(schema: dict) -> tempfile.TemporaryDirectory:
    folder = tempfile.TemporaryDirectory()
    with open(os.path.join(folder.name, "schema.json"), "w", encoding="utf-8") as f:
        json.dump(schema, f, ensure_ascii=False)
    return folder


class LayerSchemaTests(unittest.TestCase):
    def test_installs_once_and_adds_only_what_is_missing(self) -> None:
        doc = cad.Document.new("Mahal")
        with package(SCHEMA) as folder:
            said = context(doc, folder).apply_declarative_schema("schema.json")
        self.assertEqual(said.message, "3 grup ve katman kuruldu.")
        yeri = doc.layer("oda")
        self.assertEqual(yeri.name, "Oda")
        self.assertEqual([f.name for f in yeri.fields], ["oda_no", "durum"])
        self.assertTrue(yeri.fields[0].required)
        # The value list the field links is the field's own values.
        self.assertNotIn("domain", yeri.fields[1].to_json())
        self.assertEqual([(v.code, v.label) for v in yeri.fields[1].values], [("BOS", "Boş"), ("DOLU", "Dolu")])
        group = doc.layer("mahal")
        self.assertEqual([c.id for c in group.children], ["oda", "teslim_kaydi"])
        # Again: nothing changes.
        revision = doc.info().revision
        with package(SCHEMA) as folder:
            again = context(doc, folder).apply_declarative_schema()
        self.assertEqual(again.message, "Katmanlar zaten kurulu: değişiklik yok.")
        self.assertEqual(doc.info().revision, revision)
        # A later version's field: only it is added, the user's own field kept.
        cad.layers.edit(doc, operation="fields", layer="teslim_kaydi",
                        fields=[*doc.layer("teslim_kaydi").fields, cad.LayerField(name="not", kind="text")])
        later = copy.deepcopy(SCHEMA)
        later["layers"][1]["fields"].append({"name": "teslim_alan", "kind": "text"})
        with package(later) as folder:
            grown = context(doc, folder).apply_declarative_schema()
        handover = next(r for r in grown.rows if r["Tür"] == "Katman" and r["Kimlik"] == "teslim_kaydi")
        self.assertEqual(handover["Sonuç"], "vardı; 1 alan eklendi")
        self.assertEqual([f.name for f in doc.layer("teslim_kaydi").fields],
                         ["oda_id", "teslim_tarihi", "not", "teslim_alan"])

    def test_a_path_outside_the_package_a_missing_file_and_no_drawing_are_refused(self) -> None:
        doc = cad.Document.new("Mahal")
        with package(SCHEMA) as folder:
            ctx = context(doc, folder)
            for path in ("../schema.json", "/etc/passwd", "yok.json"):
                with self.assertRaises(ValueError):
                    ctx.apply_declarative_schema(path)
            with self.assertRaises(ext.NotAvailable):
                context(None, folder).apply_declarative_schema()
        newer = dict(SCHEMA, version=2)
        with package(newer) as folder, self.assertRaises(ext.NotAvailable):
            context(doc, folder).apply_declarative_schema()


if __name__ == "__main__":
    unittest.main()
