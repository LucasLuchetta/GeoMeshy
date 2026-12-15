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
- Extend QEM with crease constraints, error metrics and optional color tolerance.
- Explicit UV storage, UV unwrap and textured GLB/OBJ export.
- Robust triangle-mesh CSG, clearance and cross-section queries.
- Curve/lattice deformation and custom-profile sweeps.

## Explicit stitching and triangle reduction

- `m.boundary_loops()` returns ordered boundary vertex indices (zero-based).
- `m.bridge_boundaries(first, second, color)` connects two equal-size boundary
  loops already present in one mesh (use `join` on open surfaces first).
  The strip shares the original vertices, reverses the second ring, and chooses
  its cyclic alignment by minimum squared connector distance. The new strip is
  named `bridge` (unique suffix if needed). Does not intersect solids, match
  different ring sizes, weld coincident vertices, or test self-intersections.
- `m.decimate_qem(target)` reduces indexed triangles with accumulated plane
  quadrics and edge-constrained optimal collapse positions. Independent
  collapses are batched deterministically; link and local normal checks reject
  unsafe collapses. Boundary vertices, group boundaries and exact face-color
  transitions are protected. It rejects invalid input and returns an explicit
  error if the target cannot be reached. Input limits: 250k triangles / 500k
  vertices, 128 rounds. Does not produce quads or guarantee a global
  geometric error bound, vertex-manifoldness, symmetry or self-intersection freedom.

```rhai
let low = icosphere(1.0, 3, 0xaaaaaa).decimate_qem(400);
let b = box(1,1,1).select_facing([0,-1,0],1);
let t = box(1,1,1).select_facing([0,1,0],1);
join([b,t]).bridge_boundaries(0,1,0xaaaaaa)
```

For graph skin, generate with a sufficiently high `max_triangles` ceiling and
then explicitly call `.decimate_qem(target)`. The limit in `skin_wrap` is not
itself a remeshing target. Use flat colors per layer for predictable reduction.

## Procedural sculpting and Bézier surfaces

All brushes return a new mesh, preserve indexed faces, colors and layer names,
and use world-space meters. Compact ellipsoidal masks accept a scalar radius
or `[rx,ry,rz]`. Vertices in the same existing weld bucket receive the same
displacement; indices are not welded. Small strengths and adequate surface
density are important. Local face-collapse/normal checks reject destructive
edits; they do not guarantee a lack of global self-intersections.

| Rhai | Purpose |
| --- | --- |
| `m.sculpt_inflate(center,radii,amount)` | push/pull along normals |
| `m.sculpt_grab(center,radii,delta)` | translate a localized region |
| `m.sculpt_crease(a,b,radius,depth)` | groove along a segment; negative depth raises a ridge |
| `m.sculpt_smooth(center,radii,strength,iterations)` | local Jacobi relaxation, open boundaries locked |
| `m.gaussian_deform(center,sigma,delta)` | smooth RBF translation, tapered cutoff at 4 sigma |
| `bezier_patch(control,u,v,color)` | open bicubic 4x4 patch, row-major, u/v subdivision counts |

Compact mask: max(0, 1 - squared ellipsoidal distance)^3. Smooth may shrink
volume. Brushes use Euclidean rather than geodesic distance and may affect
nearby surfaces. Patch winding is increasing u cross increasing v; use
explicit boundary stitching for joining appropriate patches. There is no
automatic facial topology or patch C1 continuity enforcement.

See [face_volume_study.rhai](../examples/skeleton/face_volume_study.rhai)
for a procedural cheek, orbit, nose and chin blockout. It is a geometry
experiment, not a validated finished face, rig or expression system.

## Implicit anatomical volumes

- `sdf::muscle_volume(a,b,[tendon_a,tendon_b],[belly_width,belly_depth],peak,width_reference)`
  produces an approximate elliptical spindle with a smoothly varying cross-section.
  Endpoints are attachment centers; the ends have rounded caps. Peak position is
  0.05..0.95 along the axis; the reference must not be parallel to the axis.
- `sdf::gaussian_offset(field,center,sigma,amount)` changes the scalar field
  before meshing (positive adds volume, negative carves it). Sigma is an XYZ
  vector. This approximate offset drops scene color metadata; set a mesh color
  or apply it before building a colored scene.

Both compose with `sdf::smooth`, `sdf::cut`, and the graph's `skin_field`.
See [arm_anatomy_study.rhai](../examples/skeleton/arm_anatomy_study.rhai).
This is a static geometry experiment, not anatomically validated muscle
simulation, contraction, or skinning.

## Advanced topology tools

- `m.weld_vertices(tolerance)`: real Euclidean-distance indexed weld, using a
  deterministic spatial grid and original representative positions. Retains
  face colors and groups, rejects collapsed/flipped/duplicate faces and invalid
  vertex links. Does not delete degenerates or perform a boolean union.
- `m.validate_vertex_links()`: returns true or errors; checks indexed edges and
  whether each used vertex has a single connected path/cycle of adjacent faces.
- `m.bridge_adaptive(first,second,color)`: unequal-size boundary-loop bridge
  using a monotone dynamic-programming strip with triangle shape costs. Starts
  at a nearest vertex pair, preserves both rings, inserts n+m triangles.
  Caps: 1024 vertices per ring and 500k DP cells. No global intersection
  guarantees or automatic selection of corresponding loops.
- `m.recover_quads(max_angle_deg,min_quality)`: pairs compatible adjacent
  triangles into convex quads, returns an array of maps with `vertices` and
  `source_faces` (zero-based). Unpaired triangles remain in the array. The
  score is the minimum projected corner sine times shortest/longest edge ratio;
  max angle is 0..60 degrees, quality 0..1. Exact group/color seams are retained.
  This is polygon recovery, not a curvature-field quad remesher. The Mesh and
  GLB exporters remain triangular; returned polygon records are metadata.

Welding and adaptive bridging validate local topology but do not test global
self-intersections. A successful vertex-link audit does not certify geometry.

### Open sweeps and hole capping

`sweep_profile_open(path,profile,scale,twist_deg,color)` generates the side
surface with no end caps. Its winding follows the section orientation, not
the signed volume of an open surface.

`m.fill_boundary(index,tolerance,color)` closes a selected simple planar
boundary (including concave polygons) with ear clipping and existing vertices.
Tolerance is maximum deviation from the Newell plane in meters; loops up to
512 vertices are supported. Rejects self-crossing projected rings, invalid
topology and degenerate ears. Recompute boundary loop indices after each
operation. Does not detect intersections with the rest of the mesh.

Example: [adaptive_transition.rhai](../examples/mesh_modifiers/adaptive_transition.rhai)
combines open sweeps with 8 and 15 vertices per ring, adaptive bridging,
and hole filling. No anatomy-specific library is required.

## Spatial queries (BVH)

`let index = mesh.bvh();` creates an immutable snapshot of the original
triangles and a median-split bounding-volume hierarchy (leaf size 8).
Cloning the index shares its allocation. Rebuild it after changing the
source geometry. It accepts valid nondegenerate triangle soups, including
open surfaces, with up to 500k triangles / 1M vertices.

- `index.nearest_surface(point,max_distance)` finds the closest point on
  a triangle, not merely a vertex.
- `index.raycast(origin,direction,max_distance,cull_backfaces)` finds the
  first nonnegative hit, with optional backface culling. Directions are
  normalized; distances are world meters.
- Both return unit `()` on a miss, or a map containing `face` (original
  zero-based triangle index), `point`, `normal` (flat source normal),
  `barycentric` (three weights in original index order), and `distance`.
- `index.triangle_count` and `index.node_count` expose index size.

The hierarchy prunes by AABB bounds and uses exact triangle-level queries
up to floating-point tolerance. It does not compute signed distances,
inside/outside classification or collision-free motion.

### Surface correspondence and projection

- `m.shrinkwrap(index, #{max_distance: 1, offset: 0, strength: 1})`:
  project referenced vertices to the nearest target surface.
- `m.project_along(index,direction,both_directions,cull_backfaces,options)`:
  cast rays along a fixed world direction, optionally also in reverse,
  selecting the closest hit.
- `m.surface_correspondence(index,max_distance)`: per-vertex hit maps
  (or unit on misses and unused vertices), aligned to the source vertex list.
  Rhai output capped at 50k source vertices.
- `m.transfer_face_colors(target,max_distance)`: nearest target triangle
  color at each source face centroid.
- Rust `projection::interpolate_scalar` interpolates a target vertex
  attribute using a hit's barycentric coordinates. Caller must use the same
  target topology as the BVH snapshot.

Projection options use meters and strength 0..1; offset follows the flat
target face normal (not a guaranteed clearance). All referenced vertices
must hit for mesh projection; local face degeneration and flips reject the
entire edit. Exact duplicate positions share correspondence. Source
connectivity, groups and face colors are retained, except the explicit
color-transfer operation. No global intersection test or inside/outside
classification; sharp edges and concavities can cause discontinuities.
Source operations are capped at 200k vertices / 400k triangles.

See [surface_projection.rhai](../examples/mesh_modifiers/surface_projection.rhai).

## Edge remeshing passes

`m.split_long_edges(max_length)` splits all long edges in one conforming pass.
Shared edges use one midpoint; the result preserves original piecewise-linear
geometry, winding and face attributes. New edges can still exceed the limit.

`m.collapse_short_edges(min_length,feature_angle)` performs one independent,
shortest-first batch of midpoint collapses. Boundary, exact material/group
seams and sharp-dihedral vertices are locked; the local link and normal checks
from QEM are reused. Not all short edges can necessarily be collapsed.

