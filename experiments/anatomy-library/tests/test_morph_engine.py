import io
import json
import struct
import unittest

import numpy as np
import trimesh

from anatomy_runtime.morph_engine import MorphEngine, field
from anatomy_runtime.morph_glb import export_glb


def decode(blob):
    magic, version, length = struct.unpack_from("<4sII",blob)
    assert (magic,version,length)==(b"glTF",2,len(blob))
    n,kind = struct.unpack_from("<I4s",blob,12)
    assert kind==b"JSON"
    doc = json.loads(blob[20:20+n])
    m,kind = struct.unpack_from("<I4s",blob,20+n)
    assert kind==b"BIN\x00" and m==len(blob)-28-n
    return doc,blob[28+n:]


def access(doc,binary,index):
    a=doc["accessors"][index]
    v=doc["bufferViews"][a["bufferView"]]
    n={"SCALAR":1,"VEC2":2,"VEC3":3}[a["type"]]
    dt="<f4" if a["componentType"]==5126 else "<u4"
    return np.frombuffer(binary,dtype=dt,count=a["count"]*n,offset=v["byteOffset"]).reshape(-1,n)


class MorphTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.e=MorphEngine()

    def test_catalog_and_neutral(self):
        e=self.e
        self.assertGreaterEqual(len(e.specs),50)
        self.assertEqual(e.audit({})["triangles"],14318)
        for part,(v,f,uv) in e.parts.items():
            np.testing.assert_array_equal(e.vertices({},part),v)
        for key in e.specs:
            self.assertGreater(np.linalg.norm(e.target(key,"body")),1e-8,key)

    def test_symmetry_ground_and_compact_support(self):
        e=self.e
        v=np.array([[.13,1.38,.10],[-.13,1.38,.10],[0,-.00951,0]])
        for k,s in e.specs.items():
            if s["kind"]=="macro":
                continue
            d=field(v,s)
            np.testing.assert_allclose(d[0],d[1]*[-1,1,1],atol=1e-10,err_msg=k)
            self.assertAlmostEqual(d[2,1],0.,msg=k)
        d=e.target("nose_projection","body")
        self.assertTrue(np.all(d[e.parts["body"][0][:,1]<1.4]==0))

    def test_presets_and_linear_composition(self):
        e=self.e
        for preset in e.catalog["presets"]:
            with self.subTest(preset=preset):
                w=e.weights(preset)
                report=e.audit(w)
                self.assertEqual(report["triangles"],14318)
                self.assertTrue(report["uv_preserved"])
        p="body"
        base=e.parts[p][0]
        a=e.vertices({"biceps":.5,"jaw_width":-.6},p)
        np.testing.assert_allclose(a,base+.5*e.target("biceps",p)-.6*e.target("jaw_width",p))
        np.testing.assert_array_equal(a,e.vertices({"jaw_width":-.6,"biceps":.5},p))

    def test_eye_and_body_share_field(self):
        e=self.e
        self.assertGreater(np.linalg.norm(e.target("eye_spacing","eyes")),0)
        self.assertGreater(np.linalg.norm(e.target("eye_spacing","body")),0)

    def test_invalid(self):
        e=self.e
        for w in ({"missing":0},{"height":True},{"height":1.01},{"height":float("nan")},[]):
            with self.assertRaises(ValueError):
                e.weights(overrides=w)
        with self.assertRaises(ValueError):
            e.audit({},100)
        with self.assertRaises(ValueError):
            export_glb(e,{},native=True,targets=["height","height"])

    def test_native_roundtrip_equivalence_and_uvs(self):
        e=self.e
        w=e.weights(overrides={"height":.25,"jaw_width":-.4,"biceps":.3})
        blob,meta=export_glb(e,w,native=True,targets=["height","jaw_width"])
        doc,binary=decode(blob)
        self.assertEqual(meta["target_count"],4)
        for mesh in doc["meshes"]:
            name=mesh["name"]
            p=mesh["primitives"][0]
            v=access(doc,binary,p["attributes"]["POSITION"]).copy()
            for a,t in zip(mesh["weights"],p["targets"]):
                v+=a*access(doc,binary,t["POSITION"])
            np.testing.assert_allclose(v,e.vertices(w,name),atol=2e-7)
            np.testing.assert_array_equal(access(doc,binary,p["indices"]).reshape(-1,3),e.parts[name][1])
            for key,uv in e.parts[name][2].items():
                np.testing.assert_array_equal(access(doc,binary,p["attributes"][key]),uv.astype("float32"))
        baked,_=export_glb(e,w)
        loaded=trimesh.load(io.BytesIO(baked),file_type="glb",force="scene",process=False)
        self.assertEqual(sum(len(m.faces) for m in loaded.geometry.values()),14318)

    def test_seam_and_scene_skin_integration(self):
        from anatomy_runtime.skin import body_uv
        e=self.e
        scene,audit=e.scene(e.weights("athlete"))
        np.testing.assert_array_equal(body_uv(scene),e.parts["body"][2]["TEXCOORD_0"])
        v=e.parts["body"][0]
        _, inv=np.unique(v,axis=0,return_inverse=True)
        inv=inv.reshape(-1)
        _,first=np.unique(inv,return_index=True)
        p=scene.geometry["body"].vertices
        np.testing.assert_array_equal(p,p[first[inv]])


if __name__=="__main__":
    unittest.main()
