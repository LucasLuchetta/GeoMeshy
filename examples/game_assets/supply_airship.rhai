// Small supply airship: one GLB node per movable piece, materials bound by name in the engine.
// Bow at +X. Shows box, lathe, tube, plate, grid, blob, add and mirror.
const TITLE = "Supply airship";
const VIEWS = ["side", "front", "35,-25", "150,20"];
const MATERIALS = #{
    wood:   #{ color: 0xb07a4c, roughness: 0.75 },
    canvas: #{ color: 0xe9dcc0, roughness: 0.9 },
    accent: #{ color: 0x2f8f8a, roughness: 0.6 },
    brass:  #{ color: 0xf0b84a, metallic: 0.8, roughness: 0.3 },
    iron:   #{ color: 0x5a6070, metallic: 0.7, roughness: 0.45 },
    rope:   #{ color: 0x9a7f55 },
    lamp:   #{ color: 0xffc766, glow: 1.0 },
};
const LENGTH = 6.0;

// Hull surface: u from stern to bow, v from rail to keel.
fn hull(u, v, out) {
    let beam = (1.05 + out) * (1.0 - 0.94 * ((u - 0.3) / 0.7).max(0.0) ** 1.9) * smoothstep(-0.7, 0.35, u);
    let rail = 0.55 * (1.0 - u / 0.35).max(0.0) ** 2 + 0.75 * ((u - 0.55) / 0.45).max(0.0) ** 2;
    let depth = 1.35 * (1.0 - 0.5 * ((u - 0.6) / 0.4).max(0.0) ** 2) + out;
    let a = v * PI() / 2.0;
    let side = cos(a).max(0.0) ** 0.65;
    vec3((u - 0.5) * global::LENGTH + 0.5 * u * u * (1.0 - v), rail - (depth + rail) * sin(a) ** 1.2, side * beam)
}

