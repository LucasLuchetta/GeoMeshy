// A small cottage whose surfaces come from the native material library (docs/materials.md).
const TITLE = "Cottage with library materials";
const WALL_HEIGHT = 2.6;
const RIDGE = 1.7;

const TEXTURES = #{
    ground: "lush-grass",
    path: #{ material: "cobblestone", scale: 0.7 },
    base: "rubble-wall",
    walls: #{ material: "red-brick", scale: 1.2 },
    roof: "clay-roof-tile",
    door: #{ material: "oak-planks", scale: 0.8 },
    frames: #{ material: "pine-planks", tint: 0xD8D0C0 },
    chimney: "old-brick-mossy",
    handle: "brass",
};

fn build() {
    let h = global::WALL_HEIGHT;
    let r = global::RIDGE;
    let m = box(9.0, 0.2, 8.0).move(0, -0.1, 0).named("ground");
    m += box(1.3, 0.06, 2.0).move(0, 0.03, 3.0).named("path");
    m += box(5.3, 0.5, 4.3).move(0, 0.25, 0).named("base");
    m += box(5.0, h, 4.0).move(0, 0.5 + h / 2, 0).named("walls");
    let top = 0.5 + h;
    let slope = atan(r / 2.4).to_degrees();
    let length = sqrt(r * r + 2.4 * 2.4) + 0.3;
    for side in [-1.0, 1.0] {
        m += box(5.8, 0.14, length).rotate("x", side * slope).move(0, top + r / 2 - 0.02, side * 1.2).named("roof");
        m += box(0.12, r, 0.12).move(side * 2.42, top + r / 2, 0).named("frames");
        m += box(0.95, 1.05, 0.12).move(side * 1.6, 1.95, 2.0).named("frames");
    }
    m += box(1.15, 2.15, 0.12).move(0, 1.55, 2.0).named("frames");
    m += box(0.95, 2.0, 0.14).move(0, 1.5, 2.02).named("door");
    m += sphere(0.05).move(0.36, 1.45, 2.12).named("handle");
    m += box(0.7, 2.0, 0.7).move(1.6, top + 1.1, -0.9).named("chimney");
    m
}
