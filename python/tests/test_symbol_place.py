"""Sembol yerleştir through the public Python host (docs/adr/9377): `cad.symbols.place` places a library point symbol
at its own size and turn as the window's tool does; a second size leaves the first; the file carries the sizes under
the required extension `kentos.symbol-places` (read back by the independent reader); as a drawing the symbol is
objects of its own; a line symbol is refused with the command's words."""
from pathlib import Path
import sys
import tempfile
import unittest

from kentos import cad
from kentos.cad.errors import CommandFailed

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/kcad'))
import kcad  # Independent saved-file reader.

TREE = 'genel.nokta.doga.agac'


class SymbolPlace(unittest.TestCase):
    def test_a_tree_at_its_own_size_and_turn_goes_into_the_file(self):
        doc = cad.Document.from_bytes((ROOT / 'fixtures/kcad/v2/minimal.kcad').read_bytes())
        first = cad.symbols.place(doc, layer_id='0', symbol=TREE, at=[(500010.0, 4400010.0)], size=3,
                                  angle=30)
        second = cad.symbols.place(doc, layer_id='0', symbol=TREE, at=[(500020.0, 4400010.0)], size=6)
        a = doc.entity(first.uids[0]).entity
        b = doc.entity(second.uids[0]).entity
        self.assertEqual((a.symbol, a.symbol_place.size, a.symbol_place.angle), (TREE, 3.0, 30.0))
        self.assertEqual((b.symbol_place.size, b.symbol_place.unit), (6.0, cad.types.SymbolSizeUnit.PAPER))
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'semboller.kcad'
            doc.save(path)
            header, written = kcad.read(path.read_bytes())
            self.assertEqual(header['extensions'], ['kentos.symbol-places'])
            places = [e.get('symbolPlace') for e in written['entities'] if e.get('symbol') == TREE]
            self.assertEqual(places, [{'size': 3.0, 'unit': 'paper', 'angle': 30.0}, {'size': 6.0, 'unit': 'paper'}])

    def test_as_a_drawing_the_symbol_is_objects_and_a_line_symbol_is_refused(self):
        doc = cad.Document.from_bytes((ROOT / 'fixtures/kcad/v2/minimal.kcad').read_bytes())
        drawn = cad.symbols.place(doc, layer_id='0', symbol=TREE, at=[(500010.0, 4400010.0)], size=2.5,
                                  unit='world', as_='drawing')
        kinds = [doc.entity(uid).entity.kind for uid in drawn.uids]
        self.assertEqual(kinds, ['hatch', 'hatch'])
        with self.assertRaises(CommandFailed) as refused:
            cad.symbols.place(doc, layer_id='0', symbol='temel.cizgi.surekli', at=[(0.0, 0.0)], size=3)
        self.assertEqual(refused.exception.code, 'not_a_point_symbol')


if __name__ == '__main__':
    unittest.main()
