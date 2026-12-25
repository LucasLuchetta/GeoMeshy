# UVs, texture baking and hidden faces

Three native steps that turn a finished model into a lighter, textured asset:

1. **Hidden faces**: drop triangles nobody can see.
2. **Automatic UVs**: one atlas for the whole model, with a measured quality report.
3. **Baking**: color, ambient occlusion and a tangent-space normal map, plus a textured GLB.

Everything runs on the CPU, without Blender. Start from the
[baked shield](../examples/game_assets/baked_shield.rhai): 446 triangles that carry the
planks, wood grain, rivets and engraving of a 58,276-triangle version.

```sh
geomeshy uv model.rhai -o out/layout.png             # layout image and quality report
geomeshy bake model.rhai --out out --remove-hidden   # textured GLB, PNG maps, report
geomeshy beauty out/model_baked.glb -o out/beauty.png   # look at the result
```

## Mesh, normal map or color?

Decide this for each detail before modeling it:

| Question | Put the detail in |
| --- | --- |
| Does it change the silhouette, cast a shadow you notice, move, or get touched? | **Mesh** |
| Does it only change how light falls on the surface: grooves, seams, rivets, bevels, engraving, grain? | **Normal map**: model it in `build_high()` and bake |
| Is it flat: paint, stains, wood tone, emblems, printing? | **Color**: `color:` / `paint_where`, baked into the color map |

- Judge at the game camera. A bump smaller than about two pixels there is not mesh.
- A normal map does not move the outline or show parallax. Seen edge-on, it is flat.
- Texels limit detail too: at 450 texels per meter, one texel is 2.2 mm and a groove needs
  three or four. Read `uv.texels_per_meter` in the report.
- Triangles saved on rivets are worth spending on the silhouette.

## Automatic UVs

`geomeshy uv` and `geomeshy bake` build the same atlas: faces are grouped by direction,
flattened close to their true shape, joined where that removes seams, and packed. Every
chart has the same scale, and no two faces share texels.

| Flag | Option in `uv_report` | Default | Meaning |
| --- | --- | --- | --- |
| `--size` | `size` | 1024 | Side of the square texture (`uv`: 64 to 8192, `bake`: up to 4096) |
| `--padding` | `padding` | 4, less below 512 | Empty texels between charts |
| `--hard-angle` | `hard_angle` | 50 | Edges that bend more, in degrees, are always seams |
| `--max-stretch` | `max_stretch` | 1.35 | Stretch accepted when joining charts |

In a script, `mesh.uv_report()` or `mesh.uv_report(#{ size: 2048 })` returns the report as a
map without changing the mesh, so `extra_checks` can test it.

The report is measured on the finished layout, separately from the code that made it:

| Field | Read it as |
| --- | --- |
| `ok`, `errors` | False when faces overlap, flip, leave the texture or lose their UVs. The command then fails |
| `coverage` | Share of the texture in use. 0.4 to 0.6 is usual; thin parts lower it |
| `texels_per_meter` | Sharpness: mean and the 2nd and 98th percentiles |
| `stretch` | 1 is none. `p95` matters more than `max`, often one sliver |
| `gutter_texels` | Smallest gap between charts; too small bleeds in mipmaps |
| `faces_below_a_texel` | Triangles too small for this texture size |
| `charts`, `warnings` | Seam count and what to look at |

A mesh does not store UVs: any later edit needs a new unwrap, which `bake` does itself.

## Baking

| File | Content |
| --- | --- |
| `<name>_baked.glb`, `_baked.html` | Model with UVs, tangents and textures; nodes, materials, pivots and rigid animations are kept |
| `<name>_color.png` | sRGB color, material color included, without occlusion |
| `<name>_ao.png` | Ambient occlusion |
| `<name>_normal.png` | Tangent-space normals, green up (OpenGL, glTF, Godot, Unity). Unreal needs green flipped |
| `<name>_uv.png` | Layout, one color per chart |
| `<name>_bake.json` | Report: triangles, texels, UV quality, warnings |

### Detail from `build_high()`

