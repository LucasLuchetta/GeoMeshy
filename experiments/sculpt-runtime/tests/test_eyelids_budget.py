import unittest
from types import SimpleNamespace
import numpy as np
from sculpt_runtime.eyelids import lid_ridge_field
from sculpt_runtime.budget import mesh_limits, check_triangle_budget


class EyelidBudgetTests(unittest.TestCase):
    def setUp(self):
        self.params = dict(c=[0,0,.34], width=.125, upper=.077, lower=.075,
                           eye_center=[0,0,.241], eye_radii=[.151,.119,.114],
                           corner_power=.65)

    def field(self, x, y, z, **overrides):
        return lid_ridge_field(tuple(np.asarray(v) for v in (x,y,z)),
                               **(self.params | overrides))

    def test_ridges_follow_globe_and_are_asymmetric(self):
        uy, ly = .086, -.084
        uz = .241+.114*np.sqrt(1-(uy/.119)**2)
        lz = .241+.114*np.sqrt(1-(ly/.119)**2)
        self.assertAlmostEqual(float(self.field(0,uy,uz)), .028, places=6)
        self.assertAlmostEqual(float(self.field(0,ly,lz)), .018, places=6)
        self.assertLess(float(self.field(0,0,.35)), .001)
        self.assertLess(float(self.field(0,uy,uz-.2)), .001)
        self.assertEqual(float(self.field(.126,uy,uz)), 0.)

    def test_grid_broadcast_and_invalid_inputs(self):
        xyz = np.ogrid[-.2:.2:9j,-.2:.2:11j,.1:.5:13j]
        f = lid_ridge_field(xyz, **self.params)
        self.assertEqual(f.shape, (9,11,13))
        self.assertTrue(np.isfinite(f).all())
        self.assertGreater(float(f.max()), 0.)
        for override in ({'thickness':0}, {'eye_radii':[1,0,1]}, {'upper_strength':-1}, {'tilt':float('nan')}):
            with self.assertRaises(ValueError): self.field(0,0,.3,**override)

    def test_mesh_limits_and_budget(self):
        self.assertEqual(mesh_limits({}), (4,None))
        self.assertEqual(mesh_limits({'eye_subdivisions':3,'triangle_budget':20000}), (3,20000))
        for recipe in ({'eye_subdivisions':True},{'eye_subdivisions':6},{'triangle_budget':0},{'triangle_budget':1.5}):
            with self.assertRaises(ValueError): mesh_limits(recipe)
        parts = [SimpleNamespace(faces=[0]*12),SimpleNamespace(faces=[0]*8)]
        self.assertEqual(check_triangle_budget(parts,20),20)
        self.assertEqual(check_triangle_budget(parts,None),20)
        with self.assertRaisesRegex(ValueError,'20 > 19'): check_triangle_budget(parts,19)
