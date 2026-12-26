"""The drawing's picture from Python (docs/adr/9520 §3): the PNG an agent looks at, the part asked for, the refusals."""

import struct
import tempfile
import unittest
from pathlib import Path

from kentos import cad


def size(png: bytes) -> tuple[int, int]:
    assert png.startswith(b"\x89PNG\r\n\x1a\n")
    width, height = struct.unpack(">II", png[16:24])
    return width, height


class Picture(unittest.TestCase):
    def test_a_drawing_is_seen_as_it_prints(self) -> None:
        doc = cad.Document.new(name="Resim")
        layer = doc.active_layer
        cad.polygon.create(doc, layer_id=layer, pts=[(0, 0), (8, 0), (8, 4), (0, 4)])
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "oda.png"
            png = doc.picture(path, side=800)
            self.assertEqual(path.read_bytes(), png)
        width, height = size(png)
        self.assertGreater(width, height)
        self.assertLess(abs(width - 800), 30)
        self.assertNotEqual(png, doc.picture(bbox=(0, 0, 2, 2), side=800))

    def test_a_drawing_with_nothing_in_it_is_refused(self) -> None:
        with self.assertRaises(cad.InvalidInput):
            cad.Document.new(name="Boş").picture()


if __name__ == "__main__":
    unittest.main()
