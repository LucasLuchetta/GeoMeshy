import unittest
import numpy as np
from sculpt_runtime.curves import cubic_path,stroke_field
from sculpt_runtime.core import Sculpt,audit

P=[[-.2,0,.34],[-.1,.08,.36],[.1,.08,.36],[.2,0,.34]]
class CurveTests(unittest.TestCase):
    def test_path_endpoints_and_midpoint(self):
        a=cubic_path(P,24);np.testing.assert_allclose(a[0],P[0]);np.testing.assert_allclose(a[-1],P[-1]);np.testing.assert_allclose(a[12],[0,.06,.355],atol=1e-12);self.assertEqual(len(a),25)
    def test_join_shared_endpoint(self):
        p=P+[[.3,0,.34],[.4,0,.34],[.5,0,.34]];a=cubic_path(p,8);self.assertEqual(len(a),17);np.testing.assert_allclose(a[8],P[-1])
    def test_stroke_sampling_convergence(self):
        xyz=np.ogrid[-.3:.31:31j,-.2:.21:31j,.2:.5:31j];a=stroke_field(xyz,P,[.04,.04,.04],steps=16);b=stroke_field(xyz,P,[.04,.04,.04],steps=32);self.assertTrue(np.all((a>=0)&(a<=1)));self.assertLess(np.abs(a-b).max(),.15)
    def test_signed_strokes(self):
        s=Sculpt(resolution=56).clay([0,0,0],[.4,.4,.4]);v=s.remesh().volume;s.stroke(P,[.04,.04,.05],.035);w=s.remesh().volume;self.assertGreater(w,v);s.stroke(P,[.04,.04,.05],-.07);m=s.remesh();self.assertLess(m.volume,v);self.assertTrue(audit(m)['watertight'])
    def test_invalid(self):
        with self.assertRaises(ValueError):cubic_path(P[:3])
        with self.assertRaises(ValueError):stroke_field(np.ogrid[:1:3j,:1:3j,:1:3j],P,[.04,0,.04])
        with self.assertRaises(ValueError):stroke_field(np.ogrid[:1:3j,:1:3j,:1:3j],[P[0]]*4,[.04,.04,.04])
