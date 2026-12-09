import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import numpy as np

from anatomy_runtime.character import Character
from anatomy_runtime.geometry_quality import bind_surface,transfer_surface,surface_metrics,enforce_surface
from anatomy_runtime.equipment import SurfaceAttachment
from anatomy_runtime.rigging import Rig,rotation,append_skin
from anatomy_runtime.source_character import SourceCharacter,parse_visible_obj,catalog
from anatomy_runtime.source_targets import git_blob_sha1
from anatomy_runtime.character_showcase import VARIANTS
from test_morph_engine import decode,access


class GeometryTests(unittest.TestCase):
    def setUp(self):
        self.v=np.array([[0.,0,0],[1,0,0],[0,1,0]])
        self.f=np.array([[0,1,2]])

    def test_transfer_and_equipment(self):
        p=np.array([[.25,.25,.1]])
        b=bind_surface(self.v,self.f,p,max_distance=.2)
        np.testing.assert_allclose(b["barycentric"],[[.5,.25,.25]])
        d,_=transfer_surface(self.v,self.f,self.v,p,max_distance=.2)
        np.testing.assert_allclose(d,[[.25,.25,0]])
        a=SurfaceAttachment.bind(self.v,self.f,p,max_distance=.2)
        np.testing.assert_allclose(a.fit(self.v,self.f,self.v+[1,2,3]),p+[1,2,3])
        np.testing.assert_allclose(a.transfer_weights(self.f,np.eye(3)),[[.5,.25,.25]])
        with self.assertRaises(ValueError):
            a.fit(self.v*2,self.f,self.v)
        with self.assertRaises(ValueError):
            bind_surface(self.v,self.f,p,max_distance=.01)

    def test_surface_metrics(self):
        m=surface_metrics(self.v,self.v*2,self.f)
        self.assertAlmostEqual(m["area_ratio_max"],4)
        self.assertAlmostEqual(m["edge_ratio_max"],2)
        with self.assertRaises(ValueError):
            enforce_surface(surface_metrics(self.v,self.v*10,self.f))

    def test_skin_identity_and_pose(self):
        rig=Rig.from_landmarks({"joint-root":[0,0,0],"joint-tip":[1,0,0]},(("root",None),("tip","root")))
        indices,weights=rig.influences(self.v)
        np.testing.assert_allclose(weights.sum(1),1,atol=1e-6)
        np.testing.assert_allclose(rig.deform(self.v,indices,weights,{}),self.v,atol=1e-6)
        posed=rig.deform(self.v,indices,weights,{"root":rotation([0,0,1],np.pi/2)})
        np.testing.assert_allclose(posed,[ [0,0,0],[0,1,0],[-1,0,0]],atol=1e-6)
        c=Character()
        blob,_=c.export_bytes()
        skin=append_skin(blob,rig,{k:c.engine.vertices({},k) for k in c.engine.parts})
        doc,_=decode(skin)
        self.assertEqual(len(doc["skins"][0]["joints"]),2)
        self.assertTrue(all("JOINTS_0" in p["attributes"] for m in doc["meshes"] for p in m["primitives"]))


class SourceTests(unittest.TestCase):
    def test_catalog(self):
        c=catalog()
        self.assertGreaterEqual(len(c["controls"]),150)
        self.assertEqual(len({x["id"] for x in c["controls"]}),len(c["controls"]))
        self.assertGreaterEqual(sum(x["negative"] is not None for x in c["controls"]),150)

    def test_ordered_visible_mesh_and_independent_signs(self):
        obj=b"v 0 0 0\nv 10 0 0\nv 0 10 0\nv 0 0 10\nvt 0 0\nvt 1 0\nvt 0 1\ng body\nf 1/1 2/2 3/3\ng helper-tights\nf 1/1 2/2 4/3\ng joint-pelvis\nf 1/1 2/2 4/3\n"
        pos=b"1 0 1 0\n"
        neg=b"1 0 -2 0\n"
        def entry(path,raw):
            return {"path":path,"sha":git_blob_sha1(raw)}
        pack={"revision":"fixture","base":entry("base.obj",obj),"controls":[{"id":"test","category":"face","positive":entry("pos.target",pos),"negative":entry("neg.target",neg)}]}
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            for name,raw in [("base.obj",obj),("pos.target",pos),("neg.target",neg)]:
                (root/name).write_bytes(raw)
            with patch("anatomy_runtime.source_character.catalog",return_value=pack):
                e=SourceCharacter(root)
                self.assertEqual(len(e.parts["body"][1]),1)
                np.testing.assert_allclose(e.vertices({"test":-.5},"body")[1],[1,-.1,0])
                blob,_=e.export({"test":.5},native=True,targets=["test"])
                doc,binary=decode(blob)
                p=doc["meshes"][0]["primitives"][0]
                np.testing.assert_allclose(access(doc,binary,p["targets"][1]["POSITION"])[1],[0,-.2,0],atol=1e-7)
                self.assertIn("joint-pelvis",e.landmarks({}))
                (root/"pos.target").write_bytes(b"bad")
                e.cache.clear()
                with self.assertRaises(ValueError):
                    e.vertices({"test":.5},"body")


class CharacterTests(unittest.TestCase):
    def test_recipes_and_showcase(self):
        c=Character().apply_preset("athlete").morph(jaw_width=.2)
        recipe=c.recipe()
        clone=Character().load_recipe(recipe)
        np.testing.assert_array_equal(c.engine.vertices(recipe["weights"],"body"),clone.engine.vertices(clone.recipe()["weights"],"body"))
        recipe["reference_sha256"]="bad"
        with self.assertRaises(ValueError):
            clone.load_recipe(recipe)
        self.assertEqual(len(VARIANTS),12)
        for name,(preset,overrides) in VARIANTS.items():
            with self.subTest(name=name):
                c.apply_preset(preset).morph(**overrides)
                self.assertEqual(c.validate()["triangles"],14318)


class IntersectionTests(unittest.TestCase):
    def test_crossing_and_disjoint_triangles(self):
        from anatomy_runtime.intersections import self_intersections
        v=np.array([[0.,0,0],[1,0,0],[0,1,0],[.25,.25,-1],[.25,.25,1],[.8,.25,0],[3,3,3],[4,3,3],[3,4,3]])
        f=np.array([[0,1,2],[3,4,5],[6,7,8]])
        report=self_intersections(v,f)
        self.assertTrue(report["complete"])
        self.assertEqual(report["intersecting_or_touching_pairs"],1)
        self.assertEqual(self_intersections(v,f[[0,2]])["intersecting_or_touching_pairs"],0)
