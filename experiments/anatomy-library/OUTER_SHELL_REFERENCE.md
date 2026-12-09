# Outer-shell reference ingestion (experimental)

Use a locally supplied, Y-up humanoid GLB to measure its external silhouette without adding the asset to this repository.

```sh
cd experiments/anatomy-library
python -m anatomy_runtime.reference_ingest /path/to/reference.glb --front +Z --out outputs/reference-profile.json
python -m unittest discover -s tests -v
```

The profile records a source SHA-256, normalized bounds, geometry diagnostics after positional welding, 39 horizontal and 28 lateral section envelopes. Scene transforms are applied. Front direction is explicit; the user must verify that the source is upright and in the desired rest pose. The normalization uses the bounding box, not anatomical landmarks. The lateral sections are not guaranteed to be arms.

A dressed model's outer shell cannot be treated as a naked body template. The envelopes are measurements rather than contour meshes, and do not recover hidden surfaces, semantic segmentation, UV correspondence, joints or weights. No original source meshes or textures are bundled. Keep third-party reference data local unless its redistribution rights have been verified.

Next: semantic landmarks, region-specific contour loops, independent procedural clothing recipes, and silhouette/surface-error comparison against generated candidates. Do not append this schema to the CC0 anatomy atlas as if it were homologous topology.