`m.flip_edges(feature_angle)` performs one vertex-disjoint batch of interior
diagonal flips that improve the minimum normalized triangle quality.
It does not move vertices or cross protected features, and retains source face
slots and attributes. All three passes require valid vertex links and are
capped at 250k faces and vertices. Feature angle is in degrees, 0..180.
These are local operations, not global self-intersection prevention.

### Iterative triangular remeshing

`m.isotropic_remesh(#{target_length:0.05, iterations:3, feature_angle:45,
relax_strength:0.5, reproject:true})` composes split (> 4/3 target length),
collapse (< 4/5), triangle-quality flips, tangential Jacobi relaxation and
optional nearest-surface reprojection on the original BVH snapshot.
Iterations 1..8; 250k element ceiling. Boundary, material/color and sharp
feature vertices remain fixed during collapse/relax/projection; splitting
can refine protected edges. Feature detection is recomputed per pass.

`m.tangential_relax(strength,iterations,feature_angle)` (1..16 iterations)
performs the relaxation independently, without projection. Backtracking
rejects local face collapses/flips; if no safe step is found, returns an error.

`m.mesh_quality()` returns unique indexed edge count, min/mean/max edge
length, coefficient of variation (edge_cv), min/mean triangle quality
(2 sqrt(3) times doubled area / sum of squared edge lengths).
Use these metrics to compare distributions, not as a guarantee of shape accuracy.
Reprojection is nearest-point, not a bijection or collision test. No global
intersection guarantee, exact triangle budget or guaranteed convergence;
feature vertices can remain off the original surface after edge edits.
The output is triangular, not a curvature-aligned quad mesh.

### Indexed surface analysis

`m.geodesic_distance([seed_vertex_indices],max_distance)` runs multi-source
Dijkstra over unique indexed edges. Returns one value per input vertex, unit
for unreachable, unused or out-of-range vertices. Distances are in meters.
This is an edge-path approximation (not exact continuous surface geodesics);
unwelded seams are disconnected.

`m.curvature_estimate()` returns one record per vertex: angle_defect (radians),
area (one third of incident triangle areas), gaussian (interior angle defect
over area, inverse square meters), and boundary (boolean). Gaussian is unit
at boundary and unused vertices; boundary defect uses pi instead of 2 pi.
This is a discrete estimate, not principal curvature directions or a smooth
curvature tensor. Both operations use the existing topology checks and
250k native element cap; Rhai array output is limited to 50k vertices.

## Generic deformation fields

All operations preserve indexed connectivity, colors and layers. Position
edits reject non-finite vertices and local face collapse/excessive rotation.
They do not check global self-intersections or guarantee rigid rotations.

- `lattice(lo,hi,nx,ny,nz)`: trilinear displacement grid (2..32 per axis).
  `l.set_offset(i,j,k,delta)` uses zero-based indices; all controls start at
  zero. Coordinates outside the box clamp to its boundary. Apply with
  `m.lattice_deform(l)`. This is piecewise trilinear, not a spline lattice.
- `rbf_field(centers,offsets,sigma,regularization)`: fit Gaussian radial
  basis interpolation by pivoted elimination (1..64 controls).
  Apply with `m.rbf_deform(field)`. Zero regularization interpolates controls
  up to numerical tolerance; positive regularization trades accuracy for
  conditioning. Near-singular systems are rejected.
- `m.geodesic_grab(seed_indices,radius,delta)`: compact displacement falloff
  along the indexed edge graph; disconnected surfaces are unaffected.
- `m.laplacian_deform(anchor_indices,offsets,iterations)`: approximate
  harmonic displacement by uniform Jacobi diffusion with fixed anchors,
  1..128 iterations within work budget. Not rotation-invariant ARAP and
  not a guaranteed converged sparse solve. Pin unaffected regions with zero
  offsets. Unanchored components remain unchanged.

All offsets and sigma/radius are world meters. No implicit weld.

### Spine fields and transported frames

`spine_field(path,y_min,y_max)` maps a straight rest spine on world Y to
a target polyline using normalized arc length and transported cross sections.
Apply with `m.spine_deform(field)`. X and Z are transverse rest coordinates;
the rest spine is at x=z=0. Points outside the Y interval extend along
endpoint tangents. Smooth/sample the path before use (e.g. Catmull-Rom).
The shared curve frame code now uses minimal-rotation transport rather
than normal projection, including a deterministic half-turn fallback.
This is a static deformation, not a skeletal animation or collision solver.
No guarantee of local volume preservation, especially around tight bends.

Example: [deformation_fields.rhai](../examples/mesh_modifiers/deformation_fields.rhai)
compares the same source mesh under lattice, RBF and spine deformation.

## Rigging and skinning

The animation rig is separate from the geometric skeleton graph. It has a
single root, parent-before-child insertion, named bones, and world-space
rest joint/tip coordinates. Rest bone axes are world-aligned, not automatically
aligned to segment direction. Up to 256 bones.

```rhai
let r=rig();
r.bone("root","",[0,0,0],[0,1,0]);
r.bone("child","root",[0,1,0],[0,2,0]);
let skin=model.bind_distance(r,0.05,4);
let pose=r.bind_pose();
pose.rotate_bone("child",[0,0,1],30);
skin.skin_pose(pose)
```

- `bone`: empty parent means root, otherwise existing parent name.
- `bind_pose`, `rotate_bone(name,axis,degrees)`, `translate_bone(name,delta)`,
  `joint_position(name)`: hierarchical local pose; setters replace the
  respective local rotation/translation rather than accumulating.
- `bind_distance(rig,radius,power)`: inverse distance to rest segments,
  regularized by radius (meters), power 1..8; strongest four influences.
  No visibility, volumetric heat diffusion or anatomy-specific constraints.
- `skin_weights(vertex)`, `set_weights(vertex,joints,weights)`:
  inspect/edit zero-based indices; normalize and keep strongest four.
- `smooth_weights(strength,iterations)`: indexed Jacobi weight smoothing,
  1..16 iterations, no implicit weld.
- `transfer_weights(target,max_distance)`: nearest-surface barycentric
  weight transfer to another rest mesh; errors on misses.
- `skin_pose(pose)`: linear blend skinning, returns a baked Mesh.
  `rest_mesh()` returns the immutable bind geometry as a Mesh.

Skin and pose hierarchies must match exactly. Skinning preserves topology
and attributes, rejects collapsed triangles and non-finite positions,
but has no collision or volume guarantee. Pose data is separate from Mesh.

### Export an actual GLB skin

Define `fn build_skin()` returning a Skin. The separate CLI command
`geomeshy skin model.rhai -o out/model.glb` exports the rest mesh with
glTF 2.0 skin, joint hierarchy, JOINTS_0 (unsigned short VEC4), WEIGHTS_0
(float VEC4), and column-major inverse bind matrices. Attributes follow
original triangle corner order; this initial exporter deliberately uses
flat-shaded, unwelded corners to avoid position/weight mismatches in the
existing smooth exporter. It does not emit animation clips, custom
materials, LOD skins or poses. The normal `build` command still exports
the Mesh returned by build() (baked if skin_pose was used).

Example: [two_bone_skin.rhai](../examples/mesh_modifiers/two_bone_skin.rhai).
Use normal build to compare rest and posed geometry, then skin to export
the actual bind skeleton. No Blender/engine import validation is implied.

### Advanced weight binding and pose blending

- `m.bind_geodesic(rig,seed_sets,radius,power,max_distance)`: explicit
  vertex-index seed array per bone, in insertion order. Edge-graph distance
  replaces Euclidean segment distance. Every vertex must be covered; no
  fallback across disconnected components. Bounded work (2M vertex-bone
  and face-bone products). This is not automatic heat binding.
- `pose.pose_blend(other,t)`: shortest-arc quaternion slerp of local
  rotations and linear interpolation of local translations, t in 0..1.
- `skin.skin_pose_dual(pose)`: dual quaternion skinning with hemisphere
  alignment to the strongest influence. Supports rigid transforms only;
  can reduce twist shrinkage but does not guarantee volume or collision
  freedom. GLB export contains ordinary glTF linear-skinning weights,
  not a dual-quaternion runtime extension.

## Procedural animation and inverse kinematics

`animation_clip(rig,name,duration,mode)` creates a clip of full-pose keys
(time in seconds, duration 0.0001..3600, 1024 keys). Modes: "linear" uses
local quaternion SLERP and linear translation; "step" holds previous key.
`clip.keyframe(time,pose)` inserts/replaces sorted keys. `clip.sample_animation(time,looping)`
clamps or wraps time; holds first/last keyed pose outside keyed interval.
For seamless cycles explicitly repeat the first pose at duration.

`pose.pose_additive(reference,layer,weight)` applies weighted local
rotation/translation deltas on top of the base pose. `pose_blend` remains
available for ordinary crossfades.

`pose.tip_position(bone)` returns the posed rest segment endpoint.
`pose.look_at_constraint(bone,target)` returns a new pose aiming that
segment at a world point by minimum rotation.

`pose.ik_two_bone(root,child,target,pole,tolerance)` analytically solves
two segments (direct parent and child; endpoint is child tip).
Pole is a world-space point. Unreachable targets are clamped and reported.
`pose.ik_ccd(root,effector,target,tolerance,iterations,max_step_deg)`
iterates ancestor joints toward the effector tip (1..128 iterations,
up to 64 joints). Both return a map containing pose, error (meters),
iterations and converged. Neither mutates the input pose. Step limit is
not a joint-angle constraint; no anatomical limits or collision handling.

