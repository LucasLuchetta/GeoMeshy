# Medieval knights: knight_01 and knight_02

The supplied GLB contains two complete dressed warriors in one indexed primitive. Exact-position welding for analysis reveals two independent components: 23,102 and 26,898 triangles. The extraction retains original exported positions, normals, UVs, face winding, and all three 4096² PNG texture payloads. It does not weld the exported vertices (which would destroy seam attributes). Each output is a one-node, one-primitive GLB with a matrix normalizing height to an assumed 1.8 m, floor Y=0 and approximate front +Z (visually estimated yaw -45/+45 degrees).

| ID | Triangles | Exported vertices | Welded vertices | Description |
| --- | ---: | ---: | ---: | --- |
| knight_01 | 23102 | 17821 | 11543 | armored warrior, back weapon |
| knight_02 | 26898 | 20687 | 13441 | armored warrior with hand sword |

Source SHA256: 9f111d9572011361d500bd3dec13887d10a18999b7499778ed72af65b9cc6ec1.

## Reuse
From experiments/anatomy-library, install the corresponding GLBs from the separately supplied local asset pack:

```sh
python -m anatomy_runtime.base_catalog install knight_01 /path/to/pack/knight_01/anatomy.glb
python -m anatomy_runtime.base_catalog install knight_02 /path/to/pack/knight_02/anatomy.glb
python -m anatomy_runtime.base_catalog build knight_01 --triangle-budget 30000 --out outputs/knight_01.glb
python -m anatomy_runtime.base_catalog build knight_02 --triangle-budget 30000 --width 1.1 --out outputs/knight_02.glb
python -m anatomy_runtime.skin guides --base knight_01 --triangle-budget 30000 --size 512 --out outputs/knight_guides
```

Use these as dressed stylized references for recoloring, reprojection and whole-model proportions. The cape, armor, hair and weapons are fused into each component, not independent equipment. Repainting the model is not equivalent to recovering hidden anatomy. The 20k budget will reject both. No skeleton, animations, independent garment morphs, UV overlap analysis, self-intersection analysis, or decimation are provided. Both textures include the shared original atlas; texture cropping is intentionally avoided.

## Local validation
Each extracted GLB was reloaded independently: one welded connected component, watertight, consistent winding, zero degenerate faces, Y range 0–1.8 m. Original position/normal/UV tuples and embedded image bytes were checked. The source pack includes the deterministic extraction script and manifest. The source license is unverified: do not commit or redistribute binary assets without permission. CI and artistic reskin remain unverified.
