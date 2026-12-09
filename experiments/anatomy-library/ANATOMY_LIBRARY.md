# Anatomy Library v1 — experimental

This library begins with one actual source topology (Quaternius Universal Base Characters, Superhero Male, CC0-1.0), already included in this branch. It does not claim 16 independently authored anatomies. See ANATOMY_REFERENCE.md for source provenance.

## What exists

- 41 overlapping coordinate-based region candidates extracted from the real quantized reference, with vertex indices, bounding boxes and centroids. Eyes and eyebrows are measured from their actual separate primitives. Facial candidates are approximate; no anatomical segmentation or landmark accuracy is implied.
- 16 parameter presets: neutral, heroic, titan, slender, athletic, stocky, tall, compact, toon, chibi, dwarf, elf, orc, golem, stylized_adventurer, giant.
- Eight bounded continuous morph factors: head, shoulders, chest, waist, hips, legs, arm_span, depth.
- Shared coordinate deformation across body, eyes and eyebrows; source connectivity preserved and fixed 14,318 triangle cost. Rest pose is retained, with no rig or animation.
- GLB export and audit JSON. Budget failure is explicit; there is no decimation fallback.
- Tests for catalog consistency, all 16 profiles, symmetry, invalid input and GLB roundtrip.

## Usage

From experiments/anatomy-library:

```sh
python -m anatomy_runtime.anatomy_library --list
python -m anatomy_runtime.anatomy_library --preset chibi --out outputs/anatomy/chibi.glb
python -m anatomy_runtime.anatomy_library --preset heroic --overrides '{"head":1.15,"waist":0.9}' --out outputs/anatomy/hero.glb
python -m unittest discover -s tests -v
```

The atlas is bound to the existing source blob identity. Vertex indices refer to that exact quantized topology and must not be transferred to another mesh. Audit records the current reference JSON SHA-256. The atlas itself does not provide detachable meshes.

## Verification status

An independent JavaScript numerical cross-check of the same deformation equations against all 14,318 source triangles for all 16 presets found finite positions and no increase in faces with cross-product norm <= 1e-12. The Python runtime and unittest suite were not executed in the environment that authored this change. GLB export, winding, welded closure, visual quality, self-intersections and animation remain unqualified.

## Expansion plan

1. Import the remaining regular, heroic and teen references from Quaternius after verifying exact source files, license and hashes. Store each as a distinct base, with its own atlas. Avoid false claims of topological correspondence.
2. Develop an import compiler for arbitrary CC0 humanoids: coordinate/scale normalization, source provenance, semantic landmark annotations, region masks, symmetry and quality reports.
3. Add head families, hands with fingers, ears, noses and mouth/orbit detail as independently qualified components or local morphs. Region indices are not yet a stitching interface.
4. Establish homologous topology before blending different base meshes. Use cage or landmark correspondence and surface-error benchmarks; do not linearly interpolate unrelated vertex lists.
5. Add rig transfer, joint weights, pose tests, self-intersection detection, artist-approved turntables and LOD budgets.
6. Add independently reconstructed regional surfaces with silhouette and surface-distance validation, then port stable operations to Rust.

Keep this experimental and do not merge as production anatomy until the acceptance gates are met.

## Skin engine extension

See [IMAGE_TO_SKIN.md](IMAGE_TO_SKIN.md) for recovered original UVs, calibrated reference views, CPU texture baking, five synthetic skin fixtures and CI validation. This extension does not add independent anatomical bases.
