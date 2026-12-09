# Mesh modifiers: capability expansion

Reference for feature discovery: [Sculta](https://github.com/wrong-nebula/sculta),
[public language reference](https://github.com/wrong-nebula/sculta/blob/main/docs/reference/language-and-formats.md).
Sculta is GPL-3.0; GeoMeshy is MIT. This implementation uses GeoMeshy's own
mesh model and elementary geometry, not upstream source code or dependencies.
It is not a syntax-compatible port.

## Native modifiers (Rhai)

| Operation | Meaning |
| --- | --- |
| `m.twist("y", 45)` | Rotate cross-sections from 0 degrees at minimum to 45 degrees at maximum on the chosen axis. |
| `m.taper("y", 0.5)` | Scale cross-sections from 1 to 0.5 about their bounding-box centerline. |
| `m.align("x", "min", 2)` | Place min, center or max at an absolute coordinate. |
| `m.place_on(base, 0.02)` | Place lowest Y at base's highest Y plus gap, retaining X/Z. |
| `m.pattern_linear(5, [0.2, 0, 0])` | Five translated copies including the original. |
| `m.pattern_radial(8, "y", [0,0,0])` | Eight equally spaced rotated copies around a pivot. |

All return a new mesh; the source remains unchanged. Y is up, lengths are in
meters and angles in degrees. Deformation retains topology, face colors, named
groups and material flags. It does not add vertices, guarantee watertightness
or prevent self-intersections; use a densely sampled source for curved effects
and run the existing validation. Patterns preserve layer names (repeated names
remain shared logical layers); they are geometry copies, not GPU instances or
boolean unions. Counts are capped at 256 and 2 million vertices/faces.

## Remaining capability roadmap

| Capability from Sculta | GeoMeshy status / proposed next step |
| --- | --- |
| Deform: bend, curve, lattice | Not part of this PR; add topology-aware deformation and fixtures. |
| Bevel / extrude / inset | Add mesh edge/face selectors and topology operators; rounded primitives are not general bevels. |
| Subdivision surfaces | Add crease-aware triangle subdivision with attribute propagation. |
| Decimation | Add QEM with boundary/material constraints and target triangle budget. |
| UV unwrap | Add explicit UV representation and GLB/OBJ export support before unwrapping. |
| Solidify | Existing SDF shell is not general triangle-mesh solidify; implement boundary walls and thickness checks. |
| Mesh booleans | Existing SDF union/cut/intersect are distinct; evaluate robust triangle-mesh CSG. |
| Clearance / section | Add spatial queries and regression fixtures. |
| Curves / sweep | Extend existing lathe/tube with transported frames and custom profiles. |

Start with game-asset requirements, not CAD/STEP parity. For each batch add
unit tests, Rhai integration tests, and inspect character and scenery renders.
