import unittest
import numpy as np
from sculpt_runtime.orbit import lid_arc, aperture_distance
from sculpt_runtime.core import Sculpt, audit, ellipsoid
from sculpt_runtime.paint import eye

class OrbitTests(unittest.TestCase):
    def test_corner_control(self):
        q=np.array([-1.,-.8,0.,.8,1.]);a=lid_arc(q,.5);b=lid_arc(q,.75)
        self.assertEqual(b[0],0);self.assertEqual(b[-1],0);self.assertEqual(b[2],1);self.assertLess(b[1],a[1]);np.testing.assert_equal(b,b[::-1])
    def test_signed_opening(self):
        self.assertLess(aperture_distance(0,0,.13,.09,.07,power=.72),0)
        self.assertGreater(aperture_distance(.15,0,.13,.09,.07,power=.72),0)
        self.assertGreater(aperture_distance(0,-.08,.13,.09,.07,power=.72),0)
    def test_closed_sculpt(self):
        s=Sculpt(resolution=56).clay([0,0,0],[.4,.4,.4]);v=s.remesh().volume
        s.aperture([0,0,.35],.14,.09,.07,[-.1,.2],corner_power=.72)
        m=s.remesh();self.assertLess(m.volume,v);self.assertTrue(audit(m)['watertight'])
    def test_eye_style(self):
        m=ellipsoid([0,0,0],[.14,.12,.11],2);a,im=eye(m,[0,0,0],[.14,.12,.11],128);b,jm=eye(m,[0,0,0],[.14,.12,.11],128,style='illustrative')
        self.assertFalse(np.array_equal(np.asarray(im),np.asarray(jm)));np.testing.assert_equal(a.faces,b.faces)
        with self.assertRaises(ValueError):eye(m,[0,0,0],[.14,.12,.11],128,style='unknown')
    def test_invalid(self):
        with self.assertRaises(ValueError):lid_arc(0,2)
        with self.assertRaises(ValueError):aperture_distance(0,0,0,.09,.07)
