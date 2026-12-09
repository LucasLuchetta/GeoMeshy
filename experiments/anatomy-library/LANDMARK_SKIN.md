# Landmark-guided AI texture projection

## Why

Direct AI generation of a UV atlas failed because image generation changed island placement and semantic correspondence. The successful chat prototype instead rendered the real anatomy, generated artistic front/profile views, manually aligned anatomical landmarks with a thin-plate spline (TPS), then projected the aligned art back onto the existing UVs using depth and smooth surface normals. The original body topology remained unchanged.

## Reproduction

From `experiments/anatomy-library`:

```sh
python -m pip install -r requirements.txt
python -m anatomy_runtime.landmark_skin guides --recipe recipes/warrior_head_v1.json --out outputs/warrior-guides
python -m anatomy_runtime.landmark_skin bake --recipe recipes/warrior_head_v1.json --art inputs/warrior-original.png --out outputs/warrior
python -m unittest discover -s tests -v
```

The original AI-generated PNG is an external input from the chat, not included in this PR. Its exact 1728x864 resized artwork is required for the supplied landmark recipe. A new generated image requires a new set of source points. For the reference recipe the guide camera uses a 0.30 m span around (0,1.685,-0.005) in the neutral reference pose. It is not appropriate for every morph without calibration.

The recipe records target guide pixels and source artwork pixels in top-left-origin (x,y) pairs, with view-specific portrait bounds. It contains 47 frontal and 44 profile correspondences from the prototype. Source coordinates are measured in the resized whole artwork, not local panel coordinates. Use the reference guide renders to identify matching points around the eyes, brows, nose, mouth, chin, ears, neck and contour. Review the warped images before accepting a bake.

## Prompt for image generation

Attach the actual front and side guide renders produced by GeoMeshy. Ask for:

> Paint these exact two orthographic head-and-neck views of the SAME adult fantasy game character: [DESCRIPTION]. Use a professional hand-painted stylized RPG aesthetic with deliberate color shapes and controlled texture detail. Preserve the head silhouette, facial proportions, eye corners, brows, nose tip, nostrils, lips, jaw, ears and neck placement as closely as possible. Left panel: frontal view. Right panel: strict matching profile, facing the same direction as the supplied guide. Neutral expression, neutral diffuse lighting, simple uniform neutral-gray background, no lettering, no accessories, no perspective change, no new geometry, no hair volume extending past the guide. Make skin, facial hair, scars and other painted details coherent across both views. Do not generate an atlas or redraw the layout. Output only the two-view artwork.

For a full-body extension, generate four consistent views (front, rear, left, right) in the exact same neutral pose and camera geometry. Clothing that changes the silhouette must be handled separately as geometry; texture cannot create it.

## Agent replication checklist

1. Use the real GeoMeshy anatomy, never a newly generated replacement mesh.
2. Render calibrated guides and retain the mesh signature and camera metadata.
3. Generate art using those guides as images, not text alone.
4. Mark guide/source anatomical landmark pairs manually; reject mismatched pose or incompatible silhouette.
5. Fit inverse TPS, inspect warped views and report landmark residuals. A low residual does not prove accurate alignment between landmarks.
6. Bake with depth visibility and smooth-normal weights in linear color, preserving original body UVs. Use dedicated projections for eyes and eyebrows.
7. Export textured GLB, confidence and inference masks, UV PNG, front/profile/rear previews, and audit JSON.
8. Reimport the GLB and compare triangle count and material textures. Review visual quality in multiple angles. Do not claim the head-only experiment is a fully textured body.

## Evidence and limitations

Original chat prototype, on the actual CI-exported reference GLB: 14,318 triangles, 1536x1536 body texture, 365,031 of 418,976 head texels covered by projection (87.12456%), including a mirrored profile. Eyes, eyebrows and body had textures after GLB reload. No added triangles. The remaining surface was extrapolated from profile art, not independently observed; rear appearance and asymmetrical details are unverified. The user approved the visual direction, not production quality.

The implementation in this PR is a portable refactor of that prototype, using the existing anatomy library rather than hardcoded sandbox paths. The original artwork and local preview are not committed; the above figures refer to the original experiment, not a new CI run. The refactor still requires CI validation and visual comparison. Tests exercise synthetic warps and GLB roundtrip. There is no automatic landmark detector, fold-over detection, intrinsic albedo extraction, rigging, or full-body artistic validation. The saturation foreground heuristic is specific to this sample and unsuitable for many skin tones or grayscale art; use an explicit foreground mask in the warp API for other art. Front-projected eye and brow UVs are experimental. This is a draft.
