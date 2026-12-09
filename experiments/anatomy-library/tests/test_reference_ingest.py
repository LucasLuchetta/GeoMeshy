import unittest
import numpy as np
import trimesh
from anatomy_runtime.reference_ingest import measure


class ReferenceIngestTest(unittest.TestCase):
    def test_normalization_and_sections(self):
        box = trimesh.creation.box(extents=[2,4,1])
        box.apply_translation([3,5,7])
        result = measure(trimesh.Scene(box))
        self.assertEqual(result["normalized_bounds"]["extent"], [.5,1,.25])
        self.assertEqual(result["source_geometry"]["triangles"],12)
        self.assertTrue(result["source_geometry"]["watertight_welded"])
        self.assertEqual(len(result["horizontal_sections"]),39)
        self.assertEqual(len(result["lateral_sections"]),28)
        self.assertEqual(result["horizontal_sections"][19]["full"]["extent"], [.5,0,.25])

    def test_front_and_invalid(self):
        scene = trimesh.Scene(trimesh.creation.box())
        self.assertEqual(measure(scene, "-Z")["orientation"]["source_front"],"-Z")
        with self.assertRaises(ValueError):
            measure(scene, "+X")
        with self.assertRaises(ValueError):
            measure(trimesh.Scene())


if __name__ == "__main__":
    unittest.main()
