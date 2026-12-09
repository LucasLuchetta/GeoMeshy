import unittest
import numpy as np
import trimesh
from anatomy_runtime.anatomy_library import build, load_library, morph, parameters


class AnatomyLibraryTests(unittest.TestCase):
    def test_atlas_matches_reference(self):
        atlas, src, _ = load_library()
        parts = {p["name"]: p for p in src["parts"]}
        self.assertEqual(len(atlas["regions"]), 41)
        self.assertEqual(len(atlas["presets"]), 16)
        self.assertEqual(len({r["id"] for r in atlas["regions"]}), 41)
        for region in atlas["regions"]:
            ids = region["vertex_indices"]
            self.assertEqual(len(set(ids)), region["vertex_count"])
            v = np.asarray(parts[region["part"]]["vertices"])*src["source_quantization_m"]
            self.assertTrue(all(0 <= i < len(v) for i in ids))
            np.testing.assert_allclose(np.stack([v[ids].min(0), v[ids].max(0)], axis=1),
                                       region["bounds_m"], atol=1e-5)
            np.testing.assert_allclose(v[ids].mean(0), region["centroid_m"], atol=1e-5)

    def test_neutral_and_all_presets(self):
        atlas, src, _ = load_library()
        for name in atlas["presets"]:
            with self.subTest(preset=name):
                scene, report = build(name)
                self.assertEqual(report["triangles"], 14318)
                for part in src["parts"]:
                    m = scene.geometry[part["name"]]
                    original = np.asarray(part["vertices"])*src["source_quantization_m"]
                    np.testing.assert_array_equal(m.faces, np.asarray(part["faces"]).reshape(-1, 3))
                    if name == "neutral":
                        np.testing.assert_allclose(m.vertices, original, atol=1e-12)
                    self.assertTrue(np.isfinite(m.vertices).all())

    def test_mirror_and_ground(self):
        v = np.array([[.25, 1.43, .04], [-.25, 1.43, .04], [0, -.00951, 0]])
        a = morph(v, parameters("chibi"))
        np.testing.assert_allclose(a[0], a[1]*[-1, 1, 1])
        self.assertAlmostEqual(a[2, 1], v[2, 1])

    def test_invalid(self):
        for overrides in ({"head": 0}, {"head": float("nan")}, {"head": True}, {"invalid": 1}):
            with self.assertRaises(ValueError):
                parameters("neutral", overrides)
        with self.assertRaises(ValueError):
            build("missing")
        with self.assertRaises(ValueError):
            build(triangle_budget=100)

    def test_glb_roundtrip(self):
        import io
        scene, report = build("toon")
        reloaded = trimesh.load(io.BytesIO(scene.export(file_type="glb")), file_type="glb", force="scene", process=False)
        self.assertEqual(sum(len(m.faces) for m in reloaded.geometry.values()), report["triangles"])


if __name__ == "__main__":
    unittest.main()