### Animated GLB export

The existing `skin` CLI now also reads optional `fn build_animations()`
returning an array of AnimationClip values (max 32; matching skin rig,
unique names, nonempty clips). Exports standard glTF animation channels
for absolute local joint translation and XYZW quaternion rotation.
Interpolation is LINEAR or STEP; quaternion signs are aligned between
keys; endpoints are explicitly held at 0/duration. Rejects distinct key
times that collide after float32 conversion. No animation-specific
extension or baked DQ deformation is written. Runtime loop behavior is
a player choice, not a glTF property.

Example: [procedural_animation.rhai](../examples/mesh_modifiers/procedural_animation.rhai).

```powershell
geomeshy build examples/mesh_modifiers/procedural_animation.rhai --out out/animation
geomeshy skin examples/mesh_modifiers/procedural_animation.rhai -o out/animation/animated.glb
```

### FABRIK and explicit hinge constraints

`pose.ik_fabrik(root,effector,target,tolerance,iterations)` solves a fixed-root
chain using forward/backward reaching, then reconstructs local rotations.
Same result map as CCD, preserving segment lengths. Unreachable targets
extend the chain and report residual. A deterministic perturbation handles
straight-chain singularities; there is no pole vector, twist optimization
or in-solver joint constraint. Convergence is not guaranteed.

`pose.limit_hinge(bone,axis,min_deg,max_deg)` removes local swing and clamps
signed twist to the specified interval within -180..180 degrees. Axis is
in parent-local coordinates. Returns a new pose; this is an explicit
post-process and may change the IK endpoint. No anatomical limits are
hardcoded.

### Closed-volume spatial queries

`m.solid_index()` validates closed indexed topology and builds a reusable
BVH. `index.signed_distance(p)` is negative inside, positive outside, zero
within a scale-dependent surface tolerance. `index.contains_point(p)`
tests strict interior. Uses orientation-independent ray parity with
deterministic retries on ambiguous edge hits. Nested shells alternate
solid/void. Requires a simple non-self-intersecting closed surface;
the topology checks do not prove geometric validity. Weld disconnected
seams explicitly before construction. `bvh.unsigned_distance(p)` works
on open surfaces; `bvh.raycast_all(o,d,max,cull)` returns all triangle hits
in sorted order, including coincident hits on shared edges.

### Reusable scalar grids

`sdf::volume_grid(field,lo,hi,step)` samples a bounded regular grid (max 2M
samples). Upper bounds round up to the next lattice point. Grid clones
share the sample array. `grid.dims`, `grid.sample_count`, `grid.grid_eval(p)`
(trilinear, errors outside), `grid.grid_volume(iso)` (approximate midpoint
occupancy), `grid.grid_extract(iso,color,max_triangles)` (direct Surface Nets).
Extraction requires all boundary samples strictly above the iso level,
uses sign-consistent orientation, and rejects invalid vertex links or
open surfaces. It does not smooth, solve ambiguous cells or check global
self-intersections; empty results are allowed. Exact iso/grid coincidences
can fail; adjust origin or resolution. 500k triangle cap. The older
`sdf::mesh` remains unchanged.

### Approximate mesh CSG and volumetric reconstruction

All volume operations take an options map `#{res:0.025,color:0xaaaaaa,
max_triangles:250000}` (defaults; sample cap 2M, triangle cap 500k).
Closed inputs must have valid indexed vertex links and no open boundaries.
They are assumed simple, without global self-intersections. A concatenated
mesh with overlapping components uses parity, not a union; pass them as
separate inputs to the boolean functions.

| Rhai | Purpose |
| --- | --- |
| `m.mesh_to_sdf()` | reusable signed distance field |
| `m.mesh_to_udf()` | unsigned field, including open surfaces |
| `a.mesh_union(b,options)` | sampled union |
| `a.mesh_difference(b,options)` | sampled subtraction |
| `a.mesh_intersection(b,options)` | sampled intersection |
| `a.mesh_smooth_union(b,blend,options)` | polynomial smooth union |
| `mesh_union_many([a,b,...],blend,options)` | up to 16 independent solids, blend 0 for hard union |
| `m.voxel_remesh(options)` | rebuild triangle surface |
| `m.mesh_offset(amount,options)` | dilate or erode |
| `m.mesh_shell(inner,outer,options)` | asymmetric hollow envelope |
| `m.mesh_thicken(thickness,options)` | rounded envelope of open or closed surface |

Use `sdf::volume_grid` with mesh-derived fields to detect non-finite
classification failures. Direct operators choose padded bounds and audit
the extracted topology. Shell/rounded thickness must be at least 2 grid
steps; this does not guarantee preservation of thin features.
Empty results are valid. Reconstruction discards source vertex indices,
layers, colors and skin weights; a new constant color is supplied.
Transfer attributes separately if required. These are sampled operations,
not exact triangle CSG, not globally intersection-checked, and not
guaranteed to reproduce sharp creases. Increasing resolution increases
cost; ambiguous cells may require changing resolution. Example:
[volumetric_operators.rhai](../examples/mesh_modifiers/volumetric_operators.rhai).

## Position-based cloth draping

`m.cloth_state()` creates a reusable CPU simulation state on indexed
triangles. Structural distance constraints use all unique edges; distances
between opposite vertices of adjacent triangles approximate bending.
Equal inverse masses for free vertices; no implicit weld.

- `s.pin_rest(i)`, `s.pin_vertex(i,p)`, `s.unpin_vertex(i)` edit fixed anchors.
- `s.cloth_position(i)` returns a simulated vertex.
- `s.cloth_simulate(options)` or `s.cloth_simulate(solid_index,options)`
  returns a new state with positions/velocities advanced. Defaults:
  dt=1/60 seconds, steps=30, iterations=6, gravity=[0,-9.81,0],
  damping=0.04, stretch=0.95, bend=0.15, clearance=0.005 meters.
- `s.cloth_mesh()` bakes positions, preserving indexed topology and colors.
- `s.cloth_metrics()`: max/mean relative stretch, max speed, pinned count.

Max 50k vertices, 100k triangles, 240 steps and 32 constraint iterations,
plus work budgets. Collision is discrete vertex-to-solid projection,
not continuous collision detection, self-collision, friction, or edge/face
collision. Pinned vertices are not collision-tested. Thin obstacles can
be tunneled through; high stretch, clipping or inverted cloth remains
possible. No material-specific cloth constitutive model or guaranteed
physical accuracy. Example: [cloth_drape.rhai](../examples/mesh_modifiers/cloth_drape.rhai).

## Guide-based strand geometry

Generic curves for hair, fibers, foliage and decoration. Guide functions:

- `blend_guides(a,b,weight,samples)`: arc-resampled interpolation.
- `curl_guide(path,radius,turns,samples)`: transported curl with fixed root.
- `project_guide_root(path,bvh,max_distance,offset,fade)`: nearest-root
  projection with arc-length displacement fade (fraction of guide length).
- `strand_guides(path,options)`: deterministic golden-angle root disk
  with transported clumping, returns arrays of guides.

Geometry: `hair_lock(path,options)` is a closed elliptical taper;
`hair_ribbon(path,options)` is a single-sided open strip;
`hair_bundle(path,options)` generates separately named capped strands.
Shared options: width=0.04, depth=0.015 (full dimensions in meters),
tip_scale=0.08, samples=12, sides=6, twist_deg=0, color. Bundle adds
count=12, spread=0.05 (root disk radius), tip_spread=0.15, seed=0,
max_triangles=100000. Caps count exactly 2*sides*samples per strand;
ribbons 2*(samples-1). Bundle limits: 512 strands, 250k triangles.
No automatic scalp distribution, collision, inter-strand separation,
strand physics, UVs, cards with alpha textures, or grooming library.
Project individual roots explicitly. Example:
[procedural_strands.rhai](../examples/mesh_modifiers/procedural_strands.rhai).

## Facial surface foundation

`coons_patch(bottom,top,left,right,u,v,color)` uses four arc-parameterized polyline boundaries and transfinite interpolation. Bottom/top run left-to-right, left/right bottom-to-top. Corners must match. `patch_network()` creates a bicubic network; `add_patch(name,controls,color)` returns index; `connect_patch(a,side_a,b,side_b,reverse,fit_c1)` declares a seam (sides u0/u1/v0/v1). Optional C1 fitting copies the master boundary and reflects its adjacent control row; `surface_continuity(...)` returns position and derivative error. `build_patches(subdivisions,tolerance,require_c1)` shares indexed seam vertices and audits all declared seams. No implicit proximity weld, global intersection test or general multi-patch C1 optimizer.

### Parametric craniofacial geometry

`cranial_surface(options)` builds a closed continuous envelope using
latitude rings and analytic coupled cheek, brow, orbit, bridge, nasal tip,
alar, nostril-dimple, muzzle and chin volumes. `facial_skin(options)`
replaces three rectangular parameter regions with explicitly shared
eyelid and lip loops and recessed closed cavities. The skin remains one
indexed connected surface. `facial_surface(options)` adds separate
eyeball and ear geometry (toggle eyes/ears). No imported base meshes.

