# GeoMeshy Morph Engine v1 (experimental)

A character is no longer just a skin. This reference-bound engine exposes 52 signed controls in five categories and 9 presets. All controls alter actual reference vertex positions; no primitives, remeshing or decimation are used. Original connectivity, vertex order and all recovered UV sets are retained. The base is the CC0 Quaternius superhero male anatomy, not a new anatomical scan.

## CLI

Run from experiments/anatomy-library after installing requirements.txt.

```sh
python -m anatomy_runtime.morph_engine --list
python -m anatomy_runtime.morph_engine --preset titan --out outputs/titan.glb
python -m anatomy_runtime.morph_engine --preset elf --weights '{"ear_point":0.8,"jaw_width":-0.4}' --out outputs/elf.glb --guides outputs/elf-guides
python -m anatomy_runtime.morph_engine --preset athlete --native --targets height,muscle,body_fat,jaw_width --out outputs/creator.glb
python -m unittest discover -s tests -v
```

Weights are signed in [-1,1], zero neutral. Overrides replace preset values. Targets are deterministic, additive and evaluated in reference space, independent of input ordering. Macros are linear combinations of local targets. Macro and local sliders can stack; excessive combinations are not guaranteed valid. Audits reject introduced degeneracies and extreme edge ratios, not all self-intersections.

Native GLB exports separate positive/negative targets so engines need not support negative weights. Map a signed slider to max(w,0) and max(-w,0). Each mesh uses the same target ordering; inactive selected targets still exist. Unselected active controls are baked into the base; changing those requires re-export. Native targets include POSITION and approximate NORMAL deltas; blended normals are approximate and engine behavior/target count limits vary. Prefer exporting only the selected controls for runtime. Static GLB recomputes normals and retains all UV sets. Native targets are dense and can be large.

## Python and skin engine

```python
from anatomy_runtime.morph_engine import MorphEngine
from anatomy_runtime.morph_glb import export_glb
from anatomy_runtime.skin import guides
from pathlib import Path

engine = MorphEngine()
w = engine.weights("orc", {"jaw_width": .7, "muscle": .55})
scene, audit = engine.scene(w)
guides(scene, Path("outputs/orc-guides"))
blob, metadata = export_glb(engine, w)
Path("orc.glb").write_bytes(blob)
```

Generate new artistic views and landmark correspondences from the morphed scene, never from the neutral reference. The original body UV and vertex indices are compatible with skin.py. No change to the existing skin CLI or landmark projection is made; this is an API integration point.

## Design and limitations

- Compact smooth ellipsoidal deformation fields, Y-up, bilateral X symmetry, +Z front; eye and eyebrow geometry use the same fields.
- Anatomical control regions are based on measured reference bounds. They are procedural approximations, not artist-authored sculpt targets, muscle simulations, or accurate medical anatomy. The current mesh limits facial detail.
- No rig, equipment fitting, corrective blend shapes, collision/self-intersection solver, animation, retopology, cross-topology target transfer or interactive game editor yet.
- GLB supports runtime adjustment; a viewer must synchronize weights across body, eyes and brows. No claim of compatibility with every engine or runtime target limit.
- The six-character clay comparison and independent visual review are acceptance gates before production. Tests include neutral identity, symmetry, locality, composition, presets, UV retention, native target reconstruction, reimport and skin integration. Tests must run in CI; do not treat authored tests as passing results.

Next: artist-sculpted reference-bound displacement library, corrective combinations, rig/pose transfer, armor fitting, interactive preview, visual quality benchmarks.

## CI showcase

The workflow publishes six baked GLBs, calibrated per-character guides and a common-camera front/profile sheet so relative height and silhouette can be compared. An independent JavaScript evaluation of the exact catalog and source geometry found all 52 controls nonzero on body, 14,318 triangles, no increase in degenerate triangles for the nine presets, and edge ratios across presets 0.2985–1.9217. This is not Python CI, a GLB validator, or visual approval.
