# GeoMeshy declarative language (`.geo`)

`.geo` is a compact, line-oriented language for static assemblies. It shares
the Rust mesh, render, validation and export pipeline with Rhai models.

```text
model "Robot arm"
style toon
expect height 0.8..1.2

box base 0.6 0.2 0.5 #cccccc 0 0.1 0
box arm 0.2 0.6 0.2 #4d80cc 0 0.5 0
box claw 0.35 0.2 0.2 #cca633 0 0.9 0
```

## Declarations

- `model "title"` sets the preview and report title.
- `style studio|toon` selects the CPU render style. The default is `studio`.
- `expect height min..max` adds a checked height range in meters.
- A part line is `<shape> <name> <dimensions> <#RRGGBB> <x> <y> <z>`.
- `mirror source new_name x` reflects an earlier part across the X=0 plane;
  the new name is unique and material/finish flags are copied.

Available shapes and dimensions:

| shape | dimensions |
| --- | --- |
| `box` | width, height, depth |
| `roundbox` | width, height, depth, corner radius |
| `sphere` | radius, segment count, ring count |
| `cylinder` | radius, height, segment count |
| `cone` | radius, height, segment count |
| `capsule` | radius, total height, segment count, hemisphere rings |
| `torus` | major radius, tube radius, segment count, tube sides |

Part positions are their center points, in meters, with Y up and the front in
the +Z direction. Colors use six-digit RGB hex; each channel is divided by 255,
matching `hx(0xRRGGBB)` in Rhai. Names must be unique within a model. Lines may
have `//` comments. Dimensions must be positive and tessellation counts range
from 3 to 512. A `roundbox` corner radius must not exceed half the smallest
dimension; capsule height must be at least twice its radius; torus major radius
must exceed its tube radius. Rounded boxes use three segments along each bevel
arc. Add three
optional angles in degrees after the position to rotate a part locally around
X, then Y, then Z; translation is applied after rotation.

Optional part modifiers follow the position or rotation: `metal` adds the
toon specular band, `smooth` exports blended normals and `glow` makes an
emissive layer. They can be combined, for example `... 0 0 0 metal smooth`.

For example, `capsule link 0.08 0.6 20 6 #4d80cc 0 0.4 0` makes a rounded
link, while `torus joint 0.12 0.025 24 8 #dba62b 0 0.7 0` adds a clean ring
around a joint. Rounded boxes, capsules and tori are direct mesh primitives.
Rounded-box bevel arcs use three parametric segments rather than voxel SDF
meshing, keeping static props compact without losing the fixed-view silhouette.
The complete
[`robot_detail.geo`](../examples/robot_arm/robot_detail.geo) model demonstrates
the primitives, finish modifiers and local finger rotations.

## Scope

`.geo` currently has no expressions, loops, imports, arbitrary-axis patterns,
rigs, LODs, booleans or arbitrary profiles. Use `.rhai` when computed geometry
or repeated patterns are a better fit. Both formats can be passed to
`geomeshy build`, `render`, `beauty` and guarded `run` candidates. `.geo` files
are parsed directly and do not execute code.
