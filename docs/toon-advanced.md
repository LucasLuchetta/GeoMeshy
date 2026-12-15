# Toon Advanced (CPU renderer)

Opt-in third style, separate from studio and the legacy toon. Use it for
stylized characters, RPG portraits and sprite renders without adding triangles.

```sh
geomeshy render examples/dark_fantasy/ash_knight.rhai -o knight.png --style toon-advanced --line 2 --ink 0.95 --size 512 --view three_quarter
```

| Control | Meaning |
| --- | --- |
| --style toon-advanced | Select the new renderer; also accepted as model STYLE |
| --line 0..4 | Stroke-width scale in output pixels (default 1.6); 0 disables ink |
| --ink 0..1 | Ink opacity (default 0.75); 0 disables ink |
| --ss 1..4 | Supersampling; default 2 |
| --view | Named view or yaw,pitch (negative pitch looks down) |

The silhouette uses the strongest ink, near-side occlusion uses a narrower
stroke, and part boundaries and sharp normal changes use weaker material-tinted
ink. Smooth named regions use interpolated lighting normals, with metal and
emissive faces retaining their existing special lighting. This avoids
wireframe-like lines on most organic surfaces but does not infer arbitrary
artist-drawn folds: model creases or use named parts to guide the result.

At small resolutions try --line 1 --ink 0.9. For pixel output, --line is
measured at the native raster size before nearest-neighbor scaling.

## Validation

Compare studio, toon and toon-advanced in front, side, back and game views
on the same mesh. Check hair and face for noise, garment seams for readability,
and whether a distant silhouette remains legible. Repeat with line/ink zero.
Run cargo test --locked -p geomeshy-render and cargo test --locked --workspace.
Review at least a character and a scenery model. No geometry, GLB shader,
HTML viewer or realtime engine changes are included in this version.