Options: width/height/depth (reference diameters in meters), jaw/cheek/
brow/nose (0..1.5), eye_open/mouth_open (0.05..1), segments (32..128,
multiple of 32), rows (16..64, multiple of 16), skin/lips/cavity/sclera/iris
colors, eyes/ears bool. Y up and +Z forward; base chin at y=0.
`facial_landmarks(options)` returns authored geometry anchors.
`eyelid_surface(outer,center,radius,width,height,color)` creates an
open ring around a globe (width/height are aperture half axes);
`orbital_surface` is its alias, not a separate orbit solver.
`lip_surface(options,samples)`, `nasal_surface(options,u,v)`,
`ear_surface(options,side,samples)` generate isolated regions for studies.
Nostrils are analytic indentations, not through-holes; ears are simplified
helix/concha shapes; iris/pupil use per-face color. Topology is structured
triangular feature loops, not a general quad retopology algorithm.
No intersection guarantees, eye closure, teeth/tongue, facial rig or
automatic fit to a foreign head. Example: [facial_surface_study.rhai](../examples/mesh_modifiers/facial_surface_study.rhai).

### Facial editing

- `m.landmark_fit(source,target,sigma,regularization)`: 1..64 authored paired
  RBF control positions. No automatic detection.
- `m.facial_edge_loops(layer)`: indexed interface rings of named layers.
- `m.adaptive_subdivision(center,radii,target_length,iterations,max_triangles)`:
  conforming local edge splits, 1..8 passes, does not synthesize detail.
- `m.surface_fairing(center,radii,strength,iterations,preserve_features)`:
  masked Taubin-like two-pass smoothing, strength 0..0.8, fixed boundary,
  optional fixed sharp/material seams.
- `m.facial_symmetry(x_plane,tolerance,strength)`: mutual mirrored vertex
  pairs, rejects missing/ambiguous partners; no reconstruction of missing half.
- `base.morph_target(target)`, `target.apply_morph(weight)`,
  `blend_morphs([targets],[weights])`: exact matching indexed topology,
  immutable rest positions, additive deltas, weights -1..1. Baked meshes,
  not glTF morph channels.
- `m.facial_quality(x_plane)`: counts, boundaries, triangle quality and
  reflected nearest-surface error. Not a test of anatomy or aesthetics.

All methods use local geometry checks; no global intersection guarantees.

The head study uses the same authored shape at multiple resolutions. `facial_resolution_study.rhai` compares 32×16 and 64×32 skin grids with matching eye/ear tessellation scaling. The low-resolution complete head has a regression-test ceiling of 2,000 triangles; this is not an artistic quality guarantee. The mouth transition region is wider than the lip outline to avoid a reversed outer band. Rust and Rhai tests cover generated feature interfaces and execute both examples.

## Surface refinement engine

`m.refine_surface(mode,options)` and `m.brush_stroke(mode,path,radius,options)`
perform index-preserving CPU filters. Modes: smooth/laplacian, cotangent
(clamped nonnegative weights), taubin, hc (compensated smoothing), bilateral/polish
(normal displacement with spatial/range weights), relax (tangent redistribution),
despeckle/remove_spikes (median normal-neighbor height threshold), flatten
(explicit plane). A stroke is the continuous swept-radius spatial mask of a
polyline, not a sequence of independent dabs. Use layers to isolate nearby parts.

Options: strength=0.45 (0..0.8), iterations=6 (1..64), feature_angle=75 degrees,
protect_layers=true, optional color_seam (RGB jump threshold; omitted means no
color lock), layers=[] (all; exact names otherwise), range_sigma=0.45 (relative
local edge length), spike_threshold=0.005 m, max_displacement=0 (disabled),
compensation=1.04 (negative Taubin pass multiplier). Flatten requires
plane_point and plane_normal. Open boundaries and unselected/shared vertices
remain fixed. Feature locks are determined once at input. Local edge-length
caps and backtracking reject excessive face rotation/degeneracy; no global
self-intersection checks or exact volume conservation. Indexed connected
topology required; no implicit weld. Existing layer colors, flags and face
indices are preserved by geometry filters.

Convenience: `bilateral_smooth(strength,iterations)`,
`taubin_smooth(lambda,mu,iterations)` (mu <= 0, |mu|/lambda <= 1.1),
`remove_spikes(threshold)`. `smooth_colors(strength,iterations)` or
`smooth_colors(options,color_sigma)` blends neighboring face colors without
moving vertices; protected layer/feature/color boundaries remain separated.
`shade_smooth()` is separate visual normal/color interpolation.

### Volume compensation and comparison study

`m.preserve_volume(reference,amount,options)` requires identical indexed
topology and winding. It computes each closed component's signed volume
relative to a local origin and applies a bounded volume-gradient correction
towards the reference (amount 0..1). Open components are unchanged; fixed
vertices stay fixed; a correction can stop early if locked or unable to
reduce the residual. This is not exact volume restoration or a collision
solver. Reference volume and topology must be meaningful; do not use
across remeshing or for overlapping components as a union-volume estimate.

Example: `examples/mesh_modifiers/surface_refinement_study.rhai` compares
the same seeded irregular sphere with bilateral, HC and volume-compensated
geometry. All four retain identical source connectivity.

### Reusable refinement masks and adaptive polish

Masks retain exact source positions and topology; `mask_rebind(mesh)`
explicitly transfers indices to matching connectivity after a position edit.
`m.spatial_mask(path,radius)`, `m.geodesic_mask(seed_indices,radius,options)`,
`m.roughness_mask(low,high,options)` create compact masks. Geodesic propagation
uses edge distances and treats locked vertices as barriers. Seed indices
must be free, not protected; disconnected components do not influence one
another. `mask_feather(radius,options)` expands/feathers along the same graph;
`mask_combine(other,mode)` supports union, intersection, multiply, subtract;
`mask_invert()`, `mask_stats()`, `mask_weights()` (50k output cap).

`m.refine_masked(mode,mask,options)` applies any filter.
`m.geodesic_polish(seeds,radius,options)` is a bilateral shortcut.
`m.adaptive_polish(low,high,feather_radius,options)` detects local
high-frequency roughness once on the input, feathers the mask (0 disables),
then applies bilateral smoothing. Low/high are dimensionless normalized
normal residual thresholds, not meters. Smooth curvature tends to cancel
but irregular tessellation and small intentional details can also be
detected. `m.inflate_masked(mask,amount,options)` is signed normal
displacement (amount in meters before strength/weight); respects locks and caps.
All masks refer to indexed vertices, not UVs. No automatic seam weld or
global collision guarantee.

### Filtered normal reconstruction and diagnostic preview

`m.normal_polish(sigma_degrees,normal_passes,options)` or
`m.normal_polish(mask,sigma_degrees,normal_passes,options)` filters
adjacent face normals with angular Gaussian/area weights, then fits
vertices to the filtered planes through original face centroids.
This modifies actual geometry rather than just shading. Open boundaries,
protected features, selected layers and optional color seams are respected.
Sigma 1..90 degrees, 1..16 normal passes. Fixed original plane centers
reduce drift but do not guarantee volume restoration. It is a bounded
explicit local reconstruction, not a global least-squares solver.

`m.mask_preview(mask)` creates a diagnostic copy with per-face colors
interpolated from mean vertex mask weight (blue = low, orange = high).
It does not change original geometry. Do not use the diagnostic copy as
the final textured asset. Example: `adaptive_refinement_study.rhai`.

### Graph multiscale polish and repair

`m.multiscale_polish(levels,gains,normal_only,options)` (or with a mask
as first argument) decomposes positions into difference-of-diffusion
bands and retains the coarsest base. Levels are cumulative graph
diffusion passes, strictly increasing in 1..128 (max 8); gains 0 removes,
1 preserves, 2 enhances. E.g. [1,4,12], [0.1,0.7,1.0] suppresses
fine detail more than broad detail. These are graph scales, not meters,
wavelets on uniform sampling, or a mesh LOD hierarchy. Normal-only
projects the combined displacement onto input vertex normals.
`m.detail_energy(levels,options)` reports RMS/max band displacement.

`m.repair_patch(mask,solve_steps,screen,options)` solves a masked
harmonic interpolation with healthy boundary anchors (1..256 Jacobi
steps, screening 0..10). Soft mask weights add a positional anchor to
the original surface. Entire unanchored unknown components are rejected.
This repairs existing vertex positions, not missing faces or anatomy.
`m.restore_patch(reference,mask,options)` restores selected vertices from
an explicitly provided reference with identical connectivity.
`m.refine_mask(weights)` creates explicit per-vertex mask weights.
All operations retain face indices, colors and layer flags and use
bounded target fitting. No global collision or guaranteed curvature
continuity; harmonic repair can flatten intended curvature.

### Quantitative before/after diagnostics

`m.refinement_report(reference,options)` requires exact matching
connectivity. Reports moved vertices, RMS/p95/max displacement in meters,
maximum face-normal rotation, surface areas, min/mean triangle quality,
normalized roughness RMS (same original protection set for both meshes),
closed-component absolute volume sums and max relative signed-volume
change across components. Volume fields are unit/null for open meshes;
relative volume is also unavailable for near-zero reference volume.
Volumes of overlapping closed components are not union volumes.

`m.surface_deviation(reference,max_samples)` supports different topology
through bidirectional nearest-triangle queries. Deterministic vertex and
centroid subsampling, 1..50k samples per direction; reports RMS and sampled
maximum, not a certified Hausdorff distance. Neither report checks global
intersection, anatomy or aesthetics. Example:
`examples/mesh_modifiers/multiscale_refinement_study.rhai`.

## Mesh repair engine

