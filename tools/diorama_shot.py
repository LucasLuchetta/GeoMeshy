"""Render the diorama in one biome: python tools/diorama_shot.py <biome> <out.png> [size]"""
import os, sys, time
from pathlib import Path
import numpy as np
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
os.environ["MESHCRAFT_BIOME"] = sys.argv[1]
from meshcraft import render
from meshcraft.__main__ import load
mod = load(Path(__file__).resolve().parents[1] / "examples/diorama/diorama.py")
t = time.time(); m = mod.build(); print(sys.argv[1], "build", round(time.time() - t, 1), len(m.f))
size = int(sys.argv[3]) if len(sys.argv) > 3 else 900
bg = {"spring": (0.80, 0.90, 0.92), "autumn": (0.95, 0.88, 0.78), "winter": (0.82, 0.88, 0.95), "desert": (0.97, 0.88, 0.74)}[sys.argv[1]]
render(m, (38, -30), size, frame=(np.array([0, 0.5, 0]), 27), sun=(-0.55, 0.8, 0.45), bg=bg, ink=0.3).save(sys.argv[2])
print("render", round(time.time() - t, 1))
