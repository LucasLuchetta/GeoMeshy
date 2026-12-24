// Ember Scout, iteration 02: desert scout with a wind-blown shawl, goggles and an ember lantern.
// Every part is generated here: lofts for limbs, thick sheets for cloth, an SDF for the face.
const TITLE = "Ember Scout";
const VIEWS = ["25,-8", "front", "side", "back"];
const EXPECT = #{ height: [1.75, 2.1] };
const MATERIALS = #{
    skin:      #{ color: 0xc98a62, roughness: 0.65 },
    hair:      #{ color: 0x7d4629, roughness: 0.6 },
    eye_white: #{ color: 0xf6efe4, roughness: 0.3 },
    iris:      #{ color: 0xd98a2b, roughness: 0.25 },
    dark:      #{ color: 0x2a1a1c, roughness: 0.5 },
    glint:     #{ color: 0xffffff, glow: 1.0 },
    jacket:    #{ color: 0x2b6f73, roughness: 0.85 },
    shawl:     #{ color: 0xfff2dc, roughness: 0.9 },
    linen:     #{ color: 0xe8d3a8, roughness: 0.95 },
    trousers:  #{ color: 0x474a63, roughness: 0.95 },
    leather:   #{ color: 0x7a4a30, roughness: 0.6 },
    hide:      #{ color: 0x4a2e25, roughness: 0.7 },
    brass:     #{ color: 0xe8b04a, metallic: 0.85, roughness: 0.3 },
    glass:     #{ color: 0x2b8f96, metallic: 0.3, roughness: 0.08 },
    ember:     #{ color: 0xff8f22, glow: 1.0 },
    sand:      #{ color: 0xe0b578, roughness: 1.0 },
    stone:     #{ color: 0xb98a63, roughness: 0.95 },
    plant:     #{ color: 0x6f9a55, roughness: 0.8 },
};
const FACE = #{
    jaw: 0.072, chin: 0.024, brow: 0.012, triangles: 3600,
    blush: [1.0, 0.72, 0.62], lip: [0.86, 0.52, 0.47], shadow: [0.8, 0.66, 0.62], lid: [0.93, 0.82, 0.76],
    open: 1.22, iris: 0.0142, gaze: 0.002, lash: 0.0022,
    brow_lift: [0.0, 0.006], brow_arch: 0.007, ears: true, brow_size: 1.0, frown: 0.002, smile: 0.005, smirk: 0.0025,
};
// Vertex colors of the shawl cloth.
const ORANGE = [0.86, 0.33, 0.16];
const CREAM = [0.95, 0.84, 0.64];
// Joints, meters. The scout's right side is -X; weight rests on that leg.
const HEAD = [0.004, 1.660, 0.020];
const RIGHT_LEG = [[-0.085, 0.90, 0.0], [-0.115, 0.49, 0.030], [-0.135, 0.085, -0.045]];
const LEFT_LEG = [[0.080, 0.89, 0.0], [0.165, 0.50, 0.095], [0.205, 0.085, 0.045]];
const RIGHT_ARM = [[-0.185, 1.350, 0.0], [-0.345, 1.165, 0.065], [-0.425, 1.315, 0.240]];
const LEFT_ARM = [[0.185, 1.350, 0.0], [0.365, 1.165, -0.050], [0.245, 1.020, 0.095]];
// Torso sections: y, center x, center z, half width, half depth.
const TORSO = [
    [0.76, -0.012, 0.000, 0.172, 0.140], [0.86, -0.015, 0.000, 0.162, 0.130], [0.95, -0.012, 0.000, 0.143, 0.112],
    [1.04, -0.005, 0.002, 0.128, 0.100], [1.15, 0.000, 0.006, 0.146, 0.110], [1.26, 0.000, 0.008, 0.168, 0.120],
    [1.34, 0.000, 0.000, 0.172, 0.108], [1.39, 0.000, -0.005, 0.125, 0.085], [1.44, 0.000, -0.005, 0.070, 0.066],
];