Without a detailed version, `bake` writes only color and occlusion: a normal map would be
flat. To get one, define `fn build_high()` in the same file, next to `build()`. It returns a
mesh or objects, like `build()`, and never ships.

```rust
const MATERIALS = #{ wood: #{ color: 0xb07a4c } };

fn crate_box(bevel) {
    let o = object("crate");
    o.box([0, 0.5, 0], [1, 1, 1], "wood", #{ bevel: bevel });
    o
}
fn build() { crate_box(0.0) }
fn build_high() { crate_box(0.04) }
```

- **Names pair the two versions.** An object (or named mesh part) takes detail from the
  same name; if no name matches, everything is one source. Inside an object, a material
  only takes detail of the same material, so wood never colors iron. Detail in a material
  that `build()` does not use goes to every part of that object.
- **Same place, same pose.** Keep both surfaces close. `--cage` is the farthest distance
  searched, in meters (default: 3% of the diagonal of each part). Too small leaves
  `texels_without_detail`; too large catches neighbors.
- **Faces must point outward** in both versions: the bake ignores back faces. A `lathe`
  profile written bottom to top faces outward. Inverted shells are reported as warnings.
- **Let the mesh follow the detail.** A groove across a coarse grid bakes as a staircase.
  Run rows of vertices along it, as each plank of the shield does.

### Options

| Flag | Default | Meaning |
| --- | --- | --- |
| `--maps` | `color,ao,normal` | Maps to write |
| `--ao-in-color` | off | Multiply occlusion into the color, for engines without an occlusion slot |
| `--ao-distance` | from `finish`, else 15% of the model | How far occlusion reaches, in meters |
| `--rays` | 64 | Occlusion directions; raise it when the map is grainy |
| `--samples` | 2 | Color and normal samples per texel side, 1 to 4 |
| `--cage` | 3% of each part | See above |
| `--remove-hidden` | off | Remove hidden faces first |

Strength, distance and ground of the occlusion come from `finish(#{ ao, ao_distance, ground })`.
Objects do not shade each other, because they can move apart in the engine.

The occlusion map darkens only ambient light, as glTF defines it, so crevices look lighter
than in the `build` GLB, whose vertex colors include occlusion. `--ao-in-color` keeps that look.

Over MCP, `bake_model` does the same (server started with `--allow-build`) and returns the
layout image with the report.

## Hidden faces

Models assembled from parts bury triangles: a dome under a rim, a post inside a wall. A
face is removed only when no ray from any of its sample points, on either side, leaves the
model.

```rust
o.remove_hidden();                        // object: runs when it is finished, after every part
let m = mesh.remove_hidden();             // mesh: returns a smaller copy
let ids = mesh.hidden_faces(#{});         // only the face indices
```

| Option | Default | Meaning |
| --- | --- | --- |
| `rays` | 64 | Directions per sample point and side |
| `spacing` | 1/64 of the diagonal | Distance between sample points, in meters |
| `ground` | none | Height of an opaque floor: faces seen only from below go too |
| `backfaces` | true | Keep faces whose back is visible, as in cups and sheets |

- Objects report `hidden_removed`; `bake` reports the total.
- Whole triangles go or stay. A large triangle with one visible corner is kept, so more cuts
  near the overlap can save more.
- An opening narrower than the sampling can be missed: lower `spacing` and raise `rays`.
- Removal leaves open edges where parts meet. That is right for a game asset and wrong for
  3D printing or CSG: do it last.
- Each object is tested alone, in its rest pose. Do not remove faces that an animation or a
  door reveals. In a rigged mesh all parts are tested together, so skip it there.

## Limits

- UVs take up to 500,000 triangles. The [island](../examples/island/island.rhai), with
  920,928, is over it.
- One atlas and one texture set per model; no overlapping or mirrored UVs, no UDIMs.
- Roughness, metal and glow stay as material values; they are not baked.
- `geomeshy skin` exports (bones and weights) are not baked.
- The occlusion and color are for the rest pose.
- `build` output is unchanged: GLB, OBJ and STL there still use vertex colors, without UVs.
