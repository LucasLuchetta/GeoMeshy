# Reusable anatomy bases

The catalog registers `anatomia_02`, the actual normalized user-supplied neutral humanoid (50,000 triangles, original UVs and embedded PBR textures, height 1.75 m). Its canonical SHA-256 is `3a98adb76e0c0672aae2cc8d33e5a8bf6208947507e1731e6a4e20ca0d37cbf4`.

The asset is supplied in a separate local pack, not in this public repository because redistribution rights are unverified. Install once from the normalized `anatomy.glb` in that pack. By default the catalog stores it under the ignored `outputs/anatomy-assets/anatomia_02/`. Set `GEOMESHY_ANATOMY_DIR` to a persistent shared local path to reuse it across clones or workspaces. No new upload or source-path argument is required after installation in that environment.

Run from `experiments/anatomy-library`:

```sh
python -m anatomy_runtime.base_catalog list
python -m anatomy_runtime.base_catalog install anatomia_02 /path/to/pack/anatomy.glb
python -m anatomy_runtime.base_catalog build anatomia_02 --triangle-budget 50000 --out outputs/hero/base.glb
python -m anatomy_runtime.base_catalog build anatomia_02 --triangle-budget 50000 --width 1.2 --height 0.9 --out outputs/dwarf/base.glb
python -m anatomy_runtime.skin guides --base anatomia_02 --triangle-budget 50000 --size 512 --out outputs/hero/guides
python -m anatomy_runtime.skin bake --base anatomia_02 --triangle-budget 50000 --size 512 --guides outputs/hero/guides --images outputs/hero/art --out outputs/hero/skin
```

For scaled bases, repeat the same width/height/depth factors in the guides and bake commands. Generate art using the actual guides, matching silhouette, pose and camera. The existing generic projection uses this base's own UVs, not Quaternius UVs. A new skin replaces the original PBR material with the baked color and neutral roughness; original normal/metal maps are preserved by the base export, not by the skin bake. The landmark-specific #8 workflow is separate and has not been calibrated for this base.

Base export with default factors is byte-identical to the installed reference. Global axis scaling modifies the node transform only, preserving all binary GLB buffers, including indices, UVs, normals and maps. This is not articulated deformation or independent anatomy morphing. It does not change the 50,000-triangle count, generate clothes, retopologize, rig or certify artistic quality. The 20,000 default budget deliberately rejects this reference unless overridden. The original public CC0 Quaternius presets continue to work unchanged.

Verified locally with the exact normalized anatomy: installation/idempotency, byte-identical clone, scaled variant, unchanged indices and UVs, preserved binary PBR payload, and budget rejection. CI, artistic skin projection, UV overlap qualification and game-ready LODs remain pending. Do not commit the local asset without establishing redistribution rights.
