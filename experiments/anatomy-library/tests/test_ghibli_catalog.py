import os
import struct
import tempfile
import unittest
from pathlib import Path

import numpy as np
from anatomy_runtime import base_catalog as catalog


class GhibliCatalogTest(unittest.TestCase):
    def test_reference_metadata(self):
        meta = catalog.entry("ghibli_01")
        self.assertEqual(meta["triangles"], 49774)
        self.assertEqual(meta["kind"], "clothed_character_reference")
        self.assertEqual(meta["distribution"], "local_only")
        self.assertFalse(meta["independent_garments"])
        self.assertIn("anatomia_02", catalog.CATALOG)
        with self.assertRaises(ValueError):
            catalog.installed_bytes("ghibli_01", triangle_budget=20000)

    @unittest.skipUnless(os.environ.get("GEOMESHY_GHIBLI_FIXTURE"), "local reference not provided")
    def test_actual_reference(self):
        src = Path(os.environ["GEOMESHY_GHIBLI_FIXTURE"])
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            target = catalog.install("ghibli_01", src, root)
            self.assertEqual(catalog.install("ghibli_01", src, root), target)
            clone = catalog.export_base("ghibli_01", root/"clone.glb", root, 50000)
            self.assertEqual(clone.read_bytes(), src.read_bytes())
            a,_ = catalog.build_scene("ghibli_01", root, 50000)
            b,_ = catalog.build_scene("ghibli_01", root, 50000, 1.15, .9, 1.05)
            x,y = a.geometry["body"],b.geometry["body"]
            np.testing.assert_array_equal(x.faces, y.faces)
            np.testing.assert_array_equal(x.visual.uv, y.visual.uv)
            np.testing.assert_allclose(y.vertices, x.vertices*[1.15,.9,1.05], atol=1e-7)
            self.assertEqual(len(x.faces), 49774)
            variant = catalog.export_base("ghibli_01", root/"variant.glb", root, 50000, 1.15)
            def payload(path):
                raw = path.read_bytes()
                return raw[20+struct.unpack_from("<I",raw,12)[0]:]
            self.assertEqual(payload(src), payload(variant))
            self.assertEqual(target.read_bytes(), src.read_bytes())


if __name__ == "__main__":
    unittest.main()
