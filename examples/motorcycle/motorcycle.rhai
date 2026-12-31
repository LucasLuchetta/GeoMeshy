// Cyberpunk motorcycle with hubless wheels: spline body panels, exposed V-twin, real controls. 2.3 m long, +Z front.
// Picture: geomeshy photo examples/motorcycle/motorcycle.rhai -o out/motorcycle.png --light studio --yaw 52 --pitch -9 --exposure 1.4 --size 1600x1200 --samples 64
// Nodes: body, engine, chassis, front_end (steers around its pivot), wheel_front and wheel_rear (spin around local X).
const TITLE = "Motorcycle";
const MATERIALS = #{
    paint:    #{ color: 0x86090f, metallic: 0.55, roughness: 0.17 },
    graphite: #{ color: 0x484b52, metallic: 0.55, roughness: 0.36 },
    black:    #{ color: 0x0d0e10, metallic: 0.2, roughness: 0.45 },
    carbon:   #{ color: 0x1c1e20, roughness: 0.25 },
    alloy:    #{ color: 0xa2a6ac, metallic: 0.95, roughness: 0.28 },
    cast:     #{ color: 0x70747a, metallic: 0.7, roughness: 0.45 },
    disc:     #{ color: 0xb4b7bb, metallic: 0.75, roughness: 0.38 },
    pipe:     #{ color: 0xffffff, metallic: 0.95, roughness: 0.24 },
    bronze:   #{ color: 0x8a6238, metallic: 0.95, roughness: 0.24 },
    rubber:   #{ color: 0x131314, roughness: 0.72 },
    seat:     #{ color: 0x1a1a1c, roughness: 0.5 },
    seam:     #{ color: 0x9a1a1c, roughness: 0.7 },
    glass:    #{ color: 0x06070a, roughness: 0.08 },
    screen:   #{ color: 0x3a4048, roughness: 0.03, clear: 0.95 },
    decal:    #{ color: 0xc9c6bf, roughness: 0.4 },
    white_led: #{ color: 0xdce8ff, glow: 0.8 },
    red_led:  #{ color: 0xff1a14, glow: 0.7 },
};
const TEXTURES = #{
    "body/carbon": #{ material: "carbon-fiber", scale: 0.8 },
    "chassis/carbon": #{ material: "carbon-fiber", scale: 0.8 },
    "front_end/carbon": #{ material: "carbon-fiber", scale: 0.8 },
    "body/seat": #{ material: "black-leather", scale: 0.45 },
    "engine/cast": #{ material: "titanium", scale: 0.4, tint: 0xd8dade },
    "engine/alloy": #{ material: "brushed-steel", scale: 0.4 },
};
const FRONT = [0.0, 0.345, 0.83];
const REAR = [0.0, 0.36, -0.76];
const STEER = [0.0, 0.80, 0.63];   // Pivot of the front end; the axis leans back 24 degrees.

// ---------------------------------------------------------------- spline skins

// Cubic B-spline through the first and last item; works on numbers and points.
fn curve(list, t) {
    let n = list.len();
    if n == 1 { return list[0]; }
    let x = t * (n - 1); let k = max(0, min(x.floor().to_int(), n - 2)); t = x - k;
    let b = list[k]; let c = list[k + 1];
    let a = if k > 0 { list[k - 1] } else { b * 2.0 - c };
    let d = if k + 2 < n { list[k + 2] } else { c * 2.0 - b };
    let s = 1.0 - t; let t2 = t * t; let t3 = t2 * t;
    a * (s * s * s / 6.0) + b * ((3.0 * t3 - 6.0 * t2 + 4.0) / 6.0) + c * ((3.0 * t2 + 3.0 * t + 1.0 - 3.0 * t3) / 6.0) + d * (t3 / 6.0)
}
fn on(net, u, v) {
    let n = net.len(); let k = max(0, min((u * (n - 1)).floor().to_int(), n - 2));
    let line = [];
    for i in 0..n { line.push(if i < k - 1 || i > k + 2 { net[i][0] } else { curve(net[i], v) }); }
    curve(line, u)
}
fn normal(net, u, v) {
    let e = 0.004;
    let du = on(net, min(u + e, 1.0), v) - on(net, max(u - e, 0.0), v); let dv = on(net, u, min(v + e, 1.0)) - on(net, u, max(v - e, 0.0));
    du.cross(dv).normalize()
}
// Control net from half sections [z, [x, y], ...], center first; the other half is mirrored.
fn net(rows) {
    let out = [];
    for r in rows {
        let line = []; let n = r.len() - 1;
        for i in 1..=n { let p = r[n + 1 - i]; if p[0] > 0.0 { line.push(vec3(-p[0], p[1], r[0])); } }
        for i in 1..=n { let p = r[i]; line.push(vec3(p[0], p[1], r[0])); }
        out.push(line);
    }
    out
}
fn flank(rows, s) { rows.map(|r| r.map(|p| vec3(p[0] * s, p[1], p[2]))) }
fn points(list) { list.map(|p| vec3(p)) }

// Body panel: the part u0..u1, lo..hi of a spline surface, with a rolled edge all around.
// lo and hi are lists of v along the panel, so its long edges can be curves. opt: nu, nv, edge, thick, lift, out.
fn skin(o, surface, u0, u1, lo, hi, mat, opt) {
    let nu = opt.nu ?? 28; let nv = opt.nv ?? 14; let r = opt.edge ?? 0.003; let thick = opt.thick ?? 0.007; let lift = opt.lift ?? 0.0; let puff = opt.puff ?? 0.0;
    let p = [];
    for i in 0..=nu { let t = i * 1.0 / nu; let a = curve(lo, t); let b = curve(hi, t); let u = u0 + (u1 - u0) * t; let line = [];
        for j in 0..=nv { line.push(on(surface, u, a + (b - a) * j / nv)); } p.push(line); }
    let mid = p[nu / 2][nv / 2]; let out = vec3(opt.out ?? [0.0, 0.5, 0.0]);
    let side = (p[nu / 2 + 1][nv / 2] - p[nu / 2 - 1][nv / 2]).cross(p[nu / 2][nv / 2 + 1] - p[nu / 2][nv / 2 - 1]);
    let sign = if side.dot(mid - out) > 0.0 { 1.0 } else { -1.0 };
    // Steps outward and downward of the rolled edge; the last one is the wall.
    let roll = [[0.0, 0.0], [0.38, 0.076], [0.71, 0.29], [0.92, 0.62], [1.0, 1.0]].map(|q| [q[0] * r, q[1] * r]); roll.push([r, r + thick]);
    let steps = |n| { let l = []; for k in 0..5 { l.push([0, -1.0, 5 - k]); } for k in 0..=n { l.push([k, 0.0, 0]); } for k in 1..=5 { l.push([n, 1.0, k]); } l };
    let us = steps.call(nu); let vs = steps.call(nv); let verts = []; let faces = []; let w = vs.len();
    for a in us { let i = a[0]; for b in vs { let j = b[0];
        let tu = (p[min(i + 1, nu)][j] - p[max(i - 1, 0)][j]).normalize(); let tv = (p[i][min(j + 1, nv)] - p[i][max(j - 1, 0)]).normalize();
        let n = tu.cross(tv).normalize() * sign; let x = roll[a[2]]; let y = roll[b[2]];
        let h = lift - max(x[1], y[1]);
        if puff > 0.0 { h += puff * (1.0 - (2.0 * i / nu - 1.0) ** 4) * (1.0 - (2.0 * j / nv - 1.0) ** 6); }
        verts.push(p[i][j] + tu * (a[1] * x[0]) + tv * (b[1] * y[0]) + n * h); } }
    for i in 0..us.len() - 1 { for j in 0..w - 1 { let a = i * w + j; let b = a + w;
        if sign > 0.0 { faces.push([a, b, b + 1]); faces.push([a, b + 1, a + 1]); } else { faces.push([a, b + 1, b]); faces.push([a, a + 1, b + 1]); } } }
    // A pane of glass needs its inner face too.
    if opt.closed ?? false { let m = verts.len(); let back = [];
        for a in us { let i = a[0]; for b in vs { let j = b[0]; let tu = (p[min(i + 1, nu)][j] - p[max(i - 1, 0)][j]).normalize(); let tv = (p[i][min(j + 1, nv)] - p[i][max(j - 1, 0)]).normalize();
            back.push(p[i][j] + tu * (a[1] * roll[a[2]][0]) + tv * (b[1] * roll[b[2]][0]) - tu.cross(tv).normalize() * (sign * (r + thick))); } }
        verts += back; for f in faces + [] { faces.push([f[0] + m, f[2] + m, f[1] + m]); } }
    o.raw(verts, faces, mat);
}
// The same panel on the left and on the right of a mirrored net.
fn pair(o, surface, u0, u1, lo, hi, mat, opt) {
    skin(o, surface, u0, u1, lo, hi, mat, opt);
    skin(o, surface, u0, u1, hi.map(|v| 1.0 - v), lo.map(|v| 1.0 - v), mat, opt);
}

