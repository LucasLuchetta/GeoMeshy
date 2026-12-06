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
allv = np.vstack([m.v for m in parts.values()])
center = (allv.min(0) + allv.max(0)) / 2
moved = []
for name, m in parts.items():
    used = m.v[np.unique(m.f)]
    mirrored = (np.abs(used[:, 0]) < 0.015).sum() == 0 and used[:, 0].min() < 0 < used[:, 0].max()
    sides = (1, -1) if mirrored else (0,)
    v = m.v.copy()
    for s in sides:  # a mirrored part (two pauldrons in one mesh) moves each side on its own
        sel = (np.sign(m.v[:, 0]) == s) if s else np.ones(len(v), bool)
        c = (m.v[sel].min(0) + m.v[sel].max(0)) / 2
        d = (c - center) * np.array([1.0, 0.45, 0.6]) * k
        v[sel] += d
    mm = m.copy()
    mm.v = v
    moved.append(mm)
scene = Mesh.join(moved)
lo, hi = scene.v.min(0), scene.v.max(0)
span = hi - lo
size = (1100, 900) if span[0] > span[1] else (900, 1100)
half = max(span[0] / 2 * size[1] / size[0], span[1] / 2) * 1.05 if span[0] > span[1] else max(span[0] / 2 * size[1] / size[0], span[1] / 2) * 1.05
im = render(scene, (0, 0), size, frame=((lo + hi) / 2, half), style="toon", ss=2)
im.save(sys.argv[2])
print("ok", len(parts), "parts")
