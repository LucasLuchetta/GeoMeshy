// Native topology and deformation showcase: armor plate and curved fin.
const TITLE = "Topology tools";
const STYLE = "studio";
fn build() {
    let base = box(1.0, 0.2, 0.8, 0x263747)
        .extrude_facing([0,1,0], 5, 0.12).named("base");
    let plate = box(0.6, 0.1, 0.5, 0xb5a78d)
        .select_facing([0,1,0], 5).subdivide(1, false).solidify(0.04)
        .place_on(base, 0.02).named("plate").metallic();
    let fin = box(0.08, 0.7, 0.15, 0x6baac2)
        .subdivide(3, false).bend("y", "x", 60).taper("y", 0.5)
        .place_on(plate, 0).named("fin");
    join([base, plate, fin, fin.mirror_at("x", 0).named("fin_mirror")])
}
