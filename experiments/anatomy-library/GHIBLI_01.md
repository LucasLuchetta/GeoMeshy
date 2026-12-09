# Ghibli 01: dressed stylized character reference

`ghibli_01` is the supplied chibi fantasy fighter, a separate catalog base from the neutral anatomia_02. The original GLB has 49,774 triangles, 37,685 exported vertices, one indexed primitive, UVs, normals and three embedded 4096² PNG textures (base color, normal, metallic/roughness). The welded mesh has 24,857 vertices, one connected component, 74,661 edges with exactly two incident faces each and consistent winding. Self-intersections and UV overlaps have not been checked.

The source is normalized with a node transform to an assumed reference height of 1.20 m (including hair), floor zero, Y up and +Z front as assessed from the textured preview. The original binary chunk is preserved exactly. Source SHA-256: aeef90e945502f26af4950a7bf07d3edf032c97a709090b278b923cbfc6f8f8b. Normalized SHA-256: 8ee1e31e1785570e088f44404628d2eb36836c989514c95b1315925b0c76ffc1.

## Reuse

Install the normalized anatomy.glb from the separate local asset pack once. Run from experiments/anatomy-library:

```sh
python -m anatomy_runtime.base_catalog install ghibli_01 /path/to/pack/anatomy.glb
python -m anatomy_runtime.base_catalog build ghibli_01 --triangle-budget 50000 --out outputs/ghibli/base.glb
python -m anatomy_runtime.base_catalog build ghibli_01 --triangle-budget 50000 --width 1.15 --height 0.9 --out outputs/ghibli/variant.glb
python -m anatomy_runtime.skin guides --base ghibli_01 --triangle-budget 50000 --size 512 --out outputs/ghibli/guides
```

The generic skin projection can use the original UVs, but repainting this base means repainting the entire dressed character, not the hidden body. New skin baking replaces original PBR textures. Reuse the same scale for guide and bake. Do not use anatomia_02's region or morph mappings on this model; garment separation, independently editable hair/weapon, rigging, anatomical morphs and LOD reduction require further work.

## Evidence

Local execution of the existing catalog runtime with the new exact entry passed install/idempotency, byte-identical clone, 3-axis scaling, identical faces and UVs, unchanged binary payload, and default 20k budget rejection. Reload of the normalized GLB verified face/UV equality and transformed positions. Full CI and new artistic skin generation are pending. The reference is local-only pending redistribution rights; a fresh clone requires the separate asset pack or an existing persistent GEOMESHY_ANATOMY_DIR. No source model or texture is committed.
