"""Eğriyi düzenle keeps a curve's Zs through the public SDK (docs/adr/9407 decision 25): a fit point moved keeps its
Z and the curve passes it there; a fit point added off the curve has none, so the call asks (``mixed_dimensions``,
nothing written) and the answer gives it the working elevation. The drawing is the shared cases'."""
import json
from pathlib import Path
import unittest
from kentos import cad

ROOT = Path(__file__).resolve().parents[2]
CASES = ROOT / 'fixtures/commands/v1/cad.curves.edit.z.json'
ZS = [1043.25, 1044.75, 1044.0, 1045.5, 1044.25]


def drawing():
    setup = json.loads(CASES.read_text())['setup']
    return cad.Document.from_bytes(json.dumps(setup).encode())


def zs(doc, uid, field):
    return [q.get('z') for q in doc.entity(uid).entity.to_json()[field]]


class CurveZs(unittest.TestCase):
    def test_a_moved_fit_point_keeps_its_z_and_one_added_off_the_curve_asks(self):
        doc = drawing()
        uid = next(iter(doc.entities())).uid
        cad.curves.edit(doc, uid=uid, edit=cad.MoveFitCurveEdit(index=2, at=(486525, 4412299)))
        self.assertEqual(zs(doc, uid, 'fit'), ZS)
        ctrl = zs(doc, uid, 'ctrl')
        self.assertEqual((ctrl[0], ctrl[-1]), (ZS[0], ZS[-1]))
        before = doc.to_bytes()
        edit = dict(kind='addFit', index=2, at=dict(x=486525, y=4412320))
        answer = cad.curves.edit.run(doc, cad.CurvesEdit.from_json(dict(uid=uid, edit=edit)), op='execute')
        self.assertEqual((answer.status, answer.error.code), ('needs_input', 'mixed_dimensions'))
        self.assertEqual(doc.to_bytes(), before)
        cad.curves.edit.run(doc, cad.CurvesEdit.from_json(dict(uid=uid, edit=edit, mixedDimensions='work')),
                            op='execute').unwrap()
        self.assertEqual(zs(doc, uid, 'fit'), ZS[:2] + [1040.5] + ZS[2:])


if __name__ == '__main__':
    unittest.main()
