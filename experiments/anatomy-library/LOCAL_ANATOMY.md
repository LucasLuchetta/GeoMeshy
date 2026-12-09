# Local anatomy reference importer

Import a user-supplied neutral anatomy as a candidate reference without publishing its source mesh or textures. The existing CC0 preset library remains unchanged.

From this directory:

```sh
python -m anatomy_runtime.local_anatomy /path/to/reference.glb outputs/local-anatomy/anatomy.glb --height 1.75 --front +Z --triangle-budget 50000
python -m unittest discover -s tests -p test_local_anatomy.py -v
```

The importer accepts a single-node, single-primitive static embedded GLB with indexed triangles, normals and UVs. It normalizes the world-space node transform (Y-up, +Z front, floor at zero, centered X/Z bounds), preserving the entire binary chunk byte for byte: indices, positions, normals, UVs, textures and PBR material extensions. It verifies reloaded face indices and transformed positions, writes a manifest with hashes and welded topology diagnostics, and rejects models exceeding the explicit triangle budget (default 20,000). The input front and target height are caller choices, not automatically inferred.

A local neutral reference was successfully normalized at 50,000 triangles; this is a reference-quality input rather than a game-ready LOD. The synthetic regression test also passed in the chat environment. Full CI is pending. No user-provided assets or derived profiles are committed: redistribution rights are unverified. Keep private inputs outside the repository and outputs under the ignored outputs directory.

This is an isolated experimental import path, not yet a multi-base preset registry. Existing morphs and skin projection recipes are calibrated to the CC0 base and must not be reused blindly. Next: annotate anatomical landmarks, validate topology and self-intersections, build UV-aware lower-LOD mesh, establish correspondence with the existing base, then test morphs, rigging and skin projection on the new reference. The importer does not establish anatomical correctness or provenance rights.
