"""The typed layer reads the old fields beside the places as the contract does (docs/adr/9407 decision 16): a path's
``zs``, a line's and a dimension's ``za`` and ``zb``, a geometry's line's two ``zs``, a point's ``z`` with a
multi-point's other points'. They are turned into the points' ``z`` and never written; a Z given both ways is refused.
Zs that are not one per vertex are no path's (decision 6): an object's are left out, an edit's geometry's refused."""

import unittest

from kentos import cad


def pt(x, y, **z):
    return {"x": x, "y": y, **z}


BASE = {"id": 1, "layerId": "cizim", "attrs": {}}


class OldZsTest(unittest.TestCase):
    def test_a_paths_zs_go_into_its_points_and_its_rings(self):
        old = {"kind": "polygon", **BASE, "pts": [pt(0, 0), pt(9, 0), pt(0, 9)], "zs": [1.0, None, 3.0],
               "holes": [{"pts": [pt(1, 1), pt(2, 1), pt(1, 2)], "zs": [7.0, 8.0, 9.0]}],
               "parts": [{"pts": [pt(5, 5), pt(6, 5), pt(5, 6)], "zs": [None, 4.0, None]}]}
        out = cad.Entity.from_json(old).to_json()
        self.assertEqual(out["pts"], [pt(0.0, 0.0, z=1.0), pt(9.0, 0.0, z=None), pt(0.0, 9.0, z=3.0)])
        self.assertEqual([p["z"] for p in out["holes"][0]["pts"]], [7.0, 8.0, 9.0])
        self.assertEqual([p["z"] for p in out["parts"][0]["pts"]], [None, 4.0, None])
        self.assertNotIn("zs", out)
        # Zs that are not one per vertex are no path's (decision 6).
        short = cad.Entity.from_json({"kind": "polyline", **BASE, "pts": [pt(0, 0), pt(1, 0)], "zs": [5.0]}).to_json()
        self.assertEqual(short["pts"], [pt(0.0, 0.0), pt(1.0, 0.0)])

    def test_a_lines_and_a_dimensions_ends(self):
        line = cad.Entity.from_json({"kind": "line", **BASE, "a": pt(0, 0), "b": pt(3, 4), "za": 5.0}).to_json()
        self.assertEqual((line["a"], line["b"]), (pt(0.0, 0.0, z=5.0), pt(3.0, 4.0, z=None)))
        dim = cad.Entity.from_json({"kind": "dimension", **BASE, "a": pt(0, 0), "b": pt(4, 3), "offset": 1.0,
                                    "height": 2.5, "zb": 2.0}).to_json()
        self.assertEqual((dim["a"]["z"], dim["b"]["z"]), (None, 2.0))
        self.assertFalse({"za", "zb"} & dim.keys())
        geometry = cad.EntityGeometry.from_json({"kind": "line", "a": pt(0, 0), "b": pt(3, 4), "zs": [None, 6.0]})
        self.assertEqual((geometry.to_json()["a"], geometry.to_json()["b"]), (pt(0.0, 0.0, z=None), pt(3.0, 4.0, z=6.0)))

    def test_a_points_place_with_a_multi_points_other_points(self):
        out = cad.Entity.from_json({"kind": "point", **BASE, "p": pt(1, 2), "z": 3.5,
                                    "parts": [{"p": pt(4, 5)}, {"p": pt(6, 7), "z": 8.0}]}).to_json()
        self.assertEqual(out["p"], pt(1.0, 2.0, z=3.5))
        self.assertEqual([q["p"] for q in out["parts"]], [pt(4.0, 5.0, z=None), pt(6.0, 7.0, z=8.0)])
        alone = cad.PointPart.from_json({"p": pt(4, 5), "z": 1.0}).to_json()
        self.assertEqual(alone, {"p": pt(4.0, 5.0, z=1.0)})

    def test_the_new_form_is_read_as_it_is(self):
        new = {"kind": "line", **BASE, "a": pt(0.0, 0.0, z=1.0), "b": pt(3.0, 4.0, z=None)}
        self.assertEqual(cad.Entity.from_json(new).to_json(), new)

    def test_an_edits_geometry_refuses_zs_that_are_not_one_per_vertex(self):
        # The command refuses them (invalid_elevations): leaving them out would write the object in plan unsaid.
        square = [pt(0, 0), pt(9, 0), pt(9, 9), pt(0, 9)]
        for old in (
            {"kind": "polyline", "pts": square[:3], "zs": [1.0, 2.0]},
            {"kind": "polyline", "pts": square[:3], "zs": [1.0, 2.0, 3.0], "parts": [{"pts": square[:2], "zs": [4.0]}]},
            {"kind": "polygon", "pts": square, "parts": [{"pts": square, "zs": [1.0, 2.0]}]},
            {"kind": "polygon", "pts": square, "holes": [{"pts": square[:3], "zs": [None]}]},
            {"kind": "polygon", "pts": square, "parts": [{"pts": square, "holes": [{"pts": square[:3], "zs": []}]}]},
            {"kind": "line", "a": pt(0, 0), "b": pt(1, 0), "zs": [1.0, 2.0, 3.0]},
        ):
            with self.subTest(old=old), self.assertRaises(cad.DecodeError) as e:
                cad.EntityGeometry.from_json(old)
            self.assertIn("köşeye", str(e.exception))
        one = cad.EntityGeometry.from_json({"kind": "polygon", "pts": square, "zs": [1.0, None, 3.0, 4.0]}).to_json()
        self.assertEqual([p["z"] for p in one["pts"]], [1.0, None, 3.0, 4.0])

    def test_a_z_given_twice_is_refused(self):
        for old in (
            {"kind": "polyline", **BASE, "pts": [pt(0, 0, z=1.0), pt(1, 0, z=None)], "zs": [1.0, None]},
            {"kind": "line", **BASE, "a": pt(0, 0, z=1.0), "b": pt(1, 0, z=None), "zb": 4.0},
            {"kind": "point", **BASE, "p": pt(0, 0, z=1.0), "z": 1.0},
        ):
            with self.assertRaises(cad.DecodeError) as e:
                cad.Entity.from_json(old)
            self.assertIn("iki kez", str(e.exception))


if __name__ == "__main__":
    unittest.main()
