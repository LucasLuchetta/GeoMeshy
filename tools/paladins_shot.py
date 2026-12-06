"""Two knights (both teams) at the game camera, toon style: python tools/knights_shot.py out.png"""
import importlib, os, sys
from pathlib import Path
import numpy as np
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT)); sys.path.insert(0, str(ROOT / "examples/knight")); sys.path.insert(0, str(ROOT / "examples/paladin"))
from meshcraft import Mesh, render, prims as P
from meshcraft.scenery import blob, hx
from meshcraft.noise import Rng

def knight(team):
    os.environ["MESHCRAFT_TEAM"] = team
    for n in [n for n in list(sys.modules) if n.startswith("iter_")]:
        sys.modules.pop(n, None)
    import iter_07_silhouette as k
    return k.build()

red, white = knight("red"), knight("white")
ground = P.box(14, 0.1, 12, hx(0x4f6b3a)).move(0, -0.05, 0).named("ground")
r = Rng(4)
pebbles = [blob((r.range(-2.2, 2.2), 0.02, r.range(-1.8, 1.8)), (0.07, 0.04, 0.06),
                [hx(0x5d6a4a), hx(0x7d8a66), hx(0x9aa680)], r).named(f"pebble{i}") for i in range(14)]
scene = Mesh.join([ground] + pebbles + [red.rotate("y", 18).move(-0.55, 0, 0), white.rotate("y", -12).move(0.55, 0, 0.1)])
im = render(scene, (20, -48), (900, 700), frame=(np.array([0, 0.9, 0.2]), 1.35), sun=(-0.5, 0.85, 0.5),
            style="toon", line=1.6, ss=3, bg=hx(0x3e5530))
im.save(sys.argv[1]); print("ok")