`m.repair_audit(min_area)` counts invalid vertices/faces, degenerate
and duplicate indexed triangles, unused vertices, boundary edges,
nonmanifold edges and winding conflicts. Edge counts exclude rejected
faces. `valid_vertex_links` checks the original input, not geometric
intersection. Areas are in square meters. `m.sanitize_mesh(min_area)`
drops invalid/degenerate/duplicate indexed faces and compacts unused
vertices, keeping the first surviving face's attributes. It can return
nonmanifold or inconsistently oriented topology: audit again.
`m.repair_winding(outward)` propagates consistent winding across edges;
rejects nonmanifold/nonorientable geometry. With outward=true each closed
component is oriented outward independently, not nested cavity-aware.
`m.remove_small_components(min_faces,min_area)` drops edge-connected
islands below both thresholds (area=0 disables area criterion); keeps
the largest if all would be removed. Use carefully on accessories.
No implicit weld, nonmanifold surgery or self-intersection resolution.

### Contact detection and guarded hole filling

`m.self_intersections(tolerance,max_hits)` uses a bounded sweep along
the largest coordinate extent, AABB rejection and separating-axis
triangle contact tests. Includes coplanar overlaps and boundary contacts;
tolerance is in meters. Returns original face-index pairs, coplanar
flag, candidate count and truncated flag. **All pairs sharing any
vertex index are skipped**; adjacent overlaps can be missed.
Floating-point tolerances, not exact predicates. Does not detect
containment without surface contact. Max 200k faces, 10M broad-phase
comparisons, 50k returned pairs; budget exhaustion errors. A zero-hit
report is not a proof of watertightness or globally valid geometry.
`m.intersection_preview(tolerance,max_hits)` recolors detected faces.

`m.boundary_info()` returns each loop index, vertex count, perimeter,
bounding-box diagonal and maximum distance to the Newell plane.
`m.fill_small_holes(options)` returns a map with mesh, filled, skipped
and rejected (original loop index and reason). Defaults:
max_perimeter=0.1 m, max_vertices=64, planarity=0.001 m, max_holes=8
(attempts), contact_tolerance=1e-9 m, color=0xcccccc. Uses existing
concave ear-clipping cap, rejects invalid links, duplicate triangles
and detected new nonadjacent contacts. Does not fill large/nonplanar
holes, distinguish intentional openings, or guarantee adjacent-face
nonintersection. Inspect every cap; no automatic filling by default.

### Explicit face excision

`m.face_indices_facing(direction,angle)` returns original indexed face
IDs facing within angle 0..90 degrees of the direction. `m.excise_faces(ids)`
removes exactly those faces and compacts vertices, rejecting empty or
invalid vertex-link topology. Face indices change after removal: recompute
contact diagnostics before another repair. No automatic deletion of one
side of an intersection; the caller chooses what to remove.
Example: `examples/mesh_modifiers/mesh_repair_study.rhai` demonstrates
a removed cap, a guarded repaired cap and colored contact diagnostics.

## Advanced artistic refinement

Artist-directed CPU operators build on the existing feature-aware refinement
engine. A mask is bound to exact rest positions and connectivity. Create one
using spatial_mask, geodesic_mask or refine_mask, and explicitly rebind it
after position-only edits. Recreate it after subdivision.

| Rhai call on a mesh | Meaning |
| --- | --- |
| sculpt_clay(mask, amount, options) | Signed normal relief, in meters |
| sculpt_flatten(mask, point, normal, options) | Target an explicit plane |
| sculpt_scrape(mask, point, normal, options) | Remove only the positive side of a plane |
| sculpt_pinch(mask, point, axis, options) | Tangentially pull toward an authored line |
| sculpt_sharpen(mask, gain, options) | Amplify local normal residual; gain 0..2 |
| sculpt_grooves(mask, origin, across, wavelength, depth, options) | Periodic directional troughs; negative depth produces ribs |
| sculpt_layer(edited, mask, gain, options) | Blend an independently saved same-topology edit, gain 0..1 |
| subdivide_detail(mask, min_weight, max_edge, max_triangles, options) | One conforming indexed edge-split pass, longest eligible edges first |
| material_boundary_mask(threshold, include_layers, options) | Detect shared indexed edges with RGB or group discontinuities |
| paint_masked_hard(mask, color, cutoff, options) | Recolor selected faces by mean mask weight without diffusion |

Use existing options: layers selects exact group names, feature_angle locks
sharp indexed edges for sculpting, protect_layers and color_seam lock
material boundaries, max_displacement caps movement, and strength and
iterations control convergence. Brush targets are frozen in rest space, so
iterations converge rather than accumulating the requested displacement.
Clay, planes, grooves and other geometry edits preserve indices and metadata;
local step caps/backtracking can reduce the requested movement.

Subdivision keeps original piecewise-linear geometry, propagates face
colors and groups, splits shared indexed edges consistently and respects
the explicit triangle budget (250k maximum). It does not infer new curvature
or repair geometric seams between disconnected indexed components. The edge
length is a selection threshold, not a guaranteed post-pass maximum. Sculpt
or project after increasing resolution. A new mask is necessary because
connectivity and vertex indices change.

For hair, use the strand engine to form locks, then author a local mask and
directional grooves. For clothing, combine cloth draping with directional
ribs or troughs near compression regions. These periodic details are not
a physical wrinkle solver. For eyes/jaw, use facial landmarks and explicitly
authored masks/planes; there is no automatic anatomical classifier.
Hard painting changes face colors; renderers may still interpolate colors
on smooth layers. Use separate garment/trim groups where a truly crisp
material break is required.

Example: [artistic_refinement_study.rhai](../examples/mesh_modifiers/artistic_refinement_study.rhai).
Use refinement_report, surface_deviation, repair_audit and fixed-view renders
for evaluation; self-intersection checks are separate. The layer operator is
position-only blending, not a multiresolution hierarchy. UV/tangent-space
normal-map baking, automatic physical wrinkles and autonomous aesthetic
scoring are follow-up work, not provided by this API.

## Mathematical craniofacial V2

The existing facial_surface, facial_skin, cranial_surface and facial_landmarks
accept an opt-in mathematical:true option. Legacy behavior remains the
default. Geometry is authored procedurally, not imported.

| Option | Default | Allowed | Meaning |
| --- | --- | --- | --- |
| mathematical | false | boolean | Enable the V2 style |
| skull_exponent | 2.4 | 2..3 | Front Lame section exponent |
| jaw_exponent | 3.6 | 2..4.5 | Lower-face section exponent |
| plane_strength | 0.35 | 0..0.8 | Jaw and cheek plane influence |
| eye_gap_ratio | 1.0 | 0.8..1.4 | Inner canthus gap / projected canthus width |
| eye_scale | 1.12 | 0.95..1.25 | Relative eyeball radius |
| eye_tilt_deg | 6 | -10..12 | Mirrored outer canthus tilt in degrees |
| mouth_width_ratio | 0.36 | 0.30..0.42 | Inner lip corner width / reference head width |

The head uses a smoothly varying Lame front cross section, analytically
weighted cheek/jaw planes, and an odd angular warp near the nose. The eye
center is solved by bounded bisection on the head envelope. Independent
cubic Bezier upper/lower lid profiles are rotated and projected onto the
same eyeball sphere. These targets refer to analytic canthi, not rendered
pixel distances or the maximum horizontal aperture extent.

facial_proportions(options) returns measured analytic eye_gap_ratio,
eye_gap_m, eye_width_m, mouth_width_ratio, head_width_ratio, head_depth_ratio
and jaw_landmark_width_ratio. Head width/depth ratios use reference
dimensions, not measured mesh bounding boxes. The extended landmark set
includes sampled eyelid/lip loops, jawline, lateral head and cranial anchors;
they are not detected mesh vertices or medical landmarks.

Example:
[mathematical_face_v2.rhai](../examples/mesh_modifiers/mathematical_face_v2.rhai).

From a Windows PowerShell session at the repository root:
```powershell
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/mathematical_face_v2.rhai --out out/face_v2
```

This is an artistic starting point, not an objective attractiveness score.
Extreme combinations can require adjustment; inspect front/profile/three-
quarter views and check mesh contacts before accepting a model. Existing
Gaussian nose and mouth volumes and facial topology remain in use.
General multi-view image fitting, statistical face models, a global
constrained optimizer and anatomically complete nose/lip/ear reconstruction
are not included in this version.

## Anatomical facial engine V3 (experimental)

V3 is a separate procedural approach, not a replacement for facial_surface.
It avoids rectangular eye/mouth patches by extracting a single scalar field
with a monotone cubic Hermite cranial loft (13 horizontal anatomical
sections), region-varying superellipse cross sections and continuous front
relief for the brow, orbital hollow, cheek, jaw, nasal bridge/tip/ala,
philtrum, lips and chin. The external ear is blended with the field and its
concha is carved with smooth CSG.

### Rhai API

- anatomical_face_v3(options): extract one connected, closed, smooth-shaded
  head using the bounded VolumeGrid, or return an error.
- anatomical_face_field(options): return the metric scalar field for custom
  procedural composition. It is not a true Euclidean SDF.
- anatomical_face_v3_landmarks(options): solve surface points at authored
  anterior anatomical X/Y anchors. Not vertex indices or a medical model.

| Option | Default | Range |
| --- | --- | --- |
| height | 0.28 m | 0.10..0.50 m |
| width | 0.202 m | 0.60..0.84 times height |
| depth | 0.224 m | 0.62..0.94 times height |
| jaw, cheek, brow, nose, lip | 1.0 | 0.65..1.35 |
| eye_open | 0.65 | 0.35..1 |
| eye_gap_ratio | 1.0 | 0.85..1.15 |
| eye_tilt_deg | 6 | -5..12 |
| ears | true | boolean |
| res | 0.0032 m | 0.008..0.04 times height; grid limits also apply |
| max_triangles | 200000 | 1000..500000 |
| color | neutral gray | RGB |

