# Game assets: objects, named materials, one script

The asset kit builds props, ships, buildings and rocks the way a Blender Python script
does, without Blender: parts with bevels, vertex colors, ray-cast occlusion, sharp edges by
angle, and a GLB with **one node per object and one primitive per named material**. Your
engine binds shaders and textures by material name.

```rhai
const TITLE = "Crate";
const MATERIALS = #{
    wood: #{ color: 0xb07a4c, roughness: 0.75 },
    iron: #{ color: 0x5a6070, metallic: 0.7, roughness: 0.45 },
};

fn build() {
    let o = object("crate");
    o.box([0, 0.5, 0], [1, 1, 1], "wood", #{ bevel: 0.04, jitter: 0.01 });
    for y in [0.12, 0.88] { o.box([0, y, 0], [1.06, 0.1, 1.06], "iron", #{ bevel: 0.02 }); }
    o.finish(#{ ao: 0.7, ao_distance: 1.0, ground: 0 })
}
```

`build()` returns one object or a list. `geomeshy api asset` prints every signature and
option of the installed version; an unknown option or material name is an error that lists
the valid ones.

## Loop

```sh
geomeshy look model.rhai -o look.png                          # one row per object, seconds
geomeshy look model.rhai -o close.png --focus chest/iron      # frame one part
geomeshy photo model.rhai -o photo.png --yaw 35 --pitch -18   # path-traced still
geomeshy turntable model.rhai -o spin.gif                     # looping GIF
geomeshy vary model.rhai -o sheet.png --set jaw=0.08..0.10 --set eye=0.9,1.0,1.1 --count 12
geomeshy build model.rhai --out out                           # GLB, OBJ, STL, HTML, PNG, JSON
geomeshy bake model.rhai --out out --remove-hidden            # textured GLB, PNG maps, UV report
```

Over MCP, `preview_model` takes the script inline and returns the image with the report.
Write the whole model first, look at it, then fix everything the image shows in one pass.

### Try many versions at once

Wrap a number in `vary("name", default)` and it becomes a knob. The model builds as usual with
the default; `geomeshy vary` builds other values side by side and photographs them on one
numbered sheet, then prints the values of each number:

```rust
const JAW = vary("jaw", 0.088);
```

- `--set jaw=0.08,0.09 --set eye=1,1.1` tries every combination (4 here, 48 at most).
- `--set jaw=0.08..0.10` samples a range; `--count 12` says how many versions to take.
- Camera flags are those of `photo` (`--focus`, `--yaw`, `--size`, `--samples`).

Choose by looking at the sheet, then write the winning numbers back as the defaults.

## From Blender

