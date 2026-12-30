# Scenes: `const SCENE`

For an anime character at night with reflections and glow, see [`STAGE`](stage.md).

`geomeshy beauty model.rhai -o out.png` draws a finished picture when the model
declares `SCENE`. It needs Chrome or Edge, not Blender. `--device gpu` uses the
graphics card; the default `cpu` is slower and does not depend on it.
Complete example: [`examples/castle/castle.rhai`](../examples/castle/castle.rhai).

Units are meters, Y is up, ground points are `[x, z]`. Colors are `"#rrggbb"` or
linear `[r, g, b]`.

## Match the camera of a picture

```rhai
// [x, y, z, pixel_x, pixel_y] for 5 or more known points, then the picture size
const CAM = camera_fit([[-16,0,-12, 672,112], [16,0,-12, 1205,112], ...], [1582, 560]);
const ROCKS = on_ground(CAM, [[151,114], [262,92]]);   // pixels -> [[x, z], ...]
```

Mark points spread over the ground and at least one above it. `CAM.error` is the mean
error in pixels. The optical centre is free, so cropped screenshots work.

## Fields

| field | content |
| --- | --- |
| `size` | `[width, height]` of the output |
| `camera` | result of `camera_fit`; add `frame: [x0, y0, x1, y1]` (picture pixels) to widen or crop |
| `ground` | `area: [x0, x1, z0, z1]`, `color`, `bumps`, `texture` (max width), `layers` |
| `scatter` | list of `kind: "grass"`, `"pebbles"` or `"flowers"` with `color`, `size: [min, max]`, and either `zones` + `count` or `at: [[x, z, radius, count], ...]` |
| `materials` | by part name, plus `"default"`: `tint`, `roughness`, `metal`, `grain`, `grain_scale`, `bump`, `crease` (degrees), `outline` (meters), `glow` |
| `ink` | outline color |
| `sky` | `color`, `power` of the ambient light, `background` |
| `lights` | `kind: "sun"` / `"spot"` (`at`, `target`, `angle`, `blend`, `softness`) or `"point"` (`at` is a list of positions); all take `color`, `power` |
| `post` | `exposure`, `ao`, `ao_radius`, `shadow`, `edges`, `glow`, `contrast`, `saturation`, `vignette` |
| `supersample` | samples per pixel side, default 2 |

## Ground layers

Layers are painted in order. Each has one shape:

| shape | meaning |
| --- | --- |
| `noise: cell, above: t` | random patches; higher `above` means fewer |
| `rect: [cx, cz, half_x, half_z]` | rectangle |
| `paths: [[[x, z], ...], ...], width` | roads (`width` is half the road) |
| `ellipses: [[x, z], ...], size: [rx, rz]` | patches |
| `poly: [[x, z], ...]` | outline of a plaza |
| `ring: [x, z, radius], width, dashes` | circle line |
| `spots: cell` | small random ovals |

Options: `color`, `alpha`, `soft` (edge blur), `grow` (offset), `wobble: [[amount, cell], ...]`
(rough edge), `seed`, `lift` (height), `within: [cx, cz, hx, hz]`, `zone` (mark an area
for `scatter`) and `zones` (paint only over those areas). For a dark rim, paint the same
shape twice with the same `seed` and `wobble`, the first time with a larger `grow`.
