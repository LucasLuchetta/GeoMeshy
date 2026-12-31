// Smooth acting: few strong poses on continuous curves. Hips lead, then chest, arms and hands; feet are planted, step, run and fly without a cut.
import "battle" as b;

// Curve through keys [second, [numbers]]. firm: never passes a key (feet, paths); else it flows through and settles.
fn mo_track(keys, t, firm) {
    let n = keys.len(); if t <= keys[0][0] { return keys[0][1]; } if t >= keys[n - 1][0] { return keys[n - 1][1]; }
    let i = 0; while t >= keys[i + 1][0] { i += 1; }
    let h = 1.0 * (keys[i + 1][0] - keys[i][0]); let u = (t - keys[i][0]) / h; let a = keys[i][1]; let c = keys[i + 1][1]; let start = i == 0; let end = i == n - 2;
    let p = if start { a } else { keys[i - 1][1] }; let q = if end { c } else { keys[i + 2][1] }; let hp = if start { h } else { 1.0 * (keys[i][0] - keys[i - 1][0]) }; let hq = if end { h } else { 1.0 * (keys[i + 2][0] - keys[i + 1][0]) };
    let w1 = u * u * (3.0 - 2.0 * u); let w2 = h * u * (1.0 - u) * (1.0 - u); let w3 = h * u * u * (1.0 - u); let out = [];
    for k in 0..a.len() { let s = (c[k] - a[k]) / h; let r = (a[k] - p[k]) / hp; let v = (q[k] - c[k]) / hq; let ma = 0.0; let mb = 0.0;
        if firm { if r * s > 0.0 { ma = 2.0 * r * s / (r + s); } if v * s > 0.0 { mb = 2.0 * v * s / (v + s); } } else { if !start { ma = (r * h + s * hp) / (h + hp); } if !end { mb = (s * hq + v * h) / (h + hq); } }
        out.push(a[k] + (c[k] - a[k]) * w1 + ma * w2 - mb * w3); }
    out }
fn mo_num(keys, t, firm) { mo_track(keys.map(|k| [k[0], [k[1] * 1.0]]), t, firm)[0] }
// Arms as 26 numbers: upper, fore, fingers, palm, curl of the left, then of the right.
fn mo_flat(pose) { let p = if type_of(pose) == "array" { pose } else { b::ARM(pose) }; let l = []; for k in 0..10 { if k % 5 == 4 { l.push(p[k] * 1.0); } else { let v = normalize(b::V(p[k])); l.push(v.x); l.push(v.y); l.push(v.z); } } l }
fn mo_arms(keys) { keys.map(|k| [k[0], mo_flat(k[1])]) }
// A leap from second a to z, h meters high, as [second, height] keys.
fn mo_arc(a, z, h) { let l = []; for i in 0..9 { let k = i / 8.0; l.push([a + (z - a) * k, 4.0 * h * k * (1.0 - k)]); } l }
// Ankle of a runner at phase p (0 to 1): forward, height, pitch. On the ground it goes back as fast as he goes forward.
fn mo_stride(p) { mo_track([[-0.15, [0.50, 0.24, 0.0]], [0.0, [0.42, 0.0, -10.0]], [0.18, [-0.03, 0.0, 2.0]], [0.35, [-0.48, 0.04, 38.0]], [0.50, [-0.52, 0.36, 70.0]], [0.68, [0.05, 0.42, 45.0]], [0.85, [0.50, 0.24, 0.0]], [1.0, [0.42, 0.0, -10.0]], [1.18, [-0.03, 0.0, 2.0]]], p, false) }
// Planted foot: steps [from, to, place, lift]; the heel leaves first and lands first.
fn mo_foot(at, steps, t) { let z = at; let y = 0.0; let pitch = 0.0; for s in steps { let u = clamp((t - s[0]) / (s[1] - s[0]), 0.0, 1.0); let e = u * u * u * (u * (u * 6.0 - 15.0) + 10.0); if u > 0.0 && u < 1.0 { let w = sin(PI() * u) ** 2.0; y = s[3] * w; pitch = 26.0 * w * (1.0 - 1.5 * u); } z += (s[2] - z) * e; } [z, y, pitch] }

