# Local image to textured GLB on CPU

This optional Python experiment makes a low-poly reference mesh from one transparent image using Stable Fast 3D (SF3D). It runs separately from the Rust engine. The procedural character workflow remains the default. No Blender, GPU, rendering service or native SF3D texture baker is needed.

## Prepare once

Run these PowerShell commands from the repository root. Use 64-bit Python 3.12. The first setup needs internet access. Keep the environment, external checkout, input, weights and results under the ignored `out/` directory.

```powershell
$method = "experiments/sf3d-cpu"
py -3.12 -m venv out/sf-env
$python = ".\out\sf-env\Scripts\python.exe"
& $python -m pip install torch==2.5.1+cpu --index-url https://download.pytorch.org/whl/cpu
& $python -m pip install -r "$method/requirements.txt"
git clone https://github.com/Stability-AI/stable-fast-3d.git out/sf-source
git -C out/sf-source checkout --detach ff21fc491b4dc5314bf6734c7c0dabd86b5f5bb2
New-Item -ItemType Directory -Force out/sf-weights
```

Obtain `config.yaml` and `model.safetensors` from the [SF3D model repository](https://huggingface.co/stabilityai/stable-fast-3d) under its access and license terms. Place both files directly in `out/sf-weights/`. Use only trusted files. The reconstruction process imports Python code from the checkout you specify. Keep the pinned revision because the adapter depends on its internal APIs.

## Reconstruct offline

Save a front-facing RGBA cutout as `out/subject.png`. Use one connected subject, a transparent background, even lighting and no cast shadow. For a character, separate the arms from the torso and leave a gap between the legs. A clean silhouette matters more than a detailed background. The script crops the nonzero alpha bounds and centers the subject at about 86% of a square.

```powershell
& $python "$method/reconstruct.py" out/subject.png --source out/sf-source --weights out/sf-weights --out out/pass-01
& $python "$method/export.py" out/pass-01 --triangles 1900 --height 1.75
Invoke-Item out/pass-01/budget-1900/review.png
```

Choose a new output directory for every reconstruction. Keep `input.png` and `raw.ply` together. To compare a second triangle budget on the same surface, run only the exporter.

```powershell
& $python "$method/export.py" out/pass-01 --triangles 1200 --height 1.75
```

Each budget gets its own directory. The exporter refuses to overwrite it. It writes a textured `model.glb`, a four-view `review.png` rendered from the reloaded GLB, and `report.json` with measured triangles, height, component count discarded and closure before UV seams. For a strict limit below 2,000, leave room for any separate accessories. Height is in meters, Y is up and +Z faces forward.

## How to evaluate a pass

1. Compare the front and three-quarter renders with the input at the intended game camera size. Check the face, outline and small gaps.
2. Inspect the side and back. Depth and hidden colors are estimates. Front projection can stretch across sloping surfaces. A convincing front view alone is insufficient.
3. Review the triangle count after export. UV seams duplicate vertices. The exporter keeps the largest connected surface by area, so detached pieces can disappear. A dressed subject yields a single shell. Rigging, garment separation and animation are outside this experiment.

## Implementation and limits

- The adapter uses the core image encoder, camera embedding, transformer, triplane upsampler and decoder. It omits lighting estimation. It skips two unused background-removal imports in a temporary copy and loads the DINOv2 parameters directly from the local checkpoint. The source checkout stays untouched.
- Reconstruction uses seed 0, six CPU threads, 512 px input, a 192 cubed field sampled in batches of 32,768, and marching cubes at density 10. This extraction differs from the upstream tetrahedral surface and material pipeline. An RSS watchdog samples the reconstruction process every 200 ms and aborts above 12 GB. This is a sampled guard, not a hard OS allocation limit.
- Export applies quadric simplification when needed and unwraps UVs with xatlas. The 512 px base color blends projected input pixels with nearby decoded vertex colors. The script checks the exported triangle count and renders orthographic views at 0, 45, 90 and 180 degrees.
- One local Windows CPU trial with a stylized character took 105.8 seconds through raw extraction and produced 26,480 triangles. The 1,900-triangle export measured 1.75 m. Timing and appearance depend on the computer and input.

## Offline tests

```powershell
& $python -m pytest -q experiments/sf3d-cpu
```

These tests use synthetic data to check image preparation, budget handling, texture embedding, scale and GLB readback. The two reconstruction commands above are the integration check with local weights.
