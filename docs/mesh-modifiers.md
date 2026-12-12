# Native mesh modeling tools

All modifiers return a new mesh. Distances are in meters, angles in degrees,
Y is up and the front faces +Z. Available in Rust and Rhai.

| Rhai operation | Meaning |
| --- | --- |
| `m.twist("y", 45)` | Rotate cross-sections around their bounding-box centerline. |
| `m.taper("y", 0.5)` | Scale cross-sections from 1 to 0.5. |
| `m.bend("y", "x", 45)` | Bend the Y centerline toward X by 45 degrees, minimum end fixed. |
| `m.mirror_at("x", 2)` | Reflect across X=2, maintaining winding. |
| `m.align("x", "min", 2)` | Place min, center or max at an absolute coordinate. |
| `m.place_on(base, 0.02)` | Place lowest Y at base's highest Y plus gap, retaining X/Z. |
| `m.pattern_linear(5, [0.2,0,0])` | Five translated copies including the original. |
| `m.pattern_radial(8, "y", [0,0,0])` | Eight rotated copies around a pivot. |
| `m.select_facing([0,1,0], 15)` | Extract faces within 15 degrees of upward. |
| `m.subdivide(2, false)` | Four-way midpoint subdivision per level. |
| `m.subdivide(1, true)` | Loop subdivision with boundary rules. |
| `m.extrude_facing([0,1,0], 10, 0.2)` | Replace selected patch with displaced cap and perimeter walls. |
| `m.solidify(0.01)` | Thicken an open sheet inward and close its perimeter. |
| `m.displace(\|p, n\| 0.004 * fbm3(p * 20.0, 1, 3))` | Move welded vertices along their normal; seams stay closed. |
| `m.displace_noise(0.002, 30.0, 7)` | Noise displacement: amplitude (m), features per meter, seed. |
| `m.grain(120.0, 0.08, 3)` | Multiply face colors by 3D fBm: mottling for skin, cloth, leather, wood. |
| `m.occlusion(0.035, 0.7)` | Bake ambient occlusion into face colors: darkens creases and part contacts. |

## Contracts and limitations

Deformation preserves indexed topology, colors and layers; it does not add
vertices. Subdivide before bending long edges. Patterns duplicate geometry,
not GPU instances, and retain shared layer names. Patterns are capped at
256 copies and 2 million vertices/faces.

Topology operations require valid, consistently oriented indexed triangles;
they reject non-manifold edges and degenerate triangles. They preserve source
face color and layer ownership, compact unused vertices and enforce element
budgets. Subdivision supports 1..4 levels. Smooth subdivision is Loop, not
Catmull-Clark or crease-aware subdivision. Unwelded seams stay unwelded.
Solidify expects open sheets, not closed solids, offsets along area-weighted
vertex normals and does not enforce exact thickness at corners. Extrusion
replaces the selected patch; open inputs can remain open. No operator
guarantees self-intersection freedom or checks full vertex manifoldness.
Run geometry checks and inspect fixed views before accepting a model.

## Examples

```rhai
let plate = box(1, 0.1, 1).select_facing([0,1,0], 5)
    .subdivide(1, false).solidify(0.02);
let curved = box(0.05, 0.8, 0.1).subdivide(3, false)
    .bend("y", "x", 60).taper("y", 0.35);
join([plate, curved])
```

See `examples/mesh_modifiers/showcase.rhai` and
`examples/mesh_modifiers/topology.rhai`.

## Next milestones

- General edge bevel, face inset and semantic edge selectors.
- QEM decimation with boundary/material constraints.
- Explicit UV storage, UV unwrap and textured GLB/OBJ export.
- Robust triangle-mesh CSG, clearance and cross-section queries.
- Curve/lattice deformation and custom-profile sweeps.
