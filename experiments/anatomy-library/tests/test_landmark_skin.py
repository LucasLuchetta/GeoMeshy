import unittest
import numpy as np
import trimesh

from anatomy_runtime.anatomy_library import build
from anatomy_runtime.landmark_skin import warp_art, head_camera, bake_region, apply_face_textures
from anatomy_runtime.skin import render


class LandmarkSkinTests(unittest.TestCase):
    def test_identity_warp_and_landmark_residual(self):
        y,x=np.mgrid[:32,:32]
        art=np.stack([x*8,y*8,(x+y)*4],axis=-1).astype(np.uint8)
        points=[[[a,b],[a,b]] for a,b in [(0,0),(31,0),(0,31),(31,31),(16,16)]]
        out,report=warp_art(art,points,32)
        np.testing.assert_array_equal(out,art)
        self.assertLess(report["max_residual_px"],1e-6)

    def test_inverse_translation(self):
        image=np.zeros((64,64,3),np.uint8)
        image[20:36,20:36]=[200,70,30]
        points=[[[a,b],[a+12,b+12]] for a,b in [(0,0),(31,0),(0,31),(31,31)]]
        out,_=warp_art(image,points,32)
        np.testing.assert_array_equal(out[8:24,8:24],image[20:36,20:36])

    def test_bad_landmarks(self):
        image=np.zeros((32,32,3),np.uint8)
        points=[[[i,i],[i,i]] for i in range(4)]
        with self.assertRaises(ValueError):
            warp_art(image,points,32)

    def test_bake_and_roundtrip(self):
        import io
        scene,base=build("neutral")
        cam=head_camera("front",128)
        art=np.full((128,128,3),[140,90,60],np.uint8)
        tex,known,inferred,report=bake_region(scene,{"front":(cam,art)},128)
        self.assertGreater(report["observed_fraction"],0)
        self.assertLess(report["observed_fraction"],1)
        self.assertFalse(inferred.any())
        self.assertTrue(np.all(tex[known]==[140,90,60]))
        apply_face_textures(scene,tex,cam,art)
        data=scene.export(file_type="glb")
        reload=trimesh.load(io.BytesIO(data),file_type="glb",force="scene",process=False)
        self.assertEqual(sum(len(m.faces) for m in reload.geometry.values()),base["triangles"])
        self.assertTrue(all(m.visual.kind=="texture" for m in reload.geometry.values()))


if __name__=="__main__":
    unittest.main()
