// Ash knight · iteration 2, rebuilt with the asset kit.
//
// Layered bevelled armor over dark mail, a wedge helm with a burning visor and one snapped
// horn, a tattered cape in the wind and a chipped greatsword driven into volcanic basalt.
// The soles stand at y = 0 on the plinth; the raised boot rests on a taller column. Front is +Z.
const TITLE = "Ash knight";
const VIEWS = ["front", "side", "back", "three_quarter"];
const MATERIALS = #{
    plate: #{ color: 0x6d7689, metallic: 0.6, roughness: 0.38 },
    trim:  #{ color: 0xd29a45, metallic: 0.85, roughness: 0.35 },
    mail:  #{ color: 0x2b2934, metallic: 0.3, roughness: 0.7 },
    cloth: #{ color: 0xb3202f, roughness: 0.9 },
    horn:  #{ color: 0xe2cfa8, roughness: 0.6 },
    blade: #{ color: 0xcfd6e0, metallic: 0.85, roughness: 0.25 },
    stone: #{ color: 0x6f6672, roughness: 0.95 },
    ember: #{ color: 0xff7a00, glow: 1.0 },
};
// World pose. Right side of the knight is -X.
const HAND_R = [-0.6, 1.03, 0.22];
const SWORD_TIP = [-1.0, -0.05, 0.5];

// ---- Shared helpers -------------------------------------------------------------------

// Signed power. Rhai compares floats with a tolerance, so take abs() before the power.
fn spow(x, k) { let y = abs(x) ** k; if x < 0.0 { -y } else { y } }

// Catmull-Rom through a list of equal-length rows, t in 0..1.
fn key(rows, t) {
    let n = rows.len() - 1;
    let x = t.max(0.0).min(1.0) * n;
    let i = x.floor().to_int().min(n - 1);
    let u = x - i;
    let a = rows[(i - 1).max(0)]; let b = rows[i]; let c = rows[i + 1]; let d = rows[(i + 2).min(n)];
    let out = [];
    for k in 0..b.len() {
        out.push(b[k] + 0.5 * u * (c[k] - a[k] + u * (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k] + u * (3.0 * (b[k] - c[k]) + d[k] - a[k]))));
    }
    out
}

// Rotation that turns +Y toward d.
fn aim(d) {
    let n = vec3(d).normalize();
    rot(acos(n.y.max(-1.0).min(1.0)) * 180.0 / PI(), atan(n.x, n.z) * 180.0 / PI(), 0)
}

// True when the grid order of f(s, t, out) faces inward.
fn inward(f) {
    let m = f.call(0.5, 0.5, 0.0);
    (f.call(0.51, 0.5, 0.0) - m).cross(f.call(0.5, 0.51, 0.0) - m).dot(f.call(0.5, 0.5, 0.01) - m) < 0.0
}

