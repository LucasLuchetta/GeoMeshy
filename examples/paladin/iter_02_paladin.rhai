// Paladin, iteration 02: knight of the rising sun with layered plate, tabard, cape and shield.
// Every part is generated here: lofts for limbs, thick sheets for plates and cloth, an SDF for the face.
const TITLE = "Paladin of the Dawn";
const VIEWS = ["25,-8", "front", "side", "back"];
const EXPECT = #{ height: [1.75, 2.2] };
const MATERIALS = #{
    skin:      #{ color: 0xd9a07c, roughness: 0.65 },
    hair:      #{ color: 0x9a5f33, roughness: 0.65 },
    eye_white: #{ color: 0xf6efe4, roughness: 0.3 },
    iris:      #{ color: 0x5f9fc4, roughness: 0.25 },
    dark:      #{ color: 0x2a1a1c, roughness: 0.5 },
    glint:     #{ color: 0xffffff, glow: 1.0 },
    steel:     #{ color: 0xc3ccd8, metallic: 0.75, roughness: 0.32 },
    iron:      #{ color: 0x6a7387, metallic: 0.7, roughness: 0.42 },
    gold:      #{ color: 0xf0b545, metallic: 0.85, roughness: 0.28 },
    cloth:     #{ color: 0xfff4e2, roughness: 0.92 },
    padding:   #{ color: 0x3b3444, roughness: 0.95 },
    leather:   #{ color: 0x6b402b, roughness: 0.65 },
    sunstone:  #{ color: 0xff9a2a, glow: 0.7 },
    stone:     #{ color: 0xa7a39c, roughness: 0.95 },
    grass:     #{ color: 0x7c9c4c, roughness: 0.9 },
};
const FACE = #{
    jaw: 0.082, chin: 0.034, brow: 0.015, triangles: 2500,
    blush: [1.0, 0.76, 0.68], lip: [0.84, 0.56, 0.52], shadow: [0.78, 0.64, 0.6], lid: [0.92, 0.8, 0.75],
    open: 1.12, iris: 0.0126, gaze: 0.002, lash: 0.0014,
    brow_lift: [-0.002, 0.001], brow_arch: 0.004, ears: false, brow_size: 1.35, frown: 0.005, smile: 0.002, smirk: 0.0015,
};
// Vertex colors of the cloth.
const CRIMSON = [0.70, 0.12, 0.15];
const IVORY = [0.96, 0.88, 0.70];
// Joints, meters. The paladin's right side is -X.
const RIGHT_LEG = [[-0.105, 0.92, 0.0], [-0.165, 0.51, 0.055], [-0.195, 0.10, 0.005]];
const LEFT_LEG = [[0.105, 0.92, 0.0], [0.170, 0.51, 0.020], [0.215, 0.10, -0.070]];
const RIGHT_ARM = [[-0.250, 1.400, 0.0], [-0.415, 1.160, -0.040], [-0.440, 1.110, 0.200]];
const LEFT_ARM = [[0.250, 1.400, 0.0], [0.425, 1.165, 0.000], [0.350, 1.080, 0.210]];
const HEAD = [0.0, 1.690, 0.020];
// Torso sections: y, center z, half width, half depth.
const TORSO = [
    [0.82, 0.000, 0.190, 0.155], [0.98, 0.000, 0.168, 0.132], [1.06, 0.002, 0.158, 0.124], [1.18, 0.006, 0.188, 0.146],
    [1.30, 0.008, 0.216, 0.162], [1.40, 0.000, 0.212, 0.146], [1.47, -0.004, 0.150, 0.110], [1.54, 0.000, 0.085, 0.082],
];

