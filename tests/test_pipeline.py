import json
from pathlib import Path
import tempfile
import unittest

import numpy as np
from PIL import Image

from meshcraft.assets import enrich_glb, unpack_glb
from meshcraft.critic import diagnose
from meshcraft.plan import validate_plan, check_plan
from meshcraft.quality import component_report
from meshcraft.prims import box
from meshcraft.workflow import Run
from meshcraft.studio import generate


PLAN = {"schema": 1, "parts": [{"id": "base"}, {"id": "arm", "parent": "base"}]}
MODEL = """from meshcraft.prims import box
def build():
    return box().named("base") + box().move(x=1).named("arm")
"""


class PipelineTests(unittest.TestCase):
    def test_plan_parent_order(self):
        with self.assertRaises(ValueError):
            validate_plan({"schema": 1, "parts": [{"id": "arm", "parent": "base"}, {"id": "base"}]})
        report = {"quality": component_report(box().named("base"))}
        self.assertTrue(check_plan(PLAN, report)["ok"])
        self.assertFalse(check_plan(PLAN, report, complete=True)["ok"])

    def test_parent_bounds_gap(self):
        plan = {"schema": 1, "parts": [{"id": "base"}, {"id": "arm", "parent": "base", "max_gap_m": 0.1}]}
        report = {"quality": component_report(box().named("base") + box().move(x=3).named("arm"))}
        self.assertFalse(check_plan(plan, report)["ok"])

    def test_critic(self):
        with tempfile.TemporaryDirectory() as folder:
            a = np.zeros((20, 20), dtype=np.uint8)
            a[2:10, 2:10] = 255
            p, q = Path(folder) / "a.png", Path(folder) / "b.png"
            Image.fromarray(a).save(p)
            Image.fromarray(a).save(q)
            self.assertEqual(diagnose(p, q)["metrics"]["iou"], 1)
            Image.fromarray(np.roll(a, 5, axis=0)).save(q)
            result = diagnose(p, q, {"tip": [0.2, 0.2]}, {"tip": [0.5, 0.5]})
            self.assertLess(result["metrics"]["iou"], 0.85)
            self.assertEqual(len(result["issues"]), 2)

    def test_pbr_and_rig(self):
        mesh = box().named("base") + box().move(x=1).named("arm")
        rig = {"joints": {"arm": {"parent": "base", "pivot": [0.5, 0, 0]}},
               "animations": [{"name": "move", "tracks": [
                   {"part": "arm", "axis": [0, 0, 1], "keys": [[0, 0], [1, 45]]}]}]}
        doc, buf = unpack_glb(enrich_glb(mesh, {"arm": {"metallic": 0.8}}, rig))
        self.assertEqual(doc["materials"][1]["pbrMetallicRoughness"]["metallicFactor"], 0.8)
        self.assertEqual(len(doc["scenes"][0]["nodes"]), 1)
        self.assertEqual(doc["animations"][0]["channels"][0]["target"]["path"], "rotation")
        self.assertEqual(doc["buffers"][0]["byteLength"], len(buf))
        with self.assertRaises(ValueError):
            enrich_glb(mesh, rig={"joints": {"base": {"parent": "arm"}, "arm": {"parent": "base"}}})

    def test_run_accept_reject_and_finish(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            model = root / "model.py"
            model.write_text(MODEL, encoding="utf-8")
            run = Run(root / "run")
            run.init(PLAN)
            first = run.candidate(model)
            self.assertTrue(first["ok"])
            run.decide(True, "front: both parts present")
            model.write_text(MODEL.replace("x=1", "x=2"), encoding="utf-8")
            bad = run.candidate(model, ["base"])
            self.assertFalse(bad["ok"])
            with self.assertRaises(ValueError):
                run.decide(True, "not acceptable")
            run.decide(False, "arm moved outside scope")
            self.assertEqual(run.status()["accepted"], first["id"])
            good = run.candidate(model, ["arm"])
            self.assertTrue(good["ok"])
            run.decide(True, "side: arm moved as planned")
            self.assertTrue(run.finish()["finished"])
            self.assertIn("GeoForge Studio", generate(run).read_text(encoding="utf-8"))
            with self.assertRaises(ValueError):
                run.candidate(model, ["arm"])


if __name__ == "__main__":
    unittest.main()