// Chipped paint along a line of constant v: small bright slivers of bare metal.
fn chips(o, surface, v, spread, count) {
    for i in 0..count { let u = random(0.04, 0.95); let w = v + random(-1.0, 1.0) ** 3 * spread; let ring = []; let n = normal(surface, u, w); if n.x * on(surface, u, w).x < 0.0 { n = n * -1.0; }
        let c = on(surface, u, w); let a = (on(surface, min(u + 0.01, 1.0), w) - c).normalize(); let b = n.cross(a); let len = random(0.0008, 0.0035); let mid = [];
        for k in 0..=7 { let t = k / 7.0 * 2.0 * PI(); let q = if k == 7 { ring[0] } else { c + n * 0.0005 + a * (cos(t) * len * random(0.6, 1.2)) + b * (sin(t) * random(0.0004, 0.0010)) }; ring.push(q); mid.push(c + n * 0.0005); }
        o.grid([ring, mid], "decal", #{ along: n, color: [0.50, 0.48, 0.46] }); }
}

// ---------------------------------------------------------------- hardware

fn ease(list, n) { let pts = points(list); let out = []; for i in 0..=n { out.push(curve(pts, i * 1.0 / n)); } out }
fn cable(o, list, r, mat) { o.tube(ease(list, list.len() * 7), r, mat, #{ segs: 10 }); }
fn turned(o, profile, mat, at, s) { o.lathe(profile, mat, #{ segs: 48, at: at, rot: [0, 0, -90.0 * s] }); }
fn aim(dir) { let d = vec3(dir).normalize(); facing(d, if abs(d.z) > 0.9 { vec3(0, 1, 0) } else { vec3(0, 0, 1) }) }
// Socket head bolt on a washer.
fn bolt(o, at, dir, r) {
    let turn = aim(dir);
    o.lathe([[r * 1.45, 0], [r * 1.45, r * 0.22], [r * 1.35, r * 0.3], [r, r * 0.3], [r, r * 1.0], [r * 0.86, r * 1.16], [r * 0.55, r * 1.16], [r * 0.5, r * 0.5], [0, r * 0.5]], "alloy", #{ segs: 14, at: at, rot: turn });
}
fn ring_bolts(o, c, radius, x, s, n, r, start) { for i in 0..n { let t = radians(start + i * 360.0 / n); bolt(o, vec3(c) + vec3(s * x, sin(t) * radius, cos(t) * radius), [s, 0, 0], r); } }
fn round_box(w, h, r) { let l = []; for q in [[1, 1, 0], [-1, 1, 90], [-1, -1, 180], [1, -1, 270]] { for i in 0..=5 { let t = radians(q[2] + i * 18.0); l.push([q[0] * (w / 2 - r) + cos(t) * r, q[1] * (h / 2 - r) + sin(t) * r]); } } l }
// Flat part cut from an outline of [z, y] points, standing across X.
fn side_plate(o, outline, x, depth, mat, bevel) { o.plate(outline.map(|p| [-p[0], p[1]]), depth, mat, #{ bevel: bevel, at: [x, 0, 0], rot: [0, 90, 0] }); }
fn arc(c, r0, r1, a0, a1) { let l = []; c = vec3(c); let n = 40; for i in 0..=n { let t = radians(a0 + (a1 - a0) * i / n); l.push([c.z + cos(t) * r1, c.y + sin(t) * r1]); } for i in 0..=n { let t = radians(a1 + (a0 - a1) * i / n); l.push([c.z + cos(t) * r0, c.y + sin(t) * r0]); } l }
fn hose_clamp(o, at, dir, r) { o.lathe([[r, -0.005], [r + 0.0025, -0.005], [r + 0.0025, 0.005], [r, 0.005]], "alloy", #{ segs: 24, at: at, rot: aim(dir) }); }
fn damper(o, low, high, r, coils, mat) {
    let a = vec3(low); let b = vec3(high); let d = (b - a).normalize(); let len = (b - a).length(); let x = d.cross(vec3(1, 0.1, 0)).normalize(); let y = d.cross(x);
    o.tube([a, a + d * (len * 0.55)], r * 0.62, "graphite", #{ segs: 24 }); o.tube([a, b], r * 0.30, "alloy", #{ segs: 18 });
    for q in [[0.16, 0], [0.90, 1]] { let c = a + d * (len * q[0]); o.lathe([[r * 0.6, -0.007], [r * 1.18, -0.007], [r * 1.25, -0.004], [r * 1.25, 0.004], [r * 1.18, 0.007], [r * 0.3, 0.007]], "alloy", #{ segs: 32, at: c, rot: aim(d) }); }
    let coil = []; let n = coils * 18; for i in 0..=n { let t = i * 1.0 / n; let g = radians(i * 20.0); coil.push(a + d * (len * (0.19 + 0.685 * t)) + x * (cos(g) * r) + y * (sin(g) * r)); }
    o.tube(coil, r * 0.17, mat, #{ segs: 9 });
    for p in [a, b] { o.lathe([[0.007, -0.016], [0.017, -0.016], [0.019, -0.013], [0.019, 0.013], [0.017, 0.016], [0.007, 0.016]], "graphite", #{ segs: 24, at: p, rot: [0, 0, 90] }); bolt(o, p + vec3(if a.x > 0 { 0.016 } else { -0.016 }, 0, 0), [if a.x > 0 { 1 } else { -1 }, 0, 0], 0.007); }
}

// Stroke letters, 4 wide and 6 high, drawn as ribbons on any surface: place(x, y) gives [point, normal].
const FONT = #{
    G: [[[4, 6], [0, 6], [0, 0], [4, 0], [4, 3], [2, 3]]], E: [[[4, 6], [0, 6], [0, 0], [4, 0]], [[0, 3], [3, 3]]], O: [[[0, 0], [0, 6], [4, 6], [4, 0], [-0.4, 0]]],
    M: [[[0, 0], [0, 6], [2, 3], [4, 6], [4, 0]]], S: [[[4, 6], [0, 6], [0, 3], [4, 3], [4, 0], [0, 0]]], H: [[[0, 0], [0, 6]], [[4, 0], [4, 6]], [[0, 3], [4, 3]]],
    Y: [[[0, 6], [2, 3], [4, 6]], [[2, 3], [2, 0]]], "0": [[[0, 0], [0, 6], [4, 6], [4, 0], [-0.4, 0]]], "7": [[[0, 6], [4, 6], [1.4, 0]]], "-": [[[0.5, 3], [3.5, 3]]],
};
fn write(o, text, weight, mat, place) {
    let x = 0.0;
    for c in text.split("") { if c == "" || c == " " { x += 3.0; continue; }
        for line in global::FONT[c] { for i in 0..line.len() - 1 { let a = line[i]; let b = line[i + 1]; let dx = (b[0] - a[0]) * 1.0; let dy = (b[1] - a[1]) * 1.0; let l = sqrt(dx * dx + dy * dy); let ex = dx / l * weight * 0.5; let ey = dy / l * weight * 0.5;
            let top = []; let low = []; let away = vec3(0, 0, 0);
            for k in 0..=4 { let t = k / 4.0; let px = x + a[0] - ex + (dx + 2.0 * ex) * t; let py = a[1] - ey + (dy + 2.0 * ey) * t;
                let p = place.call(px - ey, py + ex); let q = place.call(px + ey, py - ex); top.push(p[0]); low.push(q[0]); away = p[1]; }
            o.grid([top, low], mat, #{ along: away }); } }
        x += 5.6; }
}

// ---------------------------------------------------------------- wheels

// Tire with grooves cut along the grid lines, rim, drilled brake ring. Spins around X, centered on its pivot.
fn wheel(name, r, w, pitches, axle) {
    let o = object(name); let bead = r - 0.088; let rows = []; let nv = 44;
    for k in 0..pitches { for q in [[0.0, 0.0], [0.025, 1.0], [0.13, 1.0], [0.155, 0.0], [0.42, 0.0], [0.62, 0.0], [0.80, 0.0]] {
        let line = [];
        for j in 0..=nv { let v = j * 2.0 / nv - 1.0; let a = v * 1.80; let e = abs(v);
            // Round crown, soft shoulder, sidewall that turns in to the bead.
            let x = w * sin(a) * (1.0 + 0.0 * e); let y = r - (r - bead) * (1.0 - cos(a)) * 0.82 / (1.0 - cos(1.8)) * (1.0 + 0.22 * smoothstep(0.7, 1.0, e));
            let long = k % 2 == 0; let deep = if long { smoothstep(0.10, 0.15, e) * (1.0 - smoothstep(0.56, 0.62, e)) } else { smoothstep(0.24, 0.29, e) * (1.0 - smoothstep(0.50, 0.55, e)) };
            y -= 0.0055 * deep * q[1];
            let t = (k + q[0] + 1.5 * e ** 1.4) / pitches * 2.0 * PI(); line.push(vec3(x, y * cos(t), y * sin(t))); }
        rows.push(line); } }
    rows.push(rows[0]); o.grid(rows, "rubber", #{ away: [0, 0, 0] });
    let edge = w * 0.93;
    for s in [-1, 1] {
        for h in [0.012, 0.030, 0.034] { o.lathe([[bead + h, edge * 0.98 - 0.004], [bead + h + 0.0008, edge + 0.0045 - h * 0.05], [bead + h + 0.0022, edge + 0.0045 - h * 0.05], [bead + h + 0.003, edge * 0.98 - 0.004]], "rubber", #{ segs: 120, rot: [0, 0, -90 * s] }); }
        // Rim lip, web and the thin red pin line.
        o.lathe([[bead - 0.002, edge - 0.012], [bead + 0.007, edge - 0.002], [bead + 0.006, edge + 0.004], [bead + 0.001, edge + 0.005], [bead - 0.004, edge], [bead - 0.010, edge - 0.014], [bead - 0.028, edge - 0.020], [bead - 0.034, edge - 0.024], [bead - 0.034, 0.0]], "graphite", #{ segs: 120, rot: [0, 0, -90 * s] });
        o.lathe([[bead - 0.0035, edge + 0.0005], [bead - 0.0025, edge + 0.0025], [bead - 0.0008, edge + 0.0048], [bead + 0.0008, edge + 0.0058], [bead + 0.0012, edge + 0.0045]], "paint", #{ segs: 120, rot: [0, 0, -90 * s] });
        for i in 0..18 { let t = radians(i * 20.0); bolt(o, [s * (edge - 0.018), sin(t) * (bead - 0.019), cos(t) * (bead - 0.019)], [s, 0, 0], 0.0042); }
        // Brake ring with a waved inner edge; the holes are dark bores.
        let d0 = bead - 0.074; let d1 = bead - 0.024; let x = edge - 0.008; let ins = []; let tops = [];
        for i in 0..=144 { let t = i / 144.0 * 2.0 * PI(); let d = vec3(0, sin(t), cos(t)); let c = d0 + 0.0022 * sin(t * 12.0); ins.push([d * (c + 0.001) + vec3(s * (x - 0.0045), 0, 0), d * c + vec3(s * (x - 0.004), 0, 0), d * c + vec3(s * (x - 0.0005), 0, 0), d * (c + 0.0006) + vec3(s * x, 0, 0), d * d1 + vec3(s * x, 0, 0), d * (d1 + 0.0006) + vec3(s * (x - 0.0005), 0, 0), d * (d1 + 0.0006) + vec3(s * (x - 0.006), 0, 0)]); }
        o.grid(ins, "disc", #{ along: [s, 0, 0] });
        for i in 0..36 { for k in 0..3 { let t = radians(i * 10.0 + k * 3.2); let c = d0 + 0.012 + k * 0.0125; o.lathe([[0.0031, 0], [0, 0.0001]], "black", #{ segs: 10, at: [s * (x + 0.0003), sin(t) * c, cos(t) * c], rot: [0, 0, -90 * s] }); } }
        // Raised name on the sidewall.
        for turn in [0.0, 240.0] { let rr = r - 0.046; let put = |a, b| { let t = radians(turn + 340.0) - (a * 0.0036 / rr) * 1.0; let c = rr + b * 0.0026; [vec3(s * (w * 0.995 - (b - 3.0) * 0.00055 - 0.0002) , sin(t) * c, cos(t) * c * s * -1.0), vec3(s, 0, 0)] }; write(o, "GEOMESHY", 0.62, "cast", put); }
    }
    o.finish(#{ ao: 0.35, ao_distance: 0.05, sharp_angle: 32 }); o.place(axle)
}

// The fixed ring inside a hubless wheel, with the crescent that holds it on both sides.
fn stator(o, c, bead, half, a0, a1) {
    let r = bead - 0.078; let w = half * 0.93 - 0.004;
    o.lathe([[r, -w], [r, w], [r - 0.003, w + 0.003], [r - 0.012, w + 0.003], [r - 0.015, w], [r - 0.017, w * 0.6], [r - 0.017, w * -0.6], [r - 0.015, -w], [r - 0.012, -w - 0.003], [r - 0.003, -w - 0.003], [r, -w]], "graphite", #{ segs: 120, at: c, rot: [0, 0, 90] });
    for s in [-1, 1] {
        o.lathe([[r - 0.0085, w + 0.0032], [r - 0.0080, w + 0.0042], [r - 0.0062, w + 0.0042], [r - 0.0057, w + 0.0032]], "white_led", #{ segs: 120, at: c, rot: [0, 0, -90 * s] });
        side_plate(o, arc(c, r - 0.030, r + 0.003, a0, a1), s * (w + 0.010), 0.016, "graphite", 0.003);
        let n = ((a1 - a0) / 14.0).to_int(); for i in 0..=n { let t = radians(a0 + 5.0 + (a1 - a0 - 10.0) * i / n); bolt(o, vec3(c) + vec3(s * (w + 0.018), sin(t) * (r - 0.014), cos(t) * (r - 0.014)), [s, 0, 0], 0.0048); }
    }
    // Rollers between the ring and the rim.
    for i in 0..24 { let t = radians(i * 15.0); let p = vec3(c) + vec3(0, sin(t), cos(t)) * (r + 0.018); o.lathe([[0, -w * 0.7], [0.013, -w * 0.7], [0.015, -w * 0.64], [0.015, w * 0.64], [0.013, w * 0.7], [0, w * 0.7]], "alloy", #{ segs: 18, at: p, rot: [0, 0, 90] }); }
}
fn caliper(o, c, radius, x, s, angle) {
    let t = radians(angle); let k = object("caliper");
    let out = [[-0.055, -0.022], [-0.040, -0.034], [0.040, -0.034], [0.055, -0.022], [0.050, 0.020], [0.034, 0.030], [-0.034, 0.030], [-0.050, 0.020]];
    k.plate(out, 0.026, "paint", #{ bevel: 0.005 });
    for px in [-0.024, 0.024] { k.lathe([[0.015, 0.013], [0.015, 0.0155], [0.0135, 0.017], [0.011, 0.017], [0.010, 0.0150], [0, 0.0150]], "alloy", #{ segs: 28, at: [px, -0.003, 0], rot: [90, 0, 0] }); }
    for px in [-0.044, 0.044] { bolt(k, [px, 0.006, 0.013], [0, 0, 1], 0.0045); }
    k.box([0, 0.019, 0.0135], [0.040, 0.004, 0.002], "decal", #{ bevel: 0.0005 });
    let m = object("t"); m.add(k, #{ rot: [0, 90.0 * s, 0] });
    o.add(m, #{ at: vec3(c) + vec3(s * x, sin(t) * radius, cos(t) * radius), rot: [-(angle - 90.0), 0, 0] });
}

// ---------------------------------------------------------------- body

fn body() {
    let o = object("body");
    // Tank: one continuous surface from the headstock to the seat, cut into a spine, two shoulders and two knee panels.
    let tank = net([
        [0.555, [0, 0.905], [0.040, 0.903], [0.075, 0.885], [0.098, 0.845], [0.090, 0.785]],
        [0.440, [0, 0.950], [0.070, 0.946], [0.132, 0.918], [0.172, 0.850], [0.150, 0.765]],
        [0.280, [0, 0.978], [0.092, 0.972], [0.172, 0.935], [0.215, 0.850], [0.178, 0.745]],
        [0.110, [0, 0.962], [0.088, 0.954], [0.158, 0.912], [0.188, 0.828], [0.158, 0.720]],
        [-0.050, [0, 0.890], [0.066, 0.882], [0.112, 0.845], [0.128, 0.775], [0.112, 0.690]],
        [-0.200, [0, 0.790], [0.045, 0.783], [0.075, 0.758], [0.085, 0.715], [0.078, 0.660]]]);
    let fine = #{ nu: 44, nv: 18 };
    skin(o, tank, 0.0, 1.0, [0.385, 0.36, 0.375, 0.39, 0.40], [0.615, 0.64, 0.625, 0.61, 0.60], "graphite", fine);
    pair(o, tank, 0.0, 1.0, [0.632, 0.657, 0.642, 0.627, 0.617], [0.80, 0.85, 0.90, 0.86, 0.80], "paint", fine);
    pair(o, tank, 0.02, 0.98, [0.818, 0.868, 0.918, 0.878, 0.818], [1.0], "graphite", #{ nu: 44, nv: 10 });
    // Pin stripes, name and number.
    pair(o, tank, 0.06, 0.95, [0.655, 0.68, 0.665, 0.65, 0.64], [0.660, 0.686, 0.671, 0.655, 0.644], "decal", #{ nu: 44, nv: 1, edge: 0.0002, thick: 0.0, lift: 0.0006 });
    for s in [1, -1] {
        let put = |a, b| { let u = if s > 0 { 0.33 + a * 0.0062 } else { 0.33 + 43.0 * 0.0062 - a * 0.0062 }; let v = 0.775 - (b - 3.0) * 0.0062; if s < 0 { v = 1.0 - v; } let q = v; let n = normal(tank, u, q); if n.x * s < 0 { n = n * -1.0; } [on(tank, u, q) + n * 0.0008, n] };
        write(o, "GEOMESHY", 0.85, "decal", put);
    }
    for s in [1, -1] { let put = |a, b| { let u = if s > 0 { 0.74 + a * 0.0024 } else { 0.74 + 26.0 * 0.0024 - a * 0.0024 }; let q = 0.900 - (b - 3.0) * 0.0026; if s < 0 { q = 1.0 - q; } let n = normal(tank, u, q); if n.x * s < 0 { n = n * -1.0; } [on(tank, u, q) + n * 0.0008, n] }; write(o, "GM-07", 0.85, "decal", put); }
    for v in [0.845, 0.155] { chips(o, tank, v, 0.05, 26); } for v in [0.66, 0.34] { chips(o, tank, v, 0.02, 14); }
    // Filler cap.
    let cap = on(tank, 0.40, 0.5); let up = normal(tank, 0.40, 0.5); if up.y < 0 { up = up * -1.0; } let turn = facing(up, vec3(0, 0, 1));
    o.lathe([[0.043, -0.004], [0.043, 0.003], [0.040, 0.005], [0.034, 0.005], [0.033, 0.003], [0.030, 0.003], [0.029, 0.007], [0.026, 0.009], [0, 0.0095]], "alloy", #{ segs: 56, at: cap, rot: turn });
    for i in 0..8 { let t = radians(i * 45.0 + 20.0); bolt(o, cap + turn * vec3(sin(t) * 0.037, 0.005, cos(t) * 0.037), up, 0.0024); }
    o.box(cap + up * 0.0105, [0.008, 0.003, 0.030], "black", #{ bevel: 0.001, rot: turn });

    // Tail: rises behind the seat and ends in a thin blade over the light.
    let tail = net([
        [-0.225, [0, 0.700], [0.060, 0.700], [0.112, 0.692], [0.125, 0.665], [0.105, 0.630]],
        [-0.400, [0, 0.735], [0.075, 0.735], [0.132, 0.727], [0.150, 0.690], [0.118, 0.655]],
        [-0.560, [0, 0.815], [0.066, 0.812], [0.118, 0.793], [0.140, 0.748], [0.106, 0.712]],
        [-0.740, [0, 0.878], [0.050, 0.874], [0.090, 0.853], [0.112, 0.815], [0.084, 0.785]],
        [-0.900, [0, 0.905], [0.034, 0.902], [0.062, 0.888], [0.080, 0.864], [0.060, 0.846]],
        [-1.010, [0, 0.918], [0.022, 0.916], [0.040, 0.908], [0.050, 0.897], [0.040, 0.888]]]);
    skin(o, tail, 0.50, 1.0, [0.36, 0.38, 0.40], [0.64, 0.62, 0.60], "paint", fine);
    pair(o, tail, 0.0, 0.485, [0.685, 0.66, 0.655], [1.0, 0.96, 0.92], "paint", #{ nu: 26, nv: 12 });
    pair(o, tail, 0.50, 1.0, [0.655, 0.635, 0.615], [0.915, 0.90, 0.90], "paint", #{ nu: 30, nv: 12 });
    pair(o, tail, 0.50, 0.985, [0.930, 0.915, 0.915], [1.0], "carbon", #{ nu: 30, nv: 4 });
    pair(o, tail, 0.80, 0.97, [0.90, 0.885, 0.875], [0.926, 0.914, 0.912], "red_led", #{ nu: 20, nv: 2, edge: 0.0006, thick: 0.002, lift: 0.0002 });
    for s in [1, -1] { let put = |a, b| { let u = if s > 0 { 0.585 + a * 0.0085 } else { 0.585 + 9.6 * 0.0085 - a * 0.0085 }; let v = 0.765 - (b - 3.0) * 0.013; if s < 0 { v = 1.0 - v; } let q = v; let n = normal(tail, u, q); if n.x * s < 0 { n = n * -1.0; } [on(tail, u, q) + n * 0.0008, n] }; write(o, "07", 1.1, "decal", put); }
    // Undertail with the light bar.
    let under = net([[-0.34, [0, 0.672], [0.06, 0.668], [0.112, 0.658]], [-0.60, [0, 0.728], [0.06, 0.726], [0.106, 0.718]], [-0.86, [0, 0.825], [0.04, 0.826], [0.068, 0.838]], [-0.995, [0, 0.880], [0.02, 0.882], [0.040, 0.888]]]);
    skin(o, under, 0.0, 1.0, [0.0], [1.0], "carbon", #{ nu: 30, nv: 12, out: [0, 1.4, -0.6] });
    o.sweep(ease([[-0.040, 0.898, -1.002], [-0.02, 0.899, -1.012], [0, 0.899, -1.014], [0.02, 0.899, -1.012], [0.040, 0.898, -1.002]], 20), [[0.0038, 0.006]], "red_led", #{ front: [0, 0, 1], segs: 10 });

    // Seat: padded ribs on one spline surface, red thread along the seams.
    let pad = net([
        [0.000, [0, 0.852], [0.034, 0.848], [0.062, 0.826], [0.074, 0.790]],
        [-0.100, [0, 0.798], [0.055, 0.795], [0.094, 0.780], [0.108, 0.735]],
        [-0.230, [0, 0.755], [0.082, 0.756], [0.128, 0.742], [0.140, 0.696]],
        [-0.380, [0, 0.758], [0.092, 0.760], [0.138, 0.750], [0.150, 0.706]],
        [-0.520, [0, 0.803], [0.078, 0.803], [0.120, 0.790], [0.134, 0.748]],
        [-0.640, [0, 0.858], [0.060, 0.855], [0.100, 0.838], [0.114, 0.800]]]);
    let cuts = [0.0, 0.20, 0.30, 0.40, 0.50, 0.60, 0.70, 0.80, 1.0];
    for i in 0..cuts.len() - 1 { let a = cuts[i] + 0.008; let b = cuts[i + 1] - 0.008;
        skin(o, pad, a, b, [0.185], [0.815], "seat", #{ nu: 10, nv: 22, edge: 0.004, thick: 0.02, puff: 0.005 }); }
    pair(o, pad, 0.0, 1.0, [0.835], [1.0], "seat", #{ nu: 44, nv: 6, edge: 0.004, thick: 0.02, puff: 0.003 });
    for v in [0.165, 0.835] { for i in 2..104 { let u = i / 106.0; let e = if v > 0.5 { 0.012 } else { -0.012 }; let n = normal(pad, u, v + e); if n.y < 0 { n = n * -1.0; }
        let a = on(pad, u, v + e) + n * 0.0026; let b = on(pad, u + 0.0055, v + e) + n * 0.0026; o.tube([a, b], 0.0009, "seam", #{ segs: 5 }); } }

    // Radiator shrouds: graphite blades with a red upper edge.
    for s in [1, -1] {
        let blade = flank([
            [[0.120, 0.722, 0.485], [0.165, 0.690, 0.530], [0.176, 0.625, 0.560], [0.158, 0.545, 0.560], [0.118, 0.490, 0.530]],
            [[0.158, 0.712, 0.385], [0.205, 0.680, 0.405], [0.214, 0.620, 0.415], [0.186, 0.548, 0.405], [0.135, 0.500, 0.385]],
            [[0.176, 0.696, 0.230], [0.206, 0.674, 0.240], [0.212, 0.632, 0.245], [0.192, 0.585, 0.240], [0.150, 0.552, 0.230]],
            [[0.184, 0.678, 0.060], [0.193, 0.668, 0.060], [0.195, 0.654, 0.060], [0.190, 0.640, 0.062], [0.178, 0.630, 0.064]]], s);
        skin(o, blade, 0.0, 1.0, [0.0], [0.50, 0.52, 0.52, 0.50], "paint", #{ nu: 30, nv: 12 });
        skin(o, blade, 0.0, 1.0, [0.53, 0.55, 0.55, 0.56], [1.0], "graphite", #{ nu: 30, nv: 24 });
        skin(o, blade, 0.10, 0.92, [0.512, 0.532, 0.532, 0.522], [0.518, 0.538, 0.538, 0.532], "white_led", #{ nu: 30, nv: 1, edge: 0.0004, thick: 0.002, lift: -0.003 });
        chips(o, blade, 0.03, 0.05, 22); chips(o, blade, 0.49, 0.03, 14);
        // Louvres in the lower part.
        for i in 0..4 { let v = 0.62 + i * 0.060; skin(o, blade, 0.14 + i * 0.015, 0.50 - i * 0.045, [v], [v + 0.012], "black", #{ nu: 12, nv: 2, edge: 0.0008, thick: 0.001, lift: 0.0008 });
            skin(o, blade, 0.14 + i * 0.015, 0.50 - i * 0.045, [v + 0.014], [v + 0.032], "graphite", #{ nu: 12, nv: 3, edge: 0.002, thick: 0.002, lift: 0.004 }); }
        for q in [[0.06, 0.12], [0.70, 0.12], [0.07, 0.90]] { let n = normal(blade, q[0], q[1]); if n.x * s < 0 { n = n * -1.0; } bolt(o, on(blade, q[0], q[1]) + n * 0.0005, n, 0.0045); }
    }
    // Belly pan.
    let belly = net([
        [0.420, [0, 0.318], [0.070, 0.322], [0.108, 0.335], [0.122, 0.370]], [0.330, [0, 0.215], [0.070, 0.222], [0.110, 0.250], [0.122, 0.310]], [0.200, [0, 0.142], [0.085, 0.148], [0.140, 0.185], [0.152, 0.262]],
        [0.000, [0, 0.128], [0.090, 0.133], [0.145, 0.168], [0.158, 0.232]], [-0.180, [0, 0.140], [0.085, 0.145], [0.132, 0.172], [0.144, 0.215]], [-0.290, [0, 0.180], [0.06, 0.183], [0.10, 0.195], [0.112, 0.215]]]);
    skin(o, belly, 0.0, 1.0, [0.0], [1.0], "carbon", #{ nu: 40, nv: 30, out: [0, 0.4, 0] });
    o.finish(#{ ao: 0.45, ao_distance: 0.10, ao_scale: #{ white_led: 0, red_led: 0 }, sharp_angle: 34 })
}

// ---------------------------------------------------------------- engine

fn cylinder_unit() {
    let o = object("cylinder");
    o.lathe([[0.064, -0.02], [0.064, 0.13]], "cast", #{ segs: 48 });
    for i in 0..9 { let w = 0.176 - abs(i - 4) * 0.0015; o.plate(round_box(w, 0.168, 0.036), 0.0055, "alloy", #{ bevel: 0.0012, at: [0, 0.008 + i * 0.0125, 0], rot: [90, 0, 0] }); }
    // Head, gasket and machined cover.
    o.plate(round_box(0.180, 0.172, 0.026), 0.007, "alloy", #{ bevel: 0.0015, at: [0, 0.122, 0], rot: [90, 0, 0] });
    o.plate(round_box(0.168, 0.158, 0.022), 0.046, "cast", #{ bevel: 0.005, at: [0, 0.150, 0], rot: [90, 0, 0] });
    for i in 0..3 { o.plate(round_box(0.182, 0.150, 0.020), 0.005, "cast", #{ bevel: 0.0015, at: [0, 0.139 + i * 0.011, 0], rot: [90, 0, 0] }); }
    o.plate(round_box(0.150, 0.140, 0.026), 0.034, "graphite", #{ bevel: 0.009, at: [0, 0.190, 0], rot: [90, 0, 0] });
    for x in [-1, 1] { for z in [-1, 1] { bolt(o, [x * 0.056, 0.207, z * 0.051], [0, 1, 0], 0.006); bolt(o, [x * 0.081, 0.1255, z * 0.077], [0, 1, 0], 0.005); }
        o.lathe([[0.022, 0], [0.022, 0.005], [0.019, 0.007], [0.012, 0.007], [0.011, 0.004], [0, 0.004]], "alloy", #{ segs: 32, at: [x * 0.0838, 0.152, 0.0], rot: [0, 0, -90 * x] }); ring_bolts(o, [0, 0.152, 0], 0.0165, 0.0895, x, 3, 0.0026, 90.0);
        // Spark plug cap.
        o.tube([[x * 0.080, 0.150, 0.048], [x * 0.100, 0.160, 0.050], [x * 0.108, 0.180, 0.050]], [0.008, 0.009, 0.007], "rubber", #{ segs: 14 }); }
    o
}
// Titanium pipe with heat colors that fade away from the head.
fn header(o, list, r) {
    let n = list.len() * 9; let pts = ease(list, n); let rows = []; let cols = []; let u = vec3(1, 0, 0);
    for i in 0..=n { let d = (pts[min(i + 1, n)] - pts[max(i - 1, 0)]).normalize(); u = (u - d * u.dot(d)).normalize(); let v = d.cross(u); let ring = [];
        for j in 0..28 { let a = j / 28.0 * 2.0 * PI(); ring.push(pts[i] + u * (cos(a) * r) + v * (sin(a) * r)); } rows.push(ring);
        let t = i * 1.0 / n; let heat = [vec3(0.24, 0.27, 0.42), vec3(0.42, 0.28, 0.40), vec3(0.60, 0.42, 0.27), vec3(0.62, 0.56, 0.49), vec3(0.56, 0.55, 0.54), vec3(0.54, 0.54, 0.54)]; let c = curve(heat, min(1.0, t * 1.5)); cols.push([c.x, c.y, c.z]); }
    o.rings(rows, "pipe", #{ colors: cols });
}
fn engine() {
    let o = object("engine");
    // Crankcase halves from a side outline, joined by a machined flange.
    let shape = [[0.150, 0.165], [0.185, 0.215], [0.180, 0.330], [0.140, 0.405], [0.060, 0.440], [-0.080, 0.440], [-0.170, 0.425], [-0.270, 0.440], [-0.310, 0.400], [-0.305, 0.300], [-0.260, 0.205], [-0.180, 0.165]];
    side_plate(o, shape, 0.0, 0.215, "cast", 0.012);
    let c = [-0.06, 0.305]; side_plate(o, shape.map(|p| [c[0] + (p[0] - c[0]) * 1.045, c[1] + (p[1] - c[1]) * 1.06]), 0.0, 0.016, "alloy", 0.002);
    for s in [-1, 1] { side_plate(o, shape.map(|p| [c[0] + (p[0] - c[0]) * 0.90, c[1] + (p[1] - c[1]) * 0.88]), s * 0.112, 0.022, "cast", 0.008);
        for p in shape { bolt(o, [s * 0.122, c[1] + (p[1] - c[1]) * 0.81, c[0] + (p[0] - c[0]) * 0.835], [s, 0, 0], 0.0048); } }
    // Clutch cover on the right, generator cover on the left, small covers behind.
    let main = [0.0, 0.300, 0.055]; let back = [0.0, 0.318, -0.205];
    for s in [-1, 1] {
        turned(o, [[0.104, 0], [0.104, 0.022], [0.101, 0.026], [0.092, 0.026], [0.090, 0.030], [0.086, 0.040], [0.080, 0.043], [0.060, 0.043], [0.058, 0.040], [0.0, 0.040]], "graphite", [s * 0.118, main[1], main[2]], s);
        ring_bolts(o, main, 0.0965, 0.144, s, 12, 0.0045, 15.0);
        turned(o, [[0.072, 0], [0.072, 0.010], [0.064, 0.010]], "alloy", [s * 0.158, main[1], main[2]], s);
        turned(o, [[0.056, 0.0], [0.056, 0.006], [0.053, 0.009], [0.049, 0.009], [0.047, 0.006], [0.044, 0.004], [0.020, 0.004], [0.019, 0.010], [0.016, 0.012], [0, 0.012]], "alloy", [s * 0.157, main[1], main[2]], s);
        for i in 0..6 { let t = radians(i * 60.0); let d = vec3(0, sin(t), cos(t)); o.tube([vec3(s * 0.162, main[1], main[2]) + d * 0.018, vec3(s * 0.162, main[1], main[2]) + d * 0.047], [0.005, 0.0035], "alloy", #{ segs: 10 }); }
        turned(o, [[0.058, 0], [0.058, 0.018], [0.055, 0.021], [0.047, 0.021], [0.044, 0.025], [0.038, 0.028], [0, 0.030]], "graphite", [s * 0.118, back[1], back[2]], s);
        ring_bolts(o, back, 0.0515, 0.139, s, 7, 0.0038, 0.0);
        turned(o, [[0.015, 0], [0.015, 0.008], [0.013, 0.010], [0, 0.010]], "alloy", [s * 0.147, back[1], back[2]], s);
        // Banjo fittings where the lines enter the case, gear cover with raised letters.
        for p in [[0.400, 0.0], [0.370, -0.110], [0.380, -0.240]] { turned(o, [[0.0125, 0], [0.0125, 0.004], [0.0095, 0.006], [0.0095, 0.015], [0.0080, 0.0165], [0, 0.0165]], "bronze", [s * 0.1195, p[0], p[1]], s); }
        let lid = [[-0.050, 0.262], [-0.050, 0.335], [-0.062, 0.348], [-0.128, 0.348], [-0.143, 0.335], [-0.143, 0.262], [-0.130, 0.248], [-0.062, 0.248]];
        side_plate(o, lid, s * 0.124, 0.012, "graphite", 0.0035); side_plate(o, lid.map(|p| [-0.0965 + (p[0] + 0.0965) * 0.72, 0.298 + (p[1] - 0.298) * 0.66]), s * 0.1305, 0.004, "alloy", 0.0012);
        for p in [[0.258, -0.060], [0.258, -0.133], [0.338, -0.060], [0.338, -0.133]] { bolt(o, [s * 0.130, p[0], p[1]], [s, 0, 0], 0.0036); }
        let put = |a, b| [vec3(s * 0.1329, 0.298 + (b - 3.0) * 0.0038, -0.0965 - s * (a - 7.6) * 0.0033), vec3(s, 0, 0)]; write(o, "GEO", 0.9, "black", put);
        // Oil filler and sight glass.
        turned(o, [[0.016, 0], [0.016, 0.006], [0.013, 0.008], [0.012, 0.006], [0, 0.006]], "alloy", [s * 0.122, 0.215, -0.085], s); turned(o, [[0.0115, 0], [0.008, 0.003], [0, 0.004]], "bronze", [s * 0.1283, 0.215, -0.085], s);
    }
    // Two cylinders in a V.
    let unit = cylinder_unit();
    o.add(unit, #{ at: [0.0, 0.405, 0.075], rot: [28, 0, 0] }); o.add(unit, #{ at: [0.0, 0.415, -0.120], rot: [-24, 0, 0] });
    // Throttle bodies in the V and the air box above.
    for z in [-0.045, 0.035] { o.lathe([[0.026, -0.05], [0.026, -0.02], [0.031, -0.018], [0.031, 0.012], [0.027, 0.016], [0.034, 0.05]], "alloy", #{ segs: 32, at: [0.05, 0.62, z], rot: [0, 0, 0] }); }
    o.box([0, 0.690, 0.0], [0.24, 0.05, 0.30], "black", #{ bevel: 0.014 });
    // Exhaust: both headers meet under the right side and end in a short silencer.
    header(o, [[0.045, 0.545, 0.235], [0.060, 0.530, 0.300], [0.105, 0.420, 0.315], [0.150, 0.270, 0.260], [0.168, 0.185, 0.120], [0.170, 0.165, -0.060], [0.172, 0.170, -0.200], [0.178, 0.185, -0.290]], 0.0215);
    header(o, [[0.070, 0.560, -0.255], [0.115, 0.555, -0.300], [0.165, 0.490, -0.300], [0.182, 0.400, -0.270], [0.182, 0.300, -0.265], [0.178, 0.225, -0.270], [0.180, 0.196, -0.310]], 0.0200);
    for q in [[[0.045, 0.545, 0.235], [0, 0.2, -1]], [[0.075, 0.560, -0.258], [0, 0, -1]]] { o.lathe([[0.021, -0.004], [0.033, -0.004], [0.034, 0.0], [0.034, 0.006], [0.021, 0.008]], "alloy", #{ segs: 32, at: q[0], rot: aim(q[1]) }); }
    let can = []; let path = [[0.180, 0.190, -0.285, 0.024, 0.024], [0.186, 0.196, -0.315, 0.040, 0.044], [0.190, 0.202, -0.345, 0.046, 0.056], [0.196, 0.226, -0.450, 0.046, 0.060], [0.200, 0.250, -0.560, 0.043, 0.056], [0.200, 0.253, -0.574, 0.040, 0.052], [0.200, 0.253, -0.574, 0.031, 0.042], [0.199, 0.246, -0.540, 0.029, 0.040]];
    for q in path { let ring = []; for j in 0..48 { let a = j / 48.0 * 2.0 * PI(); let k = sin(a) * q[4]; ring.push(vec3(q[0] + cos(a) * q[3], q[1] + k, q[2] - k * 0.35)); } can.push(ring); }
    o.rings(can, "graphite", #{ cap: false });
    for z in [[0.1875, 0.1995, -0.338, 0.0465, 0.0555], [0.1985, 0.2435, -0.530, 0.0455, 0.0590]] { let band = []; for k in [[-0.006, 0.0], [-0.005, 0.0022], [0.005, 0.0022], [0.006, 0.0]] { let ring = []; for j in 0..48 { let a = j / 48.0 * 2.0 * PI(); let y = sin(a) * (z[4] + k[1]); ring.push(vec3(z[0] + cos(a) * (z[3] + k[1]), z[1] + y, z[2] + k[0] - y * 0.35)); } band.push(ring); } o.rings(band, "alloy", #{ cap: false }); }
    { let ring = []; for j in 0..32 { let a = j / 32.0 * 2.0 * PI(); let y = sin(a) * 0.041; ring.push(vec3(0.199 + cos(a) * 0.030, 0.246 + y, -0.542 - y * 0.35)); } let mid = ring.map(|p| vec3(0.199, 0.246, -0.541)); o.rings([ring, mid], "black", #{ cap: false }); }
    for x in [-0.013, 0.013] { o.lathe([[0.010, 0], [0.012, 0.0], [0.013, 0.003], [0.013, 0.026], [0.011, 0.028], [0.010, 0.026], [0.010, 0]], "pipe", #{ segs: 24, at: [0.199 + x, 0.246, -0.542], rot: aim([0, 0.15, -1]), color: [0.5, 0.42, 0.34] }); }
    // Radiator core with fins, tanks, hoses and clamps.
    let rad = object("radiator");
    for i in 0..44 { rad.box([0, -0.148 + i * 0.00688, 0], [0.216, 0.0016, 0.022], "alloy", #{ bevel: 0.0 }); }
    for i in 0..13 { rad.box([-0.105 + i * 0.0175, 0, 0.0], [0.0035, 0.30, 0.018], "black", #{ bevel: 0.0 }); }
    for s in [-1, 1] { rad.box([s * 0.121, 0, 0], [0.028, 0.325, 0.036], "graphite", #{ bevel: 0.007 }); rad.box([0, s * 0.157, 0], [0.25, 0.014, 0.034], "graphite", #{ bevel: 0.004 }); }
    rad.box([0, 0, -0.014], [0.22, 0.30, 0.004], "black", #{ bevel: 0.0 });
    o.add(rad, #{ at: [0, 0.505, 0.408], rot: [12, 0, 0] });
    for s in [-1, 1] { cable(o, [[s * 0.118, 0.625, 0.405], [s * 0.120, 0.640, 0.350], [s * 0.120, 0.600, 0.280], [s * 0.105, 0.575, 0.215]], 0.0135, "rubber"); hose_clamp(o, [s * 0.1195, 0.632, 0.362], [0, -0.35, -1], 0.0137); }
    cable(o, [[-0.118, 0.380, 0.360], [-0.135, 0.330, 0.320], [-0.140, 0.270, 0.240], [-0.130, 0.240, 0.170]], 0.0135, "rubber"); hose_clamp(o, [-0.136, 0.296, 0.283], [0, -0.7, -1], 0.0137);
    // Oil lines and harness on both sides.
    for s in [-1, 1] {
        cable(o, [[s * 0.110, 0.520, 0.120], [s * 0.128, 0.500, 0.020], [s * 0.130, 0.455, -0.040], [s * 0.128, 0.420, -0.130], [s * 0.122, 0.380, -0.240]], 0.0052, "alloy");
        cable(o, [[s * 0.106, 0.635, 0.190], [s * 0.125, 0.665, 0.120], [s * 0.128, 0.640, 0.020], [s * 0.122, 0.650, -0.080], [s * 0.106, 0.625, -0.220]], 0.0042, "rubber");
        cable(o, [[s * 0.118, 0.660, 0.160], [s * 0.138, 0.560, 0.010], [s * 0.136, 0.480, -0.010], [s * 0.130, 0.412, 0.000]], 0.0034, "seam");
        cable(o, [[s * 0.110, 0.650, 0.060], [s * 0.132, 0.570, -0.020], [s * 0.136, 0.470, -0.050], [s * 0.130, 0.382, -0.108]], 0.0048, "rubber");
        for p in [[0.128, 0.500, 0.018], [0.128, 0.424, -0.120]] { o.lathe([[0.0052, -0.008], [0.0085, -0.008], [0.0085, 0.008], [0.0052, 0.008]], "bronze", #{ segs: 6, at: [s * p[0], p[1], p[2]], rot: aim([0, 0.7, 1]) }); }
    }
    o.finish(#{ ao: 0.5, ao_distance: 0.10, sharp_angle: 34 })
}

// ---------------------------------------------------------------- frame and rear suspension

fn chassis() {
    let o = object("chassis"); let R = global::REAR;
    // Headstock between the fork clamps.
    let a = vec3(0, 0.765, 0.598); let b = vec3(0, 0.885, 0.545); o.tube([a, b], 0.034, "graphite", #{ segs: 40 });
    for q in [[a, 0.012], [b, -0.012]] { let d = (b - a).normalize(); o.lathe([[0.034, -0.008], [0.040, -0.006], [0.040, 0.006], [0.034, 0.008]], "alloy", #{ segs: 40, at: q[0] + d * q[1], rot: aim(d) }); }
    stator(o, R, 0.272, 0.118, -78.0, 78.0);
    for s in [-1, 1] {
        // Main spar from the headstock to the swing arm pivot, with a machined inlay.
        let spar = [[s * 0.030, 0.815, 0.560], [s * 0.115, 0.772, 0.440], [s * 0.172, 0.715, 0.250], [s * 0.172, 0.675, 0.040], [s * 0.158, 0.610, -0.150], [s * 0.150, 0.490, -0.258], [s * 0.148, 0.350, -0.272], [s * 0.140, 0.270, -0.258]];
        o.sweep(ease(spar, 60), [[0.012, 0.032]], "graphite", #{ front: [0, 1, 0.4], square: 0.35, segs: 28 });
        o.sweep(ease(spar.map(|p| [p[0] + s * 0.0095, p[1], p[2]]), 60), [[0.004, 0.010]], "cast", #{ front: [0, 1, 0.4], square: 0.4, segs: 16 });
        for p in [[0.187, 0.672, 0.020], [0.175, 0.616, -0.138], [0.163, 0.430, -0.268]] { bolt(o, [s * p[0], p[1], p[2]], [s, 0, 0], 0.0065); }
        // Swing arm: pivot, tapered beam, crescent on the fixed ring.
        turned(o, [[0.034, -0.012], [0.034, 0.012], [0.030, 0.015], [0.024, 0.015], [0.022, 0.010], [0.014, 0.010], [0.013, 0.016], [0, 0.016]], "alloy", [s * 0.158, 0.350, -0.275], s);
        o.sweep(ease([[s * 0.150, 0.350, -0.270], [s * 0.156, 0.358, -0.340], [s * 0.160, 0.374, -0.430], [s * 0.154, 0.372, -0.520], [s * 0.138, 0.362, -0.590]], 40), fit([[0.015, 0.036], [0.016, 0.046], [0.016, 0.046], [0.014, 0.050], [0.012, 0.064]], 40), "graphite", #{ front: [0, 1, 0], square: 0.4, segs: 32 });
        o.sweep(ease([[s * 0.1695, 0.358, -0.335], [s * 0.1735, 0.373, -0.430], [s * 0.1665, 0.371, -0.525]], 24), fit([[0.0035, 0.010], [0.0035, 0.019], [0.0035, 0.016]], 24), "black", #{ front: [0, 1, 0], square: 0.4, segs: 18 });
        for p in [[0.152, 0.400, -0.572], [0.152, 0.326, -0.572]] { bolt(o, [s * p[0], p[1], p[2]], [s, 0, 0], 0.0075); }
        damper(o, [s * 0.172, 0.422, -0.455], [s * 0.146, 0.640, -0.285], 0.0250, 8, "paint");
        o.box([s * 0.158, 0.420, -0.455], [0.022, 0.040, 0.034], "graphite", #{ bevel: 0.006 });
        o.box([s * 0.132, 0.640, -0.285], [0.020, 0.036, 0.040], "graphite", #{ bevel: 0.006 });
        // Subframe under the seat.
        o.tube(ease([[s * 0.150, 0.600, -0.150], [s * 0.126, 0.642, -0.300], [s * 0.106, 0.690, -0.460], [s * 0.080, 0.755, -0.640], [s * 0.040, 0.825, -0.800]], 30), 0.0115, "graphite", #{ segs: 20 });
        o.tube(ease([[s * 0.146, 0.500, -0.255], [s * 0.130, 0.590, -0.360], [s * 0.104, 0.690, -0.470]], 14), 0.0095, "graphite", #{ segs: 18 });
        // Foot rest on a plate held by spacers.
        side_plate(o, [[-0.215, 0.352], [-0.215, 0.462], [-0.262, 0.462], [-0.345, 0.425], [-0.352, 0.395], [-0.330, 0.382], [-0.262, 0.352]], s * 0.212, 0.007, "graphite", 0.0018);
        for y in [0.372, 0.445] { o.tube([[s * 0.155, y, -0.236], [s * 0.211, y, -0.236]], 0.009, "alloy", #{ segs: 18 }); bolt(o, [s * 0.2155, y, -0.236], [s, 0, 0], 0.006); }
        turned(o, [[0.016, 0], [0.0165, 0.004], [0.013, 0.006], [0.0125, 0.010]], "alloy", [s * 0.2155, 0.404, -0.330], s);
        let peg = [[0, 0]]; for i in 0..9 { let x = 0.010 + i * 0.0078; peg.push([0.0112, x]); peg.push([0.0112, x + 0.0045]); peg.push([0.0088, x + 0.0052]); peg.push([0.0088, x + 0.0076]); } peg.push([0.0135, 0.081]); peg.push([0.0135, 0.086]); peg.push([0.011, 0.088]); peg.push([0, 0.088]);
        turned(o, peg, "alloy", [s * 0.2155, 0.404, -0.330], s);
        // Pedal with a round tip.
        o.sweep(ease([[s * 0.219, 0.385, -0.255], [s * 0.224, 0.372, -0.190], [s * 0.224, 0.358, -0.130]], 14), [[0.0035, 0.007]], "alloy", #{ front: [0, 1, 0], square: 0.5, segs: 16 });
        bolt(o, [s * 0.223, 0.385, -0.255], [s, 0, 0], 0.006); turned(o, [[0, 0], [0.0075, 0], [0.0085, 0.002], [0.0085, 0.028], [0.0075, 0.030], [0, 0.030]], "rubber", [s * 0.224, 0.357, -0.127], s);
        // Rear brakes with lines along the arm.
        caliper(o, R, 0.223, 0.110, s, 62.0);
        cable(o, [[s * 0.135, 0.590, -0.610], [s * 0.150, 0.560, -0.545], [s * 0.160, 0.470, -0.500], [s * 0.168, 0.425, -0.400], [s * 0.160, 0.420, -0.300], [s * 0.150, 0.500, -0.220]], 0.0032, "rubber");
    }
    // Belt cover on the left.
    side_plate(o, [[-0.150, 0.330], [-0.165, 0.290], [-0.200, 0.262], [-0.250, 0.262], [-0.480, 0.282], [-0.580, 0.290], [-0.585, 0.315], [-0.470, 0.324], [-0.250, 0.374], [-0.200, 0.374], [-0.165, 0.360]], -0.176, 0.012, "carbon", 0.003);
    for p in [[0.350, -0.215], [0.285, -0.215], [0.303, -0.555]] { bolt(o, [-0.182, p[0], p[1]], [-1, 0, 0], 0.0045); }
    // Rear hugger.
    skin(o, guard(R, 18.0, 17.0, [[0.124, 0.335], [0.108, 0.366], [0.05, 0.381], [0.0, 0.384]]), 0.0, 1.0, [0.12, 0.0, 0.0, 0.10, 0.28], [0.88, 1.0, 1.0, 0.90, 0.72], "carbon", #{ nu: 40, nv: 24, thick: 0.002, edge: 0.0015, out: R });
    for s in [-1, 1] { o.sweep(ease([[s * 0.126, 0.440, -0.440], [s * 0.134, 0.420, -0.455], [s * 0.146, 0.395, -0.465]], 8), [[0.004, 0.012]], "graphite", #{ front: [0, 0, 1], square: 0.5 }); }
    // Side stand on the left.
    o.tube(ease([[-0.135, 0.205, -0.130], [-0.190, 0.120, -0.165], [-0.245, 0.012, -0.205]], 12), 0.010, "graphite", #{ segs: 18 });
    o.box([-0.248, 0.008, -0.208], [0.055, 0.010, 0.050], "graphite", #{ bevel: 0.003 }); o.box([-0.137, 0.212, -0.128], [0.036, 0.040, 0.036], "graphite", #{ bevel: 0.006 });
    o.finish(#{ ao: 0.45, ao_distance: 0.10, ao_scale: #{ white_led: 0 }, sharp_angle: 34 })
}
// Section sizes for a sweep, one for each of n + 1 points.
fn fit(list, n) { let out = []; for i in 0..=n { let t = i * 1.0 / n; out.push([curve(list.map(|q| q[0]), t), curve(list.map(|q| q[1]), t)]); } out }
// Control net of a mudguard around a wheel; half = [x, radius] from the edge to the center.
fn guard(c, start, step, half) {
    let line = half.map(|q| [-q[0], q[1]]); for i in 1..half.len() { line.push(half[half.len() - 1 - i]); }
    let rows = []; for i in 0..=5 { let t = radians(start + i * step); let d = vec3(0, sin(t), cos(t)); rows.push(line.map(|q| vec3(c) + d * q[1] + vec3(q[0], 0, 0))); } rows
}

// ---------------------------------------------------------------- fork, controls, headlight

fn front_end() {
    let o = object("front_end"); let F = vec3(global::FRONT); let axis = vec3(0, cos(radians(24.0)), -sin(radians(24.0)));
    let at = |s, x, l| F + axis * l + vec3(s * x, 0, 0);
    stator(o, F, 0.257, 0.064, 66.0, 206.0);
    let tilt = aim(axis);
    for s in [-1, 1] {
        // Bronze stanchion in a forged leg that clamps the crescent.
        o.tube([at.call(s, 0.100, 0.42), at.call(s, 0.100, 0.635)], 0.0235, "graphite", #{ segs: 36 });
        o.tube([at.call(s, 0.100, 0.24), at.call(s, 0.100, 0.45)], 0.0185, "bronze", #{ segs: 36 });
        o.lathe([[0.0186, -0.010], [0.0255, -0.010], [0.0275, -0.007], [0.0275, 0.004], [0.0245, 0.010]], "rubber", #{ segs: 36, at: at.call(s, 0.100, 0.42), rot: tilt });
        o.lathe([[0.0186, 0.016], [0.0265, 0.013], [0.0285, 0.008], [0.0285, -0.030], [0.0250, -0.052], [0.0230, -0.120], [0.0170, -0.140], [0, -0.144]], "graphite", #{ segs: 40, at: at.call(s, 0.100, 0.315), rot: tilt });
        o.lathe([[0.0235, 0], [0.0235, 0.006], [0.0215, 0.009], [0.015, 0.009], [0.014, 0.014], [0.009, 0.016], [0, 0.016]], "alloy", #{ segs: 32, at: at.call(s, 0.100, 0.632), rot: tilt });
        for l in [0.205, 0.255] { o.box(at.call(s, 0.088, l), [0.024, 0.024, 0.056], "graphite", #{ bevel: 0.005, rot: [-24, 0, 0] }); }
        side_plate(o, [[0.770, 0.590], [0.700, 0.600], [0.655, 0.560], [0.640, 0.500], [0.655, 0.445], [0.672, 0.440], [0.690, 0.490], [0.735, 0.520], [0.790, 0.530]], s * 0.079, 0.010, "graphite", 0.002);
        for p in [[0.560, 0.722], [0.500, 0.665], [0.540, 0.762]] { bolt(o, [s * 0.084, p[0], p[1]], [s, 0, 0], 0.0048); }
        caliper(o, F, 0.210, 0.058, s, 170.0);
        // Brake line from the caliper to the lever.
        cable(o, [[s * 0.076, 0.425, 0.620], [s * 0.098, 0.480, 0.610], [s * 0.128, 0.560, 0.665], [s * 0.130, 0.680, 0.640], [s * 0.128, 0.800, 0.600], [s * 0.120, 0.920, 0.575], [s * 0.160, 1.015, 0.560], [s * 0.196, 1.010, 0.546]], 0.0034, "rubber");
        o.lathe([[0.0036, -0.007], [0.0062, -0.007], [0.0062, 0.007], [0.0036, 0.007]], "bronze", #{ segs: 6, at: [s * 0.0785, 0.432, 0.619], rot: aim([0.2 * s, 0.9, -0.1]) });

        // Handlebar half, grip, bar end.
        let bar = ease([[0, 0.965, 0.570], [s * 0.070, 0.965, 0.570], [s * 0.130, 0.982, 0.555], [s * 0.200, 0.994, 0.520], [s * 0.365, 0.984, 0.455]], 30); o.tube(bar, 0.0112, "graphite", #{ segs: 24 });
        let g0 = vec3(s * 0.236, 0.9935, 0.5062); let g1 = vec3(s * 0.365, 0.984, 0.455); let gd = (g1 - g0).normalize(); let gl = (g1 - g0).length(); let turn = aim(gd);
        let grip = [[0.0112, 0.0], [0.0205, 0.0], [0.0215, 0.002], [0.0215, 0.006], [0.0172, 0.008]]; let n = 17; for i in 0..n { let y = 0.010 + i * (gl - 0.016) / n; grip.push([0.0166, y]); grip.push([0.0178, y + 0.0012]); grip.push([0.0178, y + 0.0044]); grip.push([0.0166, y + 0.0056]); } grip.push([0.0112, gl]);
        o.lathe(grip, "rubber", #{ segs: 40, at: g0, rot: turn });
        o.lathe([[0.012, 0], [0.0170, 0.001], [0.0176, 0.003], [0.0176, 0.018], [0.0160, 0.021], [0.007, 0.021], [0.006, 0.017], [0, 0.017]], "alloy", #{ segs: 36, at: g1, rot: turn });
        // Switch housing with buttons, lever perch, lever and reservoir.
        o.lathe([[0.012, -0.036], [0.0195, -0.036], [0.0215, -0.033], [0.0215, -0.004], [0.0195, -0.001], [0.012, -0.001]], "black", #{ segs: 32, at: g0, rot: turn });
        let pod = g0 - gd * 0.018; let yaw = [0, s * 22, 0];
        o.box(pod + vec3(0, 0.004, -0.018), [0.028, 0.026, 0.014], "black", #{ bevel: 0.004, rot: yaw });
        o.box(pod + vec3(0, 0.008, -0.026), [0.012, 0.006, 0.005], "seam", #{ bevel: 0.0015, rot: yaw }); o.box(pod + vec3(0, -0.003, -0.026), [0.014, 0.007, 0.004], "cast", #{ bevel: 0.0015, rot: yaw });
        let q = g0 - gd * 0.052; o.lathe([[0.0112, -0.010], [0.0175, -0.010], [0.019, -0.008], [0.019, 0.008], [0.0175, 0.010], [0.0112, 0.010]], "graphite", #{ segs: 32, at: q, rot: turn });
        o.sweep([q + vec3(0, 0, 0.012), q + vec3(s * 0.006, -0.002, 0.034), q + vec3(s * 0.030, -0.004, 0.046)], [[0.008, 0.009], [0.008, 0.010], [0.007, 0.009]], "graphite", #{ front: [0, 1, 0], square: 0.5, segs: 20 });
        bolt(o, q + vec3(s * 0.022, 0.006, 0.043), [0, 1, 0], 0.0055);
        o.sweep(ease([q + vec3(s * 0.018, -0.004, 0.044), q + vec3(s * 0.060, -0.006, 0.036), q + vec3(s * 0.120, -0.010, 0.004), q + vec3(s * 0.160, -0.013, -0.014), q + vec3(s * 0.174, -0.013, -0.014)], 30), fit([[0.006, 0.0045], [0.0065, 0.0034], [0.0055, 0.0030], [0.0055, 0.0032], [0.006, 0.0050]], 30), "alloy", #{ front: [0, 1, 0], square: 0.7, segs: 18 });
        if s > 0 { let pot = q + vec3(-0.006, 0.030, 0.030); o.tube([pot - vec3(0, 0.026, 0.004), pot + vec3(0, 0.002, 0)], 0.008, "graphite", #{ segs: 18 });
            o.lathe([[0, 0], [0.018, 0.0], [0.020, 0.002], [0.020, 0.026]], "bronze", #{ segs: 36, at: pot, rot: [6, 0, 0] }); o.lathe([[0.020, 0.026], [0.0215, 0.027], [0.0215, 0.033], [0.0195, 0.035], [0, 0.035]], "black", #{ segs: 36, at: pot, rot: [6, 0, 0] }); }
        // Slim bar-end mirror.
        let m0 = g1 + gd * 0.012; let m1 = m0 + vec3(s * 0.050, 0.075, 0.035);
        o.sweep(ease([m0, m0 + vec3(s * 0.030, 0.018, 0.012), m1], 14), fit([[0.0050, 0.0065], [0.0036, 0.0060], [0.0032, 0.0045]], 14), "graphite", #{ front: [0, 0, 1], square: 0.6, segs: 16 });
        let face = facing(vec3(s * -0.10, 0.06, -1.0), vec3(0, 1, 0));
        mirror_shell(o, [[0.0002, -0.011], [0.030, -0.009], [0.041, -0.003], [0.0425, 0.002], [0.0410, 0.004], [0.0392, 0.003]], "graphite", m1, face); mirror_shell(o, [[0.0395, 0.002], [0.0002, 0.0024]], "glass", m1, face);
        // Bracket that carries the headlight.
        o.sweep(ease([at.call(s, 0.090, 0.50), [s * 0.094, 0.815, 0.690], [s * 0.080, 0.820, 0.735]], 10), [[0.004, 0.014]], "graphite", #{ front: [0, 1, 0], square: 0.5 });
    }
    // Clamps: one outline, milled edges, pinch bolts.
    for q in [[0.470, 0.030], [0.605, 0.018]] {
        let half = [[0.0, 0.026], [0.050, 0.022], [0.082, 0.032], [0.108, 0.032], [0.132, 0.012], [0.132, -0.014], [0.108, -0.032], [0.082, -0.030], [0.045, -0.058], [0.0, -0.074]]; let line = half + []; for i in 1..half.len() - 1 { let p = half[half.len() - 1 - i]; line.push([-p[0], p[1]]); }
        o.plate(line.map(|p| [p[0], -p[1]]), q[1], "graphite", #{ bevel: 0.004, at: at.call(1, 0.0, q[0]), rot: [90.0 - 24.0, 0, 0] });
        for s in [-1, 1] { bolt(o, at.call(s, 0.118, q[0]) + vec3(0, 0.012, 0.029), [0, 0.4, 0.9], 0.0055); }
    }
    o.lathe([[0.022, 0], [0.022, 0.005], [0.018, 0.008], [0.010, 0.008], [0.009, 0.004], [0, 0.004]], "alloy", #{ segs: 6, at: at.call(1, 0.0, 0.612) + vec3(0, -0.021, -0.049), rot: tilt });
    for s in [-1, 1] { o.box([s * 0.045, 0.935, 0.572], [0.026, 0.056, 0.036], "graphite", #{ bevel: 0.006 }); o.box([s * 0.045, 0.969, 0.571], [0.030, 0.028, 0.040], "graphite", #{ bevel: 0.007 }); for z in [-0.013, 0.013] { bolt(o, [s * 0.045, 0.983, 0.571 + z], [0, 1, 0], 0.004); } }
    // Display: speed, bar graph and name on black glass. The rider looks toward +Z, so the left of the picture is +X.
    let c = vec3(0, 1.002, 0.528); let turn = facing(vec3(0, 0.78, -0.62), vec3(0, 0.62, 0.78));
    o.box(c, [0.142, 0.012, 0.078], "black", #{ bevel: 0.004, rot: turn }); o.box(c + turn * vec3(0, 0.0062, 0), [0.130, 0.002, 0.066], "glass", #{ bevel: 0.0006, rot: turn });
    o.tube([c + turn * vec3(0, -0.006, 0), vec3(0, 0.965, 0.566)], 0.010, "black", #{ segs: 16 });
    let speed = |a, b| [c + turn * vec3(0.020 - a * 0.0038, 0.0078, b * 0.0038 - 0.010), turn * vec3(0, 1, 0)]; write(o, "70", 0.7, "white_led", speed);
    let name = |a, b| [c + turn * vec3(0.058 - a * 0.0012, 0.0078, 0.018 + b * 0.0012), turn * vec3(0, 1, 0)]; write(o, "GEO", 0.7, "white_led", name);
    for i in 0..16 { o.box(c + turn * vec3(0.056 - i * 0.0074, 0.0076, -0.024), [0.0052, 0.0006, 0.004 + 0.0002 * i], if i < 11 { "white_led" } else { "red_led" }, #{ rot: turn }); }

    // Headlight mask: red brow, black glass band, graphite chin on one surface.
    let mask = []; for r in [[0.930, 0.650, 0.086, 0.622], [0.888, 0.728, 0.114, 0.655], [0.830, 0.782, 0.122, 0.682], [0.772, 0.782, 0.096, 0.705], [0.728, 0.748, 0.052, 0.715]] {
        let line = []; for x in [-1.0, -0.72, -0.36, 0.0, 0.36, 0.72, 1.0] { line.push(vec3(x * r[2], r[0], r[3] + (r[1] - r[3]) * (1.0 - abs(x) ** 2.2))); } mask.push(line); }
    let deep = [0, 0.83, 0.60];
    skin(o, mask, 0.0, 0.26, [0.0], [1.0], "paint", #{ nu: 14, nv: 36, out: deep });
    skin(o, mask, 0.285, 0.60, [0.0], [1.0], "glass", #{ nu: 14, nv: 36, out: deep });
    skin(o, mask, 0.625, 1.0, [0.0], [1.0], "graphite", #{ nu: 14, nv: 36, out: deep });
    // Running light that turns down at the ends, and a row of small projectors on each side.
    let front = |u, v| { let n = normal(mask, u, v); if n.z < 0 { n = n * -1.0; } n };
    let line = []; for i in 0..=60 { let v = 0.06 + i * 0.88 / 60.0; let e = abs(v * 2.0 - 1.0) / 0.88; let u = 0.335 + 0.07 * e ** 8.0; line.push(on(mask, u, v) + front.call(u, v) * 0.0008); } o.tube(line, 0.0019, "white_led", #{ segs: 8 });
    pair(o, mask, 0.435, 0.525, [0.10, 0.12], [0.375, 0.375], "black", #{ nu: 6, nv: 16, edge: 0.002, thick: 0.001, lift: 0.0026, out: deep });
    pair(o, mask, 0.450, 0.510, [0.12, 0.135], [0.362, 0.362], "alloy", #{ nu: 6, nv: 16, edge: 0.0012, thick: 0.001, lift: 0.0034, out: deep });
    for v in [0.155, 0.215, 0.275, 0.33] { for w in [v, 1.0 - v] { o.lathe([[0.0066, 0.0], [0.0066, 0.004], [0.0056, 0.0048], [0.0050, 0.0040], [0.0048, 0.0036], [0, 0.0036]], "black", #{ segs: 28, at: on(mask, 0.48, w) + front.call(0.48, w) * 0.0030, rot: aim(front.call(0.48, w)) });
        o.lathe([[0.0047, 0.0036], [0.0036, 0.0058], [0.0018, 0.0068], [0, 0.0070]], "white_led", #{ segs: 24, at: on(mask, 0.48, w) + front.call(0.48, w) * 0.0030, rot: aim(front.call(0.48, w)) }); } }
    for i in 0..5 { skin(o, mask, 0.70 + i * 0.045, 0.72 + i * 0.045, [0.30 + i * 0.012], [0.70 - i * 0.012], "black", #{ nu: 2, nv: 20, edge: 0.0010, thick: 0.001, lift: 0.0008, out: deep }); }
    // Smoked fly screen: a closed pane of clear glass.
    let screen = []; for r in [[0.934, 0.652, 0.080, 0.624], [0.985, 0.628, 0.082, 0.592], [1.035, 0.592, 0.070, 0.556], [1.062, 0.566, 0.050, 0.540]] { let line = []; for x in [-1.0, -0.6, 0.0, 0.6, 1.0] { line.push(vec3(x * r[2], r[0], r[3] + (r[1] - r[3]) * (1.0 - x * x))); } screen.push(line); }
    skin(o, screen, 0.02, 1.0, [0.0], [1.0], "screen", #{ nu: 20, nv: 26, thick: 0.0015, edge: 0.0015, closed: true, out: [0, 0.98, 0.45] });
    for s in [-1, 1] { bolt(o, on(screen, 0.10, 0.5 + s * 0.38) + vec3(0, 0.001, 0.002), [s * 0.4, 0.3, 1], 0.0035); }

    // Front fender with stays.
    skin(o, guard(F, 52.0, 20.0, [[0.074, 0.322], [0.066, 0.348], [0.034, 0.362], [0.0, 0.365]]), 0.0, 1.0, [0.40, 0.14, 0.0, 0.0, 0.16], [0.60, 0.86, 1.0, 1.0, 0.84], "carbon", #{ nu: 44, nv: 22, thick: 0.002, edge: 0.0015, out: F });
    for s in [-1, 1] { for t in [104.0, 136.0] { let g = radians(t); let d = vec3(0, sin(g), cos(g)); o.sweep(ease([F + d * 0.334 + vec3(s * 0.0755, 0, 0), F + d * 0.295 + vec3(s * 0.081, 0, 0), F + d * 0.186 + vec3(s * 0.082, 0, 0)], 10), [[0.0026, 0.007]], "cast", #{ front: [0, d.z, 0.0 - d.y], square: 0.6 }); bolt(o, F + d * 0.327 + vec3(s * 0.076, 0, 0), [s, 0, 0], 0.0042); } }

    o.finish(#{ ao: 0.45, ao_distance: 0.10, ao_scale: #{ white_led: 0, red_led: 0 }, sharp_angle: 34 });
    let out = object("front_end"); out.add(o, #{ at: vec3(global::STEER) * -1.0 }); out.place(global::STEER)
}
// Mirror head: a lathe pressed into a wide, softly cornered shape.
fn mirror_shell(o, profile, mat, at, turn) { let rows = []; for q in profile { let ring = []; for j in 0..56 { let a = j / 56.0 * 2.0 * PI(); let c = cos(a); let s = sin(a); let x = abs(c) ** 0.7; let z = abs(s) ** 0.7; if c < 0 { x = -x; } if s < 0 { z = -z; } ring.push(at + turn * vec3(x * q[0] * 1.35, q[1], z * q[0] * 0.62)); } rows.push(ring); } o.rings(rows, mat, #{ cap: false }); }

fn build() {
    random_seed(7);
    [body(), engine(), chassis(), front_end(), wheel("wheel_front", 0.345, 0.064, 40, global::FRONT), wheel("wheel_rear", 0.360, 0.118, 36, global::REAR)]
}
fn data() { #{ wheel_axis: [1, 0, 0], steer_axis: [0, 0.9135, -0.4067], steer_pivot: global::STEER } }