Reference width and depth control scale, not exact bounding-box dimensions.
The default is a clay sculpt, with eyelid and ocular relief integrated in the
surface rather than separate eyeballs or open eye and mouth cavities. Nostril
depressions are relief, not through-holes. No rig, skin weights, separate
facial muscle meshes, anatomical optimizer or general retopology solver yet.

The engine rejects invalid or disconnected output and obeys the existing
2M grid sample limit and explicit triangle budget. Lower res means more
resolution and greater CPU/memory cost. It does not silently decimate.
Some lattice configurations may be ambiguous; the engine tries deterministic
origin shifts for Surface Nets, then extracts the original grid with a
conforming six-tetrahedra-per-cell split. This preserves distinct crossing
edges, uses global edge IDs and checks vertex links, winding, closedness and
the single-component contract. The fallback is piecewise-linear, not the
same geometry or triangle count as Surface Nets. Exact/near endpoint
crossings are clamped by at most 1e-5 of the lattice edge length to avoid
coincident vertices. Explicit triangle budgets remain hard limits; neither
resolution nor topology checks are relaxed. The default budget is now 200k,
and the 2.8 mm HQ example explicitly specifies 250k. An independent Python
reconstruction of the HQ sampled field produced 205752 fallback triangles
and zero indexed edges with incidence other than two; this is not a
substitute for the Rust tests or rendering the actual result.

From the repository root in PowerShell:
```powershell
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/anatomical_face_v3.rhai --out out/face_v3
```

Use neutral material and inspect front, profile and three-quarter views.
The preset is an experimental artistic approximation, not a claim of
perfect anatomy. Do not infer artistic quality from manifoldness alone.

## Anatomical facial V4 — orbital anatomy and implicit surface polish

V4 is opt-in and reuses the V3 cranial loft, jaw, nose, mouth and ears.
It replaces the previous ocular relief with a smooth implicit socket,
an anterior almond-shaped channel defined by the upper/lower lid curves,
and two independent spherical eyeballs. Skin remains a connected closed
solid; the two eyeballs are separately named closed components. Actual
skin triangle distance at each globe center must exceed its radius.
This is a local eye/skin clearance guarantee, not global collision testing.

Rhai:
- anatomical_face_v4(options, polish_iterations): neutral clay skin and globes.
- anatomical_face_v4(options, polish_iterations, sclera, iris): optional
  per-face iris/pupil color on the sphere; not a texture or corneal shader.
- anatomical_face_v4_field(options): skin-only implicit field.
- mesh.implicit_surface_polish(field, step, passes, strength): position-only
  tangential relaxation and bounded Newton projection. Fixed open boundaries;
  per-vertex local face rotation/area checks and final original-face audit.
  Use only with the field that generated the input mesh.

V4 uses the existing V3 option map, with the tighter requirement
res / height <= 0.014 and sufficient distance between orbital centers.
The triangle cap includes the two eyeballs (10240 triangles reserved).
The gray HQ example retains V3 dimensions, controls, 2.8 mm resolution and
250k cap. V4 allows 0..4 polish passes; the generic operator allows 1..8
and strength 0..0.5, subject to a bounded work budget. Zero strength is
identity. No global collision check or guarantee of uniform triangle
quality. The local smoothing can decline individual vertex moves rather
than introduce inverted faces. The skin field is approximate, not a true
Euclidean SDF.

An independent Python numerical reconstruction of the HQ field counted
225660 skin triangles with the tetrahedral fallback, plus 10240 globe
triangles. It found no negative samples on the domain boundary and one
6-connected negative lattice component. These are proxy observations,
not execution of the Rust implementation or artistic approval.

Run from the repository root in PowerShell:
```powershell
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/anatomical_face_v4.rhai --out out/face_v4
```
Inspect front, profile and three-quarter views. Nose/lip reconstruction,
cornea/tear duct geometry, independent animated lids and rigging are
subsequent work.

## Anatomical facial V5 — nasal/labial refinement and landmark fitting

V5 is opt-in and composes the existing V4 orbital CSG and extraction
with localized anterior warps of the accepted V3/V4 cranial field.
The upper and rear cranial loft, ear construction and orbital algorithm
are retained. No imported mesh or new dependency.

The V5 detail map accepts:

| Option | Default | Range |
| --- | --- | --- |
| nasal_width | 1.0 | 0.8..1.2 |
| nasal_tip | 0.9 | 0.65..1.25 |
| nostril_radius | 0.017 | 0.014..0.022 times head height |
| lip_width | 1.0 | 0.8..1.2 |
| lip_fullness | 0.8 | 0.5..1.25 |
| philtrum | 0.75 | 0..1 |
| jaw_plane | 0.55 | 0..1 |
| cheek_plane | 0.45 | 0..1 |
| muscle_definition | 0.40 | 0..1 |
| nostrils | true | boolean |

The nasal and lip widths scale the newly authored localized relief and
landmark locations, rather than enforcing exact dimensions on the complete
surface. The nostrils are exterior-connected blind capsule pockets carved
with smooth CSG; they do not model the airway. The radius must be at least
1.2 sampling steps. Set nostrils:false to inspect the uncut surface.
Muscle definition is a geometric approximation, not independently riggable
muscles. The mouth remains a closed-mouth sculpt; no teeth, tongue or
interior oral cavity. Skin and eye geometry retain the V4 topology and
clearance audits; they do not receive a general intersection guarantee.

### Rhai interface

- anatomical_face_v5(face, detail, polish_passes): gray/monochrome sculpt.
- anatomical_face_v5(face, detail, polish_passes, sclera, iris): colored globes.
- anatomical_face_v5_field(face, detail): implicit skin field, no eyeballs.
- anatomical_face_v5_landmarks(face, detail): 25 authored points in meters,
  sampled from the pre-orbital, pre-nostril relief. They are not detected
  image landmarks or necessarily points of the final cut skin.
- facial_preset_v5(name): returns a map with face and detail maps.
  Names: neutral, angular, anime, soft, heroic, elder.
- fit_facial_landmarks_v5(face, detail, targets, passes): deterministic
  bounded coordinate search. Returns face, detail, initial_error,
  final_error, evaluations and accepted_steps.

The fitter optimizes 13 shape parameters against 1..25 named targets in
the same metric head coordinate system. It minimizes RMS Euclidean error
normalized by fixed head height; it does not infer targets from images,
fit pose, or prove the resulting mesh is valid. Passes: 1..12; at most
26 candidate evaluations per pass plus the initial evaluation.
Candidate failures do not replace a valid best candidate. Inspect the
final mesh after fitting. Dimensions, grid resolution and triangle budget
remain fixed.

### Example commands (PowerShell, repository root)

```powershell
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/anatomical_face_v5.rhai --out out/face_v5
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/anatomical_face_v5_anime.rhai --out out/face_v5_anime
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/facial_fit_v5_study.rhai --out out/face_v5_fit
```

The initial V5 angular example uses 3.2 mm sampling and an explicit total
250k triangle cap, compared with the V4 HQ example at 2.8 mm. This is an
explicit experimental preset choice, not automatic coarsening. To compare
at identical sampling, change res to 0.0028; the cap still applies and the
build may reject it. The six presets have not been visually calibrated.

## Calibrated multi-view facial fitting

Fit the V5 procedural shape to manually supplied 2D landmarks. Each view
has a fixed calibrated camera; the model minimizes a confidence-weighted
Huber loss over normalized reprojection residuals, with optional shape
regularization. Cameras are not optimized and no images or external meshes
are loaded by the Rust engine.

Camera map fields:

| Field | Meaning |
| --- | --- |
| yaw | degrees; 0 front (+Z), +90 looks from +X |
| pitch, roll | degrees, default 0 |
| scale | pixels per meter for orthographic, focal length in pixels for perspective |
| cx, cy | pixel location of projected pivot |
| pivot | metric point; default [0,0.14,0] |
| distance | camera distance from pivot in meters; omit for orthographic |

Coordinates are original image pixels, origin top-left, Y downward.
Landmark L means negative model X, R positive model X. Use only visible
anchors. The 25 V5 landmarks are analytic pre-cut anchors, not measured
vertices of the final eyelids or nostrils. Camera calibration and alignment
must match the supplied reference; orthographic scale can be estimated as
pixel head height divided by head height in meters.

Rhai functions:

- project_facial_landmarks(face, detail, camera) -> map of named [u,v].
- triangulate_facial_point([{camera,point}, ...]) -> metric Vec3.
  Point is [u,v] or [u,v,confidence]. Uses weighted ray least squares,
  rejects parallel or ill-conditioned geometry; does not reject every
  possible noisy correspondence.
- fit_facial_multiview(face, detail, views, config) -> map. Each view
  has camera, normalization (reference head height in pixels), optional
  weight (default 1), and landmarks (name -> [u,v] or [u,v,confidence]).
  Provide 2..8 views, at least two nonparallel active camera directions,
  four distinct active anchors and at least one active anchor in each view.
  Confidence is 0..1. Config: passes 1..16, huber 0.001..0.25,
  regularization 0..0.1. Defaults: 8, 0.025, 0.0001.

