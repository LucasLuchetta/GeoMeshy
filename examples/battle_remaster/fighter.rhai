// What both fighters of the sheet share: body, face, locks of hair, sewn trousers, shoes, wraps.
// The design comes from sheet.png, on longer legs and with a smaller head: about seven heads tall.
// Heights of the trunk are written as on the sheet; UP is how much the longer legs lift them.
export const UP = 0.09;
export const SKIN = #{
    skin:   #{ color: 0xf3c69f, roughness: 0.6 },
    face:   #{ color: 0xf5caa4, roughness: 0.6, painted: true },
    paint:  #{ color: 0xffffff, roughness: 0.35, painted: true },
    glint:  #{ color: 0xffffff, glow: 0.4 },
    gold:   #{ color: 0xd9a654, metallic: 0.7, roughness: 0.35 },
    silver: #{ color: 0xb9c6dc, metallic: 0.7, roughness: 0.32 },
    ember:  #{ color: 0xff7424, glow: 1.0 },
    chillglow: #{ color: 0x5fd0ff, glow: 1.0 },
    hair:   #{ color: 0xffffff, roughness: 0.5 },
};
fn body(pose) { human(#{ height: 1.83, male: 1.0, muscle: 0.85, shoulders: 0.45, waist: -1.0, weight: -0.3, neck: 0.3, upper_arms: 0.5, hands: -0.1, fingers_width: 0.1, feet: 0.0, smooth: 60,
    levels: #{ knee: 0.51, crotch: 0.89, waist: 1.12, bust: 1.30, shoulders: 1.435, neck: 1.495 }, trunk: [[1.03, 0.296, 0.208], [1.12, 0.262, 0.195], [1.19, 0.300, 0.212], [1.29, 0.375, 0.248]] } + pose) }
export const BIG = 1.22; const CHIN = 1.512;
fn head_at(h) { vec3(0, global::CHIN + 0.112 * global::BIG, h.joint("neck_01").z + 0.045) }
fn sized(part, name, at) { let o = object(name); o.add(part, #{ scale: global::BIG }); o.finish(#{ sharp_angle: 75 }); o.place(at); o }

// ---------- Head, local frame at the middle of the skull ----------
// [height, half width, front, back]: a young face, narrow V of the chin, wide at the eyes.
const HEAD = [[-0.112, 0.006, 0.066, 0.048], [-0.106, 0.015, 0.071, 0.030], [-0.092, 0.034, 0.075, 0.000], [-0.069, 0.055, 0.076, -0.030], [-0.046, 0.066, 0.076, -0.056], [-0.020, 0.071, 0.077, -0.082],
              [0.020, 0.075, 0.083, -0.100], [0.055, 0.076, 0.080, -0.100], [0.085, 0.065, 0.062, -0.088], [0.105, 0.041, 0.025, -0.055], [0.112, 0.006, -0.010, -0.022]];
const OUTLINE = [1, 2, 3].map(|c| catmull_rom(global::HEAD.map(|r| vec3(r[c], r[0], 0)), 6));
fn at_height(y, column) { let line = global::OUTLINE[column - 1]; interp(y, line.map(|p| p.y), line.map(|p| p.x)) }
fn face_z(x, y) {
    let front = at_height(y, 2); let side = front - 0.42 * (front - at_height(y, 3));
    let nose = 0.015 * exp(-((x / 0.0060) ** 2.0)) * smoothstep(-0.014, -0.052, y) * smoothstep(-0.064, -0.054, y);
    side + (front - side) * fmax(0.0, 1.0 - fmin(abs(x) / at_height(y, 1), 1.0) ** 2.5) ** 0.42 + nose
}
fn on_face(x, y, out) { vec3(x, y, face_z(x, y) + out) }
// open: lids, 0 to 1. shout: mouth, 0 to 1. The drawing carries the look, so relief stays small.
fn head(look, open, shout) {
    let o = object("head"); let rows = []; let tones = [];
    for y in linspace(-0.112, 0.112, 72) { let row = []; let w = at_height(y, 1); let back = at_height(y, 3); let side = at_height(y, 2) - 0.42 * (at_height(y, 2) - back);
        for i in 0..=80 { let t = i / 40.0 - 1.0; let a = PI() * (0.45 * t + 0.55 * t ** 3.0); let x = w * sin(a); let z = if cos(a) > 0.0 { face_z(x, y) } else { side - (side - back) * abs(cos(a)) ** 0.9 }; row.push(vec3(x, y, z));
            let q = abs(x); let blush = 0.14 * exp(-(((q - 0.044) / 0.012) ** 2.0) - (((y + 0.050) / 0.008) ** 2.0));
            // Shade of the jaw, under the hair, and the hollow of the cheek: hard-edged, as in a cel.
            let jaw = smoothstep(0.032, 0.002, z) * smoothstep(-0.040, -0.052, y); let fringe = smoothstep(0.004, 0.010, y + 0.006 * sin(x * 160.0)); let cheek = 0.0 * smoothstep(0.0, 0.004, q - 0.050 + (y + 0.075) * 0.55) * smoothstep(-0.050, -0.062, y);
            tones.push(mix(mix([1, 1, 1], [1.0, 0.76, 0.70], blush), [0.88, 0.74, 0.70], clamp(fmax(jaw, fmax(0.12 * fringe, cheek)), 0.0, 1.0))); }
        rows.push(row); }
    let c = (rows[0][0] + rows[0][40]) / 2.0; let e = (rows[71][0] + rows[71][40]) / 2.0; rows.insert(0, rows[0].map(|p| lerp(c, p, 0.02))); rows.push(rows[72].map(|p| lerp(e, p, 0.02)));
    let first = tones.extract(0, 81); let last = tones.extract(71 * 81, 81);
    o.grid(rows, "face", #{ away: [0, 0.01, 0], colors: first + tones + last });
    for s in [-1, 1] {
        eye(o, look, s, open);
        // Ear: a round shell with a rolled rim and a dark hollow.
        let at = |a, k| { let r = radians(a); vec3(s * (0.070 + 0.010 * k + 0.005 * (1.0 - cos(r))), -0.030 + 0.027 * k * cos(r) + 0.003, -0.014 + (0.016 * k) * sin(r) * -1.0) };
        o.mesh(blob([[[s * 0.074, -0.028, -0.016], [0.007, 0.026, 0.016], rot(0, s * -22, s * -8)], [[s * 0.071, -0.048, -0.008], [0.006, 0.011, 0.009]]], 0.003, #{ smooth: 3, triangles: 700 }), "face", #{ color: [1, 1, 1] });
        o.sweep(catmull_rom([[s * 0.074, -0.012, 0.000], [s * 0.081, -0.004, -0.013], [s * 0.084, -0.016, -0.027], [s * 0.081, -0.036, -0.025], [s * 0.076, -0.050, -0.012]], 5), linspace(0.0030, 0.0030, 21).map(|r| [r, r]), "face", #{ segs: 8 });
        o.mesh(blob([[[s * 0.0785, -0.026, -0.012], [0.0035, 0.015, 0.0075], rot(0, s * -22, s * -8)]], 0.0025, #{ smooth: 2, triangles: 200 }), "face", #{ color: [0.80, 0.60, 0.56] });
    }
    // Nose: a dot of shade under the tip, nothing more.
    o.tube([[-0.0035, -0.0600], [0.0, -0.0612], [0.0035, -0.0600]].map(|q| on_face(q[0], q[1], 0.0006)), [0.0003, 0.0009, 0.0003], "paint", #{ color: [0.62, 0.38, 0.28] });
    // Mouth: a lens that opens downward, with a row of teeth and a short line under the lip.
    let us = linspace(-1, 1, 17); let half = 0.0095 + 0.0130 * shout; let top = |u| -0.0790 - 0.0022 * u * u + 0.0010 * u; let low = |u| top.call(u) - 0.0008 - shout * 0.019 * (1.0 - u * u);
    o.grid(linspace(0, 1, 6).map(|t| us.map(|u| on_face(half * u, lerp(low.call(u), top.call(u), t), 0.0007))), "paint", #{ along: [0, 0, 1], color: [0.34, 0.08, 0.09] });
    o.grid(linspace(0, 1, 3).map(|t| us.map(|u| on_face(half * 0.92 * u, lerp(top.call(u) - fmin(0.0050, 0.4 * (top.call(u) - low.call(u))), top.call(u), t), 0.0012))), "paint", #{ along: [0, 0, 1], color: [1, 1, 1] });
    o.tube(us.map(|u| on_face(half * 1.06 * u, top.call(u), 0.0014)), us.map(|u| 0.0009 * (1.0 - 0.6 * u * u)), "paint", #{ color: [0.46, 0.22, 0.18] });
    o.tube(linspace(-1, 1, 7).map(|u| on_face(0.004 * u, -0.0875 - 0.016 * shout + 0.0006 * u * u, 0.0006)), 0.0005, "paint", #{ color: [0.78, 0.50, 0.42] });
    o
}
// Sharp eye painted as thin layers. u: -1 nose, 1 temple. The upper lid comes down with its lashes.
fn eye(o, look, s, open) {
    let cx = 0.0395; let cy = -0.0205; let w = 0.0235;
    let raised = |u| cy - 0.0010 + 0.0072 * u + 0.0058 * (1.0 - abs(u) ** 2.6); let lower = |u| cy - 0.0010 + 0.0072 * u - 0.0168 * (1.0 - abs(u - 0.05) ** 2.3 * (if u > 0.05 { 1.10 } else { 0.90 }));
    let upper = |u| lerp(lower.call(u) + 0.0009, raised.call(u), open); let at = |u, y, k| on_face(s * (cx + u * w), y, k); let us = linspace(-0.97, 0.97, 21); let ts = linspace(0, 1, 9); let tint = [];
    let rows = ts.map(|t| us.map(|u| { tint.push(mix([1, 1, 1], [0.62, 0.62, 0.74], smoothstep(0.62, 0.80, t))); at.call(u, lerp(fmin(lower.call(u), upper.call(u)), upper.call(u), t), 0.0006) }));
    o.grid(rows, "paint", #{ along: [0, 0, 1], colors: tint });
    let disc = |mat, rx, ry, dx, dy, k, paint| { let v = []; let c = []; let f = []; let n = 32; let rings = [0.0, 0.3, 0.55, 0.78, 0.90, 1.0];
        for r in rings { for i in 0..n { let a = 2.0 * PI() * i / n; let u = clamp((dx + cos(a) * rx * r) / w, -0.95, 0.95); let y = clamp(cy + dy + sin(a) * ry * r, lower.call(u) + 0.0002, upper.call(u) - 0.0002); v.push(at.call(u, y, k)); c.push(paint.call(r, sin(a) * r)); } }
        for q in 0..rings.len() - 1 { for i in 0..n { let b = (i + 1) % n; f.push([q * n + i, q * n + n + i, q * n + n + b, q * n + b]); } }
        o.raw(v, f, mat, #{ colors: c, flip: s < 0 }); };
    // Red iris: dark above and at the rim, burning orange below.
    disc.call("paint", 0.0098, 0.0128, -0.0058, -0.0030, 0.0012, |r, y| if r > 0.86 { shade(look.iris, 0.32) } else { mix(mix(shade(look.iris, 1.55), look.iris, smoothstep(-0.8, 0.0, y)), shade(look.iris, 0.42), smoothstep(0.05, 0.75, y)) });
    disc.call("paint", 0.0042, 0.0062, -0.0058, -0.0020, 0.0017, |r, y| [0.05, 0.05, 0.07]);
    disc.call("glint", 0.0024, 0.0026, -0.0058 - s * 0.0036, 0.0016, 0.0023, |r, y| [1, 1, 1]); disc.call("glint", 0.0012, 0.0013, -0.0058 + s * 0.0038, -0.0080, 0.0023, |r, y| [1, 0.92, 0.8]);
    let line = |curve, from, to, dy, radii, k, color| { let list = linspace(from, to, 19); o.sweep(list.map(|u| at.call(u, curve.call(clamp(u, -1.0, 1.0)) + dy.call(u), k)), list.map(|u| [radii.call(u), 0.0008]), "paint", #{ segs: 6, color: color }); };
    line.call(upper, -1.04, 1.06, |u| 0.0010, |u| 0.0016 + 0.0011 * smoothstep(-1.0, 0.2, u) * smoothstep(1.08, 0.80, u), 0.0022, [0.09, 0.07, 0.09]);
    line.call(lower, -0.20, 1.02, |u| -0.0003, |u| 0.0003 + 0.0006 * smoothstep(0.0, 0.85, u), 0.0012, [0.42, 0.18, 0.16]); 
    // Heavy brow, low at the nose.
    let brow = linspace(0, 1, 13); o.sweep(brow.map(|t| on_face(s * lerp(0.0105, 0.0660, t), -0.0190 + 0.0290 * t - 0.0030 * t * t * t, 0.0022)), brow.map(|t| [0.0036 * (1.0 - 0.72 * t) * smoothstep(-0.10, 0.10, t) + 0.0003, 0.0012]), "paint", #{ segs: 6, color: look.brow });
}

// ---------- Hair: every lock is a root on the skull and a tip read from the sheet ----------
fn skull(turn, up) { let c = cos(radians(up)); vec3(sin(radians(turn)) * 0.079 * c, 0.018 + sin(radians(up)) * 0.100, -0.012 + cos(radians(turn)) * 0.098 * c) }
// The hair is one solid mass, an egg around the skull, and locks that lie on it and leave it only at the outline.
// mass: #{ mid, size, low }: middle, radii, and how far down it reaches (degrees) from the front to the back.
// full: 2 is an ellipsoid, more fills its corners.
fn on_mass(m, d) { let p = if "full" in m { m.full } else { 2.0 }; (abs(d.x / m.size[0]) ** p + abs(d.y / m.size[1]) ** p + abs(d.z / m.size[2]) ** p) ** (-1.0 / p) }
fn between(a, b, t) { let k = acos(clamp(dot(a, b), -1.0, 1.0)); if k < 0.02 { return a; } a * (sin((1.0 - t) * k) / sin(k)) + b * (sin(t * k) / sin(k)) }
fn mass_shell(o, m, ink, source) { let mid = vec3(m.mid); let src = normalize(vec3(source) - mid); let rows = []; let colors = [];
    for t in linspace(0, 1, 40) { let row = []; for a in linspace(0, 360, 121) { let low = interp(fmin(a, 360.0 - a), [0, 35, 55, 75, 100, 140, 180], m.low); let e = radians(lerp(89.5, low, t)); let r = radians(a); let d = vec3(cos(e) * sin(r), sin(e), cos(e) * cos(r));
            // Strands: grooves that run away from the source of the hair.
            let side = cross(src, d); let turn = atan(dot(side, vec3(0, 1, 0)), dot(d, vec3(0, 0, 1)) + 0.001); let s = 0.5 + 0.5 * cos(turn * 26.0 + 2.0 * sin(turn * 7.0)); row.push(mid + d * (on_mass(m, d) * (0.97 + 0.02 * s))); colors.push(shade(mix(ink[1], ink[0], 0.65 * smoothstep(0.30, -0.45, d.y)), 0.88 + 0.12 * s)); }
        rows.push(row); }
    o.grid(rows, "hair", #{ away: mid, colors: colors }); }
// source: where this part of the hair grows from. start: how far along the way from the source to the tip the lock begins.
fn lock(o, m, ink, source, tip, start, wide, layer, tone) {
    let thick = if "sag" in m { 0.24 + 0.14 * smoothstep(0.10, 0.17, tip[1]) } else { 0.26 }; let mid = vec3(m.mid); tip = vec3(tip); let src = normalize(vec3(source) - mid); let b = normalize(tip - mid); let far = length(tip - mid); let a = between(src, b, start); let side = normalize(cross(a, b)); let n1 = 30; let path = [];
    if "sag" in m {
        // Flame: nearly straight from its root to the tip, a little hollow so the tip flicks up; it slides over the mass where it would enter it.
        let root = mid + a * on_mass(m, a) * 0.90; let knee = lerp(root, tip, 0.55) - vec3(0, m.sag * length(tip - root), 0);
        for i in 0..=n1 { let t = i * 1.0 / n1; let p = root * ((1.0 - t) * (1.0 - t)) + knee * (2.0 * t * (1.0 - t)) + tip * (t * t); let d = normalize(p - mid); let r = length(p - mid); let least = on_mass(m, d) * layer * lerp(0.92, 1.0, smoothstep(0.0, 0.3, t)); let k = 0.012; let x = clamp(0.5 + 0.5 * (r - least) / k, 0.0, 1.0); path.push(mid + d * (lerp(least, r, x) + k * x * (1.0 - x))); }
    } else {
        for i in 0..=n1 { let t = i * 1.0 / n1; let d = normalize(between(a, b, 1.0 - (1.0 - t) ** 1.30)); let r = on_mass(m, d) * lerp(0.84, layer, smoothstep(0.0, 0.30, t)); path.push(mid + d * lerp(r, far, clamp((t - 0.18) / 0.82, 0.0, 1.0) ** 1.10)); }
    }
    let n = 40; let rows = []; let colors = [];
    for i in 0..=n1 { let t = i * 1.0 / n1; let along = normalize(path[fmin(i + 1, n1).to_int()] - path[fmax(i - 1, 0).to_int()]); let high = cross(along, side); let w = wide * (0.42 + 0.44 * smoothstep(0.0, 0.40, t)) * (1.0 - clamp((t - 0.30) / 0.70, 0.0, 1.0) ** 1.35) + 0.0003; let row = [];
        for k in 0..n { let e = 2.0 * PI() * k / n; let c = cos(e); let q = sin(e); row.push(path[i] + side * (w * c) + high * (w * (if q > 0.0 { q ** 1.15 * thick } else { q * thick * 0.9 }) - 0.004 * smoothstep(0.25, 0.0, t)));
            // One light tone, one shade along an edge and on what hangs low; fine strands.
            let base = mix(mix(ink[0], ink[1], 0.55), ink[1], smoothstep(0.02, 0.30, t)); base = mix(base, ink[2], 0.85 * smoothstep(0.30, 0.62, t));
            // A hard band of shine across the lock, a shade along both edges, and the power of the fighter in the tip.
            let up = fmax(q, 0.0); let band = 0.46 + 0.05 * c; base = mix(base, ink[3], 0.70 * smoothstep(0.060, 0.030, abs(t - band)) * smoothstep(0.60, 0.80, up));
            base = mix(base, ink[4], smoothstep(0.62, 0.98, t)); base = mix(base, ink[0], 0.75 * smoothstep(0.78, 0.93, abs(c)) * smoothstep(1.0, 0.6, t) + 0.35 * smoothstep(0.02, -0.09, path[i].y) * smoothstep(0.93, 0.80, abs(c)));
            colors.push(shade(base, tone * (1.0 - 0.10 * (0.5 + 0.5 * cos(c * 9.0 + 1.0)) ** 2.0))); }
        rows.push(row); }
    o.rings(rows, "hair", #{ colors: colors });
}

// ---------- Skin that shows ----------
// The arms of the sheet are thicker than any body of `human`: biceps, triceps and forearm grow outward.
fn bare(o, h, keep) { let arm = on_arm(h); let from = arm.from; let way = arm.way;
    o.mesh(h.garment(keep, #{ gap: |p, region| { if !region.starts_with("arm") { return 0.0; } let t = dot(vec3(abs(p.x), p.y, p.z) - from, way); 0.011 * exp(-(((t - 0.30) / 0.13) ** 2.0)) + 0.006 * exp(-(((t - 0.62) / 0.12) ** 2.0)) + 0.006 * exp(-(((t - 0.08) / 0.10) ** 2.0)) }, thickness: 0, smooth: 4 }), "skin"); }
fn neck(o, h, at, low_y, wide) { let z = h.joint("neck_01").z; let up = at.y - 0.050;
    o.grid(linspace(0, 1, 10).map(|t| { let k = smoothstep(0.0, 0.8, t); let flare = wide * (1.0 - smoothstep(0.0, 0.35, t)) ** 2.0; linspace(0, 360, 41).map(|d| { let a = radians(d); vec3(sin(a) * (lerp(0.070, 0.062, k) + flare), lerp(low_y - 0.020, up, t), lerp(z + 0.004, at.z - 0.036, k) + cos(a) * (lerp(0.070, 0.065, k) + flare * 0.4)) }) }), "skin", #{ away: [0, low_y + 0.05, at.z - 0.03] });
}
// Fraction along the straightened arm, shoulder to wrist.
fn on_arm(h) { let sh = h.rest_joint("upperarm_l"); let hand = h.rest_joint("hand_l"); #{ from: sh, way: (hand - sh) / dot(hand - sh, hand - sh) } }
fn along(arm, p) { dot(vec3(abs(p.x), p.y, p.z) - arm.from, arm.way) }

// ---------- Baggy trousers: sewn, much wider and longer than the leg, gathered at the cuff ----------
const CUFF = 0.385;
fn side_name(s) { if s > 0 { "l" } else { "r" } }
fn trousers(o, h, mat, tint) {
    let t = sewing(h); let crotch = h.rest_cast([0, 0.4, 0.012], [0, 1, 0]).y; let waist = 0.970; let fork = crotch - 0.020; let split = 0.16;
    for s in [-1, 1] { let k = if s > 0 { "_l" } else { "_r" };
        for q in [["front", 1], ["back", -1]] {
            let leg = |u, y| { let b = if q[1] > 0 { lerp(-90, 90, u) } else { lerp(270, 90, u) }; let p = h.rest_leg(side_name(s), b, y); vec3(s * fmax(s * p.x, 0.004), p.y, p.z) };
            let f = |u, v| { if v > split { return leg.call(u, lerp(fork, global::CUFF, (v - split) / (1.0 - split))); }
                let y = lerp(waist, fork, v / split); let a = if q[1] > 0 { u * 90.0 } else { 180.0 - u * 90.0 }; let p = h.rest_trunk(s * a, fmax(y, crotch + 0.016)); lerp(vec3(p.x, y, p.z), leg.call(u, fork), smoothstep(crotch + 0.045, fork, y)) };
            t.panel(q[0] + k, f, #{ grid: [15, 45], ease: [1.02, 1.10], lift: 0.02, taut: 3, room: |u, v| 0.008 + 0.040 * smoothstep(0.30, 0.80, v) * smoothstep(1.0, 0.90, v) * (0.80 + 0.20 * smoothstep(0.0, 0.35, if q[1] > 0 { u } else { u })) });
            t.pin(q[0] + k + ".top", #{}); t.pin(q[0] + k + ".bottom", #{}); }
        t.sew("front" + k + ".right", "back" + k + ".right"); t.sew("front" + k + ".left", [split, 1], "back" + k + ".left", [split, 1]); }
    for q in ["front", "back"] { t.sew(q + "_l.left", [0, split], q + "_r.left", [0, split]); }
    let w = t.drape(#{ res: 0.015, sew: 50, settle: 80, bend: 0.55, gap: 0.010, friction: 0.5 });
    o.cloth(w, [], mat, #{ thickness: 0.003, color: |p, x, y, b| tint, lining: shade(tint, 0.92) }); w
}

// ---------- Limbs ----------
fn ring_on(h, s, bone, y_or_t) { if bone == "arm" { linspace(0, 360, 41).map(|a| h.skin_point(h.rest_arm(s, a, y_or_t))) } else { linspace(0, 360, 41).map(|a| h.skin_point(h.rest_leg(s, a, y_or_t))) } }
fn cord(o, h, s, bone, at, gap, r, mat, tint) { o.tube(ring_on(h, s, bone, at).map(|q| q.point + q.normal * gap), r, mat, #{ segs: 8, color: tint }); }
// A sleeve of hard or soft shell between two places on a limb. gap: its distance at both ends; tone darkens the faces between the edges.
fn shell(o, h, s, bone, from, to, gap, mat, tint) { let rows = []; let colors = []; let n = 26;
    for i in 0..=n { let t = i * 1.0 / n; let ring = ring_on(h, s, bone, lerp(from, to, t)); let k = 0; rows.push(ring.map(|q| q.point + q.normal * lerp(gap[0], gap[1], t))); for a in 0..=40 { colors.push(shade(tint, 0.90 + 0.22 * smoothstep(0.55, 1.0, abs(cos(radians(a * 18.0)))))); } }
    let c = rows[13][0]; c = (rows[13][0] + rows[13][20]) / 2.0; let ends = (rows[0][0] + rows[0][20]) / 2.0; o.grid(rows, mat, #{ away: c, colors: colors }); }
// Bandage: turns that overlap like roof tiles, each a little tilted.
fn wrap(o, h, s, bone, from, to, turns, gap, mat, tint) { shell(o, h, s, bone, from, to, [gap, gap], mat, shade(tint, 0.6));
    for i in 0..turns { let a0 = lerp(from, to, i * 1.0 / turns); let a1 = lerp(from, to, (i + 1.30) / turns); if i == turns - 1 { a1 = to; } let tilt = (a1 - a0) * 0.28 * (if i % 2 == 0 { 1.0 } else { -1.0 }); let rows = []; let tone = 0.92 + 0.10 * ((i * 5) % 3) / 2.0;
        for t in linspace(0, 1, 6) { rows.push(linspace(0, 360, 41).map(|a| { let q = h.skin_point(if bone == "arm" { h.rest_arm(s, a, lerp(a0, a1, t) + tilt * sin(radians(a + 40.0 * i))) } else { h.rest_leg(s, a, lerp(a0, a1, t) + tilt * sin(radians(a + 40.0 * i))) }); q.point + q.normal * (gap + 0.0045 * sin(PI() * (0.12 + 0.80 * t))) })); }
        o.sheet(rows, 0.002, mat, #{ away: (rows[2][0] + rows[2][20]) / 2.0, color: shade(tint, tone) }); }
}
// Boot foot: sections from the heel to the toe: z, half width, top. The sole, its welt and the toe cap are parts of their own.
const SOLE = [[-0.066, 0.018, 0.060], [-0.058, 0.033, 0.105], [-0.026, 0.040, 0.142], [0.010, 0.040, 0.132], [0.050, 0.041, 0.098], [0.090, 0.046, 0.074], [0.130, 0.045, 0.062], [0.166, 0.033, 0.050], [0.190, 0.012, 0.032]];
fn shoe(o, h, s, turn, look) {
    let part = object("shoe"); let pts = catmull_rom(global::SOLE.map(|r| vec3(r[0], r[1], r[2])), 4); let lift = |z| 0.018 * smoothstep(0.050, -0.020, z) + 0.010 * smoothstep(0.13, 0.20, z);
    let ring = |x, y0, y1, w, k| { let mid = (y0 + y1) / 2.0; let tall = (y1 - y0) / 2.0; linspace(0, 345, 24).map(|d| { let c = cos(radians(d)); let e = sin(radians(d)); let p = if e < 0.0 { 0.45 } else { k }; vec3(w * sign(c) * abs(c) ** p, mid + tall * sign(e) * abs(e) ** p, x) }) };
    let colors = []; part.rings(pts.map(|p| { for q in 0..24 { colors.push(shade(look.boot, if p.x > 0.118 { 0.62 } else { 1.0 })); } ring.call(p.x, 0.014 + lift.call(p.x), p.z, p.y, 0.90) }), "boot", #{ colors: colors });
    part.rings(pts.map(|p| ring.call(p.x * 1.03 + 0.001, if p.x < 0.005 { 0.0 } else { fmax(0.0, lift.call(p.x) - 0.004) }, 0.018 + lift.call(p.x), p.y + 0.005, 0.45)), "boot", #{ color: look.sole });
    for q in [-1, 1] { part.tube(pts.map(|p| vec3(q * (p.y + 0.0055), 0.020 + lift.call(p.x), p.x * 1.03)), 0.0024, look.trim, #{ segs: 6 }); }
    // Seam of the toe cap and a strap over the instep.
    let cap = linspace(-88, 88, 15).map(|e| vec3(0.0465 * sin(radians(e)), 0.020 + 0.047 * abs(cos(radians(e))) ** 0.9, 0.118)); part.tube(cap, 0.0020, look.trim, #{ segs: 5 });
    let arch = linspace(-80, 80, 15); part.strap(arch.map(|e| vec3(0.0435 * sin(radians(e)), 0.030 + 0.080 * abs(cos(radians(e))) ** 0.9, 0.050)), arch.map(|e| vec3(sin(radians(e)), cos(radians(e)), 0.35)), 0.024, 0.005, "boot", #{ color: look.sole });
    part.plate([[0, 0.018], [0.012, 0], [0, -0.018], [-0.012, 0]], 0.006, look.trim, #{ bevel: 0.0015, at: [0, 0.114, 0.056], rot: [-62, 0, 0] });
    let a = h.joint("foot_" + s); let k = if s == "l" { 1 } else { -1 }; o.add(part, #{ at: [a.x, 0, a.z], rot: [0, k * turn, 0], scale: 1.12 });
}
// Line of trim on a seam of the trousers.
fn pipe(o, w, edge, r, mat) { let e = w.edge(edge, 0.004); o.tube(smooth_path(e.points, 4), r, mat, #{ segs: 6 }); }
// Cut stone in a frame.
fn gem(o, at, normal, w, tall, frame, stone) { let g = object("gem"); g.plate([[0, tall], [w, 0], [0, -tall], [-w, 0]], 0.008, frame, #{ bevel: 0.002 }); g.plate([[0, tall * 0.62], [w * 0.62, 0], [0, -tall * 0.62], [-w * 0.62, 0]], 0.013, stone, #{ bevel: 0.002 }); o.add(g, #{ at: at, rot: facing([0, 1, 0], normal) }); }

// ---------- Waist ----------
// Cloth that stands off the hips as an ellipse. a: 0 front, 90 left. y: height.
fn around(h, a, y, out) { let r = radians(a); let t = clamp((1.03 - y) / 0.28, -0.2, 1.1); let c = h.joint("spine_01") + vec3(0, 0, 0.038); let w = lerp(0.148, 0.238, t) + out; let d = lerp(0.138, 0.200, smoothstep(0.0, 0.70, t)) + out; vec3(c.x + sin(r) * w, y + global::UP, c.z + 0.006 + cos(r) * d) }
// Sash of three folds around the waist.
fn sash(o, h, lo, hi, mat, tint, out) {
    for i in 0..3 { let y0 = lerp(lo, hi, i / 3.0) - 0.004; let y1 = lerp(lo, hi, (i + 1) / 3.0) + 0.004; let k = out + 0.004 * ((i * 2) % 3);
        o.sheet(linspace(0, 1, 7).map(|t| linspace(0, 360, 73).map(|a| around(h, a, 1.03, k + 0.008 * sin(PI() * t) + 0.0015 * sin(radians(a * 5.0 + 90.0 * i))) + vec3(0, lerp(y0, y1, t) - 1.03 + 0.005 * sin(radians(a * 2.0 + 100.0 * i)), 0))), 0.003, mat, #{ away: [0, (lo + hi) / 2.0, h.joint("spine_01").z], color: shade(tint, 0.92 + 0.08 * i) }); }
}
// Ribbon along a path; wide in the plane that faces the front.
fn ribbon(o, path, wide, mat, tint, fold) { let p = catmull_rom(path.map(|q| vec3(q)), 8); let n = p.len() - 1;
    let rows = []; for i in 0..=n { let t = i * 1.0 / n; let w = lerp(wide[0], wide[1], t); let d = normalize(p[fmin(i + 1, n).to_int()] - p[fmax(i - 1, 0).to_int()]); let side = normalize(cross(d, vec3(0, 0, 1))); rows.push(linspace(-1, 1, 9).map(|e| p[i] + side * (w * e) + vec3(0, if i == n { 0.030 * (e + 1.0) * 0.5 } else { 0.0 }, fold * sin(e * 4.0 + t * 5.0) * smoothstep(0.0, 0.5, t) + 0.004 * cos(e * 3.0)))); }
    o.sheet(rows, 0.003, mat, #{ along: [0, 0, 1], color: tint }); }
// Points on the front or back of the trunk, by x and y as drawn.
fn cast(h, x, y, side, lift) { let q = (); for k in 0..12 { try { q = h.skin_cast([x * (1.0 - 0.04 * k), y + global::UP, side], [0, 0, -side]); } catch { q = (); } if q != () { break; } } q.point + q.normal * lift }
fn band(o, h, center, normal, wide, gap, thick, mat) { let s = h.section(center, normal, 64); o.strap(s.points, s.normals, wide, thick, mat, #{ gap: gap, closed: true }); #{ points: s.points.map(|p| p), normals: s.normals } }
fn rim(o, h, center, normal, gap, r, mat) { let s = h.section(center, normal, 72); let p = []; for i in 0..72 { p.push(s.points[i] + s.normals[i] * gap); } p.push(p[0]); o.tube(p, r, mat, #{ segs: 8 }); }
// Chains that let the hair swing.
fn hair_chains(p) {
    let c = p.head; let k = p.big; let lock = |name, a, b, stiff| #{ name: name, from: "head", path: [0.25, 0.5, 0.75, 1.0].map(|t| c + lerp(vec3(a), vec3(b), t) * k), stiff: stiff, drag: 20, hang: 0.05, wind: 0.5 };
    #{ hair: [lock.call("crown", [0, 0.05, 0], [0.02, 0.22, -0.05], 2000), lock.call("back", [0, 0.02, -0.05], [0, 0.07, -0.18], 1900), lock.call("nape", [0, -0.02, -0.05], [0, -0.07, -0.12], 1900), lock.call("brow", [0, 0.05, 0.05], [0, -0.03, 0.11], 1800)] }
}
export const TRUNK = ["pelvis", "spine", "neck", "clavicle", "upperarm"];
export const LEGS = ["pelvis", "thigh", "calf", "foot", "ball"];
// Rows of bones around the hips for a skirt that ends at height low; the thighs push them away.
fn hem_chains(h, name, angles, low) { angles.map(|a| #{ name: name + "_" + a, from: "pelvis", path: [1.0, 0.92, 0.84, low].map(|y| around(h, a, y, 0.012)), stiff: 2000, drag: 45, hang: 0.30, wind: 0.5 }) }