// Point on the torso, `out` meters above the padding. Angle 0 is +X, 90 the front.
fn torso(y, deg, out) {
    let ys = global::TORSO.map(|r| r[0]); let col = |k| interp(y, ys, global::TORSO.map(|r| r[k]));
    let a = radians(deg);
    vec3(cos(a) * (col.call(2) + out), y, col.call(1) + sin(a) * (col.call(3) + out))
}
fn reversed(list) { let r = list; r.reverse(); r }
// Armor plate: thick sheet with a rolled gold edge along its last column.
fn plated(o, rows, mat, trim, opt) {
    sheet(o, rows, 0.008, mat, opt);
    if trim > 0.0 { o.tube(rows.map(|r| r[r.len() - 1]), trim, "gold", #{ segs: 5 }); }
}
// Closed band of armor around a limb with rims at both ends.
fn guard(o, path, radii, front, rims) {
    let ridge = |t, a| 1.0 + 0.10 * fmax(0.0, 1.0 - abs(a - PI() / 2.0) / 0.45);
    wrap(o, path, radii, front, "steel", #{ n: 18, fold: ridge });
    let last = path.len() - 1;
    for e in rims {
        let p = path[e]; let d = normalize(path[fmin(e + 1, last).to_int()] - path[fmax(e - 1, 0).to_int()]); let r = radii[e];
        wrap(o, [-0.010, 0.0, 0.010].map(|k| p + d * k), [-0.004, 0.009, -0.004].map(|g| [r[0] + g, r[1] + g]), front, "gold", #{ n: 18, fold: ridge });
    }
}
// Domed plate: pole along +Y, `low` is the elevation of the rim in degrees by azimuth.
fn dome(o, radii, low, trim, mat) {
    let rows = []; let big = radii[0] > 0.14;
    for u in linspace(0, 360, if big { 29 } else { 21 }) {
        let a = radians(u); let row = [];
        for v in linspace(0, 1, if big { 7 } else { 5 }) {
            let e = radians(lerp(89.0, low.call(u), v)); let lip = 1.0 + 0.05 * smoothstep(0.85, 1.0, v);
            row.push(vec3(cos(e) * cos(a) * radii[0] * lip, sin(e) * radii[1], cos(e) * sin(a) * radii[2] * lip));
        }
        rows.push(row);
    }
    plated(o, rows, mat, trim, #{ lining: [0.5, 0.5, 0.55] });
}
// Rising sun over two mountain ridges. `surface` maps flat (x, y, height) to the curved part under it.
fn emblem(o, size, surface) {
    let put = |outline| o.mesh(extrude(outline.map(|p| [p[0] * size, p[1] * size]), 0.010, 0xffffff).map_vertices(surface), "gold", #{ color: [1, 1, 1] });
    put.call(linspace(0, PI(), 13).map(|a| [cos(a) * 0.26, sin(a) * 0.26 + 0.02]));
    for k in 0..7 {
        let a = PI() * k / 6.0; let long = if k % 2 == 1 { 0.62 } else { 0.74 }; let w = if k % 2 == 1 { 0.045 } else { 0.065 };
        let q = |r, s| [cos(a) * r - sin(a) * s, sin(a) * r + cos(a) * s + 0.02];
        put.call([q.call(0.33, -w), q.call(long * 0.72, -w * 0.8), q.call(long, 0), q.call(long * 0.72, w * 0.8), q.call(0.33, w)]);
    }
    for y in [-0.12, -0.36] {
        let w = if y > -0.2 { 0.70 } else { 0.46 };
        put.call([[-w, y - 0.16], [-w * 0.45, y + 0.02], [-w * 0.2, y - 0.07], [w * 0.15, y + 0.06], [w, y - 0.16], [w * 0.80, y - 0.24], [w * 0.15, y - 0.07], [-w * 0.2, y - 0.20], [-w * 0.45, y - 0.12], [-w * 0.8, y - 0.24]]);
    }
}

// ---------- Armor ----------

fn leg(o, joints, turn) {
    let hip = vec3(joints[0]); let knee = vec3(joints[1]); let ankle = vec3(joints[2]);
    let front = normalize(vec3(sin(radians(turn)), 0, cos(radians(turn))));
    let up = |t| lerp(hip, knee, t); let shin = |t| lerp(knee, ankle, t);
    wrap(o, [up.call(-0.1), up.call(0.5), knee, shin.call(0.4), ankle], [[0.105, 0.110], [0.092, 0.096], [0.072, 0.076], [0.072, 0.080], [0.050, 0.055]], front, "padding", #{ n: 14 });
    guard(o, [0.18, 0.40, 0.64, 0.86].map(|t| up.call(t)), [[0.116, 0.122], [0.112, 0.118], [0.100, 0.106], [0.088, 0.094]], front, [0, 3]);
    guard(o, [0.16, 0.34, 0.60, 0.88, 1.02].map(|t| shin.call(t)), [[0.082, 0.088], [0.090, 0.098], [0.078, 0.086], [0.060, 0.068], [0.068, 0.080]], front, [0, 4]);
    // Knee: dome, pointed fan on the outside, gold stud.
    let k = object("knee");
    dome(k, [0.076, 0.060, 0.084], |u| 4.0, 0.006, "steel");
    k.lathe([[0.018, 0.052], [0.018, 0.064], [0.008, 0.072], [0, 0.074]], "gold", #{ segs: 10 });
    o.add(k, #{ at: knee + front * 0.040, rot: aim(front + vec3(0, 0.15, 0), [0, -1, 0]) });
    let side = normalize(cross(vec3(0, 1, 0), front)) * (if joints[0][0] < 0.0 { -1.0 } else { 1.0 });
    o.plate([[0, 0.062], [0.050, 0.030], [0.062, 0], [0.050, -0.030], [0, -0.062], [-0.040, 0]], 0.014, "steel", #{ bevel: 0.005, at: knee + side * 0.080 + front * 0.010, rot: aim([0, 1, 0], side) });
    // Sabaton: overlapping lames down to a pointed gold toe.
    let f = object("foot");
    let lame = |z0, z1, w0, w1, y0, y1, h0, h1, mat| wrap(f, [[0, y0, z0], [0, y0, z0 + 0.004], [0, y1, z1]], [[w0 - 0.006, h0 - 0.006], [w0, h0], [w1, h1]], [0, 1, 0], mat, #{ n: 16, square: 0.8 });
    lame.call(-0.092, 0.010, 0.052, 0.062, 0.058, 0.066, 0.048, 0.056, "steel");
    lame.call(-0.010, 0.055, 0.068, 0.062, 0.058, 0.050, 0.062, 0.048, "steel");
    lame.call(0.036, 0.092, 0.067, 0.060, 0.050, 0.042, 0.052, 0.040, "steel");
    lame.call(0.076, 0.128, 0.065, 0.052, 0.042, 0.036, 0.043, 0.032, "steel");
    wrap(f, [[0, 0.034, 0.114], [0, 0.034, 0.118], [0, 0.031, 0.150], [0, 0.026, 0.182]], [[0.052, 0.030], [0.058, 0.035], [0.042, 0.028], [0.010, 0.010]], [0, 1, 0], "gold", #{ n: 14, square: 0.8 });
    let half = [[0, -0.105], [0.040, -0.096], [0.056, -0.055], [0.062, 0.010], [0.066, 0.070], [0.056, 0.130], [0.022, 0.178]];
    f.plate(half + [[-0.022, 0.178], [-0.056, 0.130], [-0.066, 0.070], [-0.062, 0.010], [-0.056, -0.055], [-0.040, -0.096]], 0.022, "leather", #{ bevel: 0.004, at: [0, 0.011, 0], rot: [90, 0, 0] });
    o.add(f, #{ at: [ankle.x, 0, ankle.z], rot: rot(0, turn, 0) });
}

fn arm(o, joints) {
    let a = vec3(joints[0]); let b = vec3(joints[1]); let c = vec3(joints[2]); let front = [0, 0.25, 1];
    let s = if a.x < 0.0 { -1.0 } else { 1.0 };
    let path = catmull_rom([vec3(s * 0.14, 1.40, 0), a, lerp(a, b, 0.6), b, lerp(b, c, 0.5), c], 2);
    wrap(o, path, linspace(0.092, 0.050, path.len()).map(|r| [r, r]), front, "padding", #{ n: 12 });
    let up = |t| lerp(a, b, t); let low = |t| lerp(b, c, t);
    guard(o, [0.42, 0.60, 0.82].map(|t| up.call(t)), [[0.086, 0.086], [0.084, 0.084], [0.074, 0.074]], front, [2]);
    guard(o, [0.20, 0.36, 0.70, 0.92, 1.04].map(|t| low.call(t)), [[0.066, 0.066], [0.073, 0.073], [0.060, 0.060], [0.056, 0.056], [0.072, 0.072]], front, [0, 4]);
    // Elbow cop.
    let out = normalize(b * 2.0 - a - c);
    let k = object("elbow"); dome(k, [0.070, 0.058, 0.070], |u| 2.0, 0.006, "steel");
    k.lathe([[0.016, 0.050], [0.016, 0.062], [0, 0.072]], "gold", #{ segs: 10 });
    o.add(k, #{ at: b + out * 0.030, rot: aim(out, [0, 0.3, 1]) });
}
fn pauldron(o, s) {
    // Lames first, then the large cap that covers them.
    let p = object("pauldron");
    for q in [[-0.085, 0.108, 0.112], [-0.045, 0.124, 0.130]] {
        let l = object("lame"); dome(l, [q[1], 0.115, q[2]], |u| 2.0, 0.0055, "steel"); p.add(l, #{ at: [0.010, q[0], 0] });
    }
    dome(p, [0.150, 0.125, 0.156], |u| 6.0 - 6.0 * cos(radians(u)), 0.008, "steel");
    // Raised neck guard and a gold sun stud.
    p.lathe([[0.034, 0.112], [0.036, 0.124], [0.022, 0.134], [0, 0.138]], "gold", #{ segs: 14 });
    p.lathe([[0.015, 0.134], [0.013, 0.145], [0, 0.150]], "sunstone", #{ segs: 10 });
    let ridge = linspace(150, 30, 9).map(|e| { let a = radians(e); vec3(0, sin(a) * 0.128, cos(a) * 0.160) });
    p.tube(ridge, linspace(-1, 1, 9).map(|t| 0.009 - 0.005 * t * t), "gold", #{ segs: 6 });
    o.add(p, #{ at: [s * 0.262, 1.405, 0], rot: rot(0, 0, s * -34), scale: [s, 1, 1] });
}

// Breastplate surface: a soft keel in the middle and fuller pectorals.
fn chest_point(y, deg, out) {
    let a = if deg < -90.0 { deg + 360.0 } else { deg };
    let chest = smoothstep(1.10, 1.30, y) * smoothstep(1.46, 1.36, y);
    torso(y, deg, out + 0.016 + (0.010 + 0.022 * fmax(0.0, 1.0 - abs(a - 90.0) / 28.0)) * chest)
}
fn cuirass(o) {
    let ys = [0.84, 0.98, 1.06, 1.18, 1.30, 1.40, 1.47, 1.58];
    let radii = ys.map(|y| [torso(y, 0, 0).x, torso(y, 90, 0).z - torso(y, 0, 0).z]);
    wrap(o, ys.map(|y| vec3(0, y, torso(y, 0, 0).z)), radii, [0, 0, 1], "padding", #{ n: 16 });
    // Breastplate and backplate in one shell.
    let rows = linspace(-270, 90, 41).map(|d| [1.462, 1.42, 1.36, 1.28, 1.18, 1.09].map(|y| chest_point(y, d, 0.0)));
    o.tube(rows.map(|r| r[0]), 0.007, "gold", #{ segs: 6 });
    plated(o, rows, "steel", 0.007, #{ lining: [0.4, 0.4, 0.45] });
    // Waist plates, then three faulds that flare over the hips.
    for q in [[1.125, 1.050, 0.012, 0.016, "iron"], [1.040, 0.965, 0.016, 0.034, "iron"], [0.985, 0.915, 0.030, 0.054, "steel"], [0.935, 0.862, 0.048, 0.074, "iron"]] {
        let band = linspace(-270, 90, 27).map(|d| linspace(0, 1, 3).map(|v| torso(lerp(q[0], q[1], v), d, lerp(q[2], q[3], v))));
        plated(o, band, q[4], 0.0055, #{ lining: [0.4, 0.4, 0.45] });
    }
    // Hip plates over the thighs.
    for s in [-1, 1] {
        let rows = linspace(-1, 1, 11).map(|u| linspace(0, 1, 6).map(|v| {
            let w = 1.0 - 0.35 * v ** 3;
            let a = 90.0 - s * (47.0 + 25.0 * u * w);
            torso(0.88 - 0.21 * v + 0.05 * abs(u) ** 2 * v, a, 0.078 + 0.030 * v) }));
        sheet(o, rows, 0.009, "steel", #{ flip: s > 0, lining: [0.4, 0.4, 0.45] });
        o.tube(rows[0] + rows.map(|r| r[5]).extract(1) + reversed(rows[10]).extract(1), 0.006, "gold", #{ segs: 6 });
        o.lathe([[0.012, 0], [0.010, 0.008], [0, 0.011]], "gold", #{ segs: 8, at: rows[5][0] - vec3(0, 0.03, 0), rot: aim(normalize(rows[5][0] - vec3(0, 0.95, 0)), [0, 1, 0]) });
    }
    // Gorget with a flared gold rim.
    wrap(o, [[0, 1.44, -0.004], [0, 1.475, -0.004], [0, 1.52, 0], [0, 1.560, 0.004], [0, 1.575, 0.004]], [[0.160, 0.128], [0.142, 0.122], [0.108, 0.106], [0.106, 0.108], [0.112, 0.114]], [0, 0, 1], "steel", #{ n: 24 });
    o.tube(linspace(0, 2.0 * PI(), 25).map(|a| vec3(sin(a) * -0.112, 1.575, 0.004 - cos(a) * 0.114)), 0.007, "gold", #{ segs: 6 });
    emblem(o, 0.135, |p| chest_point(1.285 + p.y, 90.0 - degrees(p.x / 0.225), p.z + 0.002));
}

// ---------- Cloth ----------

// Crimson cloth with an ivory stripe near the hem. `wide` scales the side border.
fn bordered(u, v, wide) {
    let edge = fmin(u, 1.0 - u) * wide;
    if v > 0.955 || edge < 0.05 { global::CRIMSON } else if v > 0.90 || edge < 0.12 { global::IVORY } else { shade(global::CRIMSON, 1.02 - 0.12 * v) }
}
fn tabard_point(u, v) {
    let x = (u - 0.5) * lerp(0.190, 0.270, v);
    let z = 0.178 + 0.070 * smoothstep(0.0, 0.2, v) - 0.5 * x * x + 0.016 * v * sin(u * 13.0 + 1.0 + v * 1.5) + 0.02 * sin(v * 4.0);
    vec3(x + 0.03 * v * v, 0.995 - 0.56 * v + 0.05 * abs(u * 2.0 - 1.0) * v, z)
}
fn tabard(o) {
    let rows = [0, 0.05, 0.12, 0.25, 0.38, 0.5, 0.62, 0.75, 0.88, 0.95, 1].map(|u| linspace(0, 1, 21).map(|v| tabard_point(u, v)));
    sheet(o, rows, 0.008, "cloth", #{ flip: true, paint: |u, v| bordered(u, v, 1.0), lining: shade(global::CRIMSON, 0.6) });
    emblem(o, 0.100, |p| { let v = 0.52 - p.y / 0.56; tabard_point(0.5 + p.x / 0.23, v) + vec3(0, 0, p.z + 0.003) });
    // Belt with a sunstone buckle.
    let path = []; let outs = [];
    for t in linspace(-90, 270, 37) { path.push(torso(1.010, t, 0.034)); outs.push(vec3(cos(radians(t)), 0, sin(radians(t)) * 1.3)); }
    strap(o, path, outs, 0.050, 0.010, "leather", #{});
    let r = rot(90, 0, 0);
    o.lathe([[0.044, 0], [0.046, 0.012], [0.036, 0.020], [0, 0.020]], "gold", #{ segs: 16, at: [0, 1.010, 0.180], rot: r });
    o.lathe([[0.024, 0.018], [0.022, 0.028], [0, 0.034]], "sunstone", #{ segs: 12, at: [0, 1.010, 0.180], rot: r });
}
fn cape(o) {
    let us = linspace(0, 1, 49); let vs = [0.0, 0.07, 0.18, 0.32, 0.50, 0.68, 0.84, 0.90, 0.96, 1.0]; let rows = [];
    for u in us {
        let a = lerp(188.0, 352.0, u); let c = cos(radians(a)); let q = sin(radians(a));
        rows.push(vs.map(|v| {
            let rx = lerp(0.245, 0.46, v ** 0.9); let rz = lerp(0.190, 0.38, v ** 1.1) + 0.03 * smoothstep(0, 0.15, v) * smoothstep(0.5, 0.2, v);
            let fold = v ** 0.7 * (0.040 * sin(u * 38.0 + v * 1.5) + 0.018 * sin(u * 23.0 + 1.0));
            vec3(c * (rx + fold) + 0.10 * v * v, 1.475 - 1.36 * v + 0.03 * v * sin(u * 9.0), q * (rz + fold) - 0.05 * v * v) }));
    }
    sheet(o, rows, 0.010, "cloth", #{ paint: |u, v| bordered(u, v, 2.6), lining: shade(global::CRIMSON, 0.55) });
}

// ---------- Head ----------

fn helm_point(az, el, k) {
    let a = radians(az); let e = radians(el);
    vec3(cos(e) * sin(a) * 0.117 * k, 0.034 + sin(e) * 0.128 * k, -0.012 + cos(e) * cos(a) * 0.134 * k)
}
fn helmet(o) {
    // Face opening between the cheek guards; the rim dips over the neck.
    let azs = [0, 10, 20, 30, 38, 43, 45, 47, 54, 64, 76, 88, 100, 115, 130, 145, 160, 180];
    let azs = azs + reversed(azs).extract(1).map(|a| 360 - a);
    let low = |az| interp(180.0 - abs(180.0 - az), [0, 38, 43, 47, 54, 66, 80, 95, 115, 180], [7, 10, 6, -50, -60, -58, -44, -30, -38, -44]);
    let rows = azs.map(|az| linspace(0, 1, 9).map(|v| {
        let e = lerp(89.0, low.call(az), v); let back = smoothstep(120, 170, 180.0 - abs(180.0 - az));
        helm_point(az, e, 1.0 + 0.16 * back * smoothstep(-10, -44, e)) }));
    plated(o, rows, "steel", 0.0055, #{ flip: true, lining: [0.35, 0.35, 0.4] });
    // Brow band and comb.
    let band = linspace(-44, 44, 15).map(|az| helm_point(az, 15, 1.015)); let outs = band.map(|p| normalize(p));
    strap(o, band, outs, 0.026, 0.006, "gold", #{});
    for k in -2..=2 {
        let long = 0.060 - 0.010 * abs(k); let p = helm_point(k * 11, 19, 1.03);
        o.plate([[-0.007, 0], [0, -0.006], [0.007, 0], [0.005, long * 0.6], [0, long], [-0.005, long * 0.6]], 0.007, "gold", #{ bevel: 0.002, at: p, rot: rot(-22, k * 11, -k * 11) });
    }
    o.lathe([[0.013, 0], [0.012, 0.008], [0, 0.012]], "sunstone", #{ segs: 10, at: helm_point(0, 15, 1.05), rot: rot(76, 0, 0) });
    let comb = linspace(40, 170, 14).map(|e| { let a = radians(e); vec3(0, 0.034 + sin(a) * 0.136, -0.012 + cos(a) * 0.141) });
    wrap(o, comb, linspace(-1, 1, 14).map(|t| [0.011 * (1.15 - t * t), 0.016 * (1.15 - t * t)]), [0, 1, 0.2], "gold", #{ n: 8 });
    // Plume: a dense row of tapered locks swept back.
    for i in 0..11 {
        let e = radians(lerp(58, 158, i / 10.0)); let d = vec3(0, sin(e), cos(e)); let root = vec3(0, 0.034, -0.012) + d * 0.142;
        let k = 1.0 - 0.35 * abs(i / 5.0 - 1.0);
        for s in [-1, 1, 0] {
            let wide = s * 0.011; let k = if s == 0 { k * 1.2 } else { k };
            lock(o, [root + vec3(wide * 0.4, -0.010, 0), root + d * (0.066 * k) + vec3(wide, 0.006, -0.018), root + d * (0.105 * k) + vec3(wide * 1.6, 0, -0.070), root + d * (0.090 * k) + vec3(wide * 2.4, -0.030, -0.135)], 0.019, [1, 0, 0], "cloth", shade(global::CRIMSON, random(1.0, 1.35)));
        }
    }
}
fn beard(o) {
    let p = |a, y, k| vec3(sin(radians(a)) * 0.083 * k, y, 0.018 + cos(radians(a)) * 0.086 * k);
    for q in [[-0.046, 62, 100, 3, 0.024], [-0.074, 40, 96, 5, 0.026], [-0.098, 8, 76, 6, 0.027]] {
        for i in 0..q[3] { for s in [-1, 1] {
            let a = s * lerp(q[1], q[2], frac(i, q[3] - 1)); let y = q[0] + 0.022 * smoothstep(40, 95, abs(a)); let g = random(0.9, 1.1);
            lock(o, [p.call(a, y + 0.016, 0.93), p.call(a, y - 0.010, 1.07), p.call(a * 0.96, y - 0.036 * g, 1.05), p.call(a * 0.9, y - 0.062 * g, 0.94)], q[4] * 0.62, p.call(a, 0, 1) - vec3(0, 0, 0.018), "hair", shade([1, 0.96, 0.9], random(0.85, 1.15)));
        } }
    }
    // Chin tuft and moustache.
    for x in [-0.018, 0.0, 0.018] { lock(o, [[x, -0.096, 0.082], [x * 1.1, -0.116, 0.104], [x * 0.9, -0.142, 0.100], [x * 0.4, -0.172, 0.086]], 0.016, [0, 0, 1], "hair", shade([1, 0.96, 0.9], 1.08 - abs(x) * 6.0)); }
    for s in [-1, 1] { lock(o, [[s * 0.001, -0.052, 0.112], [s * 0.016, -0.054, 0.113], [s * 0.034, -0.064, 0.101], [s * 0.046, -0.084, 0.084]], 0.0105, [0, 0.2, 1], "hair", [1.1, 1.05, 1.0]); }
}

// ---------- Weapons ----------

// Local origin at the middle of the grip, blade along -Y.
fn sword() {
    let o = object("sword"); let v = []; let c = [];
    let stations = [[-0.115, 0.046, 0.013], [-0.30, 0.042, 0.012], [-0.75, 0.036, 0.010], [-0.99, 0.030, 0.008], [-1.13, 0.002, 0.002]];
    for s in stations { for q in [[1, 0], [0.32, 1], [-0.32, 1], [-1, 0], [-0.32, -1], [0.32, -1]] { v.push(vec3(q[0] * s[1], s[0], q[1] * s[2])); c.push(if q[1] == 0 { [1.0, 1.0, 1.0] } else { [0.86, 0.88, 0.92] }); } }
    let f = [[0, 1, 2, 3, 4, 5], [29, 28, 27, 26, 25, 24]];
    for k in 0..4 { for i in 0..6 { let j = (i + 1) % 6; f.push([k * 6 + i, k * 6 + 6 + i, k * 6 + 6 + j, k * 6 + j]); } }
    o.raw(v, f, "steel", #{ colors: c, flip: true });
    for z in [-1, 1] { o.box([0, -0.36, z * 0.0115], [0.010, 0.44, 0.004], "gold", #{ bevel: 0.001 }); }
    // Guard like a sunrise: raised arms, sunstone in the middle.
    o.tube([[-0.150, -0.060, 0], [-0.120, -0.092, 0], [-0.060, -0.106, 0], [0, -0.106, 0], [0.060, -0.106, 0], [0.120, -0.092, 0], [0.150, -0.060, 0]], [0.007, 0.014, 0.016, 0.021, 0.016, 0.014, 0.007], "gold", #{ segs: 8 });
    o.lathe([[0.036, -0.026], [0.036, 0.026]], "gold", #{ segs: 14, at: [0, -0.108, 0], rot: [90, 0, 0] });
    for z in [-1, 1] { o.lathe([[0.036, 0], [0.024, 0.008], [0.020, 0.006], [0, 0.014]], "sunstone", #{ segs: 14, at: [0, -0.108, z * 0.025], rot: [z * 90, 0, 0] }); }
    o.tube([[0, -0.095, 0], [0, 0, 0], [0, 0.095, 0]], [0.016, 0.018, 0.015], "leather", #{ segs: 10 });
    for y in linspace(-0.075, 0.075, 6) { o.tube([[0, y - 0.004, 0], [0, y + 0.004, 0]], 0.0195, "gold", #{ segs: 10 }); }
    o.lathe([[0, 0.090], [0.018, 0.092], [0.022, 0.104], [0.032, 0.118], [0.032, 0.132], [0.018, 0.146], [0, 0.150]], "gold", #{ segs: 12 });
    o
}
// Heater shield, front along +Z, gently curved.
fn shield() {
    let o = object("shield"); let bend = 0.75;
    let width = |v| 0.265 * (1.0 - fmax(0.0, (v - 0.30) / 0.70) ** 2.1);
    let point = |s, v, out, k| { let w = width.call(v) * k; let x = s * w; let top = 0.030 * (1.0 - abs(s) ** 1.3) * (1.0 - v);
        vec3(x, 0.40 - 0.84 * v + top, out - bend * x * x) };
    let ss = linspace(-1, 1, 13); let vs = [0.0, 0.05, 0.12, 0.22, 0.32, 0.42, 0.52, 0.62, 0.72, 0.81, 0.89, 0.95, 0.985];
    let body = ss.map(|s| vs.map(|v| point.call(s, v, 0.0, 1.0)));
    sheet(o, body, 0.022, "cloth", #{ flip: true, paint: |u, v| shade(global::CRIMSON, 1.05 - 0.15 * v), lining: [0.45, 0.32, 0.24] });
    // Steel frame, gold bead and rivets.
    let outline = body.map(|r| r[0]) + body[12].extract(1) + reversed(body.map(|r| r[12])).extract(1) + reversed(body[0]).extract(1);
    let inner = |q| vec3(q.x * 0.87, (q.y - 0.02) * 0.90 + 0.02, 0.014 - bend * q.x * q.x * 0.757);
    let rows = outline.map(|q| [vec3(q.x * 1.02, (q.y - 0.02) * 1.015 + 0.02, 0.006 - bend * q.x * q.x), lerp(vec3(q.x, q.y, 0.016 - bend * q.x * q.x), inner.call(q), 0.15), inner.call(q)]);
    sheet(o, rows, 0.014, "steel", #{});
    o.tube(outline.map(|q| vec3(q.x * 1.02, (q.y - 0.02) * 1.015 + 0.02, q.z)), 0.010, "gold", #{ segs: 6 });
    o.tube(outline.map(|q| inner.call(q)), 0.0055, "gold", #{ segs: 6 });
    for i in 0..outline.len() { if i % 5 == 1 { let q = lerp(outline[i], inner.call(outline[i]), 0.5);
        o.lathe([[0.011, 0], [0.009, 0.008], [0, 0.011]], "gold", #{ segs: 8, at: vec3(q.x, q.y, 0.014 - bend * q.x * q.x), rot: [90, 0, 0] }); } }
    emblem(o, 0.250, |p| vec3(p.x, p.y + 0.055, p.z + 0.004 - bend * p.x * p.x));
    // Grip and arm strap on the back.
    for y in [-0.06, 0.12] { o.tube([[-0.07, y, -0.03], [-0.06, y, -0.075], [0.06, y, -0.075], [0.07, y, -0.03]], 0.010, "leather", #{ segs: 6 }); }
    o
}

fn sword_hand() { aim([0.05, 0.12, -1.0], [1, 0, 0.1]) }

fn build_body() {
    let o = object("body");
    leg(o, global::RIGHT_LEG, -22); leg(o, global::LEFT_LEG, 30);
    cuirass(o); arm(o, global::RIGHT_ARM); arm(o, global::LEFT_ARM);
    pauldron(o, -1); pauldron(o, 1);
    tabard(o); cape(o);
    let head = object("head"); face(head, global::FACE); beard(head); helmet(head);
    o.add(head, #{ at: global::HEAD, rot: rot(2, 9, 0), scale: 1.10 });
    let steel = ["iron", "steel", "iron"];
    let fist = hand([62, 78, 55], [[0.026, -0.022, 0.006], [0.046, -0.058, 0.036], [0.022, -0.084, 0.060]], steel);
    o.add(fist, #{ at: global::RIGHT_ARM[2], rot: sword_hand(), scale: [-1.2, 1.2, 1.2] });
    let c = vec3(global::LEFT_ARM[2]); let d = normalize(c - vec3(global::LEFT_ARM[1]));
    o.add(fist, #{ at: c, rot: aim(d * -1.0, [0, -0.2, -1]), scale: 1.2 });
    o.finish(#{ ao: 0.55, ao_distance: 0.22, rays: 32, sharp_angle: 45 })
}
fn build_gear() {
    let o = object("gear");
    let grip = vec3(global::RIGHT_ARM[2]) + sword_hand() * vec3(0, -0.130, 0.043);
    o.add(sword(), #{ at: grip, rot: rot(-2, 22, -3) });
    o.add(shield(), #{ at: [0.515, 0.96, 0.295], rot: rot(-4, 24, -5) });
    o.finish(#{ ao: 0.5, ao_distance: 0.15, sharp_angle: 35 })
}
fn build_base() {
    let o = object("base");
    // Round dais of worn flagstones.
    o.lathe([[0, -0.15], [0.60, -0.15], [0.64, -0.13], [0.63, -0.075], [0.60, -0.065], [0.60, -0.015], [0, -0.015]], "stone", #{ segs: 28, wobble: 0.005, color: [0.72, 0.72, 0.76] });
    for ring in [[0.0, 0.17, 1], [0.18, 0.385, 7], [0.395, 0.595, 12]] {
        let n = ring[2];
        for k in 0..n {
            let gap = if n == 1 { 0.0 } else { 0.010 }; let a0 = 2.0 * PI() * k / n; let a1 = 2.0 * PI() * (k + 1) / n; let steps = if n == 1 { 14 } else { 5 };
            let arc = |r| linspace(a0 + gap / r, if n == 1 { a1 * (1.0 - 1.0 / steps) } else { a1 - gap / r }, steps).map(|a| [cos(a) * r, sin(a) * r]);
            let outline = if n == 1 { arc.call(ring[1]) } else { arc.call(ring[1]) + reversed(arc.call(ring[0])) };
            let worn = random(0.0, 0.006); let tone = random(0.88, 1.1);
            o.plate(outline, 0.05, "stone", #{ bevel: 0.007, at: [0, -0.025 - worn, 0], rot: [90, 0, 0], color: shade([0.93, 0.92, 0.9], tone) });
        }
    }
    // Broken column behind, rubble and grass in the joints.
    o.lathe([[0, 0], [0.115, 0], [0.115, 0.035], [0.095, 0.045], [0.085, 0.060], [0.082, 0.23], [0.070, 0.26], [0, 0.235]], "stone", #{ segs: 12, wobble: 0.02, at: [-0.42, 0, -0.27], rot: [0, 0, 0], flat: true });
    for q in [[0.44, 0.27, 0.036], [0.50, 0.18, 0.024], [-0.30, -0.47, 0.050], [-0.52, 0.10, 0.028], [-0.16, 0.50, 0.022]] {
        o.box([q[0], q[2] * 0.6, q[1]], [q[2] * 2.0, q[2] * 1.4, q[2] * 1.6], "stone", #{ bevel: q[2] * 0.3, jitter: q[2] * 0.3, rot: [0, q[0] * 200, 8], color: shade([1, 0.98, 0.95], random(0.8, 1.0)) });
    }
    for q in [[0.52, 0.02], [-0.53, -0.14], [-0.39, 0.32], [0.14, 0.54], [-0.29, -0.30]] { for k in 0..6 {
        let a = k * 1.05 + q[0] * 9.0;
        o.feather([q[0], -0.012, q[1]], [cos(a) * 0.45, 1, sin(a) * 0.45], [cos(a), -0.4, sin(a)], random(0.06, 0.12), 0.016, "grass", #{ color: [0.75, 0.8, 0.6], to: [1.15, 1.1, 0.8], steps: 3 });
    } }
    o.finish(#{ ao: 0.7, ao_distance: 0.3, sharp_angle: 35 })
}

fn build() {
    random_seed(21);
    [build_body(), build_gear(), build_base()]
}

// ---------- Shared geometry helpers ----------

// Right-handed rotation whose local Y looks along `up` and local Z as close as possible to `front`.
fn aim(up, front) {
    let y = normalize(vec3(up)); let x = normalize(cross(y, vec3(front))); let z = cross(x, y);
    let pitch = asin(clamp(-z.y, -1.0, 1.0));
    rot(degrees(pitch), degrees(atan2(z.x, z.z)), degrees(atan2(x.y, y.y)))
}
// Skin over a path. `radii[k] = [side, front]`, `front` is a fixed reference direction.
// Options: n sides, square (1 round, below 1 boxier), fold |t, angle| radius factor, cap, colors.
fn wrap(o, path, radii, front, mat, opt) {
    let n = opt.n ?? 14; let square = opt.square ?? 1.0; let last = path.len() - 1;
    let v = []; let c = []; let f = [];
    for k in 0..=last {
        let p = vec3(path[k]);
        let d = normalize(vec3(path[fmin(k + 1, last).to_int()]) - vec3(path[fmax(k - 1, 0).to_int()]));
        let side = normalize(cross(d, vec3(front))); let up = cross(side, d);
        for i in 0..n {
            let a = 2.0 * PI() * i / n;
            let m = if "fold" in opt { opt.fold.call(frac(k, last), a) } else { 1.0 };
            v.push(p + side * (power(cos(a), square) * radii[k][0] * m) + up * (power(sin(a), square) * radii[k][1] * m));
            c.push(if "colors" in opt { opt.colors[k] } else { opt.color ?? [1, 1, 1] });
        }
    }
    for k in 0..last { for i in 0..n {
        let j = (i + 1) % n;
        f.push([k * n + i, (k + 1) * n + i, (k + 1) * n + j, k * n + j]);
    } }
    if opt.cap ?? true {
        let a = []; let b = [];
        for i in 0..n { a.push(i); b.push(last * n + n - 1 - i); }
        f.push(a); f.push(b);
    }
    o.raw(v, f, mat, #{ colors: c });
}
// Signed power. Rhai compares floats with a tolerance, so tiny negatives need abs().
fn power(x, e) { let r = abs(x) ** e; if x < 0.0 { -r } else { r } }

// Cloth or leather sheet with thickness. rows[u][v] is the outer surface; `paint` is |u, v| color.
fn sheet(o, rows, thick, mat, opt) {
    let nu = rows.len(); let nv = rows[0].len(); let v = []; let c = []; let back = []; let bc = [];
    let flip = opt.flip ?? false;
    for i in 0..nu { for j in 0..nv {
        let du = rows[fmin(i + 1, nu - 1).to_int()][j] - rows[fmax(i - 1, 0).to_int()][j];
        let dv = rows[i][fmin(j + 1, nv - 1).to_int()] - rows[i][fmax(j - 1, 0).to_int()];
        let nrm = cross(du, dv); let l = length(nrm);
        nrm = if l > 1e-9 { nrm * (1.0 / l) } else { vec3(0, 1, 0) };
        if flip { nrm = nrm * -1.0; }
        let col = if "paint" in opt { opt.paint.call(frac(i, nu - 1), frac(j, nv - 1)) } else { opt.color ?? [1, 1, 1] };
        v.push(rows[i][j]); c.push(col);
        back.push(rows[i][j] - nrm * thick); bc.push(opt.lining ?? col);
    } }
    let m = v.len(); let f = [];
    let quad = |a, b, c, d| if flip { [d, c, b, a] } else { [a, b, c, d] };
    for i in 0..nu - 1 { for j in 0..nv - 1 {
        let a = i * nv + j;
        f.push(quad.call(a, a + nv, a + nv + 1, a + 1));
        f.push(quad.call(m + a, m + a + 1, m + a + nv + 1, m + a + nv));
    } }
    let rim = [];
    for i in 0..nu { rim.push(i * nv); }
    for j in 1..nv { rim.push((nu - 1) * nv + j); }
    for i in 1..nu { rim.push((nu - 1 - i) * nv + nv - 1); }
    for j in 1..nv - 1 { rim.push(nv - 1 - j); }
    for k in 0..rim.len() { let a = rim[k]; let b = rim[(k + 1) % rim.len()]; f.push(quad.call(b, a, m + a, m + b)); }
    o.raw(v + back, f, mat, #{ colors: c + bc });
}
// Flat strap along a path, lying on the direction `out` gives at each point.
fn strap(o, path, outs, width, thick, mat, opt) {
    let last = path.len() - 1; let v = []; let f = [];
    for k in 0..=last {
        let d = normalize(path[fmin(k + 1, last).to_int()] - path[fmax(k - 1, 0).to_int()]);
        let side = normalize(cross(d, outs[k])); let up = cross(side, d);
        for q in [[-0.5, 0], [-0.42, 1], [0.42, 1], [0.5, 0]] { v.push(path[k] + side * (q[0] * width) + up * (q[1] * thick)); }
    }
    for k in 0..last { for i in 0..4 { let j = (i + 1) % 4; f.push([k * 4 + i, k * 4 + j, k * 4 + 4 + j, k * 4 + 4 + i]); } }
    f.push([3, 2, 1, 0]); let e = last * 4; f.push([e, e + 1, e + 2, e + 3]);
    o.raw(v, f, mat, #{ color: opt.color ?? [1, 1, 1] });
}
// Chunky lock of hair: thick at the root, flat ridge, pointed tip.
fn lock(o, pts, width, out, mat, color) {
    let path = catmull_rom(pts, 3); let last = path.len() - 1;
    let radii = []; let colors = [];
    for k in 0..=last {
        let t = frac(k, last); let w = width * (0.62 + 0.75 * t) * (1.0 - t ** 2.6) + 0.0008;
        radii.push([w, w * 0.45]); colors.push(shade(color, 0.82 + 0.3 * t));
    }
    wrap(o, path, radii, out, mat, #{ n: 6, colors: colors });
}
// Mesh of a field: extract, smooth lightly, reduce.
fn sculpt(field, lo, hi, step, triangles) {
    sdf::mesh(field, #{ lo: lo, hi: hi, res: step, color: 0xffffff }).repair_winding(true).taubin_smooth(0.5, -0.52, 4).decimate_qem(triangles)
}
// Height of an SDF surface seen from the front.
fn front_z(f, x, y) {
    let z = 0.3;
    for i in 0..80 { let d = f.distance(vec3(x, y, z)); if d < 0.0004 { break; } z -= d * 0.7; }
    z
}

// ---------- Head: local frame, origin at the middle of the skull, 0.27 m tall ----------

fn head_field(h) {
    let half = sdf::smooth([
        sdf::ellipsoid([0, 0.030, -0.014], [0.097, 0.106, 0.112]),
        sdf::ellipsoid([0, -0.040, 0.018], [h.jaw, 0.084, 0.082]),
        sdf::ellipsoid([0, -0.112, 0.066], [h.chin, 0.022, 0.024]),
        sdf::ellipsoid([0.046, -0.036, 0.058], [0.032, 0.030, 0.030]),
        sdf::capsule([0.012, 0.030, 0.090], [0.056, 0.030, 0.072], h.brow, h.brow * 0.8),
    ], 0.028);
    let nose = sdf::smooth([
        sdf::capsule([0, 0.016, 0.090], [0, -0.026, 0.120], 0.0080, 0.0140),
        sdf::ellipsoid([0.013, -0.031, 0.105], [0.010, 0.009, 0.012]),
    ], 0.010);
    let lips = sdf::smooth([
        sdf::ellipsoid([0, -0.063, 0.092], [0.024, 0.007, 0.014]),
        sdf::ellipsoid([0, -0.076, 0.090], [0.019, 0.008, 0.014]),
    ], 0.004);
    let skin = sdf::smooth([sdf::smooth([half, nose], 0.012), lips], 0.010);
    // Shallow orbit so the brow and the cheek frame the eye.
    sdf::mirror_x(sdf::cut(skin, sdf::ellipsoid([0.041, 0.003, 0.112], [0.034, 0.026, 0.036])))
}
fn skin_color(p, h) {
    let q = vec3(abs(p.x), p.y, p.z);
    let spot = |a, r| { let d = q - vec3(a); (1.0 - dot(d, d) / (r * r)).max(0.0) };
    let c = mix([1, 1, 1], h.blush, 0.55 * spot.call([0.058, -0.036, 0.075], 0.036) + 0.45 * spot.call([0, -0.026, 0.128], 0.022));
    c = mix(c, h.lip, fmin(1.0, 2.0 * spot.call([0, -0.075, 0.106], 0.016) + 1.2 * spot.call([0.012, -0.066, 0.104], 0.011)));
    c = mix(c, h.shadow, 0.55 * smoothstep(-0.095, -0.13, p.y - (p.z - 0.05) * 0.5));
    mix(c, h.shadow, 0.5 * spot.call([0.036, 0.006, 0.09], 0.026))
}
// Eye built on a sphere: white, iris, pupil and highlight are cut by the same lid curves.
fn eye(o, field, s, h) {
    let r = 0.036; let x0 = 0.041; let y0 = -0.002;
    let c = vec3(s * x0, y0, front_z(field, s * x0, y0) - r + 0.007);
    // u runs from the nose (-1) to the temple (1).
    let upper = |u| h.open * (0.0185 * (1.0 - abs(u) ** 2.4) + 0.003 * u) ;
    let lower = |u| -0.0125 * (1.0 - abs(u) ** 2.2) + 0.003 * u;
    let at = |u, y, k| { let x = (u * 0.0285 + 0.001); let q = (r * r - x * x - y * y).max(0.0) ** 0.5; c + vec3(s * x, y, q) * k };
    let us = linspace(-1, 1, 13);
    let rows = linspace(0, 1, 6).map(|t| us.map(|u| at.call(u, lerp(lower.call(u), upper.call(u), t), 1.0)));
    let tint = []; for t in linspace(0, 1, 6) { for u in us { tint.push(shade([1, 1, 1], 1.0 - 0.38 * smoothstep(0.55, 1.0, t))); } }
    o.grid(rows, "eye_white", #{ along: [0, 0, 1], colors: tint });
    let gaze = h.gaze * s;
    let disc = |mat, radius, k, dx, dy, inner, outer| {
        let v = []; let col = []; let f = []; let n = 20;
        for ring in [0.0, 0.55, 1.0] { for i in 0..n {
            let a = 2.0 * PI() * i / n; let x = dx + cos(a) * radius * ring; let u = clamp(x / 0.0285, -1.0, 1.0);
            let y = clamp(dy + sin(a) * radius * ring * 1.08, lower.call(u), upper.call(u));
            v.push(at.call(u, y, k)); col.push(if ring > 0.9 { outer } else { shade(inner, 1.0 - 0.25 * sin(a)) });
        } }
        for k in 0..2 { for i in 0..n { let j = (i + 1) % n; f.push([k * n + i, k * n + n + i, k * n + n + j, k * n + j]); } }
        o.raw(v, f, mat, #{ colors: col, flip: s < 0 });
    };
    disc.call("iris", h.iris, 1.012, gaze, 0.001, [1.0, 1.0, 1.0], [0.35, 0.35, 0.35]);
    disc.call("dark", h.iris * 0.5, 1.022, gaze, 0.001, [1, 1, 1], [1, 1, 1]);
    disc.call("glint", 0.0038, 1.036, gaze + s * 0.0045, 0.0062, [1, 1, 1], [1, 1, 1]);
    // Upper lash line with a small wing, skin lid above it, thin lower lid.
    let line = |curve, dy, k| us.map(|u| at.call(u * 1.03, curve.call(u) + dy, k));
    let thick = us.map(|u| 0.0011 + h.lash * (0.45 + 0.55 * smoothstep(-1, 0.9, u)));
    o.tube(line.call(upper, 0.0004, 1.05), thick, "dark", #{ segs: 6, color: [1, 1, 1] });
    o.tube(line.call(upper, 0.0070, 0.985), us.map(|u| 0.0052 - 0.0022 * u * u), "skin", #{ segs: 8, color: h.lid });
    o.tube(line.call(lower, -0.0026, 0.985), us.map(|u| 0.0036 - 0.0014 * u * u), "skin", #{ segs: 6, color: h.lid });
}
fn brow(o, field, s, h) {
    let path = []; let radii = [];
    for t in linspace(0, 1, 7) {
        let x = s * lerp(0.013, 0.068, t);
        let y = 0.028 + h.brow_lift[if s < 0 { 0 } else { 1 }] + h.brow_arch * sin(t * 2.6) - 0.012 * t * t - h.frown * (1.0 - t);
        path.push([x, y, front_z(field, x, y) + 0.0015]);
        radii.push([(0.0072 - 0.0052 * t) * h.brow_size * (0.55 + 0.45 * smoothstep(0, 0.15, t)), 0.0042 - 0.002 * t]);
    }
    wrap(o, path, radii, [0, 0, 1], "hair", #{ n: 6, color: [0.8, 0.8, 0.8] });
}
fn mouth(o, field, h) {
    let path = []; let radii = [];
    for t in linspace(-1, 1, 11) {
        let x = t * 0.027 + 0.001; let y = -0.0698 + h.smile * t * t + h.smirk * t;
        path.push([x, y, front_z(field, x, y) + 0.0004]); radii.push([0.0019 - 0.0009 * t * t, 0.0016]);
    }
    wrap(o, path, radii, [0, 0, 1], "dark", #{ n: 6, color: [1, 0.6, 0.55] });
}
fn ear(o) {
    let m = blob([[[0.101, 0.002, -0.016], [0.011, 0.031, 0.021], rot(0, -18, -8)], [[0.098, -0.025, -0.006], [0.009, 0.013, 0.011]]], 0.004, #{ smooth: 2, triangles: 200 });
    o.mesh(m, "skin", #{ color: [0.98, 0.88, 0.84] });
    let hollow = blob([[[0.109, 0.004, -0.012], [0.005, 0.019, 0.011], rot(0, -18, -8)]], 0.003, #{ smooth: 1, triangles: 80 });
    o.mesh(hollow, "skin", #{ color: [0.78, 0.6, 0.55] });
}
fn face(o, h) {
    let field = head_field(h);
    o.mesh(sculpt(field, [-0.14, -0.16, -0.16], [0.14, 0.17, 0.16], 0.0045, h.triangles), "skin", #{ color: |p, n| skin_color(p, h) });
    for s in [-1, 1] { eye(o, field, s, h); brow(o, field, s, h); }
    if h.ears { let ears = object("ears"); ear(ears); ears.mirror("x"); o.add(ears); }
    mouth(o, field, h);
    field
}

// ---------- Hand: wrist at the origin, fingers along -Y, palm to +Z, thumb to +X (left hand) ----------

// `curl` bends the three phalanges, `mats` is [palm, first phalanx, fingertips].
fn hand(curl, thumb, mats) {
    let o = object("hand");
    let palm = blob([[[0, -0.052, 0], [0.045, 0.050, 0.020]], [[0.020, -0.072, 0], [0.026, 0.030, 0.019]], [[-0.020, -0.070, 0], [0.025, 0.028, 0.018]],
        [[0.026, -0.036, 0.008], [0.022, 0.032, 0.020]], [[0, -0.002, 0], [0.029, 0.040, 0.026]]], 0.006, #{ smooth: 3, triangles: 320 });
    o.mesh(palm, mats[0], #{ color: [1, 1, 1] });
    let digit = |joints, r| {
        let path = []; let radii = []; let last = joints.len() - 1;
        for k in 0..last {
            path.push(joints[k]); radii.push(r * (1.06 - 0.07 * k));
            path.push(lerp(joints[k], joints[k + 1], 0.5)); radii.push(r * (0.96 - 0.06 * k));
        }
        let d = normalize(joints[last] - joints[last - 1]);
        for q in [[-0.4, 0.86], [0.1, 0.74], [0.42, 0.42]] { path.push(joints[last] + d * (r * q[0])); radii.push(r * q[1]); }
        // Glove up to the first joint, bare skin or plate beyond it.
        let split = fmin(3, path.len() - 2).to_int();
        let tube = |a, b, mat, grow| wrap(o, path.extract(a, b - a), radii.extract(a, b - a).map(|x| [x * grow, x * grow]), [0.2, 0.3, 1], mat, #{ n: 8 });
        tube.call(split - 1, path.len(), mats[2], 1.0);
        tube.call(0, split, mats[1], 1.12);
    };
    for i in 0..4 {
        let size = [0.97, 1.05, 1.0, 0.86][i]; let bend = 0.0; let joints = [vec3(0.0325 - i * 0.0218, -0.080 + 0.004 * abs(i - 1.3), 0)];
        for k in 0..3 {
            bend += curl[k] * (1.0 + 0.05 * i);
            joints.push(joints[k] + vec3(0, -cos(radians(bend)), sin(radians(bend))) * ([0.043, 0.030, 0.024][k] * size));
        }
        digit.call(joints, 0.0118 * size);
    }
    digit.call(thumb.map(|p| vec3(p)), 0.0142);
    o
}
