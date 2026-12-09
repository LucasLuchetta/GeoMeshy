import json
import struct
import tempfile
import unittest
from pathlib import Path

import numpy as np
import trimesh

from anatomy_runtime.mesh_partition import partition


def read_glb(path):
    raw = path.read_bytes()
    size, _ = struct.unpack_from("<II",raw,12)
    return json.loads(raw[20:20+size]), raw[28+size:]


class MeshPartitionTest(unittest.TestCase):
    def test_exact_face_partition_and_original_payload(self):
        with tempfile.TemporaryDirectory() as folder:
            src = Path(folder)/"box.glb"
            dst = Path(folder)/"split.glb"
            trimesh.creation.box().export(src)
            labels = np.array(["a"]*6+["b"]*6)
            self.assertEqual(partition(src,labels,dst),{"a":6,"b":6})
            a, original = read_glb(src)
            b, result = read_glb(dst)
            self.assertEqual(result[:len(original)], original)
            self.assertEqual(len(b["meshes"]),2)
            old = a["meshes"][0]["primitives"][0]
            for mesh in b["meshes"]:
                prim = mesh["primitives"][0]
                self.assertEqual(prim["attributes"], old["attributes"])
                self.assertEqual(b["accessors"][prim["indices"]]["count"],18)
            self.assertEqual(sum(len(m.faces) for m in trimesh.load(dst,force="scene",process=False).geometry.values()),12)
            with self.assertRaises(ValueError):
                partition(src,np.array(["a"]),dst)


if __name__ == "__main__":
    unittest.main()