// One moment of a performance q: from (z at the start), side (1 looks left on the screen, -1 right), and curves in seconds:
// path (meters forward, of the hips), high, hip, tilt, bend, twist, arms, l and r (steps), air, legs, run.
fn mo_play(q, t) {
    let get = |name, at, firm| if name in q { mo_num(q[name], at, firm) } else { 0.0 };
    let side = q.side; let d = get.call("path", t, true); let high = get.call("high", t, true); let tilt = get.call("tilt", t, true); let hip = get.call("hip", t, false); let air = clamp(get.call("air", t, true), 0.0, 1.0); let go_ = clamp(get.call("run", t, true), 0.0, 1.0);
    let m = b::actor(t, q.from, if side > 0 { 0 } else { 180 }); m.wind = vec3(0.6, 0.5, 0.0); let breath = sin(t * 2.4 + q.from); let a = radians(tilt); let H = 1.04;
    let stride = 2.6; let ph = d / stride; ph = ph - floor(ph); let two = ph * 6.2832;
    // Turns around the hips.
    let fwd = d - H * sin(a); m.move.root = vec3(0, high + H * (1.0 - cos(a)), q.from + side * fwd); if "x" in q { m.move.root.x = get.call("x", t, true); } m.turn.root = [tilt, if side > 0 { 0.0 } else { 180.0 }, 0.0];
    hip += -0.005 * breath * (1.0 - air) + go_ * (0.035 * cos(2.0 * two + 0.6) - 0.03); m.move.pelvis = vec3(0, hip, 0);
    // The wave up the spine: each part a little later than the one below.
    let parts = [["pelvis", 0.22, 0.36, 0.0], ["spine_01", 0.26, 0.18, 0.025], ["spine_02", 0.28, 0.24, 0.05], ["spine_03", 0.24, 0.22, 0.075]];
    for p in parts { let bend = get.call("bend", t - p[3], false) + go_ * 26.0; let twist = get.call("twist", t - p[3], false); let sway = sin(two + 0.7) * go_ * (if p[0] == "pelvis" { -9.0 } else { 9.0 }); m.turn[p[0]] = vec3(bend * p[1] + 0.5 * breath, twist * p[2] + sway, 0); }
    let bend = get.call("bend", t - 0.03, false) + go_ * 26.0; let twist = get.call("twist", t - 0.03, false); let look = 1.0 - 0.75 * air * clamp(abs(tilt) / 60.0, 0.0, 1.0);
    m.turn.neck_01 = vec3(-0.34 * bend * look, -0.38 * twist * look, 0); m.turn.head = vec3(-0.42 * bend * look - 0.4 * breath, -0.44 * twist * look, 0);
    // Arms: shoulder, elbow, hand, one after the other.
    let u = mo_track(q.arms, t - 0.02, false); let f = mo_track(q.arms, t - 0.05, false); let h = mo_track(q.arms, t - 0.08, false); let s = sin(two + 0.7);
    let dir = |l, i| vec3(l[i], l[i + 1], l[i + 2]);
    for e in [["l", 0, 1.0], ["r", 13, -1.0]] { let i = e[1]; let x = e[2]; let sw = s * x; let w = go_;
        m.aim["upperarm_" + e[0]] = lerp(dir.call(u, i), normalize(vec3(0.32 * x, -0.75, -0.12 - 0.60 * sw)), w); m.aim["lowerarm_" + e[0]] = lerp(dir.call(f, i + 3), normalize(vec3(-0.12 * x, 0.12 - 0.40 * sw, 0.85)), w);
        let hand = #{ fingers: lerp(dir.call(h, i + 6), vec3(-0.1 * x, 0.2 - 0.3 * sw, 0.95), w), palm: lerp(dir.call(h, i + 9), vec3(-x, 0, 0), w), curl: clamp(lerp(h[i + 12], 1.0, w), 0.0, 1.0) }; if x > 0.0 { m.hand_l = hand; } else { m.hand_r = hand; } }
    // Feet: on the ground, running, in the air; weights carry one into the other.
    let fly = if "legs" in q { mo_track(q.legs, t, false) } else { [0.0, 0.0, 0.0, 0.0, 0.0, 0.0] };
    for e in [["l", 0.27, 0.0, -0.04, 10.0, 0], ["r", -0.25, 0.5, 0.02, -42.0, 3]] { let g = mo_foot(e[1], if e[0] in q { q[e[0]] } else { [] }, t); let at = vec3(e[3], g[1], g[0] - d); let pitch = g[2]; let r = mo_stride((ph + e[2]) % 1.0);
        at = lerp(at, vec3(0, r[1], r[0]), go_); pitch = lerp(pitch, r[2], go_); let k = e[5]; at = lerp(at, vec3(0, fly[k], fly[k + 1]), air); pitch = lerp(pitch, fly[k + 2], air);
        let foot = #{ at: at, pitch: pitch, yaw: e[4] * (1.0 - fmax(go_, air)) }; if k == 0 { m.foot_l = foot; } else { m.foot_r = foot; } }
    m }

// Knocked down at second at: thrown back by way, high meters up, lands on the hips, slides and rests. Adds its keys to q.
fn mo_fall(q, at, way, high) {
    let d = mo_num(q.path, at, true); let add = |l, extra| l.filter(|k| k[0] <= at) + extra;
    q.path = add.call(q.path, [[at + 0.02, d], [at + 0.38, d - way * 0.62], [at + 0.66, d - way * 0.90], [at + 1.05, d - way]]);
    q.high = [[at, 0.0], [at + 0.10, high * 0.55], [at + 0.24, high], [at + 0.40, high * 0.45 - 0.13], [at + 0.60, -0.89], [at + 0.70, -0.84], [at + 0.84, -0.90], [at + 1.2, -0.90]];
    q.tilt = [[at, 0.0], [at + 0.24, -32.0], [at + 0.44, -68.0], [at + 0.64, -90.0], [at + 1.0, -90.0]]; q.air = [[at, 0.0], [at + 0.16, 1.0]];
    q.legs = [[at, [0.0, 0.27, 0.0, 0.0, -0.25, 0.0]], [at + 0.22, [0.10, 0.50, -5.0, 0.04, 0.22, 20.0]], [at + 0.48, [0.24, 0.52, 10.0, 0.16, 0.38, 20.0]], [at + 0.78, [0.10, 0.12, 24.0, 0.28, 0.10, 10.0]], [at + 1.15, [0.02, -0.02, 26.0, 0.30, -0.04, 4.0]]];
    q.bend = add.call(q.bend, [[at + 0.12, 34.0], [at + 0.42, 26.0], [at + 0.72, 4.0], [at + 1.1, 0.0]]); q.twist = add.call(q.twist, [[at + 0.35, 0.0], [at + 1.0, 4.0]]); q.hip = add.call(q.hip, [[at + 0.3, 0.0], [at + 1.0, 0.0]]);
    q.arms = add.call(q.arms, mo_arms([[at + 0.18, [[0.50, 0.05, 0.85], [0.25, 0.20, 0.95], [0.2, 0.0, 1.0], [-0.4, -0.8, 0.2], 0.3, [-0.50, 0.05, 0.85], [-0.25, 0.20, 0.95], [-0.2, 0.0, 1.0], [0.4, -0.8, 0.2], 0.3]], [at + 0.48, [[0.75, 0.35, 0.55], [0.55, 0.60, 0.55], [0.4, 0.7, 0.5], [-0.3, -0.4, 0.8], 0.3, [-0.80, 0.25, 0.50], [-0.60, 0.50, 0.55], [-0.4, 0.7, 0.5], [0.3, -0.4, 0.8], 0.3]], [at + 0.86, [[0.90, -0.25, -0.05], [0.80, 0.45, 0.05], [0.7, 0.7, 0.0], [0.1, -0.1, 1.0], 0.35, [-0.95, -0.10, -0.05], [-0.75, -0.60, 0.05], [-0.6, -0.8, 0.0], [-0.1, -0.1, 1.0], 0.35]]]));
    q }
