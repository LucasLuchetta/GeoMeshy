"""Regenerate every README image: python tools/make_docs.py  (about 10 minutes, CPU only)"""
import shutil
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from meshcraft import Mesh, render, strip  # noqa: E402
from meshcraft.__main__ import build  # noqa: E402

IMG = ROOT / "docs" / "img"
IMG.mkdir(parents=True, exist_ok=True)
py = sys.executable

# 1. dioramas: one generator, four biomes
for b in ("spring", "autumn", "winter", "desert"):
    subprocess.run([py, str(ROOT / "tools/diorama_shot.py"), b, str(IMG / f"diorama_{b}.png"), "900"], check=True)
tiles = [Image.open(IMG / f"diorama_{b}.png") for b in ("spring", "autumn", "winter", "desert")]
grid = Image.new("RGB", (1800, 1800))
for i, t in enumerate(tiles):
    grid.paste(t, ((i % 2) * 900, (i // 2) * 900))
grid.resize((1200, 1200), Image.LANCZOS).save(IMG / "dioramas.png")

# 2. island
subprocess.run([py, str(ROOT / "tools/shot.py"), str(ROOT / "examples/island/island.py"), str(IMG / "island.png")], check=True)

# 3. character: every iteration, its sheet, and an evolution strip at one scale
iters = sorted((ROOT / "examples" / "cultivator").glob("iter_*.py"))
meshes = []
for p in iters:
    m, rep = build(p, p.parent / "out")
    meshes.append(m)
    shutil.copy(p.parent / "out" / f"{p.stem}.png", IMG / f"cultivator_{p.stem}.png")
    print(p.stem, rep["triangles"], rep.get("extra", ""))
lo = np.min([m.bounds()[0] for m in meshes], 0)
hi = np.max([m.bounds()[1] for m in meshes], 0)
frame = ((lo + hi) / 2, (hi - lo).max() / 2 * 1.02)
tiles = [render(m, "three_quarter", 520, frame=frame) for m in meshes]
labels = [" ".join(p.stem.split("_")[1:]) for p in iters]
strip(tiles, labels, 400).save(IMG / "evolution.png")

# 4. layers of the final character, added one by one
final = meshes[-1]
names = [g for g, _, _ in final._grp()]
steps = [["body"], ["body", "boots"], ["body", "boots", "robe", "sash"], names]
shots = []
for s in steps:
    m = Mesh.join([final.layer(n) for n in s])
    shots.append(render(m, "three_quarter", 420, frame=frame))
strip(shots, ["body", "+ boots", "+ robe, sash", "+ hair, sword"], 400).save(IMG / "layers.png")

# 5. pagoda (hard surface)
pm, _ = build(ROOT / "examples" / "pagoda" / "pagoda.py", ROOT / "examples" / "pagoda" / "out")
render(pm, (30, -20), 600).save(IMG / "pagoda.png")
print("ok")
