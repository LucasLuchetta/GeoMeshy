"""Exploded view of a model's parts: python tools/exploded.py model.py out.png [factor]

Each part from build_parts() is pushed away from the body's center along the
line to its own center, so every piece can be checked on its own.
"""
import importlib.util
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from meshcraft import Mesh, render  # noqa: E402

path = Path(sys.argv[1]).resolve()
sys.path.insert(0, str(path.parent))
spec = importlib.util.spec_from_file_location(path.stem, path)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
k = float(sys.argv[3]) if len(sys.argv) > 3 else 0.6
parts = mod.build_parts()
center = np.array([0.0, 0.95, 0.0])
moved = []
for name, m in parts.items():
    c = (m.v.min(0) + m.v.max(0)) / 2
    d = (c - center) * np.array([1.0, 0.45, 0.6])
    moved.append(m.move(*(d * k)))
scene = Mesh.join(moved)
lo, hi = scene.v.min(0), scene.v.max(0)
im = render(scene, (0, 0), (900, 1100), frame=((lo + hi) / 2, (hi - lo).max() / 2 * 1.05), style="toon", ss=2)
im.save(sys.argv[2])
print("ok", len(parts), "parts")
