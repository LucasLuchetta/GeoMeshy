import io
import tempfile
import unittest
from pathlib import Path

import numpy as np
from PIL import Image
import trimesh

from anatomy_runtime.anatomy_library import build
from anatomy_runtime.skin import apply_texture, bake, body_uv, camera, pixels, project, render, signature


class SkinTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.scene, cls.report = build("neutral")

    def test_uv_invariant_under_morph(self):
        other, _ = build("chibi")
        uv = body_uv(self.scene)
        np.testing.assert_array_equal(uv, body_uv(other))
        self.assertEqual(uv.shape, (7281, 2))
        self.assertTrue(((uv>=0)&(uv<=1)).all())

    def test_pixel_center_and_barycentric(self):
        tri = np.array([[0.,0.],[4.,0.],[0.,4.]])
        yy,xx,w = next(pixels(tri, 8))
        np.testing.assert_allclose(w.sum(1),1)
        np.testing.assert_allclose(w@tri,np.column_stack((xx+.5,yy+.5)))
        self.assertTrue((w>=-1e-8).all())

    def test_depth_and_front_back(self):
        scene = trimesh.Scene()
        scene.add_geometry(trimesh.creation.box(extents=[1,1,1]),geom_name="body")
        front = camera(scene,"front",128)
        back = camera(scene,"back",128)
        img,depth = render(scene,front)
        self.assertEqual(int(img[64,64,3]),255)
        self.assertAlmostEqual(depth[64,64],.5)
        self.assertAlmostEqual(render(scene,back)[1][64,64],.5)
        np.testing.assert_allclose(project([[0,0,.5]],front),[[64,64,.5]])

    def test_checker_texture_roundtrip(self):
        scene, _ = build("neutral")
        y,x = np.mgrid[:64,:64]
        checker = np.repeat((((x//8+y//8)%2)*255).astype(np.uint8)[:,:,None],3,axis=2)
        glb = apply_texture(scene,checker).export(file_type="glb")
        result = trimesh.load(io.BytesIO(glb),file_type="glb",force="scene",process=False)
        body = result.geometry["body"]
        self.assertEqual(body.visual.kind,"texture")
        self.assertIsNotNone(body.visual.material.baseColorTexture)
        np.testing.assert_allclose(body.visual.uv,scene.geometry["body"].visual.uv,atol=1e-6)
        self.assertEqual(sum(len(m.faces) for m in result.geometry.values()),14318)

    def test_front_only_and_multiview(self):
        with tempfile.TemporaryDirectory() as tmp:
            cams = {name:camera(self.scene,name,128) for name in ("front","back","left","right")}
            meta = {"mesh_sha256":signature(self.scene),"cameras":cams}
            images = {}
            for name,cam in cams.items():
                rgba,_ = render(self.scene,cam)
                rgba[:,:,:3] = [20,90,180]
                images[name] = Path(tmp)/f"{name}.png"
                Image.fromarray(rgba).save(images[name])
            front,mask1,a = bake(self.scene,meta,{"front":images["front"]},128)
            full,mask2,b = bake(self.scene,meta,images,128)
            self.assertGreater(a["observed_fraction"],0)
            self.assertLess(a["observed_fraction"],1)
            self.assertGreater(b["observed_fraction"],a["observed_fraction"])
            self.assertTrue(np.all(full[mask2] == [20,90,180]))
            self.assertTrue(np.all(front[mask1] == [20,90,180]))
            self.assertFalse(np.any(mask1 & ~mask2))
            with self.assertRaises(ValueError):
                bake(self.scene,{"mesh_sha256":"incorrect"},images,128)

if __name__ == "__main__":
    unittest.main()
