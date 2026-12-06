import unittest

import numpy as np

from meshcraft.mesh import Mesh
from meshcraft.quality import component_report, compare_reports


def tetra(name, x=0):
    v = np.array([[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1]], float)
    v[:, 0] += x
    return Mesh(v, [[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
                name=name)


class QualityTests(unittest.TestCase):
    def test_local_bounds_and_repeated_names(self):
        model = tetra("body") + tetra("eye", 10) + tetra("eye", 12)
        parts = component_report(model)["components"]
        self.assertEqual(parts["body"]["size_m"]["width"], 1)
        self.assertEqual(parts["eye"]["triangles"], 8)
        self.assertEqual(parts["eye"]["connected_components"], 2)
        self.assertEqual(parts["eye"]["bounds_m"][0][0], 10)

    def test_edit_scope(self):
        before = component_report(tetra("body") + tetra("eye", 2))
        after = component_report(tetra("body") + tetra("eye", 3))
        self.assertTrue(compare_reports(before, after, allow_changes=["eye"])["ok"])
        fail = compare_reports(before, after, allow_changes=["body"])
        self.assertFalse(fail["ok"])
        self.assertEqual(fail["changed"], ["eye"])

    def test_removal_and_addition(self):
        a = component_report(tetra("body") + tetra("eye", 2))
        b = component_report(tetra("body") + tetra("nose", 2))
        self.assertFalse(compare_reports(a, b)["ok"])
        self.assertTrue(compare_reports(a, b, allow_changes=["nose"],
                                       allow_removals=["eye"])["ok"])

    def test_fingerprint_face_order(self):
        a = tetra("body")
        b = Mesh(a.v, np.roll(a.f[::-1], 1, axis=1), a.c[::-1], name="body")
        self.assertEqual(compare_reports(component_report(a), component_report(b))
                         ["unchanged"], ["body"])

    def test_material_change(self):
        a = tetra("body")
        b = a.glowing()
        self.assertEqual(compare_reports(component_report(a), component_report(b))
                         ["changed"], ["body"])

    def test_topology_warning(self):
        a = tetra("body")
        b = Mesh(a.v, a.f[:2], a.c[:2], name="body")
        result = compare_reports(component_report(a), component_report(b))
        self.assertTrue(result["ok"])
        self.assertIn("triangle_loss", {w["code"] for w in result["warnings"]})
        self.assertIn("open_edges_increased", {w["code"] for w in result["warnings"]})


if __name__ == "__main__":
    unittest.main()
