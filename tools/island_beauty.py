"""Beauty shot of the island: python tools/island_beauty.py out.png [seed]"""
import os, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
if len(sys.argv) > 2:
    os.environ["MESHCRAFT_SEED"] = sys.argv[2]
from meshcraft.__main__ import load
from meshcraft.beauty import shot
m = load(Path(__file__).resolve().parents[1] / "examples/island/island.py").build()
shot(m, sys.argv[1], yaw=25, pitch=38, size=(1600, 900), target=[0, 0, 6], dist=105, fov=42, fog=[110, 320],
     sky=("#6fa8d8", "#d8ecf4"), shadow_radius=72, shadow_center=[0, 2, 0], sun=(-0.55, 0.7, 0.45), sun_power=3.6)
