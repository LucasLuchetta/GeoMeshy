import json
import unittest
import numpy as np
from sculpt_runtime.anatomy import ROOT, deform, section_head, template_scene

class AnatomyTests(unittest.TestCase):
    def test_identity_and_symmetry(self):
        v=np.array([[.3,1.43,.01],[-.3,1.43,.01],[0,1.75,.07]])
        np.testing.assert_array_equal(deform(v,0),v)
        a=deform(v)
        self.assertAlmostEqual(a[0,0],-a[1,0])
        np.testing.assert_allclose(a[0,1:],a[1,1:])
        self.assertGreater(a[2,1],v[2,1])
        with self.assertRaises(ValueError): deform(v,2)

    def test_template_preserves_indices(self):
        data=json.loads((ROOT/"quaternius_template.json").read_text())
        s=template_scene(data,0)
        for p in data["parts"]:
            m=s.geometry[p["name"]]
            np.testing.assert_array_equal(m.faces,np.asarray(p["faces"]).reshape(-1,3))
            np.testing.assert_allclose(m.vertices,np.asarray(p["vertices"])*data["source_quantization_m"])
        self.assertEqual(len(s.geometry["body"].faces),12566)

    def test_section_loft(self):
        data=json.loads((ROOT/"quaternius_head_sections.json").read_text())
        m=section_head(data,0)
        self.assertEqual(len(m.faces),29*64*2)
        self.assertTrue(m.is_watertight)
        self.assertTrue(m.is_winding_consistent)
        self.assertGreater(m.volume,0)
        self.assertTrue(np.isfinite(m.vertices).all())
