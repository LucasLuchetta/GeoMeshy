# Character Creator V2 — phase 1

This is an experimental extension of the merged V1 engine, not an artistic qualification or a complete character creator.

## Agent workflow

Run from this directory after installing requirements:

```sh
python -m anatomy_runtime.character_engine --discover
python -m anatomy_runtime.character_engine --manifest targets/manifest.json --discover
python -m anatomy_runtime.character_engine --manifest targets/manifest.json --recipe recipe.json --out character.glb
python -m unittest discover -s tests -v
```

A recipe contains schema=1, reference_sha256, manifest_sha256 (null without a manifest), asset_sha256 (object from discovery), optional preset and weights (signed [-1,1]). The hashes must match discovery. Existing V1 presets and controls remain available. Scene generation can use the inherited scene() method for existing skin tools.

## Asset contract

Each sparse JSON asset contains schema=1, name, topology, source, license, category, positive and negative arrays of [vertex_index, dx, dy, dz]. Coordinates and displacement units must match the source mesh. Missing indices are zero. Both signs are independent and no sign is inferred. The topology hash includes ordered neutral coordinates and faces. A manifest contains schema=1, reference_sha256, controls, optional presets and correctives. Each control has id, category and parts mapping every named part to a relative JSON path or explicit null (no displacement). Asset name/category must agree with its manifest entry. Coincident UV seam vertices must receive equal deltas.

Corrective entries use the same part contract plus conditions mapping at least two controls to +1/-1 and optional start threshold (default .5). Their positive field is multiplied by the product of normalized activation ramps. Correctives are authored deltas, not an automatic sculpting algorithm. Export with correctives is baked only; native GLB cannot reproduce these nonlinear rules with independent sliders alone. Native GLB otherwise stores both signed POSITION deltas; blended normals remain an approximation. Baked and native exports retain V1 topology and UVs.

Utilities provide indexed MakeHuman-style target text parsing, anatomical masks, mirror with seam/symmetry checks, landmark-based proper similarity alignment, and a distance-limited nearest-vertex transfer baseline. This baseline must not be mistaken for anatomical surface correspondence, cage deformation or production fitting. Source/target coordinate systems and units must be established by the importer. The source-only MakeHuman nose pack is bundled under reference/source_targets; it is not registered to Quaternius.

## External sources and licensing review

- MakeHuman core graphical assets (base mesh and targets) are CC0 according to https://static.makehumancommunity.org/about/license.html and https://github.com/makehumancommunity/makehuman/blob/master/makehuman/license.txt . Its application code has a different license; no application code copied.
- MPFB core graphical assets are CC0, add-on code GPLv3: https://github.com/makehumancommunity/mpfb2/blob/master/LICENSE.md . Community add-ons/assets may differ. Verify exact path and revision before redistribution.
- MB-Lab remains a research candidate; code/data license and provenance for exact files not verified in this phase. No MB-Lab files copied.
- glTF 2.0 morph target specification: https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#meshes-morph-targets . POSITION targets are displacements, not absolute positions.
- Existing Quaternius anatomy retains the repository's reference license and provenance. No change to its asset files.

For each future import, record upstream URL, exact commit, file hash, license, units, coordinate frame, source topology, transfer report, affected parts and visual acceptance. Do not infer that a source index matches Quaternius. Reject failed alignment and seam validation. Separate source-specific catalogs from presets; no synthetic controls merely to reach 150.

## Outstanding acceptance

1. CI V1 and V2; reference mesh and native/baked GLB validation.
2. Expand the initial CC0 source pack, acquire its exact original anatomy, and establish correspondence (barycentric surface/landmark regions, error metrics, visual review). Do not blindly apply nearest vertex across anatomies.
3. Extend genuine semantic controls, independent anatomical families, corrective asset catalog, geometry checks (self-intersection, orientation, eye/mouth compatibility), rig, fitting, and real interactive creator.
4. Integrate PR #8 only after its independent review; generate guides from the deformed mesh and verify landmark alignment.
5. Twelve genuine clay GLBs/renders and then textured showcase. Existing 14,318 triangle anatomy is a starting point, not proof of distinct anatomy or artistic quality.
6. Benchmark Python paths before considering Rust migration. Evaluate linear/dual quaternion skinning and cage fitting when rig/asset contracts exist.

The inherited audit does not check self-intersection or artistic approval. Tests added here use synthetic displacement fixtures and cannot establish quality of imported art.

## Initial source-only sculpt pack

`reference/source_targets/makehuman_nose_v1.json` contains four paired controls (eight original sculpt targets, 1,162 indexed rows), pinned to MakeHuman commit a8bc2d54ff0ac92e78ff71431b1023eda42bf482. The original base OBJ is not bundled. Its Git blob SHA-1 and each target blob SHA-1 are recorded. Exact source: https://github.com/makehumancommunity/makehuman/tree/a8bc2d54ff0ac92e78ff71431b1023eda42bf482/makehuman/data/targets/nose . Use source_targets.load_source_pair with the original base OBJ and explicit unit scale; it verifies source bytes before constructing a topology-bound TargetAsset. It is not yet an active GeoMeshy control; landmark and region registration and visual acceptance are required first.
