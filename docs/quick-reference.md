# Quick reference

Meters, Y up, front +Z, degrees. Enough for most props and simple creatures. Signatures of anything else: `geomeshy api NAME`, MCP `api_reference`. This script runs as it is:

```rhai
const CLOTH = 0x3A6EA5;                         // top-level constants; read them as global::NAME

fn build() {
    let o = object("sample");
    // Hard shapes. Options are always optional.
    o.box([0, 0.05, 0], [0.6, 0.1, 0.4], "wood", #{ bevel: 0.01, color: 0x8A5A33 });       // center, full size
    o.lathe([[0, 0.1], [0.08, 0.1], [0.05, 0.25], [0, 0.25]], "clay", #{ segs: 24 });      // [radius, y] pairs
    o.plate([[-0.05, 0], [0.05, 0], [0, 0.1]], 0.01, "metal", #{ at: [0, 0.3, 0.1] });     // XY outline, thickness in Z
    // Round shapes along a path.
    o.tube([[0.2, 0.1, 0], [0.2, 0.3, 0], [0.25, 0.4, 0]], 0.02, "metal");                 // radius, or one per point
    let path = [];
    for i in 0..=20 {                           // many points on a sharp bend, or the skin pinches
        let a = PI() * frac(i, 20);             // frac: 1 / 4 == 0 in Rhai
        path.push([-0.2 + 0.06 * cos(a), 0.1 + 0.15 * sin(a), 0]);
    }
    let sizes = path.map(|p| [0.012, 0.02]);    // sweep: always pairs [side, front], one or one per point
    o.sweep(path, sizes, "cloth", #{ front: [0, 0, 1],
        color: |p, n| if sin(p.y * 150.0) > 0.0 { global::CLOTH } else { 0xFFFFFF } });
    // Organic body: ellipsoids [center, radii] melted together. voxel is about 1/40 of the size.
    let body = blob([[[0, 0.4, 0], [0.1, 0.08, 0.08]], [[0, 0.5, 0.03], 0.06]], 0.008,
        #{ smooth: 8, triangles: 4000 });       // smooth is a number of passes
    o.mesh(body, "fur", #{ color: |p, n| if p.y > 0.48 { 0xF6E7CF } else { 0xD98A3D } });
    // Pairs: a loop with a sign. o.mirror("x") copies everything added so far.
    for s in [-1.0, 1.0] {
        o.mesh(blob([[[0.02 * s, 0.51, 0.085], 0.01]], 0.002, #{}), "eye", #{ color: 0x15120F });
    }
    o.finish(#{ ao: 0.4, ground: 0.0 });        // contact shadows; ground is the height of the floor
    o                                           // an object, a list of objects, or a mesh
}
```

Rules that save a retry:

- Every part takes `at`, `rot: [x, y, z]`, `color`, `colors`, `flat`, `flip`.
- `color` is 0xRRGGBB or, except on `box`, `crystal` and `feather`, a function `|p, n|` of position and normal. It colors vertices: stripes on a tail need several path points per stripe.
- Functions see their arguments and `global::NAME` only. `sin`, `cos`, `sqrt` need floats: `2.0`, not `2`.
- Sink parts into each other by a few millimeters. Look at the side view: eyes, ears and nose float there first.
- An error lists every mistake found in the script. Fix all of them, then preview again.
- Work in a file, change only the lines at fault, and preview by path.
