"""Aerial beauty shot: python tools/shot.py examples/island/island.py out.png [yaw pitch zoom]"""
import sys, time
from pathlib import Path
import numpy as np
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from meshcraft import render
from meshcraft.__main__ import load

mod = load(Path(sys.argv[1]))
t = time.time(); m = mod.build(); print("build", round(time.time() - t, 1), "s", len(m.f), "tris")
yaw, pitch, zoom = (float(a) for a in (sys.argv[3:6] if len(sys.argv) > 5 else (35, -42, 1.0)))
lo, hi = m.bounds()
center = np.array([0.0, 2.0, 0.0])
half = 62 / zoom
t = time.time()
im = render(m, (yaw, pitch), (1600, 900), frame=(center, half * 0.56), sun=(-0.5, 0.85, 0.35),
            bg=(0.47, 0.70, 0.80), outline=True, ink=0.35)
im.save(sys.argv[2]); print("render", round(time.time() - t, 1), "s")
