"""Kalem kalınlıkları through the public Python host (docs/adr/9369): the project's named pens are a key of
`cad.settings.set`, as Proje ayarları writes them; a pen given another weight takes the objects at its old weight with
it, the pens go into the file under the required extension `kentos.pens` (read back by the independent reader), and a
name twice is refused with the window's words."""
from pathlib import Path
import sys
import tempfile
import unittest

from kentos import cad
from kentos.cad.errors import CommandFailed

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/kcad'))
import kcad  # Independent saved-file reader.


class Pens(unittest.TestCase):
    def test_a_pen_names_a_weight_and_takes_its_objects_along(self):
        # The extension's sample (fixtures/kcad/v2/pens.kcad, written by the independent KCAD writer): İnce 0.18,
        # Orta 0.35, Kalın 0.70 and Pafta çerçevesi 1.40 mm.
        doc = cad.Document.from_bytes((ROOT / 'fixtures/kcad/v2/pens.kcad').read_bytes())
        self.assertEqual([p.name for p in doc.info().settings.pens], ['İnce', 'Orta', 'Kalın', 'Pafta çerçevesi'])
        made = cad.entities.create(doc, layer_id='0', objects=[cad.types.NewObject.from_json(
            {'geometry': {'kind': 'line', 'a': {'x': 0, 'y': 0}, 'b': {'x': 10, 'y': 0}}, 'lineWeight': 0.35})])
        uid = made.created[0]
        changed = cad.settings.set(doc, pens=[cad.Pen(name='İnce', weight=0.18), cad.Pen(name='orta', weight=0.5),
                                              cad.Pen(name='Kalın', weight=0.7)])
        self.assertEqual(changed.pen_objects, 1)
        self.assertFalse(changed.pen_layers)  # none: left out of the answer
        self.assertEqual(doc.entity(uid).entity.line_weight, 0.5)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'kalemler.kcad'
            doc.save(path)
            header, written = kcad.read(path.read_bytes())
            self.assertEqual(header['extensions'], ['kentos.pens'])
            self.assertEqual(written['settings']['pens'][1], {'name': 'orta', 'weight': 0.5})
        with self.assertRaises(CommandFailed) as refused:
            cad.settings.set(doc, pens=[cad.Pen(name='İnce', weight=0.18), cad.Pen(name='ince', weight=0.25)])
        self.assertEqual(refused.exception.code, 'invalid_pens')
        self.assertEqual(refused.exception.message, 'Kalem kalınlıkları: “İnce” adı iki kalemde var.')


if __name__ == '__main__':
    unittest.main()
