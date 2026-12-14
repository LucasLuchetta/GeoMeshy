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

`width` follows the world X axis (world Y for limbs that run along X) and `depth` is the other section axis, so a vertical torso with width 1.5 and depth 0.7 is wide left-to-right and shallow front-to-back.

The graph is split into limbs at endpoints and branch points (degree != 2). Each limb is swept with an elliptical section whose radius, width and depth are interpolated between nodes. Limbs are named `limb:<first>-<last>`, joint blobs `joint:<node>`, so `layer()` and `paint` can address them. Validation errors name the node (unknown node, duplicate name, radius <= 0, coincident nodes).

Example: [examples/skeleton/arm_and_hand.rhai](../examples/skeleton/arm_and_hand.rhai).

## Known limits (next PRs)

- The original `build()` limbs overlap at branch points (hidden by joint blobs); there is no automatic seam reconstruction at graph junctions. Generic equal-size boundary bridging is available separately. `loft` already returns per-ring vertex indices in Rust (`Lofted.rings`) for that stage.
- No quad topology, automatic quad retopology, rigging or skin weights; explicit triangle ceilings and QEM reduction are available. Output is triangles.
- Radius/width/depth are interpolated linearly between nodes; positions use the chosen curve.
- Not a human generator: a graph that looks like a body is a modeling choice, not an anatomy library.

## Organic graph skin (implicit surface)

The new `g.skin_wrap(options)` extracts a single exterior isosurface directly
from elliptical graph limbs, rather than concatenating capped meshes. Each limb
uses a sampled centerline with interpolated cross-section radii. Distinct limbs
blend at junctions; the result can still have multiple connected components
when the underlying graph or geometry is disconnected.

```rhai
g.skin_wrap(#{resolution: 0.025, smoothness: 0.025, samples: 3,
    interpolation: "catmull_rom", offset: 0.0, relax: 1,
    max_triangles: 250000, color: 0xc89878})
```

- `resolution`: grid cell size in meters; smaller values cost more.
- `smoothness`: junction blend radius; 0 uses a hard union.
- `samples`: centerline samples per edge (1..64).
- `offset`: approximate field expansion/contraction, not exact cloth thickness.
- `relax`: surface relaxation iterations (0..8).
- `max_triangles`: hard output ceiling, not an automatic decimation target.
  Exceeding it raises an error. Sampling also has a bounded CPU/memory preflight.
- `max_cells`: conservative lattice-cell budget, default 2,000,000, range 1..8,000,000.
- `sampling_budget`: estimated work budget, default 150,000,000, range 1..3,000,000,000.
  Work is estimated as cells × sampled segments × (1 + relax). Raise both budgets
  explicitly when needed; the error reports estimated and allowed values.
  These are not memory or wall-clock guarantees. The independent graph, relaxation,
  and triangle ceilings still apply. Use trusted local scripts for expensive builds.
- `g.skin_field(options)`: returns the reusable SDF for subsequent SDF operations;
  mesh-only options are ignored by this method.

An opt-in high-quality example is [organic_humanoid_hq.rhai](../examples/skeleton/organic_humanoid_hq.rhai).

Example: [organic_humanoid.rhai](../examples/skeleton/organic_humanoid.rhai).
This is an anatomy blockout, not a finished character. Features smaller than
the grid spacing may disappear, nearby limbs can fuse, orientation uses a
front-axis reference (not a fully transported cross-section), and the approximate
field does not guarantee manifoldness for arbitrary inputs. No quad remeshing, automatic graph-junction stitching, skin weights, UVs or rig export are provided yet.

## Low-poly budget experiment

[organic_humanoid_lowpoly.rhai](../examples/skeleton/organic_humanoid_lowpoly.rhai) applies `.decimate_qem(2000)` to the existing graph skin. It either returns at most 2000 triangles or errors if constraints prevent the target. It is not a guarantee of facial or hand detail. See [mesh modifiers](mesh-modifiers.md#explicit-stitching-and-triangle-reduction).
