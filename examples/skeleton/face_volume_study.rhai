// Stylized facial-volume blockout. This is not a complete face or expression rig.
// +Z forward; the skull is generated from code, then sculpted with local brushes.
// Subdivide/mesh sufficiently before sculpting; reduce triangles after shaping.
const TITLE = "Procedural face volume study";
const STYLE = "toon";

fn build() {
    let head = icosphere(1.0, 4, 0xc99779).scale(0.100,0.136,0.095)
        .move(0,0.15,0);
    // Raise cheeks and brow, recess orbital areas, project nose and chin.
    let head = head
        .sculpt_inflate([0.052,0.135,0.072],[0.058,0.048,0.070],0.009)
        .sculpt_inflate([-0.052,0.135,0.072],[0.058,0.048,0.070],0.009)
        .sculpt_inflate([0.046,0.180,0.082],[0.043,0.030,0.045],-0.009)
        .sculpt_inflate([-0.046,0.180,0.082],[0.043,0.030,0.045],-0.009)
        .gaussian_deform([0,0.154,0.091],[0.019,0.034,0.035],[0,0,0.018])
        .sculpt_grab([0,0.075,0.070],[0.052,0.045,0.055],[0,-0.004,0.005]);
    head.named("face").shade_smooth()
}
