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

# 5. pagoda (hard surface)
pm, _ = build(ROOT / "examples" / "pagoda" / "pagoda.py", ROOT / "examples" / "pagoda" / "out")
render(pm, (30, -20), 600).save(IMG / "pagoda.png")
print("ok")
