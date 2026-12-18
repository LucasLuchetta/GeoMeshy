import unittest,tempfile
from pathlib import Path
import numpy as np
import trimesh
from sculpt_runtime.core import Sculpt,audit,execute,ellipsoid
from sculpt_runtime.paint import skin,eye,bake_cylindrical_positions
class RuntimeTests(unittest.TestCase):
 def test_closed_smooth_union(self):
  s=Sculpt(resolution=44).clay([-.15,0,0],[.3,.3,.3]).clay([.15,0,0],[.3,.3,.3]);a=audit(s.remesh());self.assertEqual(a['components'],1);self.assertTrue(a['watertight']);self.assertEqual(a['degenerate_triangles'],0);self.assertGreater(a['volume'],0)
 def test_carve_removes_volume(self):
  s=Sculpt(resolution=44).clay([0,0,0],[.4,.4,.4]);v=s.remesh().volume;s.carve([0,0,.35],[.22,.22,.2]);self.assertLess(s.remesh().volume,v)
 def test_brush_add_and_remove(self):
  s=Sculpt(resolution=44).clay([0,0,0],[.35,.35,.35]);v=s.remesh().volume;s.brush([0,0,.35],[.1,.1,.1],.07);w=s.remesh().volume;self.assertGreater(w,v);s.brush([0,0,.35],[.1,.1,.1],-.07);self.assertAlmostEqual(s.remesh().volume,v,places=5)
 def test_deterministic(self):
  r={'grid':{'resolution':40},'operations':[{'op':'clay','c':[0,0,0],'r':[.35,.35,.35]},{'op':'smooth','sigma':.6}]};a,b=execute(r),execute(r);np.testing.assert_array_equal(a.vertices,b.vertices);np.testing.assert_array_equal(a.faces,b.faces)
 def test_grid_boundary_rejected(self):
  with self.assertRaises(ValueError):Sculpt(resolution=32).clay([0,0,0],[1,1,1]).remesh()
 def test_unknown_recipe_op_rejected(self):
  with self.assertRaises(ValueError):execute({'grid':{'resolution':32},'operations':[{'op':'arbitrary'}]})
 def test_uv_glb_roundtrip(self):
  m=ellipsoid([0,0,0],[.35,.4,.35],2);p,_=skin(m,128);e,_=eye(m,[0,0,0],[.35,.4,.35],128);s=trimesh.Scene([p,e]);
  with tempfile.TemporaryDirectory() as tmp:
   path=Path(tmp)/'a.glb';s.export(path);r=trimesh.load(path,force='scene',process=False);self.assertEqual(len(r.geometry),2)
   for g in r.geometry.values():self.assertEqual(g.visual.kind,'texture');self.assertEqual(len(g.visual.uv),len(g.vertices));self.assertIsNotNone(g.visual.material.baseColorTexture)
 def test_aperture_carves_and_stays_closed(self):
  s=Sculpt(resolution=56).clay([0,0,0],[.4,.4,.4]);v=s.remesh().volume
  s.aperture([0,0,.35],.14,.10,.06,[-.12,.25],tilt=.08)
  a=audit(s.remesh());self.assertLess(a['volume'],v);self.assertTrue(a['watertight']);self.assertEqual(a['components'],1);self.assertEqual(a['nonmanifold_edges'],0)
 def test_aperture_validation(self):
  s=Sculpt(resolution=32).clay([0,0,0],[.3,.3,.3])
  with self.assertRaises(ValueError):s.aperture([0,0,.3],.1,.1,.07,[.1,-.1])
 def test_position_bake_sphere(self):
  m=ellipsoid([0,0,0],[.4,.4,.4],3);x,y,z=m.vertices.T;uv=np.c_[np.arctan2(x,z)/(2*np.pi)+.5,(y+.4)/.8]
  p=bake_cylindrical_positions(m,uv,128);self.assertEqual(p.shape,(128,128,3));self.assertTrue(np.isfinite(p).all());self.assertGreater(p[64,64,2],.37);self.assertLess(p[64,0,2],-.37)
if __name__=='__main__':unittest.main()
