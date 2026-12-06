"""Crab hero shot at the game camera: python tools/crab_shot.py examples/crab/iter_04_glow.py out.png"""
import importlib.util, sys
from pathlib import Path
import numpy as np
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
src = Path(sys.argv[1]).resolve(); sys.path.insert(0, str(src.parent))
spec = importlib.util.spec_from_file_location(src.stem, src); mod = importlib.util.module_from_spec(spec); spec.loader.exec_module(mod)
from meshcraft import Mesh, render, prims as P
from meshcraft.scenery import blob, hx
from meshcraft.noise import Rng
ground = P.box(8, 0.1, 8, hx(0x5e5048)).move(0, -0.05, 0).named("ground")
r = Rng(7)
rocks = [blob((r.range(-1.2, 1.2), 0.02, r.range(-1.0, 1.0)), (0.08, 0.05, 0.07), [hx(0x4a3e34), hx(0x5a4c40), hx(0x7a6858)], r).named(f"rock{i}") for i in range(12)]
rocks = [m for m in rocks if np.linalg.norm(m.v.mean(0)[[0, 2]]) > 0.6]
scene = Mesh.join([ground, mod.build().rotate("y", -30)] + rocks)
render(scene, (25, -38), (900, 700), frame=(np.array([0, 0.35, 0]), 0.75), sun=(-0.5, 0.85, 0.5),
       style="toon", ss=3).save(sys.argv[2])
