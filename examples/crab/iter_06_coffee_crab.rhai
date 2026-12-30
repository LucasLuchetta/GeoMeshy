// Mechanical crab · iteration 6: the forge crab holds up a coffee mug.
//
// What changed from 05: a mug with the GeoMeshy hexagon, and the big claw turned upright to hold it.
// It is the picture of the support card in the README. Front is +Z.
const TITLE = "Coffee crab";
const VIEWS = ["front", "side", "35,-20", "150,-25"];
const MATERIALS = #{
    shell: #{ color: 0xf0602a, metallic: 0.15, roughness: 0.42 },
    bone:  #{ color: 0xf3dfb8, roughness: 0.55 },
    frame: #{ color: 0x3d4a5c, metallic: 0.5, roughness: 0.5 },
    steel: #{ color: 0xaebccb, metallic: 0.85, roughness: 0.3 },
    brass: #{ color: 0xf2b544, metallic: 0.85, roughness: 0.3 },
    core:  #{ color: 0x2fd9ff, glow: 1.0 },
    glaze: #{ color: 0xfff6e6, roughness: 0.25 },
    coffee: #{ color: 0x4a2412, roughness: 0.15 },
    crema: #{ color: 0xd59a5c, roughness: 0.4 },
    mark:  #{ color: 0xff6b35, roughness: 0.4 },
    heat:  #{ color: 0xff9a1c, glow: 1.0 },
};
const HIP_Y = 0.46;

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

