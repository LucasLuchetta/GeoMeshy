import struct
import json
import tempfile
import unittest
from pathlib import Path

import numpy as np
from PIL import Image
import trimesh
from anatomy_runtime.local_anatomy import import_base


def payload(path):
    raw = path.read_bytes()
    return raw[28+struct.unpack_from('<I',raw,12)[0]:]


class LocalAnatomyTest(unittest.TestCase):
    def test_normalization_and_budget(self):
        with tempfile.TemporaryDirectory() as folder:
            src, dst = Path(folder)/'source.glb', Path(folder)/'base.glb'
            mesh = trimesh.creation.box(extents=[1,2,0.5])
            mesh.visual = trimesh.visual.texture.TextureVisuals(uv=np.zeros((len(mesh.vertices),2)),image=Image.new('RGB',(2,2),'white'))
            mesh.export(src,include_normals=True)
            raw = src.read_bytes()
            n = struct.unpack_from('<I',raw,12)[0]
            doc = json.loads(raw[20:20+n])
            doc['nodes'] = [next(node for node in doc['nodes'] if 'mesh' in node)]
            doc['scenes'] = [{'nodes':[0]}]
            doc['scene'] = 0
            js = json.dumps(doc).encode()
            js += b' '*((-len(js))%4)
            src.write_bytes(struct.pack('<4sIIII',b'glTF',2,20+len(js)+len(raw[20+n:]),len(js),0x4e4f534a)+js+raw[20+n:])
            with self.assertRaises(ValueError):
                import_base(src,dst,triangle_budget=11)
            self.assertFalse(dst.exists())
            result = import_base(src,dst,front='-Z')
            self.assertEqual(result['triangles'],12)
            self.assertEqual(payload(src),payload(dst))
            self.assertTrue(result['watertight_welded'])
            self.assertTrue(dst.with_suffix('.manifest.json').exists())
            np.testing.assert_allclose(trimesh.load(dst,force='scene',process=False).bounds,[[-.4375,0,-.21875],[.4375,1.75,.21875]],atol=1e-7)
            with self.assertRaises(ValueError):
                import_base(src,src)


if __name__ == '__main__':
    unittest.main()