Fit returns face, detail, initial_loss, final_loss, initial_rms, final_rms,
per_view_rms, evaluations and accepted_steps. The loss is nonincreasing
by construction; unregularized RMS and individual view errors need not
decrease on every accepted step. Shape dimensions, camera parameters,
mesh resolution and budget are fixed. At most 26 trials per pass plus
initial and final evaluations. No silhouette, image-feature or visibility
inference, automatic camera calibration, or guarantee of unique recovery.

### Reference annotation workflow

Open tools/facial-reference-annotator.html in a browser locally. Load front
and profile references, set the camera fields, click each visible landmark
and export the generated .rhai file. Images stay in browser memory; no
network calls or dependencies. The tool provides manual calibration and
does not automatically detect landmarks. Use aligned references of the
same identity/pose. Build the script with the normal CLI and inspect the
actual mesh in multiple views.

Synthetic example (PowerShell):

```powershell
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/facial_multiview_study.rhai --out out/face_multiview
Start-Process .\tools\facial-reference-annotator.html
```

This is a calibrated landmark fitting foundation, not an end-to-end neural
image-to-3D reconstruction system. The V5 mesh validation still applies
after fitting; a low fitting error does not guarantee a valid or attractive
mesh.

## Facial contour fitting and orthographic calibration

This extension reuses the V5 procedural field and the calibrated multiview
camera model. It does not import a mesh, run neural inference or perform
differentiable rendering. It samples the actual implicit skin field with
bounded uniform ray samples; the field is not assumed to be a true SDF.

### Calibration

`calibrate_facial_camera(face, detail, seed, targets)` estimates the
orthographic scale, in-plane roll and image center from 3..25 named 2D
anchor observations and the current procedural 3D anchors. Yaw, pitch
and pivot are fixed. Non-collinear active correspondences are required.
Returns camera, rms_pixels, max_error_pixels and active_points. Incorrect
reference correspondences or a mismatched initial face can bias calibration.
No perspective calibration, automatic landmark detection or lens distortion.

### Raster and metrics

A raster map contains crop: [left,top,width,height] in original pixels,
width/height: 16..64 samples each, depth_samples: 24..96. The renderer
samples the skin only (no separate eyeballs, hair, neck or accessories).
Target rows contain # (foreground) and . (background). They must contain
both foreground/background with at least one background border pixel
around the entire mask. Use the same crop and camera for both sides.

- render_facial_silhouette(face,detail,camera,raster) returns binary rows.
- compare_facial_silhouette(face,detail,camera,raster,rows) returns
  iou, soft_iou, mean_absolute_error, boundary_chamfer and
  predicted_touches_border. Chamfer is the symmetric mean nearest boundary
  pixel-center distance divided by raster diagonal. Internal native
  coverage is continuous; Rhai target rows are binary.

### Joint optimizer

fit_facial_contours(face,detail,views,config) accepts 2..4 nonparallel
calibrated views. Each view includes camera, raster, rows, optional
weight (0.001..100), normalization (head height in pixels, defaults to
crop height), and optional landmarks with the existing [u,v,confidence]
format. Eight bounded controls: width/height, depth/height, jaw, cheek,
nose, nasal_tip, jaw_plane and cheek_plane. Height, cameras, mesh sampling
resolution and triangle cap are fixed.

Config: passes 1..6, silhouette_weight 0.01..100, landmark_weight 0..100,
regularization 0..1, sample_budget 1..30000000. Defaults: 3, 1, 2, 0.005,
8000000. A conservative field-sample bound is checked before fitting;
actual work also includes bounded landmark evaluations and validation.
The loss combines soft IoU, mean absolute coverage error, crop-border
penalty, normalized squared landmark residuals and a shape prior.
Only the combined loss is guaranteed nonincreasing. Individual metrics
can worsen. Returns face/detail, initial_loss/final_loss,
initial_metrics/final_metrics, initial_landmark_rms/final_landmark_rms,
evaluations, accepted_steps and sample_upper_bound.

Open tools/facial-silhouette-annotator.html locally to mark a closed
head outline and export mask rows and crop. Combine those with calibrated
camera data from the previous landmark annotator. Remove hair/neck and
accessories from reference masks. The tool does not segment images or
validate every possible self-crossing outline.

PowerShell synthetic study:
```powershell
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/facial_contour_fit_study.rhai --out out/face_contours
Start-Process .\tools\facial-silhouette-annotator.html
```

The coarse raster can miss narrow features; this is a shape fitting proxy,
not a guarantee of exact silhouette reproduction or artistic quality.
Build the final V5 mesh and inspect actual multi-view renders and geometry.

## Level-zero base mesh and curvature

Prefer establishing primary form before adding small features or increasing
resolution. These tools operate on a procedural reference mesh; they do
not infer missing anatomy or correct an aesthetically poor reference.

### Curvature

- curvature_report(options): counts of reliable estimates and vertices,
  mean signed and maximum absolute principal curvature in inverse meters.
- curvature_mask(low,high,options): smooth mask from maximum absolute
  principal curvature; unreliable/locked vertices are assigned zero.
- curvature_relax(scale,options): tangent redistribution damped along
  strongly curved directions; scale 0..100. Preserves connectivity,
  protected boundaries, selected layers and optional color seams, using
  checked local steps and the final original-face check.

The symmetric tangent normal derivative is estimated by weighted local
least squares. Its eigenvalues are signed principal curvatures. Outward
convex spheres have positive curvature with this convention. Noisy
normals and irregular sampling can bias estimates. This is not a full
anisotropic remesher or adaptive implicit extractor.

### Base mesh selection

mesh.build_base_mesh(config) runs existing QEM reduction, considers
bounded curvature relaxation and source-surface projection, and returns
the lowest-scoring acceptable candidate. It does not raise the budget
or return an over-budget fallback.

| Option | Default |
| --- | --- |
| target_triangles | 2000 |
| max_sample_error | 0.035 |
| max_rms_error | 0.012 |
| max_bounds_error | 0.02 |
| max_anchor_error | 0.02 |
| min_quality | 0.005 |
| samples | 4096 per direction |
| polish_passes | 2 |
| anchors | [] |

Distances are normalized by source bounding-box diagonal. The four
distance tolerances must be greater than zero and at most 0.25. The
triangle target is 4..250000, samples 128..50000, polish passes 0..4,
anchors at most 64 world-space surface points. Anchors must lie near the
reference. Each candidate must satisfy the triangle cap, sampled
bidirectional deviation, bounds error, anchor error and minimum triangle
quality limits, preserve named groups, and pass vertex-link validation
and the sorted per-component Euler/boundary-loop signature check.

The report contains mesh, method, source_triangles, triangles,
normalized_max_error, normalized_rms_error, normalized_bounds_error,
normalized_anchor_error, min_quality, mean_quality, candidates_evaluated.
Sampling is not an exact Hausdorff bound; nearest-surface anchor distance
does not enforce exact vertex correspondences, and the topology checks
do not establish global collision freedom. The source mesh remains
unchanged. QEM can fail under protected seam/topology constraints.
No UV, rig or morph transfer, quad layout or microdetail baking.

Examples (PowerShell):
```powershell
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/level_zero_face.rhai --out out/level_zero_face
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/level_zero_shape_study.rhai --out out/level_zero_shape
```

The face example is a 2000-triangle target, not a measured result.
Inspect front/profile/three-quarter renders and the actual wireframe.
If constraints reject a model, correct the underlying primary form or
explicitly reconsider the budget/tolerances; do not silently relax them.

## Direct primary face cage

`primary_face_cage(options)` generates a direct closed, symmetric procedural
head: 24 anatomical bands, 40 angular columns and two poles, exactly 962
vertices and 1920 triangles. No SDF grid, QEM reduction or imported base.
The front half receives 24 angular intervals; the rear receives 16.
Mirrored triangle diagonals maintain the bilateral layout.

Reuses the V3 option map for dimensions, jaw, cheek, brow, nose, lip,
eye_gap_ratio, ears, color and max_triangles. The standard option validation
still applies. Resolution, eye_open and eye_tilt_deg do not control the cage:
there are no eyelid cuts or separate eyeballs. Ears are integrated primary
masses rather than detailed pinnae. The cage is not an animation-ready
orbital/labial edge-loop topology or an automatic retopology solver.

The example is a separate artistic experiment, not a replacement for
V3/V5. Topology and positive volume are checked at generation; visual
quality, global self-intersection and anatomical accuracy are not guaranteed.
Inspect front, profile and three-quarter views and wireframe before
building secondary features.

```powershell
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/primary_face_cage.rhai --out out/primary_face_cage
```

## Topographic face research study

`topographic_face_study(width,height,depth,color,smooth)` generates an
original 274-vertex, 544-triangle closed face prototype. Width, height and
depth are metric scaling parameters. The model uses authored midline,
lateral contour and anatomical feature nodes, a fixed front triangulation
computed from their 2D positions, bilateral reflection and a connected
posterior cap. It has no external geometry dependency. Flat shading
(default in the example) exposes planes. Passing true enables smooth
shading without changing the geometry.

