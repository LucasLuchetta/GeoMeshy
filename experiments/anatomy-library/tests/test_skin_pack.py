import tempfile
import unittest
from pathlib import Path
import numpy as np
from anatomy_runtime.anatomy_library import build
from anatomy_runtime.skin_pack import create_pack, read_pack, layout_id


class SkinPackTests(unittest.TestCase):
    def test_reuse_and_integrity(self):
        neutral,_=build("neutral")
        chibi,_=build("chibi")
        self.assertEqual(layout_id(neutral),layout_id(chibi))
        texture=np.full((64,64,3),[15,90,180],dtype=np.uint8)
        with tempfile.TemporaryDirectory() as tmp:
            create_pack(neutral,texture,tmp)
            np.testing.assert_array_equal(read_pack(chibi,tmp),texture)
            with (Path(tmp)/"basecolor.png").open("ab") as f:
                f.write(b"tampered")
            with self.assertRaises(ValueError):
                read_pack(chibi,tmp)

    def test_incompatible_layout(self):
        a,_=build("neutral")
        b=a.copy()
        b.geometry["body"].faces=b.geometry["body"].faces[::-1].copy()
        with tempfile.TemporaryDirectory() as tmp:
            create_pack(a,np.zeros((32,32,3),dtype=np.uint8),tmp)
            with self.assertRaises(ValueError):
                read_pack(b,tmp)

if __name__=="__main__":
    unittest.main()
