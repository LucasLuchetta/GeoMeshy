import unittest
import numpy as np
from anatomy_runtime.registration import register_rgba, mask_metrics, safe_alpha, rgb_to_linear, linear_to_rgb


class RegistrationTests(unittest.TestCase):
    def test_fit_shift_and_scale(self):
        target=np.zeros((128,128),bool)
        target[24:104,44:84]=True
        source=np.zeros((64,64,4),np.uint8)
        source[8:48,5:25]=[80,110,180,255]
        aligned,report=register_rgba(source,target,"fit",.90)
        self.assertAlmostEqual(report["scale"],2.)
        self.assertGreater(report["metrics"]["iou"],.90)
        self.assertFalse(np.any(aligned[~target,3]))

    def test_pose_mismatch_rejected(self):
        target=np.zeros((64,64),bool)
        target[4:60,20:44]=True
        source=np.zeros((64,64,4),np.uint8)
        source[24:40,2:62]=255
        with self.assertRaises(ValueError):
            register_rgba(source,target,"fit",.75)

    def test_opaque_strict_is_unverified(self):
        target=np.zeros((64,64),bool)
        target[8:56,8:56]=True
        image=np.full((64,64,4),255,np.uint8)
        result,report=register_rgba(image,target)
        self.assertFalse(report["silhouette_verified"])
        self.assertIsNone(report["metrics"])
        self.assertFalse(np.any(result[~target,3]))
        with self.assertRaises(ValueError):
            register_rgba(image,target,"fit")

    def test_erosion_and_color_conversion(self):
        image=np.zeros((8,8,4),np.uint8)
        image[1:7,1:7]=255
        self.assertLess(np.count_nonzero(safe_alpha(image,1)[:,:,3]),36)
        values=np.arange(256,dtype=np.uint8)
        np.testing.assert_array_equal(linear_to_rgb(rgb_to_linear(values)),values)
        self.assertGreater(int(linear_to_rgb(np.array([.5]))[0]),127)

    def test_metrics(self):
        m=np.eye(5,dtype=bool)
        self.assertEqual(mask_metrics(m,m)["iou"],1.)
        with self.assertRaises(ValueError):
            mask_metrics(m,np.zeros_like(m))

if __name__=="__main__":
    unittest.main()
