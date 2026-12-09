import json
import struct
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import numpy as np
from PIL import Image
import trimesh

from anatomy_runtime import base_catalog as catalog
from anatomy_runtime.skin import body_uv, signature, apply_texture


def payload(raw):
    return raw[20+struct.unpack_from("<I",raw,12)[0]:]


def fixture():
    mesh = trimesh.creation.box(extents=[1,2,.5])
    mesh.visual = trimesh.visual.texture.TextureVisuals(
        uv=np.linspace(.1,.9,len(mesh.vertices)*2).reshape(-1,2),
        image=Image.new("RGB",(4,4),"white"))
    raw = mesh.export(file_type="glb",include_normals=True)
    n = struct.unpack_from("<I",raw,12)[0]
    doc = json.loads(raw[20:20+n])
    node = next(n for n in doc["nodes"] if "mesh" in n)
    node["matrix"] = np.eye(4).T.ravel().tolist()
    doc["nodes"] = [node]
    doc["scenes"] = [{"nodes":[0]}]
    doc["scene"] = 0
    js = json.dumps(doc).encode()
    js += b" "*((-len(js))%4)
    rest = raw[20+n:]
    return struct.pack("<4sIIII",b"glTF",2,20+len(js)+len(rest),len(js),0x4e4f534a)+js+rest


class BaseCatalogTest(unittest.TestCase):
    def test_install_clone_variant_skin_and_hash_guard(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            src = root/"source.glb"
            raw = fixture()
            src.write_bytes(raw)
            meta = {"sha256":catalog.digest(raw),"triangles":12,"license":"synthetic"}
            with patch.dict(catalog.CATALOG,{"test_base":meta}):
                with self.assertRaises(FileNotFoundError):
                    catalog.build_scene("test_base",root/"assets")
                target = catalog.install("test_base",src,root/"assets")
                self.assertEqual(catalog.install("test_base",src,root/"assets"),target)
                clone = catalog.export_base("test_base",root/"clone.glb",root/"assets")
                self.assertEqual(clone.read_bytes(),raw)
                a,_ = catalog.build_scene("test_base",root/"assets")
                b,_ = catalog.build_scene("test_base",root/"assets",width=1.2,height=.9,depth=1.1)
                x,y = a.geometry["body"],b.geometry["body"]
                np.testing.assert_array_equal(x.faces,y.faces)
                np.testing.assert_array_equal(x.visual.uv,y.visual.uv)
                np.testing.assert_allclose(y.vertices,x.vertices*[1.2,.9,1.1],atol=1e-7)
                uv = body_uv(a)
                np.testing.assert_allclose(uv,np.column_stack((x.visual.uv[:,0],1-x.visual.uv[:,1])))
                self.assertNotEqual(signature(a),signature(b))
                texture = np.full((16,16,3),128,np.uint8)
                apply_texture(a,texture)
                np.testing.assert_allclose(body_uv(a),uv)
                scaled = catalog.export_base("test_base",root/"scaled.glb",root/"assets",width=1.2)
                self.assertEqual(payload(scaled.read_bytes()),payload(raw))
                self.assertEqual(target.read_bytes(),raw)
                with self.assertRaises(ValueError):
                    catalog.build_scene("test_base",root/"assets",triangle_budget=11)
                with self.assertRaises(ValueError):
                    catalog.build_scene("test_base",root/"assets",width=0)
                with self.assertRaises(ValueError):
                    catalog.export_base("test_base",target,root/"assets")
                target.write_bytes(b"corrupt")
                with self.assertRaises(ValueError):
                    catalog.build_scene("test_base",root/"assets")


if __name__ == "__main__":
    unittest.main()
