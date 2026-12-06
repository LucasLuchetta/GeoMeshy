"""PBR README images (needs Chrome/Edge): python tools/beauty_docs.py"""
import os, subprocess, sys
from pathlib import Path
from PIL import Image
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from meshcraft import Mesh, arch as A, prims as P
from meshcraft.beauty import shot
from meshcraft.__main__ import load
IMG = ROOT / "docs" / "img"

subprocess.run([sys.executable, str(ROOT / "tools/island_beauty.py"), str(IMG / "island.png")], check=True)

skies = {"spring": ("#7fb6e0", "#e4f1f4"), "autumn": ("#e9b98a", "#f6e6d0"),
         "winter": ("#9db4d6", "#eef3f8"), "desert": ("#e8b780", "#f8ead2")}
for b, sky in skies.items():
    os.environ["MESHCRAFT_BIOME"] = b
    m = load(ROOT / "examples/diorama/diorama.py").build()
    shot(m, IMG / f"diorama_{b}.png", yaw=40, pitch=32, size=(900, 900), sky=sky, dist=88, target=[0, -0.5, 0])
tiles = [Image.open(IMG / f"diorama_{b}.png") for b in skies]
g = Image.new("RGB", (1800, 1800))
for i, t in enumerate(tiles):
    g.paste(t, ((i % 2) * 900, (i // 2) * 900))
g.resize((1200, 1200), Image.LANCZOS).save(IMG / "dioramas.png")

ms = [A.hall(1).move(-13, 0, 0), A.pagoda(5).move(2, 0, -2), A.watchtower(14).move(13, 0, -3),
      A.house(1).move(-6, 0, 12), A.house(2).move(3, 0, 12), A.wall(14).move(14, 0, 8)]
ground = P.box(80, 0.2, 70, (0.58, 0.70, 0.38)).move(0, -0.1, 2).named("ground")
shot(Mesh.join([ground] + ms), IMG / "architecture.png", yaw=30, pitch=26, size=(1600, 900), dist=62,
     target=[0, 3, 3], shadow_radius=30)
print("ok")
