import os
import tempfile
import unittest
from pathlib import Path

import numpy as np
import trimesh
from anatomy_runtime import base_catalog as catalog


class KnightCatalogTest(unittest.TestCase):
    def test_metadata_and_budget(self):
        for name, count in (("knight_01", 23102), ("knight_02", 26898)):
            with self.subTest(name=name):
                meta = catalog.entry(name)
                self.assertEqual(meta["triangles"], count)
                self.assertEqual(meta["distribution"], "local_only")
                self.assertFalse(meta["independent_garments"])
                self.assertFalse(meta["rigged"])
                with self.assertRaises(ValueError):
                    catalog.installed_bytes(name, triangle_budget=20000)

    @unittest.skipUnless(os.environ.get("GEOMESHY_KNIGHT_PACK"), "local fixture not installed")
    def test_real_assets(self):
        pack = Path(os.environ["GEOMESHY_KNIGHT_PACK"])
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ("knight_01", "knight_02"):
                with self.subTest(name=name):
                    src = pack / name / "anatomy.glb"
                    target = catalog.install(name, src, root)
                    self.assertEqual(catalog.install(name, src, root), target)
                    clone = catalog.export_base(name, root / (name + ".glb"), root, 30000)
                    self.assertEqual(clone.read_bytes(), src.read_bytes())
                    a, _ = catalog.build_scene(name, root, 30000)
                    b, _ = catalog.build_scene(name, root, 30000, 1.1, .9, 1.05)
                    x, y = a.geometry["body"], b.geometry["body"]
                    np.testing.assert_array_equal(x.faces, y.faces)
                    np.testing.assert_array_equal(x.visual.uv, y.visual.uv)
                    np.testing.assert_allclose(y.vertices, x.vertices * [1.1, .9, 1.05], atol=1e-7)
                    np.testing.assert_allclose(x.bounds[:, 1], [0, 1.8], atol=1e-6)
                    welded = trimesh.Trimesh(vertices=x.vertices, faces=x.faces, process=False)
                    welded.merge_vertices()
                    self.assertTrue(welded.is_watertight)
                    self.assertTrue(welded.is_winding_consistent)
                    self.assertEqual(len(welded.split(only_watertight=False)), 1)
                    self.assertEqual(len(x.faces), catalog.entry(name)["triangles"])


if __name__ == "__main__":
    unittest.main()
