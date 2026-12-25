"""An extension's layer schema (docs/adr/8057 §23): ``ctx.apply_declarative_schema("schema.json")`` sets up the
package's group and layers with their fields on the drawing, each layer by its schema name as its id; a value list's
values become the linked field's; what is there is kept and only what is missing is added, so a second run changes
nothing. Forms and relations are said not to be kept. A path outside the package and a run without a drawing are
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
    "group": {"id": "mezarlik", "name": "Mezarlık"},
    "domains": [
        {"id": "mezar_durumu", "name": "Mezar durumu", "kind": "text",
         "values": [{"code": "BOS", "label": "Boş"}, {"code": "DOLU", "label": "Dolu"}]},
    ],
    "layers": [
        {"name": "mezar_yeri", "title": "Mezar yeri", "geometry": "area", "form": "forms/mezar_yeri.kform",
         "fields": [{"name": "mezar_no", "kind": "text", "required": True, "alias": "Mezar no"},
                    {"name": "durum", "kind": "text", "domain": "mezar_durumu"}]},
        {"name": "defin_kaydi", "title": "Defin kaydı",
         "fields": [{"name": "mezar_id", "kind": "text"}, {"name": "defin_tarihi", "kind": "date"}]},
    ],
    "relations": [
        {"id": "defin-mezar", "name": "Defin kaydının mezarı", "parent": "mezar_yeri", "child": "defin_kaydi",
         "field": "mezar_id"},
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
        doc = cad.Document.new("Mezarlık")
        with package(SCHEMA) as folder:
            said = context(doc, folder).apply_declarative_schema("schema.json")
        self.assertEqual(said.message, "3 grup ve katman kuruldu; 2 tanım kurulmadı (KentOS desteklemiyor).")
        self.assertEqual([(r["Tür"], r["Kimlik"]) for r in said.rows if r["Sonuç"] == "desteklenmiyor"],
                         [("Form", "mezar_yeri"), ("İlişki", "defin-mezar")])
        yeri = doc.layer("mezar_yeri")
        self.assertEqual(yeri.name, "Mezar yeri")
        self.assertEqual([f.name for f in yeri.fields], ["mezar_no", "durum"])
        self.assertTrue(yeri.fields[0].required)
        # The value list the field links is the field's own values.
        self.assertIs(yeri.fields[1].domain, cad.UNSET)
        self.assertEqual([(v.code, v.label) for v in yeri.fields[1].values], [("BOS", "Boş"), ("DOLU", "Dolu")])
        group = doc.layer("mezarlik")
        self.assertEqual([c.id for c in group.children], ["mezar_yeri", "defin_kaydi"])
        # Again: nothing changes.
        revision = doc.info().revision
        with package(SCHEMA) as folder:
            again = context(doc, folder).apply_declarative_schema()
        self.assertEqual(again.message, "Katmanlar zaten kurulu: değişiklik yok; 2 tanım kurulmadı (KentOS desteklemiyor).")
        self.assertEqual(doc.info().revision, revision)
        # A later version's field: only it is added, the user's own field kept.
        cad.layers.edit(doc, operation="fields", layer="defin_kaydi",
                        fields=[*doc.layer("defin_kaydi").fields, cad.LayerField(name="not", kind="text")])
        later = copy.deepcopy(SCHEMA)
        later["layers"][1]["fields"].append({"name": "merhum_adi", "kind": "text"})
        with package(later) as folder:
            grown = context(doc, folder).apply_declarative_schema()
        defin = next(r for r in grown.rows if r["Tür"] == "Katman" and r["Kimlik"] == "defin_kaydi")
        self.assertEqual(defin["Sonuç"], "vardı; 1 alan eklendi")
        self.assertEqual([f.name for f in doc.layer("defin_kaydi").fields],
                         ["mezar_id", "defin_tarihi", "not", "merhum_adi"])

    def test_a_path_outside_the_package_a_missing_file_and_no_drawing_are_refused(self) -> None:
        doc = cad.Document.new("Mezarlık")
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
