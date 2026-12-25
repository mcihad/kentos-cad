"""The SDK and the host agreeing on command versions (docs/adr/0443 §3)."""

import unittest

from kentos import cad
from kentos.cad import NotRunHere, compatibility, require


class Versions(unittest.TestCase):
    def test_the_sdk_and_its_native_host_agree(self) -> None:
        c = compatibility()
        self.assertTrue(c.ok, c)
        self.assertEqual(c.extra, [])

    def test_a_host_of_another_version_is_told_before_any_call(self) -> None:
        host = [(w.id, w.version) for w in cad.COMMANDS.values()]
        host = [(i, v + 1) if i == "cad.entities.set" else (i, v) for i, v in host if i != "cad.line.create"]
        host.append(("cad.gelecek.komut", 1))
        c = compatibility(host)
        self.assertFalse(c.ok)
        self.assertEqual(c.missing, ["cad.line.create"])
        self.assertEqual(c.newer, {"cad.entities.set": (1, 2)})
        self.assertEqual(c.extra, ["cad.gelecek.komut"])
        with self.assertRaises(NotRunHere) as e:
            require("cad.entities.set", "cad.line.create", host=host)
        self.assertEqual(e.exception.code, "unknown_version")
        self.assertIn("cad.entities.set (SDK v1, KentOS v2)", e.exception.message)
        self.assertIn("cad.line.create (bu sürüm çalıştırmıyor)", e.exception.message)
        require("cad.polygon.create", host=host)
        with self.assertRaises(NotRunHere):
            require("cad.yok")


if __name__ == "__main__":
    unittest.main()
