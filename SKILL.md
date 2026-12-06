---
name: geoforge
description: Build 3D models (characters, creatures, props, buildings, terrain, maps) as Python code with the Geoforge loop - plan, build, render, measure, critique, fix. Use when asked to create or improve a 3D model, game asset, diorama or map without image or 3D generators.
---

# Geoforge

You build 3D models by writing geometry as Python, then looking at your own
renders and numbers, and improving one iteration at a time. Read `METHOD.md`
once; this file is the working checklist.

## Setup

```bash
pip install -e .            # numpy + pillow, nothing else
python -m meshcraft build examples/paladin/paladin.py
```

## A model file

```python
from meshcraft import Mesh, prims as P, sdf as S, scenery as Sc

TITLE  = "Lantern · 02 form"
EXPECT = {"height": (0.4, 0.6)}           # meters
RULER  = 0.1                              # tick unit on the sheet
NOTES  = ["what changed in this iteration"]

def build() -> Mesh:
    ...
```

`python -m meshcraft build file.py` writes, next to it in `out/`:
`.png` (4-view sheet, same scale every time), `.json` (checks),
`.glb/.obj/.stl`, `.html` (orbit viewer).

## Every iteration

1. **Read** the last `.png` with your image tool and the last `.json`.
2. **Write** the critique as the new file's docstring: worst problem first,
   name the view or check where it shows.
3. **Copy nothing**: `import iter_03 as base` and override only what the
   critique names.
4. **Build**, then look again. Stop when the critique list is cosmetic.

## Picking the right tool

| need | use |
| --- | --- |
| hard surface (buildings, furniture, weapons) | `prims.box/cylinder/lathe/tube`, `scenery.roof` |
| organic (bodies, faces, creatures, rocks) | `sdf.capsule/ellipsoid` + `smooth`, then `sdf.mesh(res=0.006)` |
| symmetric shapes | model +X only, `sdf.mirror_x` / `sdf.mirror_scene` |
| clothes, armor | `sdf.shell(body, gap)` + own volumes, separate layer, `check.penetration` |
| trims, eyes, patterns, snow | `Mesh.paint_where(mask, color)` |
| terrain, islands, maps | `scenery.Island`, heightfields, `scenery.tree/pine/bamboo/rocks/house` |
| beauty shot | `render(m, (yaw, pitch), (w, h), sun=(x, y, z), bg=rgb)` |

## Rules

- Units are meters, Y is up, models face +Z, the ground is y = 0.
- Never use image generators or 3D generation APIs. All geometry is code.
- Keep every iteration file; never edit an old one to "fix history".
- Name layers with `.named("robe")`: each becomes its own GLB node.
- A failing check is not optional: fix it or explain in the critique why the
  range was wrong.
