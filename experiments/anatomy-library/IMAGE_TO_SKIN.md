# Image-to-skin pipeline — target architecture

The library is intended to generate many distinct game characters from reusable base anatomies, with appearance supplied by AI-generated images. Geometry and appearance are separate assets.

## Proposed flow

1. Choose a compatible base topology and body morph preset. Produce a posed-neutral reference render with fixed orthographic cameras and silhouette guides.
2. Generate consistent character concept views (front, rear, left, right) conditioned on those renders, with neutral lighting, matching pose and proportions. Prefer a texture-space generation path when possible.
3. Preserve or build an atlas UV layout per base topology. A morph retains UV correspondence. The current quantized source does not contain UV coordinates, so UV preservation/reconstruction is a prerequisite, not an implemented feature.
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

M2 onward are planned, not implemented in this initial PR. No image generation service is required by the core runtime; concept images are external inputs.
