import json
from pathlib import Path
import tempfile
import unittest

import numpy as np

from anatomy_runtime.character_engine import CharacterEngine
from anatomy_runtime.target_assets import (TargetAsset, topology_id, sparse_delta,
    parse_makehuman_target, masked, mirror, landmark_alignment, transfer_nearest)
from test_morph_engine import decode, access


class AssetTests(unittest.TestCase):
    def test_sparse_and_parse(self):
        d = parse_makehuman_target("# test\n1 0.1 -0.2 0.3\n", 3, scale=0.1)
        np.testing.assert_allclose(d[1], [.01,-.02,.03])
        np.testing.assert_array_equal(d[[0,2]], 0)
        for rows in ([[0,1,2,3],[0,2,3,4]], [[3,1,2,3]], [[0,float("nan"),0,0]], [[True,1,2,3]]):
            with self.assertRaises(ValueError):
                sparse_delta(rows, 3)
        np.testing.assert_allclose(masked(d, [0,.5,1]), d*.5)

    def test_topology_order_and_mirror(self):
        v = np.array([[-1.,0,0],[1,0,0],[0,1,0]])
        f = np.array([[0,1,2]])
        self.assertNotEqual(topology_id(v,f), topology_id(v[::-1],f))
        d = np.array([[.2,.1,0],[0,0,0],[0,0,0]])
        np.testing.assert_allclose(mirror(v,d)[1], [-.2,.1,0])
        with self.assertRaises(ValueError):
            mirror(v+[.1,0,0],d)

    def test_alignment_and_transfer(self):
        s = np.array([[0.,0,0],[1,0,0],[0,1,0],[0,0,1]])
        rotation = np.array([[0.,1,0],[-1,0,0],[0,0,1]])
        t = s @ rotation*2+[4,2,1]
        a = landmark_alignment(s,t)
        np.testing.assert_allclose(a[0], rotation*2, atol=1e-12)
        self.assertLess(a[2], 1e-12)
        d = np.tile([1.,0,0], (4,1))
        out, report = transfer_nearest(s,d,t[[2,0,1]],max_distance=.001,alignment=a)
        np.testing.assert_allclose(out, np.tile([0,2,0],(3,1)),atol=1e-12)
        self.assertLess(report["max_distance"],1e-12)
        with self.assertRaises(ValueError):
            transfer_nearest(s,d,t,max_distance=.001)


class RuntimeTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.dir = Path(self.temp.name)
        self.base = CharacterEngine()
        v,f,_ = self.base.parts["body"]
        # Synthetic test fixture, not an artistic target.
        d = self.base.target("height","body")*.1
        for name in ("test_sculpt","test_fix"):
            TargetAsset(name,topology_id(v,f),"synthetic fixture","MIT","test",d,-d*.4).write(self.dir/(name+".json"))
        self.entry = lambda name: {"id":name,"category":"test","parts":{p:name+".json" if p=="body" else None for p in self.base.parts}}
        self.manifest = {"schema":1,"reference_sha256":self.base.reference_digest,"controls":[self.entry("test_sculpt")]}

    def engine(self):
        path = self.dir/"manifest.json"
        path.write_text(json.dumps(self.manifest))
        return CharacterEngine(path)

    def recipe(self,e,w):
        return {"schema":1,"reference_sha256":e.reference_digest,"manifest_sha256":e.manifest_sha256,"asset_sha256":e.asset_sha256,"weights":w}

    def test_signed_native_roundtrip(self):
        e = self.engine()
        v = e.parts["body"][0]
        d = self.base.target("height","body")*.1
        np.testing.assert_allclose(e.vertices({"test_sculpt":-.5},"body"),v-.2*d)
        w = {"test_sculpt":-.5,"height":.1}
        blob,_ = e.export(self.recipe(e,w),native=True,targets=["test_sculpt"])
        doc,binary = decode(blob)
        for mesh in doc["meshes"]:
            name = mesh["name"]
            primitive = mesh["primitives"][0]
            actual = access(doc,binary,primitive["attributes"]["POSITION"]).copy()
            for weight,target in zip(mesh["weights"],primitive["targets"]):
                actual += weight*access(doc,binary,target["POSITION"])
            np.testing.assert_allclose(actual,e.vertices(w,name),atol=3e-7)
        self.assertEqual(e.audit(w)["triangles"],14318)

    def test_corrective_activation_and_baked_only(self):
        item = self.entry("test_fix")
        item["conditions"] = {"test_sculpt":1,"height":-1}
        self.manifest["correctives"] = [item]
        e = self.engine()
        w = {"test_sculpt":.75,"height":-.75}
        self.assertAlmostEqual(e.correction_weights(w)["test_fix"],.25)
        self.assertEqual(e.correction_weights({"test_sculpt":.75})["test_fix"],0)
        expected = self.base.vertices({"height":-.75},"body")+e.assets["test_sculpt"]["body"].positive*.75+e.correctives[0][3]["body"].positive*.25
        np.testing.assert_allclose(e.vertices(w,"body"),expected)
        with self.assertRaises(ValueError):
            e.export(self.recipe(e,w),native=True)

    def test_recipe_identity_and_topology_fail_closed(self):
        e = self.engine()
        recipe = self.recipe(e,{})
        recipe["asset_sha256"] = {}
        with self.assertRaises(ValueError):
            e.recipe_weights(recipe)
        path = self.dir/"test_sculpt.json"
        data = json.loads(path.read_text())
        data["topology"] = "bad"
        path.write_text(json.dumps(data))
        with self.assertRaises(ValueError):
            self.engine()