// Point on the torso, `out` meters above the skin. Angle 0 is +X, 90 the front.
fn torso(y, deg, out) {
    let ys = global::TORSO.map(|r| r[0]); let col = |k| interp(y, ys, global::TORSO.map(|r| r[k]));
    let a = radians(deg);
    vec3(col.call(1) + cos(a) * (col.call(3) + out), y, col.call(2) + sin(a) * (col.call(4) + out))
}
fn ring_strap(o, y0, tilt, from, to, out, width, thick, mat, color) {
    let path = []; let outs = [];
    for t in linspace(0, 1, 33) {
        let d = lerp(from, to, t); let p = torso(y0 + tilt * cos(radians(d)), d, out);
        path.push(p); outs.push(normalize(vec3(cos(radians(d)), 0, sin(radians(d)) * 1.3)));
    }
    strap(o, path, outs, width, thick, mat, #{ color: color });
}

// ---------- Body and clothes ----------

fn leg(o, joints, turn) {
    let hip = vec3(joints[0]); let knee = vec3(joints[1]); let ankle = vec3(joints[2]);
    let shin = |t| lerp(knee, ankle, t);
    let path = catmull_rom([hip + vec3(0, 0.05, 0), hip, lerp(hip, knee, 0.5) + vec3(0, 0, 0.012), knee, shin.call(0.22), shin.call(0.40)], 5);
    let ts = linspace(0, 1, path.len());
    // Loose cloth: narrow knee, then a pouch over the boot.
    let radii = ts.map(|t| { let r = interp(t, [0, 0.2, 0.42, 0.60, 0.72, 0.80, 0.87, 1.0], [0.094, 0.102, 0.090, 0.074, 0.086, 0.080, 0.056, 0.050]); [r, r * 1.05] });
    let fold = |t, a| 1.0 + 0.10 * sin(a * 2.0 + t * 30.0) * smoothstep(0.30, 0.60, t) * smoothstep(0.9, 0.8, t) + 0.04 * sin(a * 3.0 - t * 11.0);
    wrap(o, path, radii, [0, 0, 1], "trousers", #{ n: 20, fold: fold, colors: ts.map(|t| shade([1, 1, 1], 1.0 - 0.18 * smoothstep(0.85, 1.0, t))) });
    // Knee patch.
    let front = normalize(vec3(sin(radians(turn)), 0.05, cos(radians(turn))));
    o.mesh(blob([[[0, 0, 0], [0.056, 0.066, 0.040]]], 0.009, #{ smooth: 1, triangles: 200 }), "leather", #{ at: knee + front * 0.058 + vec3(0, 0.005, 0), rot: rot(8, turn, 0) });

    // Boot: shaft, folded cuff, two straps, foot and sole.
    let shaft = linspace(0.30, 1.0, 6).map(|t| shin.call(t));
    wrap(o, shaft, [[0.069, 0.072], [0.066, 0.070], [0.060, 0.064], [0.053, 0.056], [0.049, 0.053], [0.050, 0.056]], front, "leather", #{ n: 14, colors: linspace(1.05, 0.8, 6).map(|k| shade([1, 1, 1], k)) });
    wrap(o, [0.44, 0.42, 0.33, 0.28, 0.27, 0.30].map(|t| shin.call(t)), [[0.070, 0.073], [0.080, 0.083], [0.083, 0.087], [0.081, 0.085], [0.074, 0.077], [0.066, 0.069]], front, "hide", #{ n: 14, color: [1.25, 1.2, 1.15] });
    for t in [0.62, 0.86] {
        let r = if t < 0.7 { 0.060 } else { 0.054 };
        wrap(o, [t - 0.035, t - 0.028, t + 0.028, t + 0.035].map(|k| shin.call(k)), [[r - 0.004, r], [r + 0.004, r + 0.008], [r + 0.004, r + 0.008], [r - 0.004, r]], front, "hide", #{ n: 14 });
        o.box(shin.call(t) + front * (r + 0.008), [0.034, 0.030, 0.010], "brass", #{ bevel: 0.004, rot: rot(0, turn, 0) });
    }
    let foot = object("foot");
    foot.mesh(blob([[[0, 0.062, -0.040], [0.047, 0.050, 0.050]], [[0, 0.070, 0.015], [0.044, 0.052, 0.075]], [[0, 0.056, 0.095], [0.054, 0.040, 0.066]], [[0, 0.100, -0.015], [0.050, 0.055, 0.056]]], 0.009, #{ smooth: 3, triangles: 520 }),
        "leather", #{ color: |p, n| shade([1, 1, 1], if p.z > 0.085 { 0.62 } else { 0.9 }) });
    let half = [[0, -0.098], [0.036, -0.088], [0.050, -0.052], [0.045, 0.005], [0.054, 0.070], [0.058, 0.115], [0.044, 0.152], [0.018, 0.170]];
    let outline = half + [[-0.018, 0.170], [-0.044, 0.152], [-0.058, 0.115], [-0.054, 0.070], [-0.045, 0.005], [-0.050, -0.052], [-0.036, -0.088]];
    foot.plate(outline, 0.026, "hide", #{ bevel: 0.006, at: [0, 0.021, 0], rot: [90, 0, 0] });
    foot.box([0, 0.010, -0.050], [0.088, 0.020, 0.080], "hide", #{ bevel: 0.004 });
    foot.box([0, 0.008, 0.095], [0.098, 0.016, 0.105], "hide", #{ bevel: 0.004 });
    o.add(foot, #{ at: [ankle.x, 0, ankle.z], rot: rot(0, turn, 0) });
}

fn sleeve(o, joints, front) {
    let a = vec3(joints[0]); let b = vec3(joints[1]); let c = vec3(joints[2]);
    let inner = lerp(a, vec3(0, a.y - 0.01, 0), 0.35);
    let path = catmull_rom([inner, a, lerp(a, b, 0.55), b, lerp(b, c, 0.22), lerp(b, c, 0.36)], 5);
    let ts = linspace(0, 1, path.len());
    let radii = ts.map(|t| { let r = interp(t, [0, 0.2, 0.42, 0.6, 0.8, 0.92, 1.0], [0.070, 0.082, 0.070, 0.062, 0.068, 0.070, 0.050]); [r, r] });
    wrap(o, path, radii, front, "jacket", #{ n: 16, fold: |t, a| 1.0 + 0.085 * sin(a * 2.0 + t * 30.0) * smoothstep(0.2, 0.5, t) * smoothstep(1.0, 0.92, t) });
    // Leather bracer with brass rims and lacing plates.
    let at = |t| lerp(b, c, t);
    wrap(o, [0.30, 0.34, 0.60, 0.88, 0.94].map(|t| at.call(t)), [[0.050, 0.050], [0.060, 0.060], [0.052, 0.052], [0.043, 0.042], [0.036, 0.035]], front, "leather", #{ n: 12 });
    for t in [0.37, 0.86] {
        let r = lerp(0.063, 0.047, (t - 0.35) / 0.5);
        wrap(o, [t - 0.03, t - 0.02, t + 0.02, t + 0.03].map(|k| at.call(k)), [[r - 0.008, r - 0.008], [r, r], [r, r], [r - 0.008, r - 0.008]], front, "brass", #{ n: 12 });
    }
}

fn tunic(o) {
    o.mesh(blob([[[-0.012, 0.88, 0], [0.142, 0.105, 0.112]]], 0.02, #{ smooth: 1, triangles: 300 }), "trousers");
    let ys = [0.80, 0.86, 0.93, 1.0, 1.06, 1.12, 1.19, 1.26, 1.32, 1.37, 1.41, 1.45];
    let path = ys.map(|y| { let p = torso(y, 90, 0); vec3((torso(y, 0, 0).x + torso(y, 180, 0).x) / 2.0, y, (p.z + torso(y, 270, 0).z) / 2.0) });
    let radii = ys.map(|y| { let l = torso(y, 0, 0) - torso(y, 180, 0); let d = torso(y, 90, 0) - torso(y, 270, 0); [l.x / 2.0, d.z / 2.0] });
    wrap(o, path, radii, [0, 0, 1], "linen", #{ n: 24, fold: |t, a| 1.0 + 0.03 * sin(a * 9.0 + 3.0 * t) * (1.0 - smoothstep(0.1, 0.5, t)), color: [1, 1, 1] });
    o.tube([[0, 1.40, -0.005], [0, 1.50, 0.004]], [0.058, 0.054], "skin", #{ segs: 14 });
}

fn jacket(o) {
    // One sheet around the back, open in front, with split tails.
    let vs = linspace(0, 1, 15); let us = linspace(0, 1, 41); let rows = [];
    for u in us {
        let side = abs(u * 2.0 - 1.0); let row = [];
        for v in vs {
            let hem = 0.80 - 0.13 * (1.0 - side) ** 0.7 + 0.03 * side ** 6;
            let y = lerp(1.405, hem, v);
            let open = interp(y, [0.70, 0.85, 1.03, 1.22, 1.40], [62, 40, 17, 24, 44]);
            let a = lerp(90 + open, 450 - open, u);
            let flare = 0.075 * smoothstep(1.03, 0.68, y);
            let fold = 0.022 * sin(u * 40.0) * smoothstep(1.02, 0.76, y);
            row.push(torso(fmax(y, 0.76), a, 0.014 + flare + fold) + vec3(0, fmin(y - 0.76, 0.0), 0));
        }
        rows.push(row);
    }
    let trim = |u, v| if u < 0.03 || u > 0.97 || v > 0.94 { [1.0, 1.0, 1.0] } else { shade([0.92, 0.95, 0.95], 1.0 - 0.15 * v) };
    sheet(o, rows, 0.009, "jacket", #{ paint: trim, lining: [0.45, 0.45, 0.5] });
    // Leather edging follows the opening and the hem.
    let edge = rows[0] + rows.map(|r| r[r.len() - 1]).extract(1) + reversed(rows[rows.len() - 1]).extract(1);
    o.tube(edge, 0.0075, "leather", #{ segs: 6, color: [1, 0.95, 0.9] });
}
fn reversed(list) { let r = list; r.reverse(); r }

fn belts(o) {
    ring_strap(o, 1.030, 0.0, 90, 450, 0.026, 0.050, 0.009, "hide", [1.2, 1.15, 1.1]);
    let p = torso(1.03, 90, 0.036);
    o.box(p, [0.070, 0.062, 0.014], "brass", #{ bevel: 0.006 });
    o.box(p + vec3(0, 0, 0.005), [0.042, 0.034, 0.012], "hide", #{ bevel: 0.003 });
    // Second belt hangs low toward the satchel.
    ring_strap(o, 0.955, -0.040, 90, 450, 0.050, 0.032, 0.008, "leather", [1, 1, 1]);
    // Belt pouches on the right hip.
    for a in [128, 158] {
        let q = torso(0.955 - 0.04 * cos(radians(a)), a, 0.066); let yaw = 90 - a;
        o.box(q + vec3(0, -0.022, 0), [0.062, 0.078, 0.042], "leather", #{ bevel: 0.010, rot: [0, yaw, 0] });
        o.box(q + vec3(0, 0.010, 0), [0.068, 0.034, 0.050], "hide", #{ bevel: 0.008, rot: [0, yaw, 0], color: [1.3, 1.2, 1.1] });
    }
    // Chest strap from the right shoulder to the left hip.
    let path = []; let outs = [];
    for t in linspace(0, 1, 14) {
        let y = lerp(1.235, 1.00, t); let a = lerp(98, 28, t ** 0.9);
        path.push(torso(y, a, 0.025)); outs.push(vec3(cos(radians(a)), 0.1, sin(radians(a)) * 1.3));
    }
    strap(o, path, outs, 0.040, 0.008, "leather", #{ color: [0.95, 0.9, 0.85] });
    // Satchel on the left hip.
    let bag = object("bag");
    bag.box([0, 0, 0], [0.200, 0.165, 0.075], "leather", #{ bevel: 0.022, taper: 0.92 });
    bag.box([0, 0.045, 0.006], [0.206, 0.090, 0.082], "leather", #{ bevel: 0.016, color: [0.78, 0.74, 0.7] });
    for x in [-0.055, 0.055] {
        bag.box([x, -0.005, 0.043], [0.022, 0.095, 0.010], "hide", #{ bevel: 0.003 });
        bag.box([x, -0.020, 0.049], [0.030, 0.024, 0.010], "brass", #{ bevel: 0.004 });
    }
    bag.tube([[-0.10, 0.105, 0], [0.10, 0.105, 0]], 0.036, "linen", #{ segs: 10, color: [0.9, 0.82, 0.75] });
    for x in [-0.06, 0.06] { bag.tube([[x - 0.010, 0.105, 0], [x + 0.010, 0.105, 0]], 0.040, "hide", #{ segs: 10 }); }
    o.add(bag, #{ at: [0.262, 0.835, -0.030], rot: [6, 74, 0] });
}

// Dagger strapped to the left thigh.
fn thigh_sheath(o) {
    let a = vec3(global::LEFT_LEG[0]); let b = vec3(global::LEFT_LEG[1]);
    let at = |t| lerp(a, b, t);
    for t in [0.36, 0.56] { let r = 0.112 - 0.018 * t; wrap(o, [t - 0.035, t - 0.025, t + 0.025, t + 0.035].map(|k| at.call(k) + vec3(0, 0, 0.008)), [[r - 0.012, r - 0.006], [r, r + 0.004], [r, r + 0.004], [r - 0.012, r - 0.006]], [0, 0, 1], "hide", #{ n: 18, color: [1.2, 1.15, 1.1] }); }
    let knife = object("knife");
    knife.plate([[-0.022, 0.05], [0.022, 0.05], [0.020, -0.12], [0, -0.165], [-0.020, -0.12]], 0.022, "leather", #{ bevel: 0.006 });
    knife.box([0, 0.052, 0], [0.050, 0.016, 0.028], "brass", #{ bevel: 0.005 });
    knife.box([0, 0.072, 0], [0.064, 0.014, 0.020], "brass", #{ bevel: 0.005 });
    knife.tube([[0, 0.075, 0], [0, 0.105, 0], [0, 0.150, 0]], [0.011, 0.014, 0.012], "hide", #{ segs: 8 });
    knife.box([0, 0.156, 0], [0.028, 0.016, 0.026], "brass", #{ bevel: 0.006 });
    o.add(knife, #{ at: at.call(0.42) + vec3(0.092, 0, 0.066), rot: aim(a - b, [0.8, 0, 0.6]) });
}

fn shawl(o) {
    // Drape over the shoulders with a point at the front.
    let us = linspace(0, 1, 57); let vs = [0.0, 0.12, 0.26, 0.42, 0.58, 0.72, 0.82, 0.90, 1.0]; let rows = [];
    for u in us {
        let a = u * 2.0 * PI() - PI() / 2.0; let row = [];
        let point = fmax(0.0, sin(a - 0.25)) ** 3; let back = fmax(0.0, -sin(a)) ** 2;
        for v in vs {
            let shoulder = abs(cos(a)) ** 1.5;
            let rx = lerp(0.082, 0.262, v ** 0.8); let rz = lerp(0.078, 0.158, v ** 0.75);
            let drop = 0.055 * v + 0.085 * v ** 3 + v * v * (0.115 * point + 0.09 * back - 0.012 * shoulder);
            let fold = 1.0 + (0.05 * sin(a * 7.0 + 2.0 * v) + 0.025 * sin(a * 13.0)) * v;
            row.push(vec3(cos(a) * rx * fold, 1.445 - drop, sin(a) * rz * fold + 0.004));
        }
        rows.push(row);
    }
    sheet(o, rows, 0.009, "shawl", #{ lining: shade(global::ORANGE, 0.55), paint: |u, v| if v > 0.70 && v < 0.80 { global::CREAM } else { shade(global::ORANGE, 0.85 + 0.2 * v) } });
    // Two thick turns around the neck.
    for q in [[1.452, 0.092, 0.090, 0.034, 7, 0.0], [1.490, 0.080, 0.080, 0.029, 5, 1.7]] {
        let path = []; let radii = [];
        for t in linspace(0, 1, 33) {
            let a = t * 2.0 * PI() - PI() / 2.0;
            path.push([cos(a) * q[1], q[0] + 0.012 * sin(a + q[5]) - 0.012 * sin(a), 0.006 + sin(a) * (q[2] + 0.008)]);
            radii.push([q[3] * (1.0 + 0.10 * sin(a * 3.0 + q[5])), q[3] * (0.95 + 0.10 * cos(a * 2.0))]);
        }
        radii[32] = radii[0];
        let turns = q[4];
        wrap(o, path, radii, [0, 1, 0], "shawl", #{ n: 12, cap: false, fold: |t, a| 1.0 + 0.10 * sin(a * 4.0 + t * 2.0 * PI() * turns), color: shade(global::ORANGE, 1.06) });
    }
    o.mesh(blob([[[0.03, 1.455, -0.115], [0.046, 0.036, 0.032], rot(0, 0, -25)]], 0.009, #{ smooth: 1, triangles: 160 }), "shawl", #{ color: global::ORANGE });
    tail(o, [[0.05, 1.46, -0.10], [0.13, 1.42, -0.20], [0.27, 1.34, -0.29], [0.42, 1.33, -0.36], [0.56, 1.24, -0.46]], 0.135, 0.0);
    tail(o, [[0.02, 1.45, -0.10], [0.07, 1.33, -0.21], [0.15, 1.16, -0.27], [0.27, 1.06, -0.33], [0.36, 0.95, -0.36]], 0.120, 2.0);
}
// Scarf end carried by the wind, with a pale stripe and a fringe.
fn tail(o, pts, width, phase) {
    let path = catmull_rom(pts, 7); let rows = []; let last = path.len() - 1;
    for k in 0..=last {
        let t = frac(k, last); let d = normalize(path[fmin(k + 1, last).to_int()] - path[fmax(k - 1, 0).to_int()]);
        let down = normalize(vec3(0, -1, 0) + d * d.y); let nrm = cross(d, down);
        let w = width * (0.55 + 0.6 * t);
        rows.push(linspace(-0.5, 0.5, 9).map(|s| path[k] + down * (s * w) + nrm * (0.030 * sin(s * 7.0 + t * 7.0 + phase) * (0.35 + t))));
    }
    sheet(o, rows, 0.008, "shawl", #{ paint: |u, v| if (u > 0.74 && u < 0.82) || (u > 0.88 && u < 0.93) { global::CREAM } else { shade(global::ORANGE, 0.9 + 0.15 * u) } });
    let end = rows[last]; let d = normalize(rows[last][4] - rows[last - 1][4]);
    for j in 0..9 { o.tube([end[j] - d * 0.01, end[j] + d * 0.022, end[j] + d * 0.05 + vec3(0, -0.008, 0)], [0.006, 0.007, 0.003], "linen", #{ segs: 5 }); }
}

fn hair(o) {
    let skull = |az, el, k| { let a = radians(az); let e = radians(el);
        vec3(cos(e) * sin(a) * 0.101 * k, 0.030 + sin(e) * 0.110 * k, -0.014 + cos(e) * cos(a) * 0.116 * k) };
    // Close cap behind the hairline.
    let rows = [];
    for i in 0..=8 { let row = []; for j in 0..=24 {
        let az = j * 15.0; let low = interp(abs(az - 180.0), [0, 80, 105, 130, 180], [-38, -22, 5, 34, 42]);
        row.push(skull.call(az, lerp(90, low, frac(i, 8)), 1.045));
    } rows.push(row); }
    o.grid(rows, "hair", #{ away: [0, 0.03, -0.014], color: [0.7, 0.68, 0.68] });
    // Layers of locks from the nape to the crown, combed back by the wind.
    for layer in [[-8, 9, 0.030, 100, 0.95], [18, 9, 0.033, 112, 0.85], [44, 9, 0.034, 128, 1.0], [68, 7, 0.034, 150, 1.12]] {
        let n = layer[1];
        for i in 0..n {
            let az = 180 + lerp(-layer[3], layer[3], frac(i, n - 1)) + random(-5, 5); let el = layer[0] + random(-4, 4);
            let sweep = if az < 180 { 14 } else { -14 };
            let kick = random(0.9, 1.15);
            let p = [skull.call(az, el + 14, 0.98), skull.call(az + sweep * 0.4, el - 6, 1.13 * kick), skull.call(az + sweep, el - 28, 1.17 * kick), skull.call(az + sweep * 1.4, el - 46, 1.30 * kick)];
            lock(o, p, layer[2], normalize(p[1] - vec3(0, 0.02, -0.014)), "hair", shade([1, 0.96, 0.92], layer[4] * random(0.85, 1.1)));
        }
    }
    // Tousled top and a fringe that falls over the goggles strap.
    for q in [[-0.062, 0.030, -0.120, 0.026, 0.95], [-0.040, 0.050, -0.095, 0.030, 1.15], [-0.012, 0.062, -0.050, 0.032, 1.0], [0.022, 0.062, 0.020, 0.032, 1.2], [0.050, 0.050, 0.085, 0.030, 1.05], [0.070, 0.026, 0.128, 0.026, 0.95], [0.006, 0.030, -0.010, 0.034, 1.1]] {
        // Root at the front hairline, rising and blown back toward +X.
        let x = q[0]; let y = 0.128 - x * x * 5.0; let z = q[1] + 0.028;
        lock(o, [[x, y - 0.020, z], [x + 0.004, y + 0.026, z + 0.004], [lerp(x, q[2], 0.5) + 0.012, y + 0.042, z - 0.055], [q[2] + 0.030, y + 0.034, z - 0.125]], q[3], [0, 1, 0.3], "hair", shade([1, 0.96, 0.92], q[4]));
    }
    for q in [[-0.070, 0.075, 0.072, -0.096, 0.010, 0.060], [-0.045, 0.080, 0.092, -0.074, 0.034, 0.092], [0.066, 0.078, 0.078, 0.095, 0.015, 0.058], [0.030, 0.078, 0.100, 0.052, 0.040, 0.106]] {
        lock(o, [[q[0], q[1], q[2]], [(q[0] + q[3]) * 0.5, (q[1] + q[4]) * 0.5 + 0.004, (q[2] + q[5]) * 0.5 + 0.014], [q[3], q[4], q[5]]], 0.020, [q[0] * 4, 0.2, 1], "hair", [1.05, 1.0, 0.95]);
    }
}
fn goggles(o) {
    let path = []; let outs = [];
    for t in linspace(0, 1, 33) { let a = t * 2.0 * PI() + PI(); path.push(vec3(sin(a) * 0.112, 0.082 - 0.012 * (1.0 - cos(a)), -0.012 + cos(a) * 0.124)); outs.push(vec3(sin(a), 0.15, cos(a))); }
    strap(o, path, outs, 0.030, 0.007, "hide", #{ color: [1.2, 1.15, 1.1] });
    for s in [-1, 1] {
        let r = rot(68, s * 24, 0); let at = [s * 0.045, 0.088, 0.090];
        o.lathe([[0.034, 0], [0.040, 0.010], [0.036, 0.022]], "hide", #{ segs: 18, at: at, rot: r });
        o.lathe([[0.030, 0.016], [0.039, 0.018], [0.040, 0.034], [0.034, 0.040], [0.029, 0.036]], "brass", #{ segs: 18, at: at, rot: r });
        o.lathe([[0.031, 0.034], [0.020, 0.039], [0, 0.041]], "glass", #{ segs: 18, at: at, rot: r });
    }
    o.box([0, 0.096, 0.122], [0.026, 0.012, 0.014], "brass", #{ bevel: 0.004, rot: [-20, 0, 0] });
}

// ---------- Props ----------

// Hangs from the origin: arched handle, brass cage, glowing ember inside.
fn lantern() {
    let o = object("lantern");
    let arch = linspace(0, PI(), 13).map(|a| vec3(cos(a) * 0.058, -0.058 + sin(a) * 0.058, 0));
    o.tube([vec3(0.062, -0.105, 0)] + arch + [vec3(-0.062, -0.105, 0)], 0.0055, "brass", #{ segs: 6 });
    o.lathe([[0.012, -0.070], [0.020, -0.082], [0.030, -0.088], [0.064, -0.112], [0.070, -0.122], [0.056, -0.128], [0, -0.128]], "brass", #{ segs: 8, flip: true });
    o.lathe([[0, -0.300], [0.058, -0.300], [0.074, -0.288], [0.070, -0.272], [0.054, -0.262], [0, -0.262]], "brass", #{ segs: 8 });
    for k in 0..8 {
        let a = PI() * k / 4.0; let q = |r, y| [cos(a) * r, y, sin(a) * r];
        o.tube([q.call(0.053, -0.266), q.call(0.064, -0.215), q.call(0.064, -0.175), q.call(0.053, -0.124)], 0.0045, "brass", #{ segs: 5 });
    }
    o.crystal([0, -0.262, 0], 0.032, 0.115, "ember", #{ sides: 7 });
    o.crystal([0.016, -0.262, 0.012], 0.017, 0.070, "ember", #{ sides: 6, rot: [18, 0, -24], color: [1, 0.75, 0.5] });
    o.crystal([-0.017, -0.262, -0.008], 0.016, 0.062, "ember", #{ sides: 6, rot: [-14, 0, 26], color: [1, 0.75, 0.5] });
    o
}

fn build_body() {
    let o = object("body");
    leg(o, global::RIGHT_LEG, -16); leg(o, global::LEFT_LEG, 30);
    tunic(o); jacket(o);
    sleeve(o, global::RIGHT_ARM, [0, 0.3, 1]); sleeve(o, global::LEFT_ARM, [0, 0.3, 1]);
    shawl(o);
    let head = object("head");
    face(head, global::FACE); hair(head);
    o.add(head, #{ at: global::HEAD, rot: rot(2, 10, -3), scale: 1.18 });
    let gloves = ["leather", "leather", "skin"];
    let fist = hand([62, 78, 55], [[0.026, -0.022, 0.006], [0.046, -0.058, 0.036], [0.022, -0.084, 0.060]], gloves);
    o.add(fist, #{ at: global::RIGHT_ARM[2], rot: grip_rot(), scale: [-1.08, 1.08, 1.08] });
    let rest = hand([38, 48, 30], [[0.026, -0.022, 0.006], [0.054, -0.050, 0.020], [0.060, -0.086, 0.030]], gloves);
    let w = vec3(global::LEFT_ARM[2]); let dir = normalize(vec3(-0.55, -0.55, 0.45));
    o.add(rest, #{ at: w, rot: aim(dir * -1.0, [-0.6, 0.2, -0.75]), scale: 1.08 });
    o.finish(#{ ao: 0.6, ao_distance: 0.22, rays: 32, sharp_angle: 48 })
}
fn grip_rot() { let a = global::RIGHT_ARM; aim(normalize(vec3(a[1]) - vec3(a[2])), [0.1, -1, 0.35]) }

fn build_gear() {
    let o = object("gear");
    belts(o); thigh_sheath(o);
    let head = object("goggles"); goggles(head);
    o.add(head, #{ at: global::HEAD, rot: rot(2, 10, -3), scale: 1.18 });
    let grip = vec3(global::RIGHT_ARM[2]) + grip_rot() * vec3(0, -0.108, 0.036);
    o.add(lantern(), #{ at: grip, rot: rot(0, -20, 4), scale: 1.12 });
    o.finish(#{ ao: 0.5, ao_distance: 0.15, sharp_angle: 40 })
}

fn build_base() {
    let o = object("base");
    // Weathered sandstone plinth, wind-blown sand on top.
    o.lathe([[0, -0.13], [0.50, -0.13], [0.54, -0.11], [0.53, -0.05], [0.56, -0.04], [0.56, -0.012], [0.53, 0.0], [0.47, 0.0], [0.46, -0.008], [0.44, -0.008], [0.43, 0.0], [0, 0.0]], "stone", #{ segs: 24, wobble: 0.006, colors: [0.7, 0.7, 0.75, 0.6, 0.85, 0.95, 1.1, 1.0, 0.55, 0.55, 1.0, 1.05].map(|k| shade([0.92, 0.9, 0.88], k)) });
    let dune = |cx, cz, r, h, turn| {
        let rows = linspace(0, 1, 7).map(|t| linspace(0, 2.0 * PI(), 25).map(|a| {
            let q = rot(0, turn, 0) * vec3(cos(a) * r * t, 0, sin(a) * r * 0.55 * t);
            vec3(cx + q.x, h * (1.0 - smoothstep(0.0, 1.0, t)) - 0.003, cz + q.z) }));
        o.grid(rows, "sand", #{ along: [0, 1, 0] });
    };
    dune.call(0.25, -0.25, 0.17, 0.075, 25); dune.call(-0.27, 0.24, 0.17, 0.035, -30); dune.call(-0.34, -0.10, 0.17, 0.045, 60);
    // Broken waystone with an ember rune.
    o.box([-0.36, 0.20, -0.20], [0.21, 0.48, 0.15], "stone", #{ bevel: 0.022, jitter: 0.014, taper: 0.86, rot: [-5, 24, 7] });
    o.box([-0.17, 0.045, -0.37], [0.15, 0.11, 0.12], "stone", #{ bevel: 0.018, jitter: 0.012, rot: [8, -30, 16], color: [0.9, 0.88, 0.86] });
    let rune = object("rune");
    for q in [[0, 0.03, 45], [0, -0.03, 45]] { rune.box([q[0], q[1], 0], [0.034, 0.034, 0.012], "ember", #{ rot: [0, 0, q[2]] }); }
    rune.box([0, -0.082, 0], [0.012, 0.050, 0.012], "ember"); rune.box([0, 0.082, 0], [0.012, 0.050, 0.012], "ember");
    o.add(rune, #{ at: rot(-5, 24, 7) * vec3(0, 0.08, 0.070) + vec3(-0.36, 0.20, -0.20), rot: rot(-8, 24, 7) });
    for q in [[0.36, 0.16, 0.050], [0.42, 0.06, 0.030], [-0.42, 0.06, 0.036], [-0.05, 0.42, 0.024], [0.10, 0.44, 0.034]] {
        o.box([q[0], q[2] * 0.55, q[1]], [q[2] * 2.0, q[2] * 1.4, q[2] * 1.6], "stone", #{ bevel: q[2] * 0.35, jitter: q[2] * 0.25, rot: [0, q[0] * 200, 8], color: shade([1, 0.97, 0.93], random(0.85, 1.05)) });
    }
    // Desert succulent.
    for ring in [[7, 0.10, 35], [5, 0.075, 62]] { for k in 0..ring[0] {
        let a = 2.0 * PI() * (k + ring[2] / 90.0) / ring[0]; let e = radians(ring[2]);
        o.feather([0.33, 0.045, -0.24], [cos(a) * cos(e), sin(e), sin(a) * cos(e)], [-cos(a), 1, -sin(a)], ring[1] * 1.3, 0.045, "plant", #{ to: [1.2, 1.15, 0.9], tip: [1, 0.75, 0.6], droop: -0.2, camber: 0.3 });
    } }
    o.finish(#{ ao: 0.7, ao_distance: 0.35, sharp_angle: 35 })
}

fn build() {
    random_seed(7);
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
