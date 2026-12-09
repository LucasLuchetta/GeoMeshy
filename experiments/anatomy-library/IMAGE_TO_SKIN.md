# Image-to-skin pipeline — target architecture

The library is intended to generate many distinct game characters from reusable base anatomies, with appearance supplied by AI-generated images. Geometry and appearance are separate assets.

## Proposed flow

1. Choose a compatible base topology and body morph preset. Produce a posed-neutral reference render with fixed orthographic cameras and silhouette guides.
2. Generate consistent character concept views (front, rear, left, right) conditioned on those renders, with neutral lighting, matching pose and proportions. Prefer a texture-space generation path when possible.
3. Preserve or build an atlas UV layout per base topology. A morph retains UV correspondence. The original glTF UV sets have now been recovered into a separate reference asset, with matching face indices and quantized position error at most 5.1 micrometers. Body TEXCOORD_0 is used for skin baking; eyes and brows remain separate untextured primitives.
4. Project the generated views onto the mesh using calibrated cameras, depth/visibility tests and surface normals. Bake visible samples to UV texture space, blend overlaps with confidence weights, fill unseen texels and dilate UV island borders. Do not claim a single frontal image reconstructs the back.
5. Export a GLB with base-color texture and optional material maps; separate intrinsic colors from baked illumination. Use geometry for silhouette-changing hair, clothing, armor, weapons and other accessories, not just texture.
6. Validate UV coverage, seams, front/back consistency, GLB reload, texture portability and visual quality in multiple camera views.

## Asset contract (proposed)

- Base: topology ID, source provenance, normalized coordinates, UV atlas, optional rig and weights.
- Shape: base ID, morph factors and accessory geometry.
- Appearance: concept view assets, camera calibration, baked base-color image and optional PBR maps.
- Character: references to shape and appearance, export budget, audit results.

Different appearance assets may share the same topology, UV layout, rig and animations; textures can be swapped without re-generating vertices. Independent anatomies need their own validated atlas and optional correspondence maps. Store source images and texture generation provenance separately.

## Milestones

- M1 (this PR): reference topology, atlas of regional measurements, 16 morph presets, static GLB and numeric audit.
- M2: UV-enabled base and a checkerboard-texture GLB roundtrip.
- M3: deterministic multiview reference renders, camera metadata and visibility-aware projection/baking of supplied images.
- M4: seam blending, missing-region handling and reusable material packs; generate at least five distinct characters on one topology.
- M5: geometry-aware accessories, hair/clothes silhouettes, rig transfer and multi-anatomy support.

M2 and M3 now have experimental code; M4 has synthetic fixtures and padding, not an artist-approved showcase. M5 remains planned. No image generation service is required by the core runtime; concept images are external inputs.

## Current implementation

From `experiments/anatomy-library`:

```sh
python -m pip install -r requirements.txt
python -m unittest discover -s tests -v
python -m anatomy_runtime.skin checker --preset neutral --out outputs/checker
python -m anatomy_runtime.skin guides --preset neutral --size 768 --out outputs/guides
# Create matching concept PNGs named front.png, back.png, left.png, right.png,
# optionally top.png and bottom.png, inside inputs/skin. Do not resize or crop.
python -m anatomy_runtime.skin bake --preset neutral --guides outputs/guides --images inputs/skin --out outputs/character
python -m anatomy_runtime.skin_demo --out outputs/showcase
```

Guides contain six calibrated orthographic renders and cameras.json, including a signature of the exact morphed mesh. The baker uses a software depth buffer, face-normal weights and alpha masks. Missing surface texels stay neutral and are identified by confidence.png. UV border padding is not seam optimization. No automatic pose or perspective correction, intrinsic-color extraction, learned inpainting, eye/eyebrow texturing, hair/clothing geometry or rig transfer is provided. Input concept images must match the guide silhouette, pose and camera orientation. Strict mode requires matching pixel dimensions; fit mode permits uniform scaling and translation of transparent images. Lighting or background contamination in supplied images is not automatically corrected.

Independent source-data verification: 512x512 raster of body TEXCOORD_0 contained 186,216 interior covered texels, zero interior overlaps and zero degenerate UV triangles at this sampling resolution. This is not a mathematical proof of zero overlap at all resolutions. The numerical cross-check does not validate the Python renderer or GLB texture export. CI workflow runs unit tests, checker export and five procedural skin fixtures (not AI art). Check CI results before claiming runtime validation.

## Registration, quality and reusable skin packs

The optional silhouette fitting mode aligns a transparent concept image to the
guide by a uniform scale and translation; it rejects mismatched silhouettes
using a configurable intersection-over-union threshold. It does not correct
pose, perspective, limb placement or inconsistent facial features. Opaque
pre-aligned images are allowed only in strict mode; their silhouette is marked
unverified. An optional alpha erosion reduces edge color contamination.

```sh
python -m anatomy_runtime.skin bake --preset neutral --guides outputs/guides --images inputs/skin --alignment fit --min-iou .80 --min-coverage .70 --edge-radius 1 --out outputs/character
python -m anatomy_runtime.skin_pack pack --preset neutral --texture outputs/character/skin.png --out skins/character
python -m anatomy_runtime.skin_pack apply --preset chibi --pack skins/character --out outputs/chibi
```

The baker now blends colors in linear light, reports multiview color
disagreement (mean and p95 weighted standard deviation), and produces four
actual textured preview views. The coverage threshold is user-configurable;
it rejects low-coverage bakes rather than pretending that unseen regions
have been reconstructed. Color disagreement is a diagnostic, not a guarantee
of seam-free texturing. The five synthetic showcase fixtures also output
textured previews.

A skin pack contains basecolor.png and skin.json, with the texture checksum
and an exact body UV/face-layout signature. It can be applied to any morph
sharing that layout without reprojecting images, but compatibility does not
guarantee that painted garment details look correct on extreme body shapes.
The pack operation assumes the input is already in that atlas, not an
arbitrary character concept image. Eyes and eyebrows remain neutral.

New unit tests cover fitting, mismatched silhouettes, color conversion and
skin pack reuse/integrity. Runtime qualification is pending CI.