// Bevelled armor plate on a surface f(s, t, out), s and t in 0..1. Sits from `lift` up to
// `lift + thick`; bs and bt are the bevel widths in parameter units.
fn panel(o, f, mat, lift, thick, bs, bt, ns, nt, color) {
    let cuts = |b, n| [0.0, 0.0] + linspace(b, 1.0 - b, n + 1) + [1.0, 1.0];
    let edge = |i, n| { let k = i.min(n - 1 - i); if k == 0 { -0.6 } else if k == 1 { 0.55 } else { 1.0 } };
    let ss = cuts.call(bs, ns); let ts = cuts.call(bt, nt);
    let rows = [];
    for i in 0..ts.len() {
        let row = [];
        for j in 0..ss.len() {
            let h = edge.call(i, ts.len()).min(edge.call(j, ss.len()));
            row.push(f.call(ss[j], ts[i], lift + thick * h));
        }
        rows.push(row);
    }
    let m = f.call(0.5, 0.5, 0.0);
    let turn = (f.call(0.51, 0.5, 0.0) - m).cross(f.call(0.5, 0.51, 0.0) - m).dot(f.call(0.5, 0.5, 0.01) - m);
    o.grid(rows, mat, #{ color: color, flip: turn < 0.0 });
}

// Closed skin of the surface f(u, v, out), u around and v along.
fn skin(o, f, mat, nu, nv, color) {
    let rows = linspace(0, 1, nv + 1).map(|v| linspace(0, 1, nu + 1).map(|u| f.call(u, v, 0.0)));
    let m = f.call(0.3, 0.5, 0.0);
    let turn = (f.call(0.31, 0.5, 0.0) - m).cross(f.call(0.3, 0.51, 0.0) - m).dot(f.call(0.3, 0.5, 0.01) - m);
    o.grid(rows, mat, #{ color: color, flip: turn < 0.0 });
}

fn rivet(o, f, s, t, lift, r) {
    let p = f.call(s, t, lift);
    o.lathe([[r, -r * 0.3], [r * 0.85, r * 0.45], [0, r * 0.75]], "steel", #{ segs: 6, at: p, rot: aim(f.call(s, t, lift + 0.01) - p) });
}

// Bolted joint: a drum across Z with a brass cap on both ends.
fn drum(o, p, r, w) {
    let h = w / 2.0;
    o.lathe([[0, -h], [r * 0.86, -h], [r, -h + r * 0.16], [r, h - r * 0.16], [r * 0.86, h], [0, h]], "frame", #{ segs: 14, at: p, rot: [90, 0, 0] });
    for s in [-1, 1] {
        o.lathe([[r * 0.6, 0], [r * 0.6, r * 0.12], [r * 0.45, r * 0.24], [0, r * 0.26]], "brass", #{ segs: 8, at: vec3(p) + vec3(0, 0, s * h), rot: [90 * s, 0, 0] });
    }
}

// Hydraulic piston: fat sleeve, bright rod, ball ends.
fn piston(o, a, b, r) {
    let a = vec3(a); let b = vec3(b);
    let m = a + (b - a) * 0.56;
    o.tube([a, m], r, "frame", #{ segs: 8 });
    o.tube([m - (b - a) * 0.05, m + (b - a) * 0.03], r * 1.25, "brass", #{ segs: 8 });
    o.tube([m, b], r * 0.55, "steel", #{ segs: 6 });
    for p in [a, b] { o.lathe([[0, -r * 1.2], [r * 1.1, -r * 0.5], [r * 1.1, r * 0.5], [0, r * 1.2]], "steel", #{ segs: 7, at: p }); }
}

fn seal(o) { o.finish(#{ ao: 0.8, ao_distance: 0.35, sharp_angle: 32, ao_scale: #{ core: 0.0, heat: 0.0 } }) }

// ---- Body -----------------------------------------------------------------------------

// Carapace: a = turn around Y (0 is the front), v = 0 at the crown, 1 at the rim, more is skirt.
fn shell_at(a, v, out) {
    let q = v.min(1.0) * PI() / 2.0;
    let A = 0.7 + 0.09 * cos(a); let B = 0.53; let H = 0.36 + 0.03 * cos(a);
    let r = sin(q) ** 0.85;
    let x = A * spow(sin(a), 0.82) * r; let z = B * spow(cos(a), 0.82) * r; let y = H * cos(q);
    let n = vec3(x / (A * A), y / (H * H), z / (B * B)).normalize();
    let over = (v - 1.0).max(0.0);
    vec3(x * (1.0 + over * 0.5), 0.5 + y - over * 0.35, z * (1.0 + over * 0.5)) + n * out
}

// One ring of n plates. `tooth` pulls the outer edge of each plate into a point.
fn plate_ring(o, n, v0, v1, lift, mat, tooth, bolts, gap) {
    for i in 0..n {
        let a0 = (i - 0.5) * 2.0 * PI() / n; let w = 2.0 * PI() / n;
        let f = |s, t, out| {
            let end = v1 + tooth * (1.0 - abs(2.0 * s - 1.0));
            shell_at(a0 + gap + (w - 2.0 * gap) * s, v0 + (end - v0) * t, out)
        };
        panel(o, f, mat, lift, 0.03, 0.09, 0.12, 6, 4, shade([1, 1, 1], random(0.86, 1.0)));
        for s in bolts { rivet(o, f, s, 0.76, lift + 0.03, 0.013); }
    }
}

// Heat vents on the four side crown plates, a bone keel on the front and back ones.
fn crown_details(o) {
    for i in 0..6 {
        let mid = i * PI() / 3.0;
        let patch = |w, v0, v1| |s, t, out| shell_at(mid + (s - 0.5) * w * (1.25 - 0.5 * t), v0 + (v1 - v0) * t, out);
        if i % 3 == 0 {
            for side in [-0.15, 0.0, 0.15] {
                let end = if side == 0.0 { 0.63 } else { 0.56 };
                let fin = |s, t, out| shell_at(mid + side * (0.7 + 0.5 * t) + (s - 0.5) * 0.1 * (0.35 + 0.9 * t * (1.6 - t)), 0.31 + (end - 0.31) * t, out);
                panel(o, fin, "bone", 0.07, 0.03, 0.25, 0.1, 1, 4, [1, 1, 1]);
            }
            continue;
        }
        panel(o, patch.call(0.62, 0.35, 0.6), "frame", 0.07, 0.024, 0.06, 0.08, 6, 3, [0.85, 0.85, 0.9]);
        for k in 0..3 {
            let v = 0.385 + k * 0.07;
            panel(o, patch.call(0.46, v, v + 0.035), "heat", 0.088, 0.01, 0.06, 0.2, 5, 1, [1, 1, 1]);
            panel(o, patch.call(0.5, v - 0.022, v + 0.004), "steel", 0.09, 0.02, 0.05, 0.25, 5, 1, [0.8, 0.8, 0.85]);
        }
    }
}

// Swept bone spines at the corners of the carapace, largest at the widest point.
fn side_horns(o) {
    for s in [-1, 1] {
        for h in [[1.02, 0.19, 0.05], [1.5, 0.17, 0.045], [2.0, 0.14, 0.04]] {
            let p = shell_at(s * h[0], 0.74, 0.04);
            let out = (shell_at(s * h[0], 0.74, 1.0) - p) * vec3(1, 0.75, 1);
            let d = out.normalize();
            o.tube([p, p + d * h[1] * 0.55 + vec3(0, 0.02, h[1] * 0.12), p + d * h[1] + vec3(0, 0.07, h[1] * 0.4)], [h[2], h[2] * 0.72, 0.004], "bone", #{ segs: 7 });
            o.lathe([[h[2] * 0.9, -0.01], [h[2] * 1.35, 0], [h[2] * 1.35, 0.022], [h[2], 0.032]], "brass", #{ segs: 10, at: p, rot: aim(d) });
        }
    }
}

fn reactor(o) {
    let at = [0, 0.86, 0];
    o.lathe([[0.24, -0.05], [0.24, 0.02], [0.215, 0.05], [0.17, 0.05], [0.16, 0.03]], "brass", #{ segs: 24, at: at });
    o.lathe([[0.165, 0.02], [0.15, 0.09], [0.1, 0.145], [0, 0.17]], "core", #{ segs: 20, at: at });
    for k in 0..6 {
        let d = rot(0, k * 60, 0);
        let arc = [[0.205, 0.03], [0.185, 0.115], [0.12, 0.18], [0.03, 0.205]].map(|p| vec3(at) + d * [p[0], p[1], 0]);
        o.tube(arc, [0.022, 0.02, 0.018, 0.016], "frame", #{ segs: 6 });
        o.lathe([[0.016, 0], [0.014, 0.01], [0, 0.014]], "steel", #{ segs: 6, at: vec3(at) + d * [0.0, 0.045, 0.195] });
    }
    o.lathe([[0.055, 0], [0.055, 0.03], [0.035, 0.05], [0, 0.05]], "brass", #{ segs: 10, at: [0, 1.05, 0] });
    // Energy lines running out through the gaps of the crown plates.
    for i in 0..6 {
        let a = (i + 0.5) * PI() / 3.0;
        let line = |s, t, out| shell_at(a + (s - 0.5) * 0.085, 0.28 + 0.4 * t, out);
        panel(o, line, "core", 0.02, 0.012, 0.2, 0.1, 1, 4, [1, 1, 1]);
    }
}

fn eye(o, s, tip) {
    let root = shell_at(s * 0.42, 0.62, 0.02);
    let tip = vec3(tip);
    let mid = lerp(root, tip, 0.5) + vec3(s * 0.035, 0, 0.02);
    o.tube([root, mid, tip], [0.036, 0.028, 0.026], "frame", #{ segs: 8 });
    for t in [0.05, 0.5] {
        let p = if t < 0.3 { root } else { mid };
        o.lathe([[0.03, -0.022], [0.05, -0.014], [0.05, 0.014], [0.03, 0.022]], "brass", #{ segs: 10, at: p, rot: aim(tip - root) });
    }
    let look_at = [92 , s * 14, 0];
    o.lathe([[0, -0.09], [0.05, -0.085], [0.082, -0.04], [0.088, 0.05], [0.07, 0.066], [0.062, 0.045]], "shell", #{ segs: 14, at: tip, rot: look_at });
    o.lathe([[0.063, 0.03], [0.05, 0.06], [0, 0.075]], "core", #{ segs: 14, at: tip, rot: look_at });
    // Hood over the lens gives the glare.
    let r = rot(0, s * 14, -s * 16);
    let hood = |u, t, out| { let a = (0.12 + 0.76 * u) * PI(); let k = 0.092 + out; tip + r * [cos(a) * k, sin(a) * k, -0.05 + 0.18 * t * (1.0 - 0.25 * abs(2.0 * u - 1.0))] };
    panel(o, hood, "bone", 0.004, 0.016, 0.06, 0.08, 6, 2, [1, 1, 1]);
}

fn build_body() {
    let o = object("body");
    // Dark hull under the plates, then the belly.
    let hull = |u, v, out| {
        let a = u * 2.0 * PI();
        if v < 0.6 { shell_at(a, v / 0.6 * 1.05, out) } else {
            let k = (v - 0.6) / 0.4; let p = shell_at(a, 1.05, 0.0); let q = cos(k * PI() / 2.0).max(0.0) ** 0.6;
            vec3(p.x * q * 0.95, p.y - 0.2 * k ** 0.6 - out, p.z * q * 0.95)
        }
    };
    skin(o, hull, "frame", 36, 15, [0.8, 0.8, 0.85]);
    plate_ring(o, 6, 0.24, 0.66, 0.05, "shell", 0.0, [0.12, 0.88], 0.045);
    plate_ring(o, 8, 0.58, 0.9, 0.026, "shell", 0.0, [0.12, 0.88], 0.014);
    plate_ring(o, 14, 0.84, 1.06, 0.004, "bone", 0.13, [0.5], 0.014);
    crown_details(o);
    side_horns(o);
    reactor(o);
    eye(o, 1, [0.25, 1.07, 0.53]);
    eye(o, -1, [-0.24, 1.0, 0.58]);
    // Mouth: furnace grille under the front rim.
    o.plate([[-0.2, 0.06], [0.2, 0.06], [0.15, -0.08], [-0.15, -0.08]], 0.1, "frame", #{ bevel: 0.02, at: [0, 0.39, 0.5] });
    o.plate([[-0.165, 0.04], [0.165, 0.04], [0.125, -0.06], [-0.125, -0.06]], 0.02, "heat", #{ at: [0, 0.39, 0.55] });
    for i in 0..6 { o.box([(i - 2.5) * 0.055, 0.385, 0.565], [0.018, 0.12, 0.03], "steel", #{ bevel: 0.005 }); }
    // Twin exhausts at the back.
    for s in [-1, 1] {
        let base = vec3(s * 0.24, 0.62, -0.4);
        o.tube([base, base + vec3(s * 0.02, 0.1, -0.1), base + vec3(s * 0.05, 0.3, -0.16)], [0.06, 0.06, 0.056], "frame", #{ segs: 12 });
        let tip = base + vec3(s * 0.05, 0.3, -0.16); let r = aim([s * 0.03, 0.2, -0.06]);
        o.lathe([[0.058, -0.07], [0.078, -0.06], [0.078, 0.03], [0.062, 0.035], [0.05, 0.0]], "brass", #{ segs: 14, at: tip, rot: r });
        o.lathe([[0.056, 0.0], [0, 0.012]], "heat", #{ segs: 14, at: tip, rot: r });
    }
    seal(o)
}

// ---- Legs -----------------------------------------------------------------------------

// Side silhouette plates in XY, extruded across Z: hip at the origin, +X points outward.
fn build_leg(name, side, yaw, reach, root) {
    let l = object("leg");
    let knee = [0.3 * reach, 0.24]; let foot = [0.52 * reach, -global::HIP_Y];
    let kx = knee[0]; let ky = knee[1]; let fx = foot[0]; let fy = foot[1];
    l.tube([[0, 0, 0], [kx, ky, 0]], 0.05, "frame", #{ segs: 8 });
    drum(l, [0, 0, 0], 0.085, 0.17);
    // Thigh: thick dark core plate, wider shell plate, bone ridge.
    l.plate([[0.05, 0.03], [kx * 0.45, ky * 0.45 + 0.1], [kx - 0.03, ky + 0.085], [kx + 0.01, ky - 0.03], [kx * 0.55, ky * 0.55 - 0.075], [0.07, -0.045]], 0.12, "shell", #{ bevel: 0.03 });
    l.plate([[kx * 0.3, ky * 0.3 + 0.045], [kx * 0.55, ky * 0.55 + 0.07], [kx * 0.8, ky * 0.8 + 0.04], [kx * 0.55, ky * 0.55 - 0.025]], 0.15, "bone", #{ bevel: 0.016 });
    drum(l, [kx, ky, 0], 0.07, 0.15);
    // Shin: shell blade that hooks inward, brass ankle, steel spike.
    let at = |t, off| { let dx = fx - kx; let dy = fy - ky; let n = sqrt(dx * dx + dy * dy); [kx + dx * t + 0.09 * sin(t * PI()) - dy / n * off, ky + dy * t + dx / n * off] };
    l.plate([at.call(0.02, 0.07), at.call(0.2, 0.085), at.call(0.62, 0.042), at.call(0.66, -0.035), at.call(0.3, -0.065), at.call(0.08, -0.05)], 0.11, "shell", #{ bevel: 0.028 });
    l.plate([at.call(0.16, 0.04), at.call(0.3, 0.045), at.call(0.52, 0.012), at.call(0.3, -0.025)], 0.135, "bone", #{ bevel: 0.014 });
    let pts = [0.58, 0.68, 0.84, 1.0].map(|t| { let p = at.call(t, 0.0); vec3(p[0], p[1], 0) });
    l.tube(pts, [0.046, 0.042, 0.03, 0.006], "steel", #{ segs: 7 });
    l.tube([lerp(pts[0], pts[1], 0.55), lerp(pts[0], pts[1], 1.1)], 0.052, "brass", #{ segs: 10 });
    for z in [-0.05, 0.05] { let e = at.call(0.3, -0.06); piston(l, [0.1, -0.07, z], [e[0], e[1], z], 0.021); }
    let o = object(name);
    o.add(l, #{ rot: rot(0, yaw, 0), scale: [1, 1, 1] });
    if side < 0 { let m = object(name); m.add(o, #{ scale: [-1, 1, 1] }); o = m; }
    seal(o);
    o.place([root[0] * side, global::HIP_Y, root[1]])
}

fn build_legs() {
    let legs = [];
    for s in [1, -1] {
        let k = if s > 0 { "l" } else { "r" };
        legs.push(build_leg(`leg_${k}1`, s, -34, 1.12, [0.56, 0.26]));
        legs.push(build_leg(`leg_${k}2`, s, -6, 1.2, [0.63, 0.07]));
        legs.push(build_leg(`leg_${k}3`, s, 20, 1.15, [0.6, -0.13]));
        legs.push(build_leg(`leg_${k}4`, s, 48, 1.05, [0.48, -0.31]));
    }
    legs
}

// ---- Claws ----------------------------------------------------------------------------

// Rounded-box loft in the XY plane. Rows are [center x, y, half width, half depth].
fn loft_at(rows, u, v, out) {
    let k = key(rows, v);
    let a = u * 2.0 * PI();
    vec3(k[0] + spow(cos(a), 0.7) * (k[2] + out), k[1], spow(sin(a), 0.7) * (k[3] + out))
}

const PALM = [[0, 0, 0.06, 0.06], [0, 0.07, 0.13, 0.11], [0.0, 0.2, 0.2, 0.145], [0.015, 0.34, 0.21, 0.14], [0.1, 0.46, 0.13, 0.11],
    [0.18, 0.58, 0.09, 0.08], [0.185, 0.7, 0.06, 0.05], [0.12, 0.82, 0.008, 0.008]];
const JAW = [[0.0, -0.05, 0.05, 0.06], [-0.04, 0.05, 0.085, 0.09], [-0.085, 0.17, 0.09, 0.08], [-0.075, 0.3, 0.062, 0.055], [0.02, 0.42, 0.008, 0.008]];
const HINGE = [-0.13, 0.4, 0];

// A plate over part of a loft: u in turns around it, v along it.
fn wrap(o, rows, u0, u1, v0, v1, mat, lift, tint) {
    let f = |s, t, out| loft_at(rows, u0 + (u1 - u0) * s, v0 + (v1 - v0) * t, out);
    panel(o, f, mat, lift, 0.022, 0.08, 0.1, 6, 5, tint);
    f
}

fn build_palm() {
    let o = object("palm");
    let rows = global::PALM;
    skin(o, |u, v, out| loft_at(rows, u, v, out), "frame", 20, 20, [1, 1, 1]);
    for h in [0.0, 0.5] {
        let f = wrap(o, rows, h + 0.03, h + 0.47, 0.24, 0.53, "shell", 0.012, [1, 1, 1]);
        for c in [[0.12, 0.16], [0.88, 0.16], [0.88, 0.84], [0.12, 0.84]] { rivet(o, f, c[0], c[1], 0.034, 0.013); }
        for k in 0..3 { wrap(o, rows, h + 0.17 + k * 0.012, h + 0.33 - k * 0.012, 0.315 + k * 0.05, 0.337 + k * 0.05, "core", 0.018, [1, 1, 1]); }
        wrap(o, rows, h + 0.04, h + 0.46, 0.1, 0.27, "bone", 0.026, [1, 1, 1]);
    }
    // Finger guard on the outer edge, teeth on the inner one.
    wrap(o, rows, -0.2, 0.2, 0.56, 0.9, "shell", 0.004, [0.94, 0.94, 0.94]);
    for t in [0.62, 0.69, 0.76, 0.83] {
        let p = loft_at(rows, 0.5, t, -0.012); let k = 0.034 * (1.6 - t);
        o.lathe([[k, 0], [k * 0.6, k * 1.1], [0, k * 2.2]], "bone", #{ segs: 6, at: p, rot: aim([-1, 0.25, 0]) });
    }
    drum(o, global::HINGE, 0.075, 0.27);
    // Charge coil in the crotch of the claw.
    o.lathe([[0.05, 0], [0.05, 0.05], [0.03, 0.075], [0, 0.08]], "core", #{ segs: 12, at: [0.02, 0.42, 0], rot: [0, 0, 8] });
    o
}

fn build_jaw() {
    let o = object("jaw");
    let rows = global::JAW;
    skin(o, |u, v, out| loft_at(rows, u, v, out), "frame", 16, 14, [1, 1, 1]);
    wrap(o, rows, 0.27, 0.73, 0.22, 0.9, "shell", 0.004, [1, 1, 1]);
    for t in [0.5, 0.62, 0.74, 0.85] {
        let p = loft_at(rows, 0.0, t, -0.012); let k = 0.03 * (1.55 - t);
        o.lathe([[k, 0], [k * 0.6, k * 1.1], [0, k * 2.2]], "bone", #{ segs: 6, at: p, rot: aim([1, 0.1, 0]) });
    }
    o
}

// Arm with its pivot at the shoulder, and the jaw with its pivot at the hinge.
fn build_claw(name, shoulder, elbow, wrist, turn, scale) {
    let k = abs(scale[1]);
    let o = object(name);
    let e = vec3(elbow); let w = vec3(wrist);
    o.lathe([[0, -0.1], [0.07, -0.075], [0.1, 0], [0.07, 0.075], [0, 0.1]], "frame", #{ segs: 14 });
    let r = 0.055 + 0.03 * k;
    for seg in [[vec3(0, 0, 0), e], [e, w]] {
        let a = seg[0]; let d = seg[1] - a;
        o.tube([a, seg[1]], r * 0.75, "frame", #{ segs: 10 });
        o.lathe([[r, 0.0], [r * 1.35, 0.03], [r * 1.5, d.length() * 0.3], [r * 1.25, d.length() * 0.56], [r * 0.9, d.length() * 0.6]], "shell", #{ segs: 10, at: a + d * 0.2, rot: aim(d) });
        o.lathe([[r * 0.9, 0], [r * 1.42, 0.008], [r * 1.42, 0.03], [r * 0.9, 0.038]], "bone", #{ segs: 10, at: a + d * 0.74, rot: aim(d) });
    }
    o.lathe([[0, -r * 1.5], [r * 1.05, -r * 1.05], [r * 1.5, 0], [r * 1.05, r * 1.05], [0, r * 1.5]], "frame", #{ segs: 12, at: e });
    o.lathe([[r * 0.7, -r * 1.75], [r * 0.7, r * 1.75], [r * 0.5, r * 1.9], [0, r * 1.9]], "brass", #{ segs: 8, at: e });
    o.lathe([[0, -r * 1.4], [r * 1.0, -r * 0.9], [r * 1.35, 0], [r * 1.0, r * 0.9], [0, r * 1.4]], "steel", #{ segs: 12, at: w });
    o.add(build_palm(), #{ at: w, rot: turn, scale: scale });
    seal(o);
    o.place(shoulder);
    let jaw = object(name + "_jaw");
    jaw.add(build_jaw(), #{ rot: turn, scale: scale });
    seal(jaw);
    let hinge = vec3(global::HINGE) * vec3(scale[0], scale[1], scale[2]);
    jaw.place(vec3(shoulder) + w + turn * hinge);
    [o, jaw]
}

// Coffee mug, pivot at the middle of the cup. The mark is the GeoMeshy hexagon.
fn build_mug(at, turn) {
    let o = object("mug");
    o.lathe([[0, -0.21], [0.15, -0.21], [0.175, -0.19], [0.195, -0.12], [0.2, 0.0], [0.2, 0.19], [0.193, 0.206], [0.18, 0.206], [0.174, 0.19], [0.172, 0.13], [0, 0.13]], "glaze", #{ segs: 48 });
    o.lathe([[0.202, -0.135], [0.206, -0.13], [0.206, -0.105], [0.2, -0.1]], "shell", #{ segs: 48 });
    o.lathe([[0.173, 0.150], [0.15, 0.156], [0, 0.156]], "coffee", #{ segs: 40 });
    o.lathe([[0.173, 0.152], [0.166, 0.163], [0.15, 0.157]], "crema", #{ segs: 40 });
    // Handle, a flattened loop on the side away from the claw.
    let pts = linspace(-1.0, 1.0, 13).map(|t| { let a = t * 1.45; vec3(0.175 + 0.135 * cos(a), 0.0 + 0.125 * sin(a), 0) });
    o.tube(pts, 0.027, "glaze", #{ segs: 12 });
    // Hexagon in three tones, like the icon.
    let c = |k| { let a = PI() / 2.0 + k * PI() / 3.0; [cos(a) * 0.1, sin(a) * 0.1] };
    let tones = [[1.0, 1.0, 1.0], [0.6, 0.52, 0.52], [0.34, 0.28, 0.28]];
    let faces = [[c.call(5), c.call(0), c.call(1), [0, 0]], [c.call(1), c.call(2), c.call(3), [0, 0]], [c.call(3), c.call(4), c.call(5), [0, 0]]];
    for i in 0..3 {
        let f = faces[i];
        let rows = linspace(0, 1, 7).map(|t| linspace(0, 1, 7).map(|q| {
            let x = (f[0][0] * (1.0 - q) + f[1][0] * q) * (1.0 - t) + (f[3][0] * (1.0 - q) + f[2][0] * q) * t;
            let y = (f[0][1] * (1.0 - q) + f[1][1] * q) * (1.0 - t) + (f[3][1] * (1.0 - q) + f[2][1] * q) * t;
            let a = x / 0.2; vec3(sin(a) * 0.206, y + 0.04, cos(a) * 0.206) }));
        o.grid(rows, "mark", #{ color: tones[i], flip: false });
    }
    o.finish(#{ ao: 0.8, ao_distance: 0.35, sharp_angle: 32, ao_scale: #{ mark: 0.0 } });
    let all = object("mug");
    all.add(o, #{ rot: turn, scale: [1.12, 1.12, 1.12] });
    all.place(at)
}

fn build() {
    random_seed(5);
    let turn = rot(10, 0, -6);
    // The palm points up, so the cup rests between the finger and the jaw.
    let big = build_claw("claw_big", [0.5, 0.47, 0.42], [0.36, 0.02, 0.2], [0.44, 0.24, 0.42], turn, [1.35, 1.35, 1.35]);
    let wrist = vec3(0.94, 0.71, 0.84);
    let cup = wrist + turn * vec3(0.03, 1.02, 0.0);
    [build_body(), build_mug(cup, rot(17, -34, 0))] + build_legs() + big
        + build_claw("claw_small", [-0.48, 0.45, 0.42], [-0.24, -0.02, 0.24], [-0.2, 0.08, 0.5], rot(52, 24, 0), [-0.85, 0.85, 0.85])
}

// Saved next to the GLB: joint axes for the animator.
fn data() {
    #{ jaw_axis: "local claw depth, open by 20 degrees", leg_order: ["1 front", "2", "3", "4 back"], core: [0, 0.95, 0] }
}
