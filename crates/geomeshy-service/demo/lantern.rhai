// A street lantern made to try GeoMeshy Studio: named parts, values and colors that can be
// changed in the panel, and a collision mesh for game engines. Meters, Y up, +Z front.

const TITLE = "Street lantern";
const EXPECT = #{ height: [1.5, 5.0] };

const HEIGHT = 2.6;      // from the ground to the arm
const ARM = 0.55;        // reach of the arm
const LAMP = 0.17;       // half the width of the lamp
const SIDES = 8;         // sides of the pole
const IRON = 0x3A4250;
const STONE = 0x8A8F98;
const LIGHT = 0xFFC765;

fn foot() {
    join([
        cylinder(0.30, 0.12, global::SIDES, global::STONE).move(0, 0, 0),
        cylinder(0.22, 0.12, global::SIDES, global::STONE).move(0, 0.12, 0),
    ]).named("foot")
}

fn pole() {
    let h = global::HEIGHT;
    join([
        cylinder(0.05, h - 0.24, global::SIDES, global::IRON).move(0, 0.24, 0),
        cylinder(0.085, 0.10, global::SIDES, global::IRON).move(0, 0.24, 0),
        cylinder(0.075, 0.06, global::SIDES, global::IRON).move(0, h * 0.62, 0),
        cone(0.07, 0.16, global::SIDES, global::IRON).move(0, h, 0),
    ]).named("pole")
}

fn arm() {
    let h = global::HEIGHT;
    let r = global::ARM;
    join([
        box(r, 0.045, 0.045, global::IRON).move(r / 2, h - 0.12, 0),
        tube([vec3(0.03, h - 0.50, 0), vec3(r * 0.35, h - 0.38, 0), vec3(r * 0.62, h - 0.14, 0)], [0.018, 0.018, 0.018], 6, global::IRON),
        box(0.025, 0.12, 0.025, global::IRON).move(r - 0.02, h - 0.20, 0),
    ]).named("arm")
}

fn lamp(part) {
    let w = global::LAMP;
    let x = global::ARM - 0.02;
    let y = global::HEIGHT - 0.26;
    if part == "glass" {
        return box(w * 1.5, w * 2.2, w * 1.5, global::LIGHT).move(x, y - w * 1.2, 0).glowing().named("glass");
    }
    let bars = [];
    for sx in [-1, 1] { for sz in [-1, 1] {
        bars.push(box(w * 0.18, w * 2.3, w * 0.18, global::IRON).move(x + sx * w * 0.82, y - w * 1.2, sz * w * 0.82));
    } }
    bars.push(box(w * 2.1, w * 0.2, w * 2.1, global::IRON).move(x, y - w * 2.4, 0));
    bars.push(cone(w * 1.65, w * 0.9, 4, global::IRON).rotate("y", 45).move(x, y - w * 0.1, 0));
    join(bars).named("frame")
}

fn build() {
    join([foot(), pole(), arm(), lamp("frame"), lamp("glass")])
}

fn build_collision() {
    let h = global::HEIGHT;
    box(0.5, h, 0.5).move(0, h / 2, 0).named("collision")
}
