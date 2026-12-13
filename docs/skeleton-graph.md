# Curves, profile sweeps and the skeleton graph

Foundation for node-based organic modeling. Everything is native Rust (crates `geomeshy-curves`, `geomeshy-skeleton`), CPU-only, deterministic and exposed to Rhai. The operators are anatomy-agnostic: limbs, tails, wings, pipes and roots are all chains of nodes.

## Curves (return point lists, usable by `tube`, `sweep_profile`, `loft`)

| Function | Notes |
| --- | --- |
| `bezier_curve(ctrl, samples)` | any degree, both ends included |
| `catmull_rom(points, per_segment)` | centripetal; passes through every point, no overshoot |
| `bspline(ctrl, degree, samples)` | clamped uniform; starts/ends on the end control points |
| `resample_curve(points, samples)` | even arc-length spacing |
| `curve_length(points)` | meters |

## Profiles and sweeps

`ellipse_profile(rx, ry, n)`, `superellipse_profile(rx, ry, exponent, n)` (2 = ellipse, large = rounded box), `rect_profile(w, h)`, `profile([[x, y], ...])`. A profile is a closed ring, normalised counter-clockwise; caps are fan-triangulated from the origin, so use star-shaped profiles. `p.resample(n)` and `p.lerp(other, t)` equalise and blend rings.

- `sweep_profile(path, profile, scale [, twist_deg [, color]])` — `scale` is a number, `[sx, sy]`, or one of those per path point (taper, flatten, bulge). Frames use parallel transport, so there is no accidental spin; `twist_deg` is spread over arc length.
- `loft(path, profiles)` — one profile per path point (e.g. box at the shoulder, ellipse at the wrist); rings are resampled to the largest count.

## Skeleton graph

```rhai
let g = skeleton_graph();
g.node("chest", [0, 1.25, 0], 0.19, 1.2, 0.8);   // name, position, radius [, width, depth multipliers]
g.node("shoulder", [0.23, 1.35, 0], 0.07);
g.node("elbow", [0.46, 1.10, 0], 0.045);
g.chain(["chest", "shoulder", "elbow"]);          // or g.edge(a, b)
g.mirror_x();                                     // adds <name>_mirror nodes and edges (once)
g.build(#{ sides: 14, samples: 6, interpolation: "catmull_rom", joints: true, color: 0xc89878 })
```

The graph is split into limbs at endpoints and branch points (degree != 2). Each limb is swept with an elliptical section whose radius, width and depth are interpolated between nodes. Limbs are named `limb:<first>-<last>`, joint blobs `joint:<node>`, so `layer()` and `paint` can address them. Validation errors name the node (unknown node, duplicate name, radius <= 0, coincident nodes).

Example: [examples/skeleton/arm_and_hand.rhai](../examples/skeleton/arm_and_hand.rhai).

## Known limits (next PRs)

- Limbs overlap at branch points (hidden by joint blobs); there is no seam reconstruction or ring bridging yet. `loft` already returns per-ring vertex indices in Rust (`Lofted.rings`) for that stage.
- No quad topology, retopology, polygon-budget control, rigging or skin weights. Output is triangles.
- Radius/width/depth are interpolated linearly between nodes; positions use the chosen curve.
- Not a human generator: a graph that looks like a body is a modeling choice, not an anatomy library.