| Blender | Kit |
| --- | --- |
| Extrude an outline | `o.plate(outline, depth, mat, #{ bevel })` |
| Extrude along a path, Curve + bevel | `o.tube(points, radii, mat, #{ segs })` |
| Curve with a flat or changing section (blade, horn, lock, brow) | `o.sweep(path, [[side, front], ...], mat, #{ front, segs, square })` |
| Skin over your own sections (shoe, sleeve, fairing) | `o.rings(rows, mat, #{ colors })` |
| Belt or band on a surface | `o.strap(points, normals, width, thickness, mat, #{ gap, closed })` |
| Solidify (armor plate, stiff leather) | `o.sheet(rows, thickness, mat, #{ away, lining })` |
| Align to a face normal | `rot: facing(up, normal)` |
| Background image, traced points | `drawing("front", #{ center, floor, top, height }).at(px, py)`; pixels in, meters out |
| Spin / Screw | `o.lathe(profile, mat, #{ segs })` |
| Loop cuts on a shaped surface | `o.grid(rows, mat, #{ away, toward or along })`: more rows, more cuts |
| Bevel | `bevel:` on `box` and `plate` |
| Mirror | `o.mirror("z")` |
| Array, instances | `for` with `o.add(other, #{ at, rot, scale })` |
| Voxel Remesh + Smooth + Decimate | `blob(balls, voxel, #{ smooth, triangles })` |
| Decimate | `mesh.decimate_qem(n)` |
| Noise, Voronoi | `perlin3(p)`, `voronoi3(p)` (`d1`, `d2`, `cell`) |
| Bisect | `o.cut(point, normal)` |
| Shade smooth by angle | `finish(#{ sharp_angle: 38 })` |
| Apply scale | not needed: coordinates are final, in meters |
| Object origin | model around the pivot, then `o.place([x, y, z])` |
| Smart UV Project | `geomeshy bake`, or `geomeshy uv` for the layout and report |
| Text object | `text("OPEN", #{ size: 0.3, depth: 0.03 })`, on an object with `o.mesh(text(...), mat, #{ at })` |
| Bake light (Cycles) | `const LIGHT` + `geomeshy bake` ([guide](texture-baking.md#light)) |
| Bake high to low | `fn build_high()` + `geomeshy bake` ([guide](texture-baking.md)) |
| Delete interior faces | `o.remove_hidden()` |

Any `Mesh` from the rest of the API (SDF, terrain, anatomy, cloth) joins an object with
`o.mesh(mesh, mat, #{ color: |p, n| ... })`. Parts with many vertices (`lathe`, `tube`, `sweep`, `rings`,
`strap`, `sheet`, `plate`, `raw`, `grid`) take the same function: position and normal before `at` and `rot`.

## Notes

- Meters, Y up, +Z front. Rotations are degrees, `rot(x, y, z)`, applied Z, X, Y.
- `box`, `lathe`, `tube`, `sweep`, `rings`, `strap`, `plate`, `crystal` face outward by construction. A `grid` is a
  sheet: say which side is out, with `away: point`, `toward: point` or `along: direction`.
  Each face turns by itself, so the point must lie behind every one. On a flared or bent shape one point may not: some faces turn inside
  out and look like a crack. Move the point toward the flare, or use `rings` or `sweep`.
- `rings`: closed sections with the same number of points, one after another; `cap: false` leaves the ends open. `sheet`: rows of the outer face,
  as in `grid`; the thickness goes inward and `lining` colors it.
- `lathe`: write the profile from either end. `flip: true` keeps the order as written and turns it once.
- Without `clear` there is no transparency: gauze and glow are pale colors, light edges and gaps between strips.
- Rhai keeps some words for itself; as names they are errors: `thread`, `new`, `use`, `with`, `match`, `case`, `default`, `static`, `shared`, `sync`,
  `spawn`, `go`, `var`, `void`, `null`, `nil`, `module`, `package`, `public`, `super`, `exit`, `goto`, `async`, `await`, `yield`.
- `1 / 4` is `0` in Rhai. Write `1.0 / 4.0` or `frac(1, 4)`.
- Colors are sRGB, per part (`color`) or per vertex (`colors`); GLB stores them linear.
- `fn data()` returns a map saved as `<name>.data.json`: sockets, sail corners, spawn points.
- The report lists triangles, open edges and inverted shells per object. Open edges are
  normal for sheets such as feathers and sails.
- `photo` is a presentation render with two light bounces, not a reference renderer.
- `photo --light studio` is the picture for a portfolio: dark set, soft boxes, rim lights, a polished floor, and the relief,
  roughness and metal of library materials at every point. Parts with `glow` light their surroundings. `--lens 0.02`
  blurs what is out of focus. It takes 160 samples unless `--samples` says otherwise; draft with 16.
- `clear: 0..1` in `MATERIALS` makes water, glass and gems in that light: refraction, reflection, and `color` deepens with
  the way inside. Use 0.94 for a pool, 0.98 for a pane, 0.6 for a small gem. Panes and drops must be closed bodies; an open sheet
  is the surface of a body, so model the bed under it. A library texture on a clear part gives only its ripples.
  The GLB carries it as `KHR_materials_transmission`; other renders draw the part solid. Clear parts are slower.

Examples: [supply airship](../examples/game_assets/supply_airship.rhai),
[sky rock](../examples/game_assets/sky_rock.rhai),
[baked shield](../examples/game_assets/baked_shield.rhai).