Research foundations:
- DeCarlo, Metaxas and Stone (1998), [An Anthropometric Face Model using Variational Techniques](https://doi.org/10.1145/280814.280823).
  The paper motivates anthropometric constraints and reference-relative
  variational fairing over a parametric surface.
- Wisetchat, Stevens and Frost (2024), [Facial modeling and measurement based upon homologous topographical features](https://doi.org/10.1371/journal.pone.0304561).
  The paper motivates independent anatomically meaningful topographic
  attributes on a subdivision control mesh.
- Li, Ma and Feng (2017), [Facial conformation modeling](https://doi.org/10.1080/16864360.2016.1273583).
  Hierarchical measurements and localized radial-basis deformation
  motivate later fitting controls.

This prototype is not a replication of the complete scientific methods.
The coordinates are original artistic hypotheses, not measured human
population means or a copied research template. It does not implement
the full variational solver, constrained feature-edge triangulation,
B-splines, separate globes, ears, neck or animation-ready edge loops.
The initial Python numerical prototype produced 274 vertices, 544
triangles and 816 edges with consistent two-face incidence and winding.
This is an independent check, not a Rust build or aesthetic validation.

Next research stages: explicitly tag anatomical ridge curves, encode
target measurements and plane normals, implement reference-relative
bending/stretching regularization, then fit against calibrated front
and profile references while keeping the primary geometry clean.

```powershell
cargo run --locked --release -p geomeshy-cli --bin geomeshy -- build examples/mesh_modifiers/topographic_face_study.rhai --out out/topographic_face
```

## Topographic human body study

`topographic_human_body(height, build, color, smooth)` generates an
original full-body primary-form A-pose study. Height is 1.2..2.4 meters;
build is 0.85..1.15 (relative torso/limb mass), not an anthropometrically
calibrated body-fat or muscle index. Color is RGB; smooth controls shading
only, not positions or topology.

The body uses explicit anatomical cross-section control coordinates at
the pelvis, waist, ribs, pectorals, clavicle, neck, deltoids, upper/lower
arms, thighs, knees, calves, ankles and feet. Shoulder openings and the
shared sagittal crotch seam connect the limb loops to the torso without
overlapping independent primitive meshes. The existing topographic head
has its bottom fan removed and is stitched to the neck. A monotone loop
zipper, face orientation propagation, unused-vertex compaction and
vertex-link validation maintain one closed, orientable indexed surface
with Euler characteristic two.

The neutral construction has 866 vertices and 1728 triangles. The hard
cap is 2000 triangles. An independent numerical reconstruction of the
neutral coordinates/connectivity yielded 2592 edges, zero invalid edge
incidences or winding conflicts, one connected face component, and
positive absolute volume of approximately 0.06923 cubic meters at 1.8 m.
This is not execution of the Rust code or an artistic quality assessment.
No global self-intersection check, rig, UV map, fingers, detailed ears
or genital anatomy. The stylized mitten hands and planar feet are
deliberately primary-form placeholders. The reference head is retained,
not an idealized replacement. Coordinates are authored geometric
hypotheses, not population measurements. Do not claim animation-ready
edge loops or exact symmetry of triangulation.

PowerShell from repository root:

```powershell
cargo build --locked --release -p geomeshy-cli --bin geomeshy
.\target\release\geomeshy.exe build examples/skeleton/topographic_human_body.rhai --out out/topographic_body
.\target\release\geomeshy.exe build examples/skeleton/topographic_human_body_smooth.rhai --out out/topographic_body_smooth
```

Inspect front, side and rear anatomy before adding secondary features.

## Topographic human body V2

`topographic_human_body_v2(options)` generates the next experimental
primary-form A-pose. It retains the original topographic face and shared
surface stitching, with adjusted head/neck proportions and a new torso
and limb parameterization. V1 remains available and unchanged.

Research motivation:
- Scheepers et al. (1997), [Anatomy-based modeling of the human
  musculature](https://doi.org/10.1145/258734.258827): separate skeletal
  structure and the shape of surrounding muscle.
- Nedel and Thalmann (1998), [Modeling and deformation of the human body
  using an anatomically-based approach](https://graphsearch.epfl.ch/en/publication/6bc71cd0-78c2-49f9-84da-af2c2085ed22):
  distinguish skeletal, muscular and skin layers.
- Cheng et al. (2018), [Parametric modeling of 3D human body shape—A
  survey](https://doi.org/10.1016/j.cag.2017.11.008): parameterize body
  shape and consider anthropometric measurements.

The implementation is inspired by these principles, not a replication
of their models, data, biomechanical simulation or full algorithms.
All coordinates and radii are original artistic hypotheses.

Options:
| Key | Default | Contract |
| --- | --- | --- |
| height | 1.8 | 1.2..2.4 meters |
| build | 1.0 | 0.85..1.15 relative muscle-envelope width |
| definition | 0.7 | 0..1 anatomical asymmetry/plane offsets |
| color | gray | RGB |
| smooth | false | Boolean, shading only |

The neutral skeleton has explicit shoulder, elbow, wrist, hip, knee and
ankle guide centers. Limb stations interpolate along bone segments;
their cross sections use different medial/lateral and anterior/posterior
radii in a local bone-axis frame. The torso includes 12 cross sections
with individual planar offsets for the iliac crest, chest, scapula,
back and abdominal transitions. Feet have anterior/posterior wedge
profiles; palms remain simplified finger masses. This is not an actual
mesh of bones or individual muscles.

`topographic_body_landmarks(options)` returns 17 named metric guide
points, including the bilateral joint centers. These are reference
coordinates, not surface landmarks, rig weights or an animation skeleton.

The mesh has 970 used vertices and 1936 triangles, within the unchanged
hard cap of 2000. Independent numerical reconstruction for neutral
and four corner combinations of build/definition verified 2904 unique
edges, zero invalid edge incidences, zero winding contradictions, one
connected face component, Euler characteristic two and positive absolute
volume. This verifies the reconstructed geometry/connectivity, not the
Rust implementation or appearance. Local and global self-intersections
are not ruled out by this check. The selected face diagonals can vary
with shape parameters; this is not a fixed-topology morph or certified
anatomical retopology system. No finger articulation, ears, UV or rig.

Examples:
```powershell
cargo build --locked --release -p geomeshy-cli --bin geomeshy
.\target\release\geomeshy.exe build examples/skeleton/topographic_human_body_v2.rhai --out out/body_v2
.\target\release\geomeshy.exe build examples/skeleton/topographic_human_body_v2_smooth.rhai --out out/body_v2_smooth
.\target\release\geomeshy.exe build examples/skeleton/topographic_human_body_v2_athletic.rhai --out out/body_v2_athletic
```

Compare fixed front, side and rear views against V1 and inspect shoulder,
neck and hip junctions before judging the anatomy or adding secondary detail.

## Anatomical junction continuity

V3 is a position-only post-process of V2, not a replacement for its
underlying anatomy. It preserves indexed triangles and all color/layer
attributes. The neutral single-body example retains 970 vertices and
1936 triangles. The comparison scene deliberately contains three copies
(5808 triangles total), not a single game asset.

Generic operators:
- `mesh.landmark_distance_mask(centers, inner, outer)`: 1..64 spatial
  centers, metric radii with 0 <= inner < outer, C1 smooth falloff, max
  union. This is not a geodesic mask.
- `mesh.constrained_joint_fairing(mask, anchors, continuity_options, refine_options)`:
  matching rest geometry; anchors are explicit vertex indices. Positive
  cumulative max_displacement required. Reuses feature and layer locks,
  clamped cotangent weights and local checked backtracking. Options:
  normal_fraction 0..1 (default .65), rest_screen 0..2 (default .12),
  guard_contacts bool (default true), contact_tolerance 0..0.01 meters
  (default 1e-9). At most 16 iterations, or 8 and 20k faces with guard.
  Returns mesh, accepted_steps, rejected_trials, active_vertices,
  energy_before/after, max_displacement, contacts_before/after (unit
  if guard disabled).

The objective is the rest-edge-length weighted mean of 1-dot(n1,n2)
over edges touching movable vertices, with fixed original mask weights.
Trial displacements blend normal and tangent components and include a
rest-position spring. A candidate must not increase measured energy
(beyond 1e-12 numerical tolerance), must pass local and original-face
checks, and, with the guard, must introduce no new detected nonadjacent
face pairs. A full truncated/error contact scan fails explicitly.
Existing intersections may remain; shared-index face pairs are excluded
by the contact detector. No continuous collision detection, global
intersection-free certificate, exact volume constraint, plane constraint
or general variational optimizer. Energy improvement is not an aesthetic
score. If no candidate passes, the original or last accepted geometry
is returned, with explicit counts in the report.

Body operators:
- `topographic_human_body_v3(body_options, intensity)`: intensity 0..1.
- `topographic_body_continuity(body_options, intensity)`: report map.
- `mesh.body_continuity_mask(body_options)`: uses V2 skeleton reference
  positions in the mesh's original world coordinates. Apply to an
  untransformed V2 of matching options. It is a spatial selection,
  not a validation that the mesh represents that body.

V3 combines shoulder, hip, knee, elbow, wrist, ankle and neck masks,
excludes the face and sole regions and most palm vertices, and uses
a cumulative displacement limit of 28 mm at 1.8 m stature. Intensity
zero leaves V2 positions unchanged (the contact audit still runs).
The defaults allow changes across sharp joint edges; the outside-mask
vertices are unchanged. Hands and feet are not reconstructed.

Examples:
```powershell
cargo build --locked --release -p geomeshy-cli --bin geomeshy
.\target\release\geomeshy.exe build examples/skeleton/topographic_human_body_v3.rhai --out out/body_v3
.\target\release\geomeshy.exe build examples/skeleton/topographic_human_body_v3_comparison.rhai --out out/body_v3_comparison
```
Inspect original, refined and blue/orange mask preview in the comparison.
If no steps were accepted, or contacts persist, diagnose the original
shoulder/pelvis connectivity before increasing the intensity.
