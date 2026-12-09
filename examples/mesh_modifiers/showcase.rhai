// Demonstrate native deformation and parametric equipment/scenery placement.
const TITLE = "Mesh modifier showcase";
const STYLE = "studio";
fn build() {
    let pedestal = box(1.4, 0.2, 1.4, 0x334155).named("pedestal");
    let post = cylinder(0.18, 0.8, 24, 0xc9a66b).taper("y", 0.55)
        .place_on(pedestal, 0).named("post").metallic();
    let studs = sphere(0.07, 12, 8, 0xe1b35b).move(0.5, 0.18, 0)
        .named("stud").pattern_radial(8, "y", [0,0,0]);
    let fin = box(0.06, 0.34, 0.15, 0x527da5).twist("y", 30)
        .move(-0.3, 0.35, 0.42).named("fin").pattern_linear(4, [0.2,0,0]);
    join([pedestal, post, studs, fin])
}
