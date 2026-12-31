// The hero of the battle remaster: green spikes, yellow armor, gray cape, seen in a 40 pixel sprite.
// What the sprite does not show (back, face from the front, seams) is invented here.
const TITLE = "Battle remaster: hero";
const STYLE = "anime";
const VIEWS = ["front", "30,-6", "side", "back"];
export const MATERIALS = #{
    skin:   #{ color: 0xf2c29c, roughness: 0.6 },
    face:   #{ color: 0xf8cba8, roughness: 0.6, painted: true },
    paint:  #{ color: 0xffffff, roughness: 0.35, painted: true },
    glint:  #{ color: 0xffffff, glow: 0.4 },
    hair:   #{ color: 0xffffff, roughness: 0.42 },
    enamel: #{ color: 0xe8a818, metallic: 0.35, roughness: 0.34 },
    amber:  #{ color: 0xb87414, metallic: 0.35, roughness: 0.40 },
    gold:   #{ color: 0xe9c777, metallic: 0.9, roughness: 0.28 },
    steel:  #{ color: 0x8d94a2, metallic: 0.9, roughness: 0.32 },
    dark:   #{ color: 0x34374a, metallic: 0.7, roughness: 0.42 },
    suit:   #{ color: 0x2f2d40, roughness: 0.85 },
    cloth:  #{ color: 0x2a2838, roughness: 0.9 },
    strap:  #{ color: 0x54382a, roughness: 0.6 },
    sole:   #{ color: 0x1b1a22, roughness: 0.8 },
    cape:   #{ color: 0xffffff, roughness: 0.92 },
    scarf:  #{ color: 0xffffff, roughness: 0.95 },
    gem:    #{ color: 0x58e6ff, glow: 0.9 },
};
export const SKINS = #{
    "armor/enamel": #{ material: "Battle enamel | smooth | 0.5 | 0.0008 | | b87c10 d99a18 eeb42c | rough=0.32 peel=0.4 | armor paint", resolution: 1024 },
    "armor/amber":  #{ material: "Burnt enamel | smooth | 0.4 | 0.0008 | grimy | 7a4a0c 9a6212 b47a1c | rough=0.4 peel=0.5 | armor paint" },
    "armor/dark":   #{ material: "Armor steel | metal | 0.3 | 0.0006 | | 2c2f3c 414557 5a5f74 | rough=0.4 | steel" },
    "armor/strap":  #{ material: "brown-leather", scale: 0.5 },
    "suit/suit":    #{ material: "Quilted weave | rough | 0.12 | 0.0010 | | 201e2c 2c2a3c 3a384e | detail=5 rough=0.9 | canvas" },
};
const POSE = #{
    aim: #{ upperarm_l: [0.74, -0.67, 0], lowerarm_l: [0.66, -0.72, 0.22], upperarm_r: [-0.74, -0.67, 0], lowerarm_r: [-0.66, -0.72, 0.22],
        thigh_l: [0.12, -1, 0.02], thigh_r: [-0.12, -1, 0.02], calf_l: [0.08, -1, -0.04], calf_r: [-0.08, -1, -0.04] },
    hand_l: #{ fingers: [0.5, -0.85, 0.2], palm: [-0.85, -0.5, 0.1], curl: 0.35 },
    hand_r: #{ fingers: [-0.5, -0.85, 0.2], palm: [0.85, -0.5, 0.1], curl: 0.35 },
};
fn figure() { human(global::POSE + #{ height: 1.76, male: 1.0, muscle: 0.75, shoulders: 0.5, waist: -0.3, weight: -0.2, neck: 0.3, hands: 0.3, feet: 0.4, smooth: 60 }) }

// ---------- Head, local frame at the middle of the skull ----------
const HEAD = [[-0.112, 0.014, 0.064, 0.040], [-0.102, 0.034, 0.074, 0.006], [-0.080, 0.053, 0.079, -0.026], [-0.050, 0.064, 0.080, -0.056], [-0.020, 0.069, 0.079, -0.082],
              [0.020, 0.074, 0.083, -0.100], [0.055, 0.076, 0.080, -0.100], [0.085, 0.065, 0.062, -0.088], [0.105, 0.041, 0.025, -0.055], [0.112, 0.006, -0.010, -0.022]];
const OUTLINE = [1, 2, 3].map(|c| catmull_rom(global::HEAD.map(|r| vec3(r[c], r[0], 0)), 6));
fn at_height(y, column) { let line = global::OUTLINE[column - 1]; interp(y, line.map(|p| p.y), line.map(|p| p.x)) }
fn face_z(x, y) {
    let front = at_height(y, 2); let side = front - 0.42 * (front - at_height(y, 3));
    let nose = 0.017 * exp(-((x / 0.0075) ** 2.0)) * smoothstep(-0.004, -0.044, y) * smoothstep(-0.056, -0.046, y);
    side + (front - side) * fmax(0.0, 1.0 - fmin(abs(x) / at_height(y, 1), 1.0) ** 2.5) ** 0.42 + nose
}
fn on_face(x, y, out) { vec3(x, y, face_z(x, y) + out) }
// open: lids, 0 to 1. shout: mouth, 0 to 1. The drawing carries the look, so relief stays small.
fn head(open, shout) {
    let o = object("head"); let rows = []; let tones = [];
    for y in linspace(-0.112, 0.112, 72) { let row = []; let w = at_height(y, 1); let back = at_height(y, 3); let side = at_height(y, 2) - 0.42 * (at_height(y, 2) - back);
        for i in 0..=80 { let t = i / 40.0 - 1.0; let a = PI() * (0.45 * t + 0.55 * t ** 3.0); let x = w * sin(a); let z = if cos(a) > 0.0 { face_z(x, y) } else { side - (side - back) * abs(cos(a)) ** 0.9 }; row.push(vec3(x, y, z));
            let q = abs(x); let blush = 0.30 * exp(-(((q - 0.044) / 0.012) ** 2.0) - (((y + 0.050) / 0.008) ** 2.0));
            // Shade of the jaw, under the hair, and the hollow of the cheek: hard-edged, as in a cel.
            let jaw = smoothstep(0.024, 0.010, z) * smoothstep(-0.040, -0.052, y); let fringe = smoothstep(0.004, 0.010, y + 0.006 * sin(x * 160.0)); let cheek = 0.45 * smoothstep(0.0, 0.004, q - 0.050 + (y + 0.075) * 0.55) * smoothstep(-0.050, -0.062, y);
            tones.push(mix(mix([1, 1, 1], [1.0, 0.76, 0.70], blush), [0.86, 0.69, 0.70], clamp(fmax(jaw, fmax(0.8 * fringe, cheek)), 0.0, 1.0))); }
        rows.push(row); }
    let c = (rows[0][0] + rows[0][40]) / 2.0; let e = (rows[71][0] + rows[71][40]) / 2.0; rows.insert(0, rows[0].map(|p| lerp(c, p, 0.02))); rows.push(rows[72].map(|p| lerp(e, p, 0.02)));
    let first = tones.extract(0, 81); let last = tones.extract(71 * 81, 81);
    o.grid(rows, "face", #{ away: [0, 0.01, 0], colors: first + tones + last });
    for s in [-1, 1] {
        eye(o, s, open);
        // Pointed ears with a darker shell.
        let ear = [vec3(s * 0.064, -0.044, 0.000), vec3(s * 0.076, -0.020, -0.008), vec3(s * 0.090, 0.006, -0.020), vec3(s * 0.106, 0.036, -0.040)];
        o.sweep(ear, [[0.008, 0.005], [0.018, 0.006], [0.014, 0.005], [0.0006, 0.0006]], "face", #{ front: [s, 0, 0.4], segs: 16 });
        o.sweep(ear.map(|p| p + vec3(s * 0.0045, 0.001, 0.003)), [[0.002, 0.002], [0.010, 0.003], [0.007, 0.002], [0.0003, 0.0003]], "face", #{ front: [s, 0, 0.4], segs: 12, color: [0.86, 0.64, 0.62] });
    }
    // Side of the nose, one short stroke.
    o.tube([[0.0085, -0.030], [0.0100, -0.040], [0.0060, -0.0475], [0.0, -0.0490]].map(|q| on_face(q[0], q[1], 0.0006)), [0.0002, 0.0006, 0.0008, 0.0002], "paint", #{ color: [0.70, 0.40, 0.30] });
    // Mouth: a lens that opens downward, with a row of teeth and a short line under the lip.
    let us = linspace(-1, 1, 17); let half = 0.020 + 0.004 * shout; let top = |u| -0.0755 - 0.0022 * u * u + 0.0010 * u; let low = |u| top.call(u) - 0.0010 - shout * 0.019 * (1.0 - u * u);
    o.grid(linspace(0, 1, 6).map(|t| us.map(|u| on_face(half * u, lerp(low.call(u), top.call(u), t), 0.0007))), "paint", #{ along: [0, 0, 1], color: [0.34, 0.08, 0.09] });
    o.grid(linspace(0, 1, 3).map(|t| us.map(|u| on_face(half * 0.92 * u, lerp(top.call(u) - fmin(0.0050, 0.4 * (top.call(u) - low.call(u))), top.call(u), t), 0.0012))), "paint", #{ along: [0, 0, 1], color: [1, 1, 1] });
    o.tube(us.map(|u| on_face(half * 1.06 * u, top.call(u), 0.0014)), us.map(|u| 0.0010 * (1.0 - 0.5 * u * u)), "paint", #{ color: [0.42, 0.16, 0.14] });
    o.tube(linspace(-1, 1, 7).map(|u| on_face(0.006 * u, -0.0875 - 0.012 * shout + 0.0006 * u * u, 0.0006)), 0.0005, "paint", #{ color: [0.78, 0.50, 0.42] });
    o
}
// Sharp eye painted as thin layers. u: -1 nose, 1 temple. The upper lid comes down with its lashes.
fn eye(o, s, open) {
    let cx = 0.0370; let cy = -0.0225; let w = 0.0195;
    let raised = |u| cy + 0.0092 * (1.0 - abs(u - 0.10) ** 2.4 * (if u < 0.10 { 0.92 } else { 1.10 })) + 0.0050 * u - 0.0012; let lower = |u| cy - 0.0092 * (1.0 - abs(u - 0.10) ** 2.4 * (if u > 0.10 { 1.15 } else { 0.88 })) + 0.0050 * u;
    let upper = |u| lerp(lower.call(u) + 0.0009, raised.call(u), open); let at = |u, y, k| on_face(s * (cx + u * w), y, k); let us = linspace(-0.97, 0.97, 21); let ts = linspace(0, 1, 9); let tint = [];
    let rows = ts.map(|t| us.map(|u| { tint.push(mix([1, 1, 1], [0.62, 0.62, 0.74], smoothstep(0.62, 0.80, t))); at.call(u, lerp(fmin(lower.call(u), upper.call(u)), upper.call(u), t), 0.0006) }));
    o.grid(rows, "paint", #{ along: [0, 0, 1], colors: tint });
    let disc = |mat, rx, ry, dx, dy, k, paint| { let v = []; let c = []; let f = []; let n = 32; let rings = [0.0, 0.3, 0.55, 0.78, 0.90, 1.0];
        for r in rings { for i in 0..n { let a = 2.0 * PI() * i / n; let u = clamp((dx + cos(a) * rx * r) / w, -0.95, 0.95); let y = clamp(cy + dy + sin(a) * ry * r, lower.call(u) + 0.0002, upper.call(u) - 0.0002); v.push(at.call(u, y, k)); c.push(paint.call(r, sin(a) * r)); } }
        for q in 0..rings.len() - 1 { for i in 0..n { let b = (i + 1) % n; f.push([q * n + i, q * n + n + i, q * n + n + b, q * n + b]); } }
        o.raw(v, f, mat, #{ colors: c, flip: s < 0 }); };
    // Red iris: dark above and at the rim, burning orange below.
    disc.call("paint", 0.0098, 0.0112, -0.0010, 0.0006, 0.0012, |r, y| if r > 0.86 { [0.34, 0.04, 0.05] } else { mix(mix([1.0, 0.66, 0.26], [0.95, 0.24, 0.10], smoothstep(-0.8, 0.0, y)), [0.48, 0.05, 0.06], smoothstep(0.05, 0.75, y)) });
    disc.call("paint", 0.0034, 0.0050, -0.0010, 0.0010, 0.0017, |r, y| [0.13, 0.02, 0.04]);
    disc.call("glint", 0.0026, 0.0028, -0.0010 - s * 0.0036, 0.0046, 0.0023, |r, y| [1, 1, 1]); disc.call("glint", 0.0013, 0.0014, -0.0010 + s * 0.0038, -0.0048, 0.0023, |r, y| [1, 0.92, 0.8]);
    let line = |curve, from, to, dy, radii, k, color| { let list = linspace(from, to, 19); o.sweep(list.map(|u| at.call(u, curve.call(clamp(u, -1.0, 1.0)) + dy.call(u), k)), list.map(|u| [radii.call(u), 0.0008]), "paint", #{ segs: 6, color: color }); };
    line.call(upper, -1.06, 1.22, |u| 0.0010 + 0.016 * fmax(0.0, u - 0.96), |u| 0.0012 + 0.0022 * smoothstep(-1.0, 0.6, u) * smoothstep(1.24, 0.95, u), 0.0022, [0.05, 0.09, 0.10]);
    line.call(lower, -0.20, 1.02, |u| -0.0003, |u| 0.0003 + 0.0006 * smoothstep(0.0, 0.85, u), 0.0012, [0.42, 0.18, 0.16]); line.call(upper, -0.50, 1.00, |u| 0.0040, |u| 0.0004, 0.0006, [0.72, 0.42, 0.34]);
    // Heavy brow, low at the nose.
    let brow = linspace(0, 1, 13); o.sweep(brow.map(|t| on_face(s * lerp(0.0125, 0.0620, t), -0.0095 + 0.0245 * t - 0.0085 * t * t * t, 0.0016)), brow.map(|t| [0.0046 * (1.0 - 0.80 * t) * smoothstep(-0.10, 0.10, t) + 0.0003, 0.0012]), "paint", #{ segs: 6, color: [0.07, 0.24, 0.21] });
}

// ---------- Hair: thick spikes swept up and back ----------
fn skull(turn, up) { // up: degrees above the horizon
    let c = cos(radians(up)); vec3(sin(radians(turn)) * 0.079 * c, 0.018 + sin(radians(up)) * 0.100, -0.012 + cos(radians(turn)) * 0.098 * c) }
// One lock: narrow root, full belly, long bent tip. Flat below, a soft ridge above.
fn spike(o, turn, up, dir, len, wide, tone, bend) {
    let from = skull(turn, up); let out = normalize(from - vec3(0, 0.0, -0.012)); let d = normalize(vec3(dir[0], dir[1], dir[2]));
    let path = catmull_rom([from - out * 0.016, from + out * 0.016 + d * (len * 0.14), from + out * 0.026 + d * (len * 0.48) + vec3(0, -bend, 0), from + out * 0.016 + d * (len * 0.80) + vec3(0, bend * 0.2, 0), from + d * len + vec3(0, bend * 2.4, 0)], 12); let last = path.len() - 1; let n = 32; let rows = []; let colors = [];
    for i in 0..=last { let t = i * 1.0 / last; let along = normalize(path[fmin(i + 1, last).to_int()] - path[fmax(i - 1, 0).to_int()]); let side = normalize(cross(along, out)); let lift = cross(side, along);
        let w = wide * (0.62 + 0.38 * smoothstep(0.0, 0.35, t)) * (1.0 - smoothstep(0.30, 1.0, t) ** 1.15) + 0.0003; let row = [];
        for k in 0..n { let a = 2.0 * PI() * k / n; let c = cos(a); let q = sin(a); let ridge = if q > 0.0 { q ** 1.35 * 0.62 } else { q * 0.30 }; row.push(path[i] + side * (w * c) + lift * (w * ridge));
            let base = mix([0.07, 0.24, 0.23], [0.17, 0.52, 0.44], smoothstep(0.05, 0.50, t)); base = mix(base, [0.40, 0.78, 0.62], 0.7 * smoothstep(0.50, 1.0, t)); base = shade(base, tone * (1.0 - 0.40 * abs(c) ** 6.0));
            // Strands: thin darker lines that run to the tip, and one soft arc of shine.
            base = shade(base, 1.0 - 0.13 * (0.5 + 0.5 * cos(c * 17.0)) ** 3.0 * smoothstep(0.05, 0.25, t)); let arc = exp(-(((t - 0.36 + 0.07 * c * c) / 0.050) ** 2.0)); colors.push(mix(base, [0.70, 0.95, 0.84], 0.50 * arc * smoothstep(0.2, 0.8, q))); }
        rows.push(row); }
    o.rings(rows, "hair", #{ colors: colors });
}
// A mane swept up and back like a flame: few large locks, small ones only to break the outline.
fn hair() {
    let o = object("hair"); let r = rng(7); let rows = [];
    for t in linspace(0, 1, 14) { rows.push(linspace(0, 360, 49).map(|a| { let low = interp(abs(a - 180.0), [0, 70, 92, 112, 135, 180], [-50, -36, -22, -12, 20, 27]); let p = skull(a, lerp(89.5, low, t)); vec3(0, 0.018, -0.012) + (p - vec3(0, 0.018, -0.012)) * 1.05 })); }
    o.grid(rows, "hair", #{ away: [0, 0.02, 0], color: [0.08, 0.24, 0.22] });
    // Nape to crown: [height on the skull, first angle, last angle, count, length, lift, width].
    for q in [[-34, 118, 242, 5, 0.13, -0.55, 0.030], [-10, 104, 256, 6, 0.18, -0.12, 0.036], [16, 88, 272, 6, 0.24, 0.30, 0.042], [42, 74, 286, 6, 0.28, 0.72, 0.045], [68, 60, 300, 4, 0.30, 1.05, 0.047]] {
        for k in 0..q[3] { let a = lerp(q[1], q[2], k * 1.0 / (q[3] - 1)) + r.range(-5, 5); let s = sin(radians(a)); let c = cos(radians(a));
            spike(o, a, q[0], [s * 0.72, q[5] + r.range(-0.10, 0.12), c * 0.35 - 0.80], q[4] * r.range(0.86, 1.14), q[6] * r.range(0.9, 1.1), r.range(0.86, 1.08), r.range(0.008, 0.024)); } }
    // Hairline: tall locks thrown over the crown, the longest a little left of the middle.
    for q in [[-74, 14, -0.72, 0.62, -0.50, 0.18, 0.030], [-52, 28, -0.52, 0.95, -0.45, 0.23, 0.036], [-28, 40, -0.26, 1.10, -0.35, 0.27, 0.041], [2, 46, 0.06, 1.15, -0.28, 0.31, 0.044], [30, 40, 0.34, 1.05, -0.36, 0.26, 0.040], [54, 28, 0.60, 0.90, -0.46, 0.22, 0.036], [76, 14, 0.80, 0.55, -0.50, 0.17, 0.030]] { spike(o, q[0], q[1], [q[2], q[3], q[4]], q[5], q[6], r.range(1.0, 1.10), 0.020); }
    // Fringe: broad locks that fall over the brow, the middle one between the eyes.
    for q in [[-52, 30, -0.50, -0.85, 0.36, 0.115, 0.021], [-27, 38, -0.30, -0.90, 0.46, 0.112, 0.023], [-4, 42, 0.10, -0.92, 0.46, 0.128, 0.025], [24, 38, 0.38, -0.88, 0.44, 0.106, 0.022], [50, 30, 0.52, -0.85, 0.34, 0.118, 0.021]] { spike(o, q[0], q[1], [q[2], q[3], q[4]], q[5], q[6], 1.10, -0.004); }
    for s in [-1, 1] { spike(o, s * 74, 6, [s * 0.14, -1.0, 0.22], 0.120, 0.021, 1.0, -0.002); spike(o, s * 94, 0, [s * 0.22, -1.0, -0.10], 0.105, 0.022, 0.92, 0.0); }
    o
}

// ---------- Clothes ----------
fn band(o, h, center, normal, wide, gap, thick, mat) { let s = h.section(center, normal, 64); o.strap(s.points, s.normals, wide, thick, mat, #{ gap: gap, closed: true }); #{ points: s.points.map(|p| p), normals: s.normals } }
fn rim(o, h, center, normal, gap, r, mat) { let s = h.section(center, normal, 72); let p = []; for i in 0..72 { p.push(s.points[i] + s.normals[i] * gap); } p.push(p[0]); o.tube(p, r, mat, #{ segs: 8 }); }
fn rivet(o, at, n, r) { o.lathe([[r, -r * 0.4], [r, r * 0.2], [r * 0.6, r * 0.65], [0, r * 0.8]], "gold", #{ segs: 10, at: at, rot: facing(n, if abs(n.y) > 0.9 { vec3(0, 0, 1) } else { vec3(0, 1, 0) }) }); }
fn buckle(o, at, normal, up, w, tall) { let b = object("buckle"); b.box([0, 0, 0], [w, tall, 0.008], "gold", #{ bevel: 0.0024 }); b.box([0, 0, 0.003], [w * 0.62, tall * 0.56, 0.008], "strap", #{ bevel: 0.0015 }); b.box([0, 0, 0.007], [w * 0.13, tall * 0.8, 0.005], "gold", #{ bevel: 0.001 }); o.add(b, #{ at: at, rot: facing(up, normal) }); }
// A plate cut from the body with a rolled gold edge: the edge follows the same line as the cut.
fn plated(o, h, inside, gap, thick, smooth, mat) { o.mesh(h.garment(inside, #{ gap: gap, thickness: thick, smooth: smooth }), mat); }
fn armor(o, u, h) {
    let hip = h.rest_joint("pelvis").y; let neck = h.rest_joint("neck_01").y; let knee = h.rest_joint("calf_l").y; let arm = h.rest_joint("lowerarm_l"); let hand = h.rest_joint("hand_l"); let sh = h.rest_joint("upperarm_l"); let ankle = h.rest_joint("foot_l");
    let along = |p| { let q = vec3(abs(p.x), p.y, p.z); let d = normalize(hand - sh); dot(q - sh, d) / length(hand - sh) };
    // Quilted suit. Folds gather behind the knees, at the crotch and in the elbows.
    let fold = |p, region| { let k = if region.starts_with("leg") { exp(-(((p.y - knee - 0.03) / 0.10) ** 2.0)) + exp(-(((p.y - hip + 0.12) / 0.09) ** 2.0)) } else if region.starts_with("arm") { exp(-(((along.call(p) - 0.50) / 0.14) ** 2.0)) } else { 0.0 }; 0.005 + 0.0045 * k * (1.0 + sin(p.y * 210.0 + p.x * 60.0 + 3.0 * perlin3(p * 14.0))) };
    u.mesh(h.garment(|p, region| if region == "head" { neck + 0.015 - p.y } else if region.starts_with("hand") || region.starts_with("foot") { -1.0 } else { 1.0 }, #{ gap: fold, thickness: 0.002, smooth: 8 }), "suit");
    let cast = |x, y, side, lift| { let c = h.skin_cast([x, y, side], [0, 0, -side]); #{ p: c.point + c.normal * lift, n: c.normal } };
    // Belly: four lames, each one under the next above, with a rolled edge below.
    for i in 0..4 { let y0 = hip + 0.050 + 0.050 * i; let gap = 0.0105 + 0.0035 * i; let dip = |p| 0.32 * fmax(0.0, 0.10 - abs(p.x));
        plated(o, h, |p, region| if region == "torso" { fmin(p.y - y0 + dip.call(p), y0 + 0.075 - p.y) } else { -1.0 }, gap, 0.006, 26, if i % 2 == 0 { "amber" } else { "enamel" });
        for side in [-1, 1] { let xs = linspace(-0.118, 0.118, 25); o.tube(xs.map(|x| cast.call(x, y0 - 0.32 * fmax(0.0, 0.10 - abs(x)) + 0.004, side, gap + 0.0065).p), 0.0030, "gold", #{ segs: 7 }); } }
    // Breastplate: high collar line, cut over the lames in a V.
    let line = |x| neck - 0.275 + 0.30 * fmax(0.0, abs(x) - 0.02) - 0.75 * fmax(0.0, abs(x) - 0.115); let yoke = |x| neck - 0.020 + 0.22 * abs(x);
    plated(o, h, |p, region| if region == "torso" || region.starts_with("arm") { fmin(fmin(p.y - line.call(p.x), yoke.call(p.x) - p.y), 0.196 - abs(p.x)) } else { -1.0 }, 0.026, 0.009, 24, "enamel");
    let edge = |f, x0, x1, side, lift, r, mat| o.tube(smooth_path(linspace(x0, x1, 33).map(|x| cast.call(x, f.call(x), side, lift).p), 3), r, mat, #{ segs: 8 });
    for side in [-1, 1] { edge.call(|x| line.call(x) + 0.004, -0.158, 0.158, side, 0.028, 0.0046, "gold"); }
    // Raised inner panel on each breast, a keel down the middle and rivets along the edge.
    for s in [-1, 1] {
        let panel = [[0.022, -0.075], [0.022, -0.215], [0.060, -0.235], [0.112, -0.215], [0.142, -0.150], [0.118, -0.085], [0.070, -0.066]].map(|q| cast.call(s * q[0], neck + q[1], 1, 0.0275).p); panel.push(panel[0]); let round = catmull_rom(panel, 6); o.tube(round, 0.0026, "gold", #{ segs: 6 });
        for q in [[0.045, -0.247], [0.085, -0.236], [0.125, -0.228]] { let c = cast.call(s * q[0], neck + q[1], 1, 0.027); rivet(o, c.p, c.n, 0.0050); }
        // Two engraved flames that rise from the keel.
        for q in [[[0.030, -0.205], [0.060, -0.200], [0.078, -0.165], [0.066, -0.130], [0.090, -0.100]], [[0.034, -0.180], [0.050, -0.165], [0.048, -0.135], [0.060, -0.110]], [[0.085, -0.195], [0.108, -0.170], [0.104, -0.140], [0.120, -0.118]]] { let p = catmull_rom(q.map(|r| cast.call(s * r[0], neck + r[1], 1, 0.0275).p), 5); o.tube(p, linspace(0, 1, p.len()).map(|t| 0.0034 * sin(PI() * (0.12 + 0.86 * t)) + 0.0003), "amber", #{ segs: 6 }); }
    }
    let keel = linspace(-0.272, -0.050, 12).map(|y| cast.call(0, neck + y, 1, 0.0285).p); o.sweep(keel, keel.map(|p| [0.0070, 0.0050]), "gold", #{ front: [0, 0, 1], segs: 10, square: 0.6 });
    let g = cast.call(0, neck - 0.118, 1, 0.030); let star = []; for k in 0..16 { let r = if k % 2 == 1 { 0.026 } else if k % 4 == 0 { 0.052 } else { 0.036 }; let a = PI() * k / 8.0; star.push([sin(a) * r, cos(a) * r]); }
    o.plate(star, 0.010, "gold", #{ bevel: 0.0028, at: g.p, rot: facing([0, 1, 0], g.n) }); o.lathe([[0.022, 0], [0.022, 0.008], [0.016, 0.012]], "dark", #{ segs: 24, at: g.p, rot: facing(g.n, [0, 1, 0]) }); o.lathe([[0.017, 0.006], [0.012, 0.016], [0, 0.020]], "gem", #{ segs: 8, at: g.p, rot: facing(g.n, [0, 1, 0]) });
    // Belts: one level, one slung, with buckle, pouch and hanging tassets.
    let b1 = band(o, h, [0, hip + 0.040, 0], [0, 1, 0], 0.046, 0.016, 0.007, "strap"); let b2 = band(o, h, [0, hip + 0.012, 0], [0.20, 1, 0], 0.028, 0.026, 0.006, "strap");
    let f = b1.points[0]; let n = b1.normals[0]; buckle(o, f + n * 0.027, n, [0, 1, 0], 0.074, 0.066); for i in [4, 6, 8, 56, 58, 60] { rivet(o, b1.points[i] + b1.normals[i] * 0.022, b1.normals[i], 0.0045); }
    let bi = 7; buckle(o, b2.points[bi] + b2.normals[bi] * 0.034, b2.normals[bi], [0.2, 1, 0], 0.036, 0.040);
    let pc = b2.points[50]; let pn = b2.normals[50]; let pouch = object("pouch"); pouch.box([0, -0.030, 0], [0.074, 0.076, 0.036], "strap", #{ bevel: 0.009 }); pouch.box([0, -0.012, 0.016], [0.080, 0.046, 0.012], "strap", #{ bevel: 0.005, color: [0.8, 0.75, 0.7] }); pouch.box([0, -0.034, 0.022], [0.014, 0.022, 0.008], "gold", #{ bevel: 0.002 }); o.add(pouch, #{ at: pc + pn * 0.046, rot: facing([0, 1, 0], pn) });
    for a in [-92, -46, 46, 92, 138, -138] { let q = h.rest_trunk(a, hip + 0.015); let s = h.skin_point(q); let m = normalize(vec3(s.normal.x, 0, s.normal.z)); let up = vec3(m.x * -0.26, 1, m.z * -0.26); let t = object("tasset");
        // Three lames on each, curved around the hip.
        for i in 0..3 { let y = -0.052 * i; let w = 0.050 + 0.006 * i; let tip = if i == 2 { 0.034 } else { 0.012 }; let rows = linspace(0, 1, 6).map(|v| linspace(-1, 1, 11).map(|e| vec3(w * e, y - v * (0.062 + tip * (1.0 - abs(e))), -0.016 * e * e + 0.003 * (2 - i) + 0.004)));
            t.sheet(rows, 0.005, if i == 1 { "amber" } else { "enamel" }, #{ along: [0, 0, 1] }); let low = rows[5]; t.tube(low, 0.0027, "gold", #{ segs: 6 }); for e in [-1, 1] { rivet(t, vec3(w * 0.76 * e, y - 0.016, 0.003 * (2 - i) - 0.004), vec3(0, 0, 1), 0.0036); } }
        o.add(t, #{ at: s.point + m * 0.030, rot: facing(up, m) }); }
    for s in ["l", "r"] { let k = if s == "l" { 1 } else { -1 }; let m = |p| vec3(k * p.x, p.y, p.z); let d = normalize(hand - arm); let ud = normalize(arm - sh);
        // Arm: strap and buckle, elbow cop, forged bracer with three ribs, glove with knuckle plates.
        let a1 = band(o, h, m.call(lerp(sh, arm, 0.72)), m.call(ud), 0.022, 0.008, 0.005, "strap"); buckle(o, a1.points[6] + a1.normals[6] * 0.013, a1.normals[6], h.turn_with("upperarm_" + s, m.call(ud)), 0.026, 0.030);
        plated(o, h, |p, region| if region == "arm_" + s || region == "hand_" + s { fmin(along.call(p) - 0.61, 0.965 - along.call(p)) * 0.5 } else { -1.0 }, |p, region| 0.011 + 0.014 * smoothstep(0.76, 0.62, along.call(p)), 0.007, 14, "enamel");
        for q in [[0.04 + 0.22, 0.0275, 0.0042], [0.93, 0.0165, 0.0036]] { rim(o, h, m.call(lerp(arm, hand, q[0])), m.call(d), q[1], q[2], "gold"); } for q in [[0.50, 0.021], [0.70, 0.0185]] { band(o, h, m.call(lerp(arm, hand, q[0])), m.call(d), 0.012, q[1], 0.0035, "amber"); }
        o.mesh(h.garment(|p, region| if region == "hand_" + s || region == "arm_" + s { along.call(p) - 0.93 } else { -1.0 }, #{ gap: 0.0035, thickness: 0.002, smooth: 2 }), "strap");
        // Boots: leather shaft, shin plate with a keel, two straps, knee cop.
        plated(o, h, |p, region| if region == "leg_" + s || region == "foot_" + s { fmin(knee - 0.035 - p.y, p.y - 0.060) } else { -1.0 }, 0.009, 0.004, 14, "strap");
        plated(o, h, |p, region| if region == "leg_" + s { fmin(fmin(knee - 0.020 + 0.5 * (p.z - ankle.z) - p.y, p.y - ankle.y - 0.045), (p.z - ankle.z + 0.012) + 0.20 * fmax(0.0, p.y - ankle.y - 0.2)) } else { -1.0 }, |p, region| 0.016 + 0.010 * smoothstep(knee - 0.14, knee - 0.02, p.y), 0.008, 18, "enamel");
        let shin = linspace(ankle.y + 0.055, knee - 0.035, 14).map(|y| { let c = h.skin_point(h.rest_leg(s, 0, y)); c.point + c.normal * (0.026 + 0.010 * smoothstep(knee - 0.14, knee - 0.02, y)) }); o.sweep(shin, shin.map(|p| [0.0056, 0.0045]), "gold", #{ front: [0, 0, 1], segs: 8 });
        let leg = vec3(k * ankle.x, 0, h.rest_joint("calf_" + s).z); for y in [ankle.y + 0.075, knee - 0.150] { let b = band(o, h, [k * ankle.x, y, leg.z - 0.01], [0, 1, 0], 0.024, 0.026, 0.005, "strap"); let i = if k > 0 { 12 } else { 52 }; buckle(o, b.points[i] + b.normals[i] * 0.032, b.normals[i], [0, 1, 0], 0.030, 0.034); }
        shoe(o, h, s, k);
        let kn = h.skin_point(h.rest_leg(s, 0, knee + 0.012)); let nn = normalize(vec3(kn.normal.x * 0.5, 0.05, kn.normal.z)); let cop = object("cop");
        cop.lathe([[0.064, -0.022], [0.060, 0.000], [0.044, 0.016], [0.018, 0.026], [0, 0.028]], "enamel", #{ segs: 28 }); cop.lathe([[0.0655, -0.024], [0.0675, -0.020], [0.0655, -0.015]], "gold", #{ segs: 28 }); cop.lathe([[0.024, 0.018], [0.020, 0.032], [0, 0.040]], "gold", #{ segs: 6 });
        o.add(cop, #{ at: kn.point + nn * 0.022, rot: facing(nn, [0, 1, 0]) });
        // Pauldron: five overlapping lames, each with its rolled edge; the top one carries a spike of light.
        let j = h.joint("upperarm_" + s); let dir = normalize(h.joint("lowerarm_" + s) - j);
        for i in 0..5 { let c = j + dir * (-0.006 + 0.034 * i) + vec3(k * 0.004, 0.010, 0); let r = 0.108 - 0.0075 * i; let up = normalize(vec3(k * 0.62, 0.95, 0) + dir * (0.24 * i)); let z = vec3(0, 0, 1); let across = normalize(cross(up, z)) * k;
            let rows = linspace(0, 1, 9).map(|v| linspace(-1, 1, 29).map(|q| { let e = radians((104.0 - 4.0 * i) * q); let b = radians(lerp(if i == 0 { -64 } else { -18 }, 34 + 6.0 * (1.0 - abs(q)), v)); c + (up * cos(e) + z * sin(e)) * (r * cos(b)) + across * (r * sin(b)) }));
            o.sheet(rows, 0.0065, if i % 2 == 1 { "amber" } else { "enamel" }, #{ away: c }); let low = rows[8].map(|p| p + normalize(p - c) * 0.0010); o.tube(low, 0.0038, "gold", #{ segs: 7 }); for q in [5, 14, 23] { let p = rows[6][q]; rivet(o, p, normalize(p - c), 0.0046); } }
    }
}
// Sections from the heel to the toe: [z, half width, sole, top]; the sole is a slab of its own.
const SHOE = [[-0.082, 0.024, 0.012, 0.085], [-0.055, 0.043, 0.010, 0.135], [0.000, 0.047, 0.010, 0.140], [0.050, 0.050, 0.010, 0.112], [0.105, 0.056, 0.010, 0.084], [0.150, 0.052, 0.010, 0.070], [0.192, 0.024, 0.016, 0.046]];
fn shoe(o, h, side, k) {
    let part = object("shoe"); let zs = catmull_rom(global::SHOE.map(|r| vec3(r[0], 0, 0)), 4); let rows = catmull_rom(global::SHOE.map(|r| vec3(r[1], r[2], r[3])), 4);
    for q in [["strap", 0.0, 1.0], ["sole", 0.005, 0.0]] { let rings = [];
        for i in 0..rows.len() { let r = rows[i]; let lo = if q[2] > 0.5 { r.y + 0.008 } else { r.y - 0.010 }; let hi = if q[2] > 0.5 { r.z } else { r.y + 0.014 }; let mid = (lo + hi) / 2.0; let tall = (hi - lo) / 2.0;
            rings.push(linspace(0, 345, 24).map(|d| { let c = cos(radians(d)); let e = sin(radians(d)); let p = if e < 0.0 || q[2] < 0.5 { 0.40 } else { 0.85 }; vec3((r.x + q[1]) * sign(c) * abs(c) ** p, mid + tall * sign(e) * abs(e) ** p, zs[i].x * (1.0 + q[1] * 4.0)) })); }
        part.rings(rings, q[0]); }
    // Steel over the toes and the instep.
    for q in [[0.095, 0.186, 0.052, 0.074, 0.046], [0.045, 0.110, 0.056, 0.106, 0.080]] { let rows = linspace(0, 1, 7).map(|t| linspace(-1, 1, 15).map(|e| { let z = lerp(q[0], q[1], t); let w = interp(z, [0.0, 0.05, 0.105, 0.150, 0.192], [0.052, 0.055, 0.061, 0.057, 0.026]); let top = interp(z, [0.0, 0.05, 0.105, 0.150, 0.192], [0.150, 0.122, 0.094, 0.080, 0.054]); vec3(w * sin(radians(88.0 * e)), 0.022 + (top - 0.022) * abs(cos(radians(88.0 * e))) ** 0.8, z) })); part.sheet(rows, 0.005, "enamel", #{ away: [0, 0.02, 0.1] }); part.tube(rows[0], 0.0030, "gold", #{ segs: 6 }); }
    let a = h.joint("foot_" + side); o.add(part, #{ at: [a.x, 0, a.z], rot: [0, k * 9, 0] });
}
// Cape: one flat piece hung from the shoulders. The mantle over it hides the pins.
fn cape(h) {
    let t = sewing(h); let y = h.joint("neck_01").y - 0.035; let top = 0.21; let hem = 0.50; let len = 1.13;
    let outline = [["top", linspace(top, -top, 13).map(|x| [x, 0])], ["right", [[-top, 0], [-0.33, -0.45], [-hem, -len]]], ["hem", linspace(-hem, hem, 25).map(|x| [x, -len - 0.035 * (1.0 - (x / hem) ** 2.0) - (if abs(x) < 0.49 { 0.02 * abs(sin(x * 16.0)) } else { 0.0 })])], ["left", [[hem, -len], [0.33, -0.45], [top, 0]]]];
    t.piece("cape", outline, #{ pull: [0, 0, -2.2], place: |x, v| vec3(x * 0.98, y + v, -0.150 - 0.05 * abs(v)) });
    t.pin("cape.top", #{ path: linspace(top, -top, 13).map(|x| vec3(x * 0.90, y - 0.30 * x * x, -0.128 + 1.1 * x * x + 0.012 * cos(x * 60.0))) });
    t.drape(#{ res: 0.018, sew: 0, settle: 150, bend: 0.08, gap: 0.03, friction: 0.2 })
}
fn mantle(o, h, at) {
    // A rolled gray collar, thicker in front.
    let y = h.joint("neck_01").y; let z = h.joint("neck_01").z;
    for q in [[0.128, 0.110, -0.026, 0.040, 1.0], [0.106, 0.092, 0.012, 0.034, 1.08]] {
        let rows = linspace(0, 350, 36).map(|a| { let s = sin(radians(a)); let c = cos(radians(a)); let mid = vec3(s * q[0], y + q[2] - 0.030 * fmax(0.0, c) + 0.004 * sin(radians(a * 7.0)), z + 0.012 + c * q[1]); let out = vec3(s, 0, c);
            linspace(0, 337.5, 16).map(|b| { let r = q[3] * (1.0 + 0.10 * sin(radians(b * 3.0 + a * 4.0))); mid + out * (r * 0.80 * cos(radians(b))) + vec3(0, r * sin(radians(b)), 0) }) });
        rows.push(rows[0]); o.rings(rows, "scarf", #{ cap: false, color: shade([0.50, 0.53, 0.60], q[4]) }); }
}
fn person() {
    random_seed(3);
    let h = figure(); let body = object("body"); let clothes = object("armor"); let suit = object("suit"); let cloak = object("cape");
    let neck = h.rest_joint("neck_01").y; let at = h.joint("head"); at = vec3(0, at.y + 0.085, at.z + 0.016); let big = 1.14;
    let low = h.section([0, neck + 0.02, h.rest_joint("neck_01").z], [0, 1, 0], 40).points; low.push(low[0]);
    body.grid(linspace(0, 1, 9).map(|t| linspace(0, 40, 41).map(|i| { let p = low[i.to_int()]; let a = radians(9.0 * i); let y = lerp(p.y - 0.03, at.y - 0.03, t);
        lerp(vec3(p.x, y, p.z), vec3(at.x + 0.047 * sin(a), y, at.z - 0.026 + 0.050 * cos(a)), smoothstep(0.0, 0.75, t)) })), "skin", #{ away: [0, neck + 0.05, at.z - 0.02] });
    armor(clothes, suit, h); mantle(clothes, h, at);
    let worn = cape(h); cloak.cloth(worn, [], "cape", #{ thickness: 0.004, color: |piece, x, y, band| if y < -1.075 { [0.24, 0.25, 0.33] } else { shade([0.56, 0.59, 0.66], 1.0 + 0.10 * y) }, lining: [0.34, 0.36, 0.44] });
    for e in ["cape.hem", "cape.left", "cape.right"] { cloak.tube(smooth_path(worn.edge(e, 0.002).points, 2), 0.0040, "gold", #{ segs: 6 }); }
    for s in [-1, 1] { let c = h.skin_cast([s * 0.128, neck - 0.112, 1], [0, 0, -1]); let pin = object("pin"); pin.plate([[0, 0.034], [0.008, 0.009], [0.026, 0], [0.008, -0.009], [0, -0.034], [-0.008, -0.009], [-0.026, 0], [-0.008, 0.009]], 0.009, "gold", #{ bevel: 0.002 }); pin.lathe([[0.007, 0], [0, 0.009]], "gem", #{ segs: 6, rot: [90, 0, 0] }); clothes.add(pin, #{ at: c.point + c.normal * 0.040, rot: facing([0, 1, 0], c.normal), scale: 0.9 }); }
    body.finish(#{ sharp_angle: 80 }); suit.finish(#{ ao: 0.3, ao_distance: 0.04, sharp_angle: 75 }); clothes.finish(#{ ao: 0.35, ao_distance: 0.05, sharp_angle: 50 }); cloak.finish(#{ sharp_angle: 80 });
    let sized = |part, name| { let o = object(name); o.add(part, #{ scale: big }); o.finish(#{ sharp_angle: 75 }); o.place(at); o };
    let lines = [0.34, 0.0, -0.34].map(|k| [0.0, -0.28, -0.56, -0.84, -1.10].map(|y| worn.at("cape", k * (0.6 + 0.75 * abs(y)), y, 0).point));
    #{ human: h, head: at, big: big, lines: lines, objects: [body, suit, clothes, cloak, sized.call(head(1.0, 0.0), "head"), sized.call(hair(), "hair")],
       faces: #{ blink: [sized.call(head(0.0, 0.0), "head")], shout: [sized.call(head(1.0, 1.0), "head")] } }
}
fn chains(p) {
    let c = p.head; let lock = |name, a, b, stiff| #{ name: name, from: "head", path: [0.25, 0.5, 0.75, 1.0].map(|t| c + lerp(vec3(a[0], a[1], a[2]), vec3(b[0], b[1], b[2]), t)), stiff: stiff, drag: 7, hang: 0.05, wind: 0.5 };
    let k = -1; #{ hair: [lock.call("crown", [0, 0.05, 0], [0, 0.33, -0.10], 480), lock.call("back", [0, 0.02, -0.05], [0, 0.06, -0.34], 380), lock.call("nape", [0, -0.02, -0.05], [0, -0.10, -0.24], 380), lock.call("brow", [0, 0.04, 0.03], [0, 0.03, 0.12], 900)],
        cape: p.lines.map(|l| { k += 1; #{ name: "cape_" + k, from: "spine_03", path: l, stiff: 26, drag: 5.5, hang: 0.9, wind: 1.0 } }) }
}
const TEXTURES = SKINS;
fn build() { person().objects }