fn build_hull() {
    let o = object("hull");
    let us = linspace(0, 1, 19);
    let strakes = 7;
    for k in 0..strakes {
        // Each plank steps out at its lower edge, like clinker planking.
        let v0 = frac(k, strakes); let v1 = frac(k + 1, strakes);
        let rows = [us.map(|u| hull(u, v0, 0.0)), us.map(|u| hull(u, v1, 0.05)), us.map(|u| hull(u, v1, -0.02))];
        let mat = if k == 1 { "accent" } else { "wood" };
        o.grid(rows, mat, #{ along: [0, -0.25, 1], color: shade([1, 1, 1], random(0.82, 1.08) - k * 0.03) });
    }
    o.tube(us.map(|u| hull(u, 0, 0.04)), 0.075, "brass", #{ segs: 6 });
    // Inner wall and deck half.
    let inside = |u, y| { let p = hull(u, 0, -0.08); vec3(p.x, y, p.z) };
    o.grid([us.map(|u| hull(u, 0, -0.03)), us.map(|u| inside.call(u, -0.28))], "wood", #{ along: [0, 0, -1], color: [0.7, 0.7, 0.7] });
    for j in 0..4 {
        let a = j / 4.0; let b = (j + 0.95) / 4.0;
        let plank = |t| us.map(|u| { let p = hull(u, 0, -0.06); vec3(p.x, -0.28, p.z * t) });
        o.grid([plank.call(a), plank.call(b)], "wood", #{ along: [0, 1, 0], color: shade([1, 0.92, 0.8], random(0.85, 1.1)) });
    }
    o.mirror("z");
    // Centre line: keel, transom, cabin, bowsprit.
    o.tube(us.map(|u| hull(u, 1, 0.03)), 0.1, "iron", #{ segs: 6 });
    let ring = linspace(0, 1, 9).map(|v| hull(0, v, 0.0));
    let face = linspace(0, 1, 9).map(|v| { let p = hull(0, 1.0 - v, 0.0); vec3(p.x, p.y, -p.z) });
    face.remove(0);
    let edge = ring + face;
    let polygon = []; for i in 0..edge.len() { polygon.push(i); }
    o.raw(edge, [polygon], "wood", #{ color: [0.75, 0.75, 0.75] });
    o.box([-1.9, 0.12, 0], [1.3, 0.85, 1.25], "wood", #{ bevel: 0.05, color: [1.1, 0.95, 0.8] });
    o.box([-1.9, 0.6, 0], [1.6, 0.12, 1.55], "accent", #{ bevel: 0.04 });
    for z in [-1, 1] {
        for x in [-2.2, -1.6] { o.box([x, 0.2, z * 0.63], [0.3, 0.34, 0.05], "lamp", #{ bevel: 0.02 }); }
    }
    o.tube([[2.9, 0.75, 0], [3.7, 1.0, 0], [4.4, 1.1, 0]], [0.1, 0.075, 0.03], "wood", #{ segs: 7 });
    // Cargo.
    let crate = object("crate");
    crate.box([0, 0.25, 0], [0.5, 0.5, 0.5], "wood", #{ bevel: 0.03 });
    for y in [0.05, 0.45] { crate.box([0, y, 0], [0.54, 0.07, 0.54], "iron", #{ bevel: 0.01 }); }
    for c in [[0.2, 0.3, 10, 1.0], [0.85, -0.25, -20, 0.85], [0.25, -0.4, 35, 0.8]] {
        o.add(crate, #{ at: [c[0], -0.28, c[1]], rot: [0, c[2], 0], scale: c[3] });
    }
    o.finish(#{ ao: 0.75, ao_distance: 1.2 })
}

fn build_balloon() {
    let o = object("balloon");
    // Panels alternate color around a lathe-like body.
    let n = 12;
    let xs = linspace(0, PI(), 17);
    let point = |t, a, k| { let r = 1.45 * sin(t) ** 0.8 * k; vec3(-3.5 * cos(t) + 0.2, 3.7 + cos(a) * r, sin(a) * r) };
    for i in 0..n {
        let rows = [0, 1, 2].map(|j| { let a = (i + j / 2.0) * 2.0 * PI() / n;
            let puff = if j == 1 { 1.035 } else { 1.0 }; xs.map(|t| point.call(t, a, puff)) });
        o.grid(rows, if i % 3 == 0 { "accent" } else { "canvas" }, #{ away: [0.2, 3.7, 0] });
    }
    for x in [-1.6, 0.2, 2.0] {
        let t = acos((0.2 - x) / 3.5); let r = 1.45 * sin(t) ** 0.8 + 0.05;
        o.lathe([[r - 0.04, -0.09], [r + 0.03, -0.05], [r + 0.03, 0.05], [r - 0.04, 0.09]], "brass", #{ segs: 36, at: [x, 3.7, 0], rot: [0, 0, 90] });
        for z in [-1, 1] {
            let foot = hull(x / global::LENGTH + 0.5, 0, 0.03);
            o.tube([[x, 3.7 - r * 0.5, z * r * 0.87], [foot.x, foot.y, z * foot.z]], 0.03, "rope", #{ segs: 5 });
        }
    }
    // Nose cap and tail fins.
    o.lathe([[0.5, 0], [0.42, 0.22], [0.2, 0.42], [0, 0.5]], "brass", #{ segs: 16, at: [3.45, 3.7, 0], rot: [0, 0, -90] });
    for a in [0, 90, 180, 270] {
        o.plate([[0, 0.45], [1.0, 1.0], [0.75, 1.9], [-0.25, 2.0]], 0.09, "accent", #{ bevel: 0.03, at: [-3.6, 3.7, 0], rot: rot(a, 0, 0) });
    }
    o.finish(#{ ao: 0.6, ao_distance: 1.5, sharp_angle: 50 })
}

fn build_propeller() {
    // Pivot at the shaft: the engine spins this node around X.
    let o = object("propeller");
    o.lathe([[0.16, 0], [0.16, 0.2], [0.09, 0.32], [0, 0.36]], "brass", #{ segs: 12, rot: [0, 0, 90] });
    for k in 0..4 {
        o.feather([-0.12, 0, 0], rot(k * 90, 0, 0) * [0, 1, 0], rot(k * 90, 0, 0) * [0.8, 0, 0.6], 0.95, 0.34, "wood", #{ camber: 0.15, droop: 0, to: [0.8, 0.75, 0.7] });
    }
    o.finish(#{ ao: 0.4 });
    o.place([-3.25, -0.2, 0])
}

fn build() {
    random_seed(4);
    [build_hull(), build_balloon(), build_propeller()]
}

// Saved as supply_airship.data.json for the game.
fn data() { #{ propeller_axis: [1, 0, 0], deck_height: -0.28 } }
