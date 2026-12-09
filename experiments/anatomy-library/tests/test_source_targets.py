import json
from pathlib import Path
import tempfile
import unittest

import numpy as np

from anatomy_runtime.source_targets import git_blob_sha1, load_source_pair
from anatomy_runtime.target_assets import parse_makehuman_target


class SourceTargetsTests(unittest.TestCase):
    def test_bundled_source_bytes(self):
        path = Path(__file__).resolve().parents[1]/"reference/source_targets/makehuman_nose_v1.json"
        pack = json.loads(path.read_text())
        self.assertEqual(pack["license"], "CC0-1.0")
        self.assertEqual(len(pack["controls"]),4)
        for item in pack["controls"]:
            for sign in ("positive","negative"):
                entry = item[sign]
                self.assertEqual(git_blob_sha1(entry["text"].encode()),entry["git_blob_sha1"])
                # Large ceiling only for parsing smoke test; actual source count
                # is validated only against the verified source OBJ.
                d = parse_makehuman_target(entry["text"],100000)
                self.assertGreater(np.linalg.norm(d),0)

    def test_pinned_base_and_independent_targets(self):
        raw = b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n"
        def entry(text):
            return {"text":text,"git_blob_sha1":git_blob_sha1(text.encode())}
        pack = {"schema":1,"license":"CC0-1.0","source":"fixture/source","revision":"test",
                "base":{"git_blob_sha1":git_blob_sha1(raw)},
                "controls":[{"id":"nose","category":"face","positive":entry("1 0.2 0 0\n"),"negative":entry("1 -0.1 0 0\n")}]}
        with tempfile.TemporaryDirectory() as tmp:
            p,b = Path(tmp)/"pack.json",Path(tmp)/"base.obj"
            p.write_text(json.dumps(pack))
            b.write_bytes(raw)
            v,f,a = load_source_pair(p,b,"nose",unit_scale=.1)
            np.testing.assert_allclose(a.positive[1],[.02,0,0])
            np.testing.assert_allclose(a.negative[1],[-.01,0,0])
            np.testing.assert_allclose(v[1],[.1,0,0])
            b.write_bytes(raw+b"\n")
            with self.assertRaises(ValueError):
                load_source_pair(p,b,"nose",unit_scale=.1)