// Bevelled armor plate on a surface f(s, t, out), s and t in 0..1, from `lift` up by `thick`.
fn panel(o, f, mat, lift, thick, bs, bt, ns, nt, tint) {
    let cuts = |b, n| [0.0, 0.0] + linspace(b, 1.0 - b, n + 1) + [1.0, 1.0];
    let edge = |i, n| { let k = i.min(n - 1 - i); if k == 0 { -0.6 } else if k == 1 { 0.5 } else { 1.0 } };
    let ss = cuts.call(bs, ns); let ts = cuts.call(bt, nt);
    let rows = [];
    for i in 0..ts.len() {
        let row = [];
        for j in 0..ss.len() {
            row.push(f.call(ss[j], ts[i], lift + thick * edge.call(i, ts.len()).min(edge.call(j, ss.len()))));
        }
        rows.push(row);
    }
    o.grid(rows, mat, #{ color: shade([1, 1, 1], tint), flip: inward(f) });
}

// Plate with a raised gold hem along its lower edge (t near 1).
fn trimmed(o, f, lift, thick, ns, nt, tint) {
    panel(o, f, "plate", lift, thick, 0.05, 0.07, ns, nt, tint);
    panel(o, |s, t, out| f.call(0.02 + 0.96 * s, 0.86 + 0.13 * t, out), "trim", lift + thick * 0.4, thick * 0.95, 0.03, 0.25, ns, 1, 1.0);
}

// Glowing crack along [s, t] points on a surface, widest in the middle.
fn crack(o, f, lift, pts, width) {
    let c = [];
    for i in 0..pts.len() - 1 { for k in 0..3 { c.push([lerp(pts[i][0], pts[i + 1][0], k / 3.0), lerp(pts[i][1], pts[i + 1][1], k / 3.0)]); } }
    c.push(pts[pts.len() - 1]);
    let p = c.map(|q| f.call(q[0], q[1], lift));
    let left = []; let right = []; let n = p.len();
    let normal = vec3(0, 0, 1);
    for i in 0..n {
        normal = (f.call(c[i][0], c[i][1], lift + 0.01) - p[i]).normalize();
        let side = (p[(i + 1).min(n - 1)] - p[(i - 1).max(0)]).cross(normal).normalize();
        let w = width * (0.12 + sin(PI() * i / (n - 1.0)));
        left.push(p[i] + side * w); right.push(p[i] - side * w);
    }
    o.grid([left, right], "ember", #{ along: normal });
}

// Limb surface from a to b. Rows are [half width, front depth, back depth]; u = 0 faces `front`.
fn limb(a, b, front, rows) {
    let d = b - a;
    let f = (front - d * (front.dot(d) / d.dot(d))).normalize();
    let side = d.cross(f).normalize();
    |ang, t, out| {
        let k = key(rows, t); let c = cos(ang);
        let deep = if c > 0.0 { k[1] } else { k[2] };
        a + d * t + side * (spow(sin(ang), 0.85) * (k[0] + out)) + f * (spow(c, 0.85) * (deep + out))
    }
}

// Closed dark under-layer of a limb or torso surface.
fn skin(o, f, nu, nv) {
    let g = |s, t, out| f.call(s * 2.0 * PI(), t, out);
    let rows = linspace(0, 1, nv + 1).map(|v| linspace(0, 1, nu + 1).map(|u| g.call(u, v, 0.0)));
    o.grid(rows, "mail", #{ flip: inward(|s, t, out| g.call(0.3 + s * 0.05, t, out)) });
}

// Part of a surface as a panel: angles a0..a1, heights t0..t1.
fn sub(f, a0, a1, t0, t1) { |s, t, out| f.call(a0 + (a1 - a0) * s, t0 + (t1 - t0) * t, out) }

fn spike(o, p, d, r, h, mat) { o.lathe([[r * 0.9, -r * 0.4], [r, 0], [r * 0.55, h * 0.5], [0, h]], mat, #{ segs: 7, at: p, rot: aim(d) }); }

// ---- Pose -----------------------------------------------------------------------------

// Everything above the waist leans in and turns toward the sword side.
fn chest(p) { let c = vec3(0, 1.08, 0); c + rot(9, -10, 3) * (vec3(p) - c) }
fn head(p) { let c = vec3(0, 1.6, 0.03); chest(c + rot(8, 16, -4) * (vec3(p) - c)) }

// ---- Torso ----------------------------------------------------------------------------

fn torso() {
    let rows = [[1.0, 0.165, 0.12, 0.12], [1.1, 0.15, 0.12, 0.11], [1.22, 0.19, 0.15, 0.13], [1.34, 0.245, 0.19, 0.16], [1.45, 0.255, 0.17, 0.16], [1.53, 0.17, 0.11, 0.12], [1.58, 0.08, 0.07, 0.08]];
    |ang, t, out| {
        let k = key(rows, t); let c = cos(ang);
        let keel = 1.0 + 0.16 * c.max(0.0) ** 6;
        let deep = if c > 0.0 { k[2] * keel } else { k[3] };
        chest([spow(sin(ang), 0.82) * (k[1] + out), k[0], spow(c, 0.82) * (deep + out)])
    }
}

fn build_torso(o) {
    let f = torso();
    skin(o, f, 24, 14);
    // Abdomen lames, each tucked under the one above.
    for k in 0..3 {
        let t = 0.34 - k * 0.105;
        panel(o, sub(f, -1.5, 1.5, t, t - 0.13), "plate", 0.012 - k * 0.002, 0.016, 0.03, 0.18, 10, 1, 0.8 - 0.04 * k);
    }
    // Breastplates left and right of the keel, back plates, collar.
    for s in [1, -1] {
        let g = |u, t, out| f.call(s * (0.02 + 1.62 * u), 0.9 - (0.58 + 0.05 * (1.0 - u)) * t, out);
        trimmed(o, g, 0.02, 0.028, 8, 7, 1.0);
        let b = sub(f, s * 1.75, s * 3.1, 0.9, 0.3);
        panel(o, b, "plate", 0.015, 0.024, 0.05, 0.06, 6, 5, 0.85);
        // Ribs carved over the breastplate.
        for k in 0..2 { panel(o, |u, t, out| f.call(s * (0.35 + 0.85 * u), 0.5 + k * 0.11 + 0.07 * u + 0.035 * t, out), "plate", 0.044, 0.014, 0.08, 0.3, 5, 1, 0.8); }
    }
    let l = |u, t, out| f.call(0.02 + 1.62 * u, 0.9 - 0.6 * t, out);
    crack(o, l, 0.063, [[0.04, 0.2], [0.16, 0.34], [0.12, 0.48], [0.3, 0.6], [0.27, 0.76]], 0.011);
    crack(o, l, 0.063, [[0.12, 0.48], [0.02, 0.62]], 0.007);
    crack(o, l, 0.063, [[0.16, 0.34], [0.36, 0.3], [0.48, 0.38]], 0.008);
    let r = |u, t, out| f.call(-0.02 - 1.62 * u, 0.9 - 0.6 * t, out);
    crack(o, r, 0.063, [[0.05, 0.1], [0.12, 0.26], [0.3, 0.3], [0.36, 0.46]], 0.009);
    // Ember heart in a gold setting.
    let h = f.call(0.0, 0.66, 0.055); let d = f.call(0.0, 0.66, 0.1) - h;
    o.lathe([[0.056, -0.03], [0.058, 0.008], [0.044, 0.018], [0.036, 0.008]], "trim", #{ segs: 6, at: h, rot: aim(d) });
    o.lathe([[0.038, 0.0], [0.024, 0.016], [0, 0.022]], "ember", #{ segs: 6, at: h, rot: aim(d) });
    // Gorget: flared collar plates.
    for s in [1, -1] {
        let g = |u, t, out| { let a = s * (0.25 + 2.7 * u); let k = 0.135 + 0.03 * t + out; chest([sin(a) * k * 1.05, 1.525 + (0.095 + 0.03 * sin(u * PI())) * t, cos(a) * k + 0.01]) };
        panel(o, g, "plate", 0.0, 0.016, 0.05, 0.12, 8, 2, 0.95);
        panel(o, |u, t, out| g.call(u, 0.84 + 0.16 * t, out), "trim", 0.006, 0.018, 0.04, 0.25, 8, 1, 1.0);
    }
}

// Belt, flared hip plates and a torn tabard.
fn build_hips(o) {
    let hip = |a, t, out| {
        let fwd = 0.2 * t * (sin(a).max(0.0) * cos(a).max(0.0)) * 1.6;
        let w = 0.18 + 0.11 * t + out; let dz = 0.145 + 0.075 * t + out;
        vec3(spow(sin(a), 0.85) * w, 1.05 - 0.36 * t + fwd * 0.35, spow(cos(a), 0.85) * dz + fwd)
    };
    for s in [1, -1] {
        for p in [[0.62, 0.38, 0.95], [1.5, 0.42, 0.9], [2.45, 0.42, 0.8]] {
            let blade = |u, t, out| hip.call(s * (p[0] + (2.0 * u - 1.0) * p[1] * (1.0 - 0.25 * t)), 0.3 + (p[2] - 0.3 + 0.12 * (1.0 - abs(2.0 * u - 1.0))) * t, out);
            trimmed(o, blade, 0.004, 0.02, 4, 4, 0.92);
            panel(o, |u, t, out| hip.call(s * (p[0] + (2.0 * u - 1.0) * p[1] * 1.04), 0.08 + 0.34 * t, out), "plate", 0.022, 0.02, 0.06, 0.12, 4, 2, 1.0);
        }
    }
    panel(o, |u, t, out| hip.call(2.0 * PI() * u, -0.06 + 0.17 * t, out), "mail", 0.026, 0.018, 0.0, 0.15, 24, 1, 1.0);
    o.plate([[0, 0.065], [0.07, 0.03], [0.05, -0.04], [0, -0.075], [-0.05, -0.04], [-0.07, 0.03]], 0.04, "trim", #{ bevel: 0.012, at: [0, 1.035, 0.2] });
    o.plate([[0, 0.035], [0.028, 0.0], [0, -0.04], [-0.028, 0.0]], 0.05, "ember", #{ bevel: 0.01, at: [0, 1.035, 0.202] });
    let hem = [0.86, 1.0, 0.8, 0.95, 0.68, 0.9, 0.74, 0.98, 0.82, 0.92, 0.7];
    let rows = linspace(0, 1, 10).map(|v| { let row = []; for j in 0..11 { let u = j / 5.0 - 1.0; let k = v * hem[j];
        row.push(vec3(u * (0.085 + 0.03 * k) - 0.05 * k * k, 1.03 - 0.62 * k, 0.17 + 0.09 * k + 0.02 * sin(u * 5.0 + v * 3.0) * v)); } row });
    cloth(o, rows, [0, 0, 1]);
}

// Two-sided cloth that chars toward its last rows and ends in a glowing hem.
fn cloth(o, rows, out) {
    let n = rows.len(); let colors = [];
    for i in 0..n { let t = i / (n - 1.0); let k = lerp(1.0, 0.16, smoothstep(0.55, 1.0, t)); for p in rows[i] { colors.push(shade([1, 0.96 , 1], k * (0.8 + 0.2 * sin(p.x * 31.0)))); } }
    let d = vec3(out) * 0.012;
    let back = rows.map(|r| r.map(|p| p - d));
    o.grid(rows, "cloth", #{ along: out, colors: colors });
    o.grid(back, "cloth", #{ along: -vec3(out), colors: colors.map(|c| shade(c, 0.55)) });
    let last = rows[n - 1]; let prev = rows[n - 2]; let burn = [];
    for j in 0..last.len() { burn.push(lerp(last[j], prev[j], -0.09)); }
    o.grid([last, burn], "ember", #{ along: out });
    o.grid([last.map(|p| p - d), burn.map(|p| p - d)], "ember", #{ along: -vec3(out) });
}

fn build_cape(o) {
    let cols = 44; let rows = []; let cut = [];
    // Long tongues with deep notches between them.
    for j in 0..=cols { let deep = [0.0, 0.05, 0.2, 0.07, 0.02][j % 5]; cut.push(1.0 - deep * random(0.5, 1.5) - random(0, 0.06) - 0.12 * (1.0 - j / 44.0)); }
    for i in 0..=18 {
        let row = [];
        for j in 0..=cols {
            let u = 2.0 * j / cols - 1.0; let v = i / 18.0 * cut[j];
            let fold = sin(u * 9.0 + v * 1.2) * 0.075 * v ** 0.7 + sin(u * 17.0 + 1.0) * 0.022 * v;
            let top = chest([u * 0.27, 1.54 - 0.02 * u * u, -0.18 + 0.04 * u * u]);
            let wind = v ** 1.5;
            row.push(vec3(top.x + u * 0.36 * v + 0.34 * wind, top.y - 1.24 * v + 0.16 * wind * (0.5 + 0.5 * u) + 0.03 * sin(v * 9.0), top.z - 0.1 * v - 0.4 * wind - 0.085 * smoothstep(0.0, 0.12, v) + fold * smoothstep(0.1, 0.4, v)));
        }
        rows.push(row);
    }
    cloth(o, rows, [0, 0.1, -1]);
    for s in [-1, 1] { o.lathe([[0.05, 0], [0.05, 0.014], [0.03, 0.028], [0, 0.03]], "trim", #{ segs: 8, at: chest([s * 0.2, 1.525, 0.1]), rot: aim([s * 0.3, 0.5, 1]) }); }
}

// ---- Helm -----------------------------------------------------------------------------

fn helm() {
    let rows = [[1.595, 0.055, 0.115, 0.08], [1.66, 0.09, 0.145, 0.11], [1.74, 0.115, 0.15, 0.135], [1.82, 0.122, 0.14, 0.14], [1.9, 0.095, 0.105, 0.11], [1.945, 0.02, 0.02, 0.02]];
    |ang, t, out| {
        let k = key(rows, t); let c = cos(ang);
        let deep = if c > 0.0 { k[2] * (1.0 + 0.16 * c ** 8) } else { k[3] };
        head([sin(ang) * (k[1] + out), k[0], c * (deep + out) + 0.03])
    }
}

fn build_helm(o) {
    let f = helm();
    skin(o, f, 24, 12);
    let brow = |a| 0.55 + 0.1 * (a / 0.85).min(1.0) - 0.3 * smoothstep(0.95, 1.5, a);
    let cheek = |a| 0.44 + 0.085 * (a / 0.85).min(1.0);
    for s in [1, -1] {
        // Skull half, heavy brow, face plate.
        panel(o, |u, t, out| { let a = 0.02 + 3.1 * u; f.call(s * a, lerp(0.985, brow.call(a), t), out) }, "plate", 0.01, 0.018, 0.02, 0.06, 14, 7, 1.0);
        panel(o, |u, t, out| { let a = 0.02 + 1.15 * u; f.call(s * a, brow.call(a) + 0.075 * (1.0 - t) - 0.005, out) }, "trim", 0.026, 0.018, 0.05, 0.25, 7, 1, 1.0);
        let face = |u, t, out| { let a = 0.02 + 1.4 * u; f.call(s * a, lerp(cheek.call(a), 0.0 + 0.1 * u, t), out) };
        panel(o, face, "plate", 0.012, 0.022, 0.04, 0.07, 7, 5, 0.9);
        // Burning eyes and breath slits.
        o.grid(linspace(0, 1, 3).map(|t| linspace(0.03, 1.0, 8).map(|a| f.call(s * a, lerp(cheek.call(a) - 0.03, brow.call(a) + 0.03, t), 0.006))), "ember", #{ away: head([0, 1.74, 0]) });
        for k in 0..3 {
            panel(o, |u, t, out| face.call(0.2 + k * 0.15 + 0.045 * u, 0.36 + 0.03 * k + 0.4 * t, out), "ember", 0.032, 0.005, 0.2, 0.1, 1, 3, 1.0);
        }
    }
    // Crest fin along the skull, longest at the back.
    for k in 0..5 {
        let a = 0.93 - 0.05 * k; let back = if k < 2 { 0.0 } else { PI() };
        let t = [0.8, 0.92, 0.94, 0.82, 0.68][k];
        let p = f.call(back, t, 0.01); let h = [0.06, 0.085, 0.11, 0.12, 0.1][k];
        spike(o, p, head([0, 1.9 + 0.12, -0.25 - k * 0.12]) - head([0, 1.9, 0]), 0.036, h * 1.35, "trim");
    }
    horn(o, 1, 1.0);
    horn(o, -1, 0.5);
}

// Ridged horn; `part` below 1 snaps it off and leaves the core burning.
fn horn(o, s, part) {
    let line = [[0.1, 1.83, 0.02, 0.05], [0.2, 1.845, 0.0, 0.05], [0.31, 1.9, 0.0, 0.042], [0.375, 2.02, 0.04, 0.032], [0.36, 2.15, 0.1, 0.019], [0.3, 2.25, 0.15, 0.002]];
    let n = (24 * part).to_int(); let pts = []; let radii = []; let colors = [];
    for i in 0..=n {
        let t = i / 24.0; let k = key(line, t);
        pts.push(head([s * k[0], k[1], k[2]]));
        radii.push(k[3] * (if i % 3 == 0 { 1.1 } else { 0.97 }));
        colors.push(shade([1, 0.95, 0.9], lerp(0.5, 1.0, smoothstep(0.05, 0.6, t))));
    }
    o.tube(pts, radii, "horn", #{ segs: 10, colors: colors });
    let base = head([s * 0.115, 1.83, 0.02]);
    o.lathe([[0.05, -0.02], [0.068, -0.01], [0.068, 0.02], [0.05, 0.03]], "trim", #{ segs: 12, at: base, rot: aim(pts[2] - pts[0]) });
    if part < 1.0 {
        let e = pts[n]; let d = (e - pts[n - 1]).normalize(); let r = radii[n];
        o.lathe([[r * 0.8, 0.002], [r * 0.4, 0.012], [0, 0.01]], "ember", #{ segs: 8, at: e, rot: aim(d) });
        for k in 0..5 { let q = aim(d) * (rot(0, k * 72, 0) * [r * 0.78, 0, 0]); spike(o, e + q, d + q * 4.0, 0.012, [0.05, 0.02, 0.035, 0.018, 0.028][k], "horn"); }
    }
}

// ---- Arms -----------------------------------------------------------------------------

// Pauldron: bands over a dome from the neck (deg < 0) to the outer arm (deg > 90).
fn pauldron(o, s, k, spikes) {
    let c = [s * 0.3, 1.455, -0.005];
    let dome = |p, z, out| {
        let a = p * PI() / 180.0; let b = z * PI() / 180.0; let q = cos(b);
        chest([c[0] + s * sin(a) * q * (0.165 * k + out), c[1] + cos(a) * q * (0.135 * k + out), c[2] + sin(b) * (0.165 * k + out)])
    };
    let bands = [[-42, 40, 0.032], [30, 72, 0.018], [62, 104, 0.004]];
    for i in 0..3 {
        let b = bands[i];
        let f = |u, t, out| { let z = -74.0 + 148.0 * u; dome.call(b[0] + (b[1] - b[0] + 9.0 * cos(z * PI() / 90.0)) * t, z, out) };
        trimmed(o, f, b[2], 0.026, 8, 4, 1.0 - 0.07 * i);
    }
    let f = |u, t, out| dome.call(-42.0 + 82.0 * t, -74.0 + 148.0 * u, out);
    if spikes {
        for q in [[0.5, 0.55, 0.15], [0.25, 0.5, 0.1], [0.75, 0.5, 0.1]] { let p = f.call(q[0], q[1], 0.05); spike(o, p, f.call(q[0], q[1], 0.1) - p, 0.034, q[2], "horn"); }
        crack(o, f, 0.061, [[0.92, 0.2], [0.8, 0.34], [0.84, 0.5], [0.66, 0.66], [0.7, 0.8]], 0.009);
    } else {
        crack(o, f, 0.061, [[0.95, 0.75], [0.76, 0.6], [0.72, 0.4], [0.5, 0.32], [0.42, 0.12]], 0.013);
        crack(o, f, 0.061, [[0.72, 0.4], [0.86, 0.24], [0.84, 0.1]], 0.008);
        crack(o, f, 0.061, [[0.76, 0.6], [0.56, 0.68], [0.45, 0.6]], 0.008);
    }
}

fn arm(o, s, elbow, hand) {
    let a = chest([s * 0.3, 1.44, 0]); let e = vec3(elbow); let h = vec3(hand);
    let front = vec3(s * 0.8, 0.1, 0.7);
    let up = limb(a, e, front, [[0.07, 0.07, 0.07], [0.068, 0.07, 0.07], [0.056, 0.058, 0.058]]);
    skin(o, up, 10, 4);
    panel(o, sub(up, -2.2, 2.2, 0.35, 0.86), "plate", 0.004, 0.018, 0.05, 0.12, 8, 2, 0.88);
    let fore = limb(e, h, front, [[0.056, 0.06, 0.06], [0.062, 0.066, 0.066], [0.05, 0.052, 0.052], [0.04, 0.042, 0.042]]);
    skin(o, fore, 10, 5);
    trimmed(o, |u, t, out| fore.call(-2.7 + 5.4 * u, 0.9 - 0.76 * t, out + 0.022 * t * t), 0.006, 0.02, 9, 4, 1.0);
    panel(o, |u, t, out| fore.call(-0.3 + 0.6 * u, 0.86 - 0.6 * t, out + 0.03 * sin(t * PI())), "plate", 0.024, 0.02, 0.2, 0.1, 2, 4, 0.8);
    // Elbow cop: dome, spike, and the flared cuff over the wrist.
    let back = (e - (a + h) * 0.5).normalize();
    o.lathe([[0.075, -0.05], [0.088, -0.02], [0.078, 0.03], [0.045, 0.06], [0, 0.07]], "plate", #{ segs: 12, at: e, rot: aim(back) });
    o.lathe([[0.078, -0.03], [0.096, -0.024], [0.096, -0.006], [0.078, 0.0]], "trim", #{ segs: 12, at: e, rot: aim(back) });
    spike(o, e + back * 0.06, back, 0.026, 0.1, "horn");
    let d = (h - e).normalize();
    o.lathe([[0.044, 0.02], [0.05, 0.0], [0.072, -0.07], [0.078, -0.075], [0.064, -0.03], [0.056, 0.02]].map(|q| [q[0], -q[1]]), "plate", #{ segs: 12, at: h - d * 0.02, rot: aim(-d) });
}

// Fingers wrapped around the grip.
fn fist(o) {
    let h = vec3(global::HAND_R); let g = sword_turn();
    for k in 0..4 {
        let y = 0.045 - k * 0.03;
        o.tube(linspace(-150, 110, 7).map(|a| { let q = a * PI() / 180.0; h + g * [cos(q) * 0.036, y, sin(q) * 0.036] }), [0.017, 0.019, 0.017, 0.019, 0.017, 0.018, 0.013], "plate", #{ segs: 6, color: shade([1, 1, 1], 0.8 + 0.05 * k) });
    }
    let back = (h - vec3(-0.52, 1.2, -0.08)).normalize();
    o.box(h - back * 0.052, [0.085, 0.11, 0.07], "plate", #{ bevel: 0.018, rot: g });
}

// Open left hand, claws spread.
fn claw_hand(o, h, d) {
    let h = vec3(h); let r = aim(d);
    o.box(h + r * [0, 0.045, 0], [0.095, 0.1, 0.048], "plate", #{ bevel: 0.018, rot: r });
    for k in 0..4 {
        let x = (k - 1.5) * 0.027; let len = [1.15, 1.35, 1.3, 1.05][k];
        let at = |y, z| h + r * [x * (1.0 + y * 5.0), 0.085 + y * len, z];
        o.tube([at.call(0, 0), at.call(0.045, 0.02), at.call(0.08, 0.01)], [0.016, 0.018, 0.013], "plate", #{ segs: 6 });
        o.tube([at.call(0.075, 0.012), at.call(0.11, -0.018), at.call(0.135, -0.055)], [0.015, 0.012, 0.001], "horn", #{ segs: 6 });
    }
    o.tube([h + r * [-0.04, 0.03, 0], h + r * [-0.085, 0.07, -0.015], h + r * [-0.09, 0.115, -0.05]], [0.018, 0.017, 0.002], "horn", #{ segs: 6 });
}

// ---- Legs -----------------------------------------------------------------------------

fn leg(o, hip, knee, ankle, yaw) {
    let a = vec3(hip); let k = vec3(knee); let e = vec3(ankle);
    let front = rot(0, yaw, 0) * [0, 0.15, 1];
    let thigh = limb(a, k, front, [[0.1, 0.1, 0.11], [0.098, 0.105, 0.105], [0.08, 0.085, 0.085], [0.066, 0.07, 0.07]]);
    skin(o, thigh, 12, 6);
    trimmed(o, sub(thigh, -1.9, 1.9, 0.2, 0.86), 0.004, 0.022, 8, 4, 0.92);
    let shin = limb(k, e, front, [[0.064, 0.07, 0.066], [0.07, 0.072, 0.088], [0.058, 0.06, 0.07], [0.048, 0.052, 0.05], [0.052, 0.056, 0.056]]);
    skin(o, shin, 12, 6);
    trimmed(o, |u, t, out| { let w = -2.75 + 5.5 * u; shin.call(w, 0.1 + 0.88 * t, out + 0.016 * cos(w).max(0.0) ** 8) }, 0.005, 0.022, 11, 5, 1.0);
    // Knee cop with side wings and a spike.
    let d = (front - (e - a).normalize() * front.dot((e - a).normalize())).normalize();
    o.lathe([[0.088, -0.05], [0.1, -0.01], [0.086, 0.045], [0.05, 0.078], [0, 0.09]], "plate", #{ segs: 10, at: k, rot: aim(d) });
    o.lathe([[0.09, -0.024], [0.11, -0.018], [0.11, 0.004], [0.094, 0.012]], "trim", #{ segs: 10, at: k, rot: aim(d) });
    spike(o, k + d * 0.08, d + vec3(0, 0.25, 0), 0.03, 0.09, "horn");
    let b = object("boot"); boot(b);
    o.add(b, #{ at: [e.x, e.y - 0.1, e.z], rot: [0, yaw, 0] });
}

// Sabaton with the sole at y = 0, the ankle over the origin, toe toward +Z.
fn boot(o) {
    let rows = [[-0.085, 0.05, 0.1], [-0.03, 0.062, 0.135], [0.06, 0.066, 0.115], [0.15, 0.062, 0.08], [0.23, 0.045, 0.055], [0.31, 0.01, 0.022]];
    let f = |a, t, out| { let k = key(rows, t); vec3(-spow(cos(a), 0.75) * (k[1] + out), 0.018 + spow(sin(a), 0.75) * (k[2] + out), k[0]) };
    o.grid(linspace(0, 1, 13).map(|t| linspace(0, PI(), 11).map(|a| f.call(a, t, 0.0))), "mail", #{ away: [0, 0, 0.1] });
    o.grid([linspace(0, PI(), 11).map(|a| f.call(a, 0.0, 0.0)), linspace(0, PI(), 11).map(|a| vec3(0, 0.06, -0.1))], "plate", #{ along: [0, 0, -1] });
    for b in [[0.55, 1.0, 0.0], [0.38, 0.64, 0.007], [0.2, 0.46, 0.014], [0.0, 0.27, 0.02]] {
        panel(o, sub(f, 0.04, PI() - 0.04, b[0], b[1]), "plate", b[2], 0.014, 0.05, 0.14, 8, 2, 0.9);
    }
    let side = linspace(0, 1, 9).map(|t| { let k = key(rows, t); [k[1] + 0.02, k[0]] });
    let ring = side.map(|p| p); for i in 0..9 { let p = side[8 - i]; ring.push([-p[0], p[1]]); }
    o.plate(ring.map(|p| [p[0], -p[1]]), 0.03, "mail", #{ bevel: 0.006, at: [0, 0.015, 0], rot: [-90, 0, 0] });
}

fn build_knight() {
    let o = object("knight");
    build_torso(o);
    build_hips(o);
    build_helm(o);
    build_cape(o);
    pauldron(o, 1, 1.18, true);
    pauldron(o, -1, 0.98, false);
    arm(o, -1, [-0.52, 1.2, -0.08], global::HAND_R);
    fist(o);
    let hand = [0.62, 0.99, 0.2];
    arm(o, 1, [0.55, 1.2, -0.06], hand);
    claw_hand(o, hand, [0.25, -0.75, 0.6]);
    leg(o, [-0.12, 0.98, 0], [-0.2, 0.53, 0.06], [-0.26, 0.1, -0.1], -28);
    leg(o, [0.12, 0.98, 0], [0.23, 0.71, 0.29], [0.28, 0.28, 0.12], 16);
    o.finish(#{ ao: 0.8, ao_distance: 0.3, sharp_angle: 34, ao_scale: #{ ember: 0.0 } })
}

// ---- Sword ----------------------------------------------------------------------------

// Local frame: grip at the origin, blade along -Y, edges along X.
fn sword_turn() { aim(vec3(global::HAND_R) - vec3(global::SWORD_TIP)) * rot(0, 55, 0) }

fn build_sword() {
    let s = object("s");
    let reach = (vec3(global::HAND_R) - vec3(global::SWORD_TIP)).length();
    // Chipped edge plate, dark spine plate, burning fuller.
    let edge = [[0.07, -0.13], [0.1, -0.2], [0.088, -0.42], [0.066, -0.45], [0.088, -0.49], [0.086, -0.8], [0.07, -0.82], [0.084, -0.87], [0.08, -1.0], [0.0, -reach],
        [-0.08, -1.04], [-0.086, -0.7], [-0.062, -0.67], [-0.088, -0.62], [-0.09, -0.34], [-0.1, -0.2], [-0.07, -0.13]];
    s.plate(edge, 0.03, "blade", #{ bevel: 0.012 });
    s.plate([[0.045, -0.13], [0.05, -0.9], [0.0, -1.08], [-0.05, -0.9], [-0.045, -0.13]], 0.046, "mail", #{ bevel: 0.01 });
    let zig = [0.0, 0.012, -0.01, 0.014, -0.006, 0.012, -0.012, 0.008, -0.008, 0.0]; let ring = [];
    for i in 0..10 { ring.push([zig[i] + 0.013 * (1.1 - i / 9.0), -0.2 - i * 0.085]); }
    for i in 0..10 { let k = 9 - i; ring.push([zig[k] - 0.013 * (1.1 - k / 9.0), -0.2 - k * 0.085]); }
    s.plate(ring, 0.052, "ember");
    // Guard of two swept fangs around an ember, wrapped grip, spiked pommel.
    for x in [-1, 1] {
        s.tube([[0, -0.1, 0], [x * 0.09, -0.09, 0], [x * 0.17, -0.12, 0], [x * 0.215, -0.2, 0]], [0.036, 0.032, 0.025, 0.002], "trim", #{ segs: 8 });
        s.lathe([[0.03, 0], [0.018, 0.02], [0, 0.026]], "ember", #{ segs: 6, at: [0, -0.11, x * 0.036], rot: [90 * x, 0, 0] });
    }
    s.box([0, -0.11, 0], [0.095, 0.085, 0.085], "trim", #{ bevel: 0.018 });
    let wrap = []; let r = [];
    for i in 0..=16 { wrap.push([0, -0.08 + i * 0.0175, 0]); r.push(if i % 2 == 0 { 0.023 } else { 0.019 }); }
    s.tube(wrap, r, "mail", #{ segs: 8, color: [1, 0.7, 0.65] });
    s.lathe([[0.02, 0.19], [0.042, 0.205], [0.046, 0.235], [0.028, 0.255], [0.02, 0.27], [0, 0.32]], "trim", #{ segs: 8 });
    let o = object("sword");
    o.add(s, #{ rot: sword_turn() });
    o.finish(#{ ao: 0.6, ao_distance: 0.15, sharp_angle: 25, ao_scale: #{ ember: 0.0 } });
    o.place(global::HAND_R)
}

// ---- Plinth ---------------------------------------------------------------------------

const CELL = 0.2;

fn hex_plate(r) { linspace(0, 300, 6).map(|a| [cos(a * PI() / 180.0) * r, sin(a * PI() / 180.0) * r]) }

// Height of the basalt column at x, z: flat stage, one step for the boot, a broken wall behind.
fn column_top(x, z) {
    if abs(x - 0.3) < 0.05 && abs(z - 0.173) < 0.05 { return 0.18; }
    let d = sqrt(x * x + z * z);
    if z < -0.6 && x < 0.2 { return 0.3 + random(0, 0.3) + 0.45 * (-x).max(0.0); }
    if d < 0.66 { return 0.0; }
    if x < -0.75 && z > 0.2 { return -0.04; }
    // The next ring still covers the lava except for three open pools.
    if d < 0.86 { return if (x > 0.5 && z > 0.3) || (x < -0.4 && z > 0.5) || (x > 0.6 && z < -0.1) { -0.3 } else { -0.03 - random(0, 0.04) }; }
    -0.09 - random(0, 0.13)
}

fn build_plinth() {
    let o = object("plinth");
    let floor = -0.42; let r = global::CELL;
    for q in -4..=4 {
        for k in -5..=5 {
            let x = 1.5 * r * q; let z = sqrt(3.0) * r * (k + q / 2.0);
            if (x / 1.12) ** 2 + (z / 0.98) ** 2 > 1.0 { continue; }
            let top = column_top(x, z); let h = top - floor;
            o.plate(hex_plate(r - 0.012), h, "stone", #{ bevel: 0.022, at: [x, floor + h / 2.0, z], rot: [90, 0, 0], color: shade([1, 0.96, 0.98], random(0.72, 1.0)) });
        }
    }
    // Lava shows only through the joints of the stage.
    o.plate(hex_plate(0.9), 0.25, "ember", #{ at: [0, -0.235, 0], rot: [90, 0, 0] });
    ruin(o);
    for c in [[0.72, -0.2, 0.62, 0.05, 0.26, 24], [0.82, -0.2, 0.5, 0.035, 0.17, -14], [-0.35, -0.2, 0.9, 0.045, 0.2, -10], [0.95, -0.25, -0.15, 0.05, 0.24, 20]] {
        o.crystal([c[0], c[1], c[2]], c[3], c[4], "mail", #{ sides: 5, rot: [c[5], 0, -c[5]] });
    }
    for c in [[0.5, 0.035, -0.35, 0.09], [-0.1, 0.03, 0.42, 0.07], [0.02, 0.025, 0.5, 0.05], [-0.62, 0.04, -0.12, 0.1]] {
        o.box([c[0], c[1], c[2]], [c[3] * 1.3, c[3], c[3]], "stone", #{ bevel: 0.012, jitter: 0.012, rot: [6, c[0] * 190, 8], color: [0.85, 0.8, 0.85] });
    }
    o.finish(#{ ao: 0.8, ao_distance: 0.4, sharp_angle: 25, ao_scale: #{ ember: 0.0 } })
}

// Stump of a fluted pillar with a gold band and ember runes.
fn ruin(o) {
    let at = vec3(-0.6, 0.45, -0.69);
    o.lathe([[0.2, 0], [0.2, 0.09], [0.165, 0.12], [0.165, 0.15]], "stone", #{ segs: 8, at: at, color: [1, 0.95, 0.95] });
    let n = 20; let rows = [];
    for i in 0..5 {
        let row = [];
        for j in 0..=n {
            let a = j * 2.0 * PI() / n; let r = if j % 2 == 0 { 0.148 } else { 0.13 };
            let break_y = 0.75 + 0.22 * sin(a + 0.6) + 0.05 * sin(a * 5.0);
            let y = if i < 4 { 0.14 + (break_y - 0.14) * i / 3.0 } else { break_y - 0.1 };
            row.push(at + vec3(cos(a) * r * (if i == 4 { 0.0 } else { 1.0 }), y, sin(a) * r * (if i == 4 { 0.0 } else { 1.0 })));
        }
        rows.push(row);
    }
    o.grid(rows, "stone", #{ away: at + vec3(0, 0.3, 0) });
    o.lathe([[0.15, 0.3], [0.168, 0.31], [0.168, 0.37], [0.15, 0.38]], "trim", #{ segs: 20, at: at, color: [0.8, 0.75, 0.75] });
}

fn build() {
    random_seed(7);
    [build_knight(), build_sword(), build_plinth()]
}

// Saved next to the GLB: where the engine attaches effects.
fn data() { #{ sword_grip: global::HAND_R, sword_tip: global::SWORD_TIP, left_palm: [0.62, 0.99, 0.2] } }
