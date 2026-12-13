# Local character reconstruction

This experimental CPU workflow turns a single front view into a textured, animated GLB.
Use a flat background, visible feet, separated arms and a neutral standing or A pose.
Use inputs you have rights to process. Everything under inputs/ and outputs/ stays local.

## First run on Windows

From experiments/neural-lab, with Python 3.12, Git, stable Rust and a working native linker installed:

```powershell
.\scripts\install.ps1
New-Item -ItemType Directory -Force outputs
rustc --edition=2021 -O contacts.rs -o outputs/contacts.exe
.\.venv\Scripts\python.exe -m neural_lab.finish --image inputs/hero.png --run outputs/hero --checker outputs/contacts.exe --lod 20000
```

The installer downloads CPU PyTorch, TripoSR source and weights and the DINO encoder.
The source commit and model revision are in [the configuration](configs/default.json).
The installer checks the TripoSR checkpoint against the model repository's LFS digest.
The initial DINO snapshot follows the upstream default branch. Use a trusted local cache.
The default cache is under %LOCALAPPDATA%/GeoMeshy/neural-lab. Override with GEOMESHY_NEURAL_HOME.
After provisioning, set HF_HUB_OFFLINE=1 for offline execution. No Blender, anatomy library,
display server or CUDA runtime is required to build or validate a model.

The first command with --image requires a new run directory. To reuse the saved
triplane and raw/mc_256.ply, omit --image. To skip all neural computation, supply
the matching dense coloured PLY and original run. For example:

```powershell
.\.venv\Scripts\python.exe -m neural_lab.finish --run outputs/hero --checker outputs/contacts.exe --dense outputs/hero/character/D_refined.ply --profile configs/stocky.json --output outputs/hero/variant
```

Run directories can contain private photos, geometry, neural fields and logs.
Keep them out of source control. A run and its cached PLY must share the same frame.
The CPU RSS sampler uses memory_limit_gb (12 GiB by default) at stage boundaries
and inside loops. Native calls can allocate between checks. A lower limit can abort a run.

## Inspect a result

Open outputs/hero/character/character.html locally in a WebGL2 browser.
The page embeds the GLB and the repository's vendored Three.js. Drag to rotate,
pause the motion and switch between material, clay, skeleton and face views.
The PNG contact sheet is a software rasterization of the exported albedo at rest,
in motion, from behind and at face scale. The browser also shades the normal map.

- character.glb contains a single indexed, dressed surface in metres, Y up and +Z front.
  Its 22 joints drive a 24 fps, 81-key mobility clip. Hands are rigid groups.
- projection.png records the contribution from the reference. Back and hidden surfaces
  rely on estimated neural colours. The texture defaults to 2048 square. --size 4096
  increases memory use. Each --lod generates an independent validated model.
- validation.json gives actual triangle count, smoothing trials, edge ratios,
  profile, joints and peak finishing RSS. character.replay.json is written after
  checking the exported binary. Check the process exit status before using any files.
- Use --budget to override the 54,500 triangle target up to 55,000. A failed reduction
  or contact check aborts that variant. Inspect the last error before reusing its output.

## How the geometry and rig are built

1. Encode the input once. Extract the 256 reference and reconstruct a narrow band at
   equivalent grid resolution 512 from the same field. Keep the raw samples untouched.
   Apply partial symmetry and masked smoothing in the normalized 1.75 m frame.
2. Scale the vertical metric above the neck during quadric simplification. Retry with
   different collapse aggressiveness if closure, winding, Euler characteristic or budget
   fail. Apply bounded normal offsets toward nearby dense samples and smooth locally.
3. Estimate stocky versus standard from lower-torso breadth. [Stocky](configs/stocky.json)
   and [standard](configs/standard.json) are editable starting poses calibrated on two
   examples. The controls use fractions of height relative to the floor. Landmark
   source and target pairs drive compact RBF corrections. They are profile priors,
   not automatic landmark detection. Use --profile for unusual proportions.
4. Locate joint centres on body slices. Multi-source Dijkstra on mesh edges separates
   arms from torso. Blend across shoulders and legs. Rank four smoothing settings by
   contacts and worst bidirectional edge stretch at the two motion extremes. Check
   the whole clip before accepting a skin. The Rust checker sweeps triangle bounds
   and applies separating-axis tests to pairs without shared indices.
5. Bake the original image and dense neural field to xatlas UVs with a foreground
   mask, facial projection window, visibility approximation, tangent-space normals
   and nearest-chart padding. Bind before UV splits and copy weights by vertex ID.
   The Python writer preserves indexing. Rust clients can independently use
   geomeshy_export::to_textured_glb with a corner atlas, a Skin and animation clips.
6. Reopen the packed GLB and check bind translations, UV duplicates, weight sums
   and the exported key poses after welding coincident seam vertices. Checks are
   discrete. Adjacent triangles, motion between keys and arbitrary new poses are
   outside the contact guarantee. Validate new motion before production use.

A dressed surface does not separate garments or recover hidden anatomy. Profile controls
cannot resolve all hair, ear, hand, nose or rear-texture errors from one view.
There are no facial bones, individual finger controls or cloth simulation here.

## Tests and comparison

```powershell
.\.venv\Scripts\python.exe -m pytest -q tests
rustc --edition=2021 --test contacts.rs -o outputs/test-contacts.exe
.\outputs\test-contacts.exe
.\.venv\Scripts\python.exe -m neural_lab.check_export outputs/hero/character/character.glb outputs/contacts.exe
.\.venv\Scripts\python.exe -m neural_lab.benchmark outputs/hero/character/character.glb inputs/baseline.glb
```

The comparison reads the baseline only after export. It assumes a shared metric frame.
It samples 200,000 points per model with seeds 0 and 1 and reports the baseline's
self-distance under the same sampling scheme. Silhouette IoU is measured at 512 by 768.
Geometry metrics do not score painting, anatomical fidelity or art direction.

This experiment adapts the repository's CPU reconstruction work at e699af3 and
the minimal transform and skinning math from its earlier rigging module.
No private reference, model weights or third-party model sources are bundled.
