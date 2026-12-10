import unittest
import numpy as np
from sculpt_runtime.facial_hair import hair_fields,grow_field,paint_hair
from sculpt_runtime.core import Sculpt,audit

class HairTests(unittest.TestCase):
    def test_symmetry_and_regions(self):
        x=np.array([-.18,.18,0.,0.,0.]); y=np.array([-.40,-.40,.30,-.40,-.24]); z=np.array([.27,.27,.32,-.32,.40]); b,m,l=hair_fields(x,y,z)
        self.assertAlmostEqual(b[0],b[1]);self.assertGreater(b[0],.8);self.assertEqual(b[2],0);self.assertEqual(b[3],0);self.assertEqual(m[4],0)
    def test_growth_and_pigment_share_region(self):
        p=(np.array([0.,0.]),np.array([-.42,.30]),np.array([.25,.32])); g=grow_field(p);c=paint_hair(np.ones((2,3)),p)
        self.assertGreater(g[0],0);self.assertEqual(g[1],0);self.assertLess(c[0,0],.4);np.testing.assert_equal(c[1],[1,1,1])
    def test_sculpt_stays_closed(self):
        s=Sculpt(resolution=56).clay([0,0,0],[.45,.48,.40]);v=s.remesh().volume;s.facial_hair();m=s.remesh();a=audit(m)
        self.assertGreater(m.volume,v);self.assertTrue(a['watertight']);self.assertEqual(a['components'],1);self.assertEqual(a['nonmanifold_edges'],0)
    def test_validation(self):
        with self.assertRaises(ValueError):grow_field((0,0,0),strength=-1)
        with self.assertRaises(ValueError):hair_fields(0,0,0,scale=0)
