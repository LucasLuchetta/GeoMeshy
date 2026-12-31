// War mech: a 6 m armored walker, rotary cannon on one shoulder and a missile pod on the other.
// Picture: geomeshy photo examples/war_mech/war_mech.rhai -o out/war_mech.png --light studio --yaw 30 --pitch 3 --fov 40 --exposure 1.35 --size 1200x1300 --samples 64
//
// Everything is modeled in world coordinates (meters, front +Z); part() then moves each
// object onto its joint, so every moving piece turns around its own origin.
const TITLE = "War mech";
const VIEWS = ["front", "side", "35,-10", "150,-15"];
const MATERIALS = #{
    paint:  #{ color: 0x4d5138, roughness: 0.55 },
    sand:   #{ color: 0x83755a, roughness: 0.6 },
    frame:  #{ color: 0x2c2e31, metallic: 0.8, roughness: 0.5 },
    cast:   #{ color: 0x35363a, metallic: 0.8, roughness: 0.65 },
    bare:   #{ color: 0x8c8e90, metallic: 0.9, roughness: 0.4 },
    chrome: #{ color: 0xd8dade, metallic: 1.0, roughness: 0.08 },
    rubber: #{ color: 0x18181a, roughness: 0.9 },
    brass:  #{ color: 0x9c7a2c, metallic: 0.9, roughness: 0.35 },
    hazard: #{ color: 0xb08a20, roughness: 0.55 },
    mark:   #{ color: 0xa8a595, roughness: 0.7 },
    red:    #{ color: 0x6e1f16, roughness: 0.55 },
    black:  #{ color: 0x070708, roughness: 0.6 },
    glass:  #{ color: 0x27343a, metallic: 0.7, roughness: 0.08 },
    canvas: #{ color: 0x6a624c, roughness: 0.95 },
    lamp:   #{ color: 0xffb45a, glow: 0.8 },
    lens:   #{ color: 0x9a3a12, glow: 0.12 },
};
const SKIN = #{
    paint:  #{ material: "Olive drab | smooth | 2.4 | 0.0006 | dusty | 3C3E32 47483B 535243 | rough=0.5 peel=0.6 | military paint", resolution: 1024 },
    low:    #{ material: "Dusty drab | smooth | 1.3 | 0.0010 | dusty | 494538 544F41 605948 | rough=0.5 peel=0.6 | military paint", resolution: 1024 },
    gun:    #{ material: "Gun steel | metal | 0.6 | 0.0008 | | 56585B 6E7073 8C8E90 | rough=0.35 scratch=0.2 | steel" },
    sand:   #{ material: "Dark sand | smooth | 1.9 | 0.0006 | grimy | 6A5D48 776950 83755B | rough=0.5 peel=0.6 | military paint", resolution: 1024 },
    frame:  #{ material: "dark-steel-grimy", scale: 1.4 },
    cast:   "cast-iron",
    bare:   #{ material: "Worn steel | metal | 0.7 | 0.0010 | grimy | 74726E 8C8A85 A3A19B | rough=0.5 scratch=0.2 | steel" },
    chrome: "polished-chrome",
    rubber: "black-rubber-dusty",
    canvas: #{ material: "Tarpaulin | rough | 0.8 | 0.0030 | grimy | 5A5340 6A624C 787058 | detail=5 rough=0.95 | canvas" },
    brass:  "brass-grimy",
    hazard: #{ material: "Warning yellow | smooth | 0.7 | 0.0006 | grimy | 8A6A1C 9A7822 A8862C | rough=0.5 peel=0.6 | paint" },
};
const TEXTURES = skins();

// Joints as [z, y] of the hip, knee, hock and ankle. The left leg steps forward.
const LEG_X = 1.22;
const LEFT = [[0.0, 3.35], [0.92, 2.46], [0.06, 1.24], [0.62, 0.46]];
const RIGHT = [[0.0, 3.35], [0.50, 2.16], [-0.78, 1.36], [-0.42, 0.46]];
const TURN = [0, 3.78, 0];
const SHOULDER_Y = 4.72;
const CANNON = [-1.86, 4.62, 0.15];
const POD = [1.86, 5.12, 0.05];

// Which library materials each object wears.
fn skins() {
    let out = #{};
    let all = #{
        pelvis: "paint sand frame cast bare rubber",
        torso: "paint sand frame cast bare rubber hazard canvas",
        head: "paint sand frame cast bare rubber",
        cannon: "paint sand frame cast bare rubber brass",
        barrels: "frame cast bare",
        missile_pod: "paint sand frame cast bare hazard",
    };
    for s in ["left", "right"] {
        all[s + "_thigh"] = "paint sand frame cast bare chrome rubber";
        all[s + "_shin"] = "paint sand frame cast bare chrome rubber";
        all[s + "_hock"] = "paint frame cast bare chrome rubber";
        all[s + "_foot"] = "paint sand frame cast bare chrome rubber hazard";
        for k in ["toe_in", "toe_out", "heel"] { all[s + "_" + k] = if k == "heel" { "paint frame cast bare rubber" } else { "paint frame cast bare chrome rubber" }; }
    }
    for name in all.keys() {
        for m in all[name].split(" ") {
            // The feet walk in dust, the barrels are oiled.
            let foot = name.contains("foot") || name.contains("toe") || name.contains("heel") || name.contains("hock");
            let skin = if m == "paint" && foot { "low" } else if m == "bare" && name == "barrels" { "gun" } else { m };
            out[name + "/" + m] = global::SKIN[skin];
        }
    }
    out
}

// ---- Vectors and small tools ------------------------------------------------------------

// Rotation that turns +Y toward d.
fn aim(d) {
    let n = vec3(d).normalize();
    rot(acos(n.y.max(-1.0).min(1.0)) * 180.0 / PI(), atan(n.x, n.z) * 180.0 / PI(), 0)
}

// Option of a map, or its usual value.
fn opt(m, k, usual) { if k in m { m[k] } else { usual } }

// Moves every edge of a flat outline inward by d. Outlines run counterclockwise.
fn inset2(p, d) {
    let n = p.len();
    let out = [];
    for i in 0..n {
        let a = p[(i + n - 1) % n]; let b = p[i]; let c = p[(i + 1) % n];
        let ux = b[0] - a[0]; let uy = b[1] - a[1]; let ul = sqrt(ux * ux + uy * uy);
        let vx = c[0] - b[0]; let vy = c[1] - b[1]; let vl = sqrt(vx * vx + vy * vy);
        ux /= ul; uy /= ul; vx /= vl; vy /= vl;
        let k = d / (1.0 + ux * vx + uy * vy).max(0.25);
        out.push([b[0] - (uy + vy) * k, b[1] + (ux + vx) * k]);
    }
    out
}

// A flat outline in space: middle, axes and counterclockwise 2D points seen along `out`.
fn flat(pts, out) {
    let c = vec3(0, 0, 0);
    for p in pts { c += vec3(p); }
    c = c / pts.len();
    let n = vec3(0, 0, 0);
    for i in 0..pts.len() { n += (vec3(pts[i]) - c).cross(vec3(pts[(i + 1) % pts.len()]) - c); }
    let pts = pts;
    if n.dot(vec3(out)) < 0.0 { pts.reverse(); n = n * -1.0; }
    n = n.normalize();
    let x = vec3(pts[1]) - vec3(pts[0]);
    x = (x - n * x.dot(n)).normalize();
    let y = n.cross(x);
    let q = [];
    for p in pts { let d = vec3(p) - c; q.push([d.dot(x), d.dot(y)]); }
    #{ c: c, x: x, y: y, n: n, q: q }
}

// ---- Fasteners and wear -----------------------------------------------------------------

// Hex bolt on its washer; d is the way it points.
fn bolt(o, p, d, r) { bolt(o, p, d, r, "cast"); }
fn bolt(o, p, d, r, washer) {
    let t = aim(d);
    o.lathe([[r * 1.55, -r * 0.2], [r * 1.55, r * 0.18], [r * 1.4, r * 0.28], [0, r * 0.28]], washer, #{ segs: 12, at: p, rot: t });
    o.lathe([[r, r * 0.2], [r, r * 0.85], [r * 0.8, r * 1.02], [0, r * 1.02]], if washer == "cast" { "bare" } else { "cast" }, #{ segs: 6, at: p, rot: t });
}

// Paint chipped to the steel along the rim of a plate. w is how far it may reach.
fn chips(o, f, p, z, b, w) {
    let n = p.len();
    let inner = inset2(p, b);
    let bw = b * 0.7;
    for i in 0..n {
        let a = p[i]; let e = p[(i + 1) % n]; let ia = inner[i]; let ie = inner[(i + 1) % n];
        let dx = e[0] - a[0]; let dy = e[1] - a[1]; let len = sqrt(dx * dx + dy * dy);
        if len < 0.05 { continue; }
        let ix = -dy / len; let iy = dx / len;
        let steps = (len / 0.014).to_int().max(4);
        let run = [];
        for k in 0..=steps {
            let t = k * 1.0 / steps;
            let ox = a[0] + dx * t; let oy = a[1] + dy * t;
            let nx = ia[0] + (ie[0] - ia[0]) * t; let ny = ia[1] + (ie[1] - ia[1]) * t;
            let s = f.c + f.x * ox + f.y * oy;
            let near = (1.0 - t.min(1.0 - t) * len / 0.10).max(0.0);
            let base = perlin3(s * 3.1) * 0.9 + perlin3(s * 17.0) * 0.75 + near * 0.45 - 0.31;
            let up = (base + perlin3(s * 41.0) * 0.7) * w;
            let low = (base + perlin3(s * 37.0 + vec3(9, 3, 5)) * 0.7) * w;
            if k == 0 || k == steps { if near < 0.5 { up = 0.0; low = 0.0; } }
            if up + low <= 0.002 {
                if run.len() > 0 { run.push([s, s, s, s].map(|q| q + f.x * (nx - ox) * 0.5 + f.y * (ny - oy) * 0.5 + f.n * (z - b * 0.5 + 0.0012))); }
                if run.len() > 2 { o.grid(run, "bare", #{ along: f.n }); }
                run = [];
                continue;
            }
            up = up.max(0.0); low = low.max(0.0);
            let lift = 0.0014;
            let r0 = s - (f.x * ix + f.y * iy) * lift + f.n * (z - b - (low - bw).max(0.0));
            let r1 = s - (f.x * ix + f.y * iy) * lift + f.n * (z - b + lift * 0.4);
            let inn = f.c + f.x * nx + f.y * ny;
            let r2 = inn - (f.x * ix + f.y * iy) * lift * 0.4 + f.n * (z + lift);
            let r3 = r2 + (f.x * ix + f.y * iy) * (up - bw).max(0.0);
            // Narrow chips stay on the bevel.
            if low < bw { r1 = r1 + (r2 - r1) * (0.5 - 0.5 * low / bw); r0 = r1; }
            if up < bw { r2 = r2 + (r1 - r2) * (0.5 - 0.5 * up / bw); r3 = r2; }
            run.push([r0, r1, r2, r3]);
        }
        if run.len() > 1 { o.grid(run, "bare", #{ away: f.c - f.n * 0.4 }); }
    }
}

// Armor plate lying on a flat outline of points in space.
// Options: thick, lift, inset (panel gap), bevel, bolts (spacing), r (bolt size), wear.
fn slab(o, pts, out, mat, opts) {
    let f = flat(pts, out);
    let thick = opt(opts, "thick", 0.05);
    let lift = opt(opts, "lift", 0.0);
    let b = opt(opts, "bevel", 0.014).min(thick * 0.44);
    let q = inset2(f.q, opt(opts, "inset", 0.006));
    let z = lift + thick;
    o.plate(q, thick, mat, #{ bevel: b, at: f.c + f.n * (lift + thick * 0.5), rot: facing(f.y, f.n) });
    let wear = opt(opts, "wear", if mat == "paint" || mat == "sand" { 0.026 } else { 0.0 });
    if wear > 0.0 { chips(o, f, q, z, b, wear); }
    let gap = opt(opts, "bolts", 0.0);
    if gap > 0.0 {
        let r = opt(opts, "r", 0.016);
        let rim = inset2(q, b + r * 2.6);
        for i in 0..rim.len() {
            let a = rim[i]; let e = rim[(i + 1) % rim.len()];
            let len = sqrt((e[0] - a[0]) ** 2 + (e[1] - a[1]) ** 2);
            let k = (len / gap).round().to_int().max(1);
            for j in 0..k {
                let t = j * 1.0 / k;
                bolt(o, f.c + f.x * (a[0] + (e[0] - a[0]) * t) + f.y * (a[1] + (e[1] - a[1]) * t) + f.n * z, f.n, r, mat);
            }
        }
    }
    f
}

// ---- Machine elements -------------------------------------------------------------------

// Turned part around an axis: profile of [radius, distance along the axis].
fn turned(o, at, axis, profile, mat, segs) { o.lathe(profile, mat, #{ segs: segs, at: at, rot: aim(axis) }); }

// Drum with chamfered rims, length l from `at` along the axis.
fn drum(o, at, axis, r, l, mat) {
    let c = (r * 0.12).min(l * 0.2);
    turned(o, at, axis, [[0, 0], [r - c, 0], [r, c], [r, l - c], [r - c, l], [0, l]], mat, if r > 0.12 { 56 } else { 28 });
}

// Face of a big joint: race, seal, bolt circle and hub, looking along the axis.
fn bearing(o, at, axis, r, mat) {
    turned(o, at, axis, [[0, 0], [r, 0], [r, 0.045], [r - 0.02, 0.065], [r * 0.83, 0.065], [r * 0.81, 0.04], [r * 0.76, 0.04]], mat, 64);
    turned(o, at, axis, [[r * 0.77, 0.03], [r * 0.77, 0.05], [r * 0.73, 0.056], [r * 0.69, 0.05], [r * 0.69, 0.03]], "rubber", 56);
    turned(o, at, axis, [[r * 0.69, 0.02], [r * 0.69, 0.075], [r * 0.66, 0.085], [r * 0.45, 0.085], [r * 0.43, 0.06], [r * 0.36, 0.06], [0, 0.06]], "cast", 56);
    turned(o, at, axis, [[r * 0.33, 0.05], [r * 0.33, 0.1], [r * 0.29, 0.12], [r * 0.16, 0.12], [r * 0.14, 0.1], [0, 0.1]], "bare", 40);
    let t = aim(axis);
    let n = if r > 0.3 { 12 } else { 8 };
    for i in 0..n {
        let a = i * 2.0 * PI() / n;
        bolt(o, vec3(at) + t * vec3(cos(a) * r * 0.555, 0.085, sin(a) * r * 0.555), axis, r * 0.05);
        if r > 0.3 { let a = a + PI() / n; bolt(o, vec3(at) + t * vec3(cos(a) * r * 0.91, 0.065, sin(a) * r * 0.91), axis, r * 0.034); }
    }
}

// Clevis eye across an axis with its pin.
fn eye(o, at, axis, r, w) {
    let n = vec3(axis).normalize();
    drum(o, vec3(at) - n * (w * 0.5), n, r, w, "cast");
    for s in [-1.0, 1.0] {
        turned(o, vec3(at) + n * (s * w * 0.5), n * s, [[r * 0.62, 0], [r * 0.62, r * 0.3], [r * 0.5, r * 0.42], [0, r * 0.42]], "bare", 20);
    }
}

// Hydraulic cylinder: the sleeve belongs to one object, the chrome rod to the other.
fn piston(sleeve, rod, a, b, r, share) {
    let a = vec3(a); let b = vec3(b);
    let d = (b - a).normalize(); let len = (b - a).length();
    let l = len * share; let x = vec3(1, 0, 0);
    eye(sleeve, a, x, r * 1.15, r * 1.9);
    turned(sleeve, a, d, [[0, r * 0.7], [r * 0.8, r * 0.7], [r * 1.12, r * 1.1], [r * 1.12, r * 1.9], [r, r * 2.0], [r, l - r * 1.5], [r * 1.18, l - r * 1.4],
        [r * 1.18, l - r * 0.3], [r * 1.05, l - r * 0.15], [r * 0.8, l], [r * 0.6, l], [r * 0.6, l - r]], "frame", 32);
    turned(sleeve, a, d, [[r * 1.02, l * 0.52], [r * 1.09, l * 0.52 + 0.006], [r * 1.09, l * 0.52 + 0.03], [r * 1.02, l * 0.52 + 0.036]], "bare", 32);
    turned(rod, a, d, [[0, l - r * 2.0], [r * 0.56, l - r * 2.0], [r * 0.56, len - r * 1.5], [0, len - r * 1.5]], "chrome", 32);
    turned(rod, a, d, [[0, len - r * 1.9], [r * 0.74, len - r * 1.9], [r * 0.8, len - r * 1.75], [r * 0.8, len - r * 0.6], [0, len - r * 0.6]], "cast", 24);
    eye(rod, b, x, r * 0.95, r * 1.7);
    // Oil line along the sleeve.
    let side = d.cross(x).normalize();
    let p = |t, k| a + d * t + side * k;
    sleeve.tube(smooth_path([p.call(r * 1.6, r), p.call(r * 1.6, r * 1.5), p.call(r * 2.4, r * 1.55), p.call(l - r * 2.0, r * 1.55), p.call(l - r, r * 1.5), p.call(l - r, r)], 1), r * 0.16, "bare", #{ segs: 8 });
}

// Warning strip on a quad a b c d (a to b is the long side): yellow plate, black diagonals.
fn stripes(o, q, out, thick) {
    let q = q.map(|p| vec3(p));
    slab(o, q, out, "hazard", #{ thick: thick, bevel: 0.004, inset: 0.0, wear: 0.022 });
    let f = flat(q, out);
    let len = (q[1] - q[0]).length(); let h = (q[3] - q[0]).length();
    let u = (q[1] - q[0]) / len; let v = (q[3] - q[0]) / h;
    let m = 0.012; let w = h * 0.42; let tall = h - 2.0 * m;
    let n = ((len - 2.0 * m - tall + w * 0.9) / (2.0 * w)).to_int();
    let start = (len - tall - (2 * n - 1) * w) * 0.5;
    for i in 0..n {
        let a = start + i * 2.0 * w;
        slab(o, [q[0] + u * a + v * m, q[0] + u * (a + w) + v * m, q[0] + u * (a + w + tall) + v * (h - m), q[0] + u * (a + tall) + v * (h - m)], out, "black", #{ thick: 0.002, lift: thick, bevel: 0.0005, inset: 0.0 });
    }
}

// Hose with swaged ends. ribs adds the rings of a protected line.
fn hose(o, pts, r, mat, ribs) {
    let path = smooth_path(pts, 3);
    o.tube(path, r, mat, #{ segs: 14 });
    let n = path.len();
    for e in [[path[0], path[1]], [path[n - 1], path[n - 2]]] {
        turned(o, e[0], vec3(e[1]) - vec3(e[0]), [[0, -r * 0.6], [r * 1.5, -r * 0.6], [r * 1.5, r * 0.9], [r * 1.25, r * 1.1], [r * 1.25, r * 3.2], [r, r * 3.5]], "bare", 12);
    }
    if ribs > 0.0 {
        let walked = 0.0;
        for i in 0..n - 1 {
            let a = vec3(path[i]); let d = vec3(path[i + 1]) - a; let len = d.length();
            while walked < len {
                turned(o, a + d * (walked / len), d, [[r * 0.95, -r * 0.24], [r * 1.18, -r * 0.14], [r * 1.18, r * 0.14], [r * 0.95, r * 0.24]], mat, 14);
                walked += ribs;
            }
            walked -= len;
        }
    }
}

// Bundle of thin cables that follow one path, held by clamps.
fn loom(o, pts, r, count) {
    for i in 0..count {
        let a = i * 2.0 * PI() / count;
        let k = r * 1.15;
        hose(o, pts.map(|p| vec3(p) + vec3(cos(a) * k, sin(a) * k, sin(a + 1.0) * k)), r, "rubber", 0.0);
    }
    let path = smooth_path(pts, 2);
    for t in [0.3, 0.7] {
        let i = (t * path.len()).to_int();
        turned(o, path[i], vec3(path[i + 1]) - vec3(path[i]), [[r * 2.0, -r], [r * 2.6, -r], [r * 2.6, r], [r * 2.0, r]], "cast", 16);
    }
}

// Grab handle: rod with two feet on a surface.
fn handle(o, a, b, out, h, r) {
    let a = vec3(a); let b = vec3(b); let n = vec3(out).normalize() * h; let d = (b - a) * 0.12;
    o.tube(smooth_path([a, a + n * 0.8, a + n + d, b + n - d, b + n * 0.8, b], 1), r, "bare", #{ segs: 10 });
    for p in [a, b] { turned(o, p, out, [[r * 2.4, -0.004], [r * 2.4, r * 0.5], [r * 1.9, r * 0.8], [0, r * 0.8]], "cast", 14); }
}

// Lamp in an armored hood; k is its radius.
fn lamp(o, at, d, k) {
    turned(o, at, d, [[0, -k * 1.3], [k * 0.8, -k * 1.2], [k * 1.2, -k * 0.5], [k * 1.2, k * 0.55], [k * 1.05, k * 0.62], [k * 0.95, k * 0.3]], "cast", 32);
    turned(o, at, d, [[k, k * 0.2], [k * 0.7, k * 0.32], [0, k * 0.38]], "lamp", 28);
    let t = aim(d);
    for s in [-0.45, 0.45] { o.tube([vec3(at) + t * vec3(s * k, k * 0.55, -k * 1.05), vec3(at) + t * vec3(s * k, k * 0.6, k * 1.05)], k * 0.07, "bare", #{ segs: 6 }); }
}

// Louvered opening: x and y are half sizes along the axes of the panel.
fn grille(o, c, right, out, hx, hy, slats) {
    let c = vec3(c); let n = vec3(out).normalize();
    let x = vec3(right).normalize(); let y = n.cross(x);
    let at = |u, v, w| c + x * u + y * v + n * w;
    o.box([0, 0, 0], [hx * 2.0, hy * 2.0, 0.01], "black", #{ at: at.call(0.0, 0.0, 0.004), rot: facing(y, n) });
    let t = 0.028;
    for s in [-1.0, 1.0] {
        o.box([0, 0, 0], [hx * 2.0 + t * 2.0, t, 0.06], "frame", #{ bevel: 0.006, at: at.call(0.0, s * (hy + t * 0.5), 0.028), rot: facing(y, n) });
        o.box([0, 0, 0], [t, hy * 2.0, 0.06], "frame", #{ bevel: 0.006, at: at.call(s * (hx + t * 0.5), 0.0, 0.028), rot: facing(y, n) });
        for u in [-1.0, 1.0] { bolt(o, at.call(u * (hx + t * 0.5), s * (hy + t * 0.5), 0.058), n, 0.008); }
    }
    for i in 0..slats {
        let v = (i + 0.5) / slats * 2.0 * hy - hy;
        o.box([0, 0, 0], [hx * 2.0, hy * 2.0 / slats * 0.98, 0.009], "paint", #{ at: at.call(0.0, v, 0.034), rot: facing(y * 0.8 - n * 0.6, n * 0.8 + y * 0.6) });
    }
    o.box([0, 0, 0], [0.014, hy * 2.0, 0.012], "bare", #{ at: at.call(0.0, 0.0, 0.05), rot: facing(y, n) });
}

// Tow shackle: lug, bow and pin. d is the way the bow hangs.
fn shackle(o, at, d, out, k) {
    let p = vec3(at); let d = vec3(d).normalize(); let n = vec3(out).normalize(); let x = d.cross(n);
    o.box([0, 0, 0], [k * 0.6, k * 1.6, k * 1.4], "cast", #{ bevel: k * 0.12, at: p + n * k * 0.5, rot: facing(d, n) });
    let q = p + n * k * 0.9;
    let bow = [];
    for i in 0..=12 { let a = i / 12.0 * PI(); bow.push(q + x * (cos(a) * k * 0.75) + d * (k * 0.5 + sin(a) * k * 1.1)); }
    o.tube([q + x * k * 0.55] + bow + [q - x * k * 0.55], k * 0.2, "red", #{ segs: 12 });
    drum(o, q - x * k * 1.0, x, k * 0.22, k * 2.0, "bare");
}

// Reactive armor: rows of blocks over a quad a b c d (a to b is one row). `gone` lists lost blocks.
fn blocks(o, q, out, nu, nv, thick, gone) {
    let q = q.map(|p| vec3(p));
    let at = |u, v| lerp(lerp(q[0], q[1], u), lerp(q[3], q[2], u), v);
    let base = flat(q, out);
    for j in 0..nv { for i in 0..nu {
        let c = [at.call(i * 1.0 / nu, j * 1.0 / nv), at.call((i + 1.0) / nu, j * 1.0 / nv), at.call((i + 1.0) / nu, (j + 1.0) / nv), at.call(i * 1.0 / nu, (j + 1.0) / nv)];
        let m = (c[0] + c[1] + c[2] + c[3]) / 4.0;
        if (j * nu + i) in gone {
            // Bare studs and rust where a block was lost.
            slab(o, c, out, "cast", #{ thick: 0.012, bevel: 0.003, inset: 0.02 });
            for s in [0.2, 0.8] { turned(o, lerp(c[0], c[2], s) + base.n * 0.01, base.n, [[0.011, 0], [0.011, 0.045], [0, 0.047]], "bare", 10); }
            continue;
        }
        slab(o, c, out, "paint", #{ thick: thick * random(0.94, 1.03), bevel: 0.013, inset: 0.009 });
        for s in [0.17, 0.83] { bolt(o, lerp(c[0], c[2], s) + base.n * thick * 1.03, base.n, 0.010, "paint"); }
        turned(o, m + base.n * thick, base.n, [[0.024, 0], [0.024, 0.004], [0.019, 0.006], [0.017, 0.002], [0, 0.002]], "cast", 20);
    } }
}

// Service cover: raised frame, lid with a pressed field, two hinges and a latch.
fn cover(o, c, right, out, hx, hy, mat) {
    let c = vec3(c); let n = vec3(out).normalize(); let x = vec3(right).normalize(); let y = n.cross(x);
    let k = 0.03;
    let shape = |w, h, e| [[-w + e, -h], [w - e, -h], [w, -h + e], [w, h - e], [w - e, h], [-w + e, h], [-w, h - e], [-w, -h + e]].map(|p| c + x * p[0] + y * p[1]);
    slab(o, shape.call(hx + 0.018, hy + 0.018, k), n, "frame", #{ thick: 0.012, bevel: 0.004, inset: 0.0 });
    slab(o, shape.call(hx, hy, k), n, mat, #{ thick: 0.028, bevel: 0.007, inset: 0.0 });
    slab(o, shape.call(hx * 0.74, hy * 0.68, k * 0.7), n, mat, #{ thick: 0.008, lift: 0.028, bevel: 0.0035, inset: 0.0, wear: 0.012 });
    for s in [-0.62, 0.62] {
        o.box([0, 0, 0], [0.06, 0.035, 0.012], "cast", #{ bevel: 0.003, at: c + x * (hx * s) + y * (hy - 0.012) + n * 0.03, rot: facing(y, n) });
        drum(o, c + x * (hx * s - 0.035) + y * (hy + 0.012) + n * 0.03, x, 0.012, 0.07, "bare");
    }
    turned(o, c - y * (hy * 0.82) + n * 0.027, n, [[0.022, 0], [0.022, 0.006], [0.018, 0.009], [0, 0.009]], "bare", 18);
    o.box([0, 0, 0], [0.055, 0.012, 0.01], "cast", #{ bevel: 0.003, at: c - y * (hy * 0.82) + n * 0.041, rot: facing(y, n) });
}

// Rolled tarpaulin with two straps.
fn roll(o, a, b, r) {
    let a = vec3(a); let b = vec3(b); let d = b - a; let u = d.normalize();
    let e = u.cross(vec3(0, 1, 0)).normalize(); let f = e.cross(u);
    let rows = [];
    for i in 0..=44 {
        let t = i / 44.0;
        let pinch = 1.0 - 0.13 * exp(0.0 - ((t - 0.25) / 0.03) ** 2) - 0.13 * exp(0.0 - ((t - 0.75) / 0.03) ** 2);
        let row = [];
        for k in 0..40 {
            let w = k / 40.0 * 2.0 * PI();
            let q = vec3(cos(w), sin(w), t * 5.0);
            let end = if i == 0 || i == 44 { 0.86 } else { 1.0 };
            let rr = r * pinch * end * (1.0 + 0.07 * perlin3(q * vec3(1.6, 1.6, 1.0)) + 0.045 * perlin3(q * vec3(5.0, 5.0, 0.7)) + 0.04 * (k / 40.0));
            row.push(a + d * t + e * (cos(w) * rr) + f * (sin(w) * rr));
        }
        rows.push(row);
    }
    o.rings(rows, "canvas");
    for t in [0.25, 0.75] {
        turned(o, a + d * t, u, [[r * 0.86, -0.022], [r * 0.95, -0.022], [r * 0.95, 0.022], [r * 0.86, 0.022]], "rubber", 36);
        o.box([0, 0, 0], [0.06, 0.05, 0.02], "bare", #{ bevel: 0.004, at: a + d * t - e * (r * 0.97), rot: facing([0, 1, 0], e) });
    }
}

// Fuel can.
fn can(o, at, out, k) {
    let n = vec3(out).normalize(); let at = vec3(at); let up = vec3(0, 1, 0); let x = up.cross(n);
    let t = facing(up, n);
    o.plate([[-0.17, -0.23], [0.17, -0.23], [0.17, 0.14], [0.09, 0.23], [-0.17, 0.23]].map(|p| [p[0] * k, p[1] * k]), 0.16 * k, "sand", #{ bevel: 0.03 * k, at: at, rot: t });
    for s in [-1.0, 1.0] { o.tube([at + (x * -0.12 + up * (-0.17 * s) + n * 0.079) * k, at + (x * 0.12 + up * (0.13 * s) + n * 0.079) * k], 0.012 * k, "sand", #{ segs: 8 }); }
    for s in [-0.04, 0.0, 0.04] { o.tube(smooth_path([at + (x * -0.13 + up * 0.22 + n * s) * k, at + (x * -0.12 + up * 0.28 + n * s) * k, at + (x * 0.0 + up * 0.28 + n * s) * k, at + (x * 0.02 + up * 0.22 + n * s) * k], 1), 0.009 * k, "sand", #{ segs: 8 }); }
    drum(o, at + (x * 0.12 + up * 0.17) * k, x * 0.7 + up * 0.7, 0.035 * k, 0.05 * k, "cast");
    for y in [-0.12, 0.06] { o.box([0, 0, 0], [0.38 * k, 0.03, 0.175 * k], "rubber", #{ bevel: 0.004, at: at + up * (y * k), rot: t }); }
}

// ---- Markings ---------------------------------------------------------------------------

// Stencil strokes on a field 2 wide and 4 high.
fn glyph(c) {
    switch c {
        "0" => [[0, 0.5, 0, 3.5], [2, 0.5, 2, 3.5], [0.5, 4, 1.5, 4], [0.5, 0, 1.5, 0]],
        "7" => [[0, 4, 2, 4], [1.9, 3.5, 0.9, 0]],
        "4" => [[0, 4, 0, 2], [0.4, 1.7, 1.5, 1.7], [2, 4, 2, 0]],
        "A" => [[0, 0, 0, 3.5], [2, 0, 2, 3.5], [0.5, 4, 1.5, 4], [0.5, 1.8, 1.5, 1.8]],
        "D" => [[0, 0, 0, 4], [0.5, 4, 1.4, 4], [2, 3.4, 2, 0.6], [0.5, 0, 1.4, 0]],
        "E" => [[0, 0, 0, 4], [0.5, 4, 2, 4], [0.5, 2, 1.6, 2], [0.5, 0, 2, 0]],
        "G" => [[0, 0.5, 0, 3.5], [0.5, 4, 2, 4], [0.5, 0, 1.6, 0], [2, 0, 2, 1.8]],
        "N" => [[0, 0, 0, 4], [2, 0, 2, 4], [0.45, 3.6, 1.55, 0.5]],
        "O" => [[0, 0.5, 0, 3.5], [2, 0.5, 2, 3.5], [0.5, 4, 1.5, 4], [0.5, 0, 1.5, 0]],
        "P" => [[0, 0, 0, 4], [0.5, 4, 1.6, 4], [2, 3.6, 2, 2.4], [0.5, 2, 1.6, 2]],
        "R" => [[0, 0, 0, 4], [0.5, 4, 1.6, 4], [2, 3.6, 2, 2.4], [0.5, 2, 1.6, 2], [1.2, 1.6, 2, 0]],
        "S" => [[0.5, 4, 2, 4], [0, 3.6, 0, 2.4], [0.4, 2, 1.6, 2], [2, 1.6, 2, 0.4], [0, 0, 1.5, 0]],
        "T" => [[0, 4, 2, 4], [1, 3.5, 1, 0]],
        "W" => [[0, 4, 0, 0.5], [2, 4, 2, 0.5], [1, 2.6, 1, 0.5], [0.3, 0, 0.8, 0], [1.2, 0, 1.7, 0]],
        "-" => [[0.4, 2, 1.6, 2]],
        _ => [],
    }
}

// Sprayed text, middle at `at`, h high, on a surface that faces `out`.
fn stencil(o, text, at, up, out, h, mat) {
    let n = vec3(out).normalize();
    let y = vec3(up); y = (y - n * y.dot(n)).normalize();
    let x = y.cross(n);
    let k = h / 4.0; let w = k * 0.58;
    let left = -(text.len() * 3.0 - 1.0) * k / 2.0;
    let i = 0;
    for c in text.chars() {
        for s in glyph(c.to_string()) {
            let a = [left + (i * 3.0 + s[0]) * k, (s[1] - 2.0) * k]; let b = [left + (i * 3.0 + s[2]) * k, (s[3] - 2.0) * k];
            let dx = b[0] - a[0]; let dy = b[1] - a[1]; let l = sqrt(dx * dx + dy * dy);
            let ux = dx / l * w * 0.5; let uy = dy / l * w * 0.5;
            let q = [[a[0] - ux - uy, a[1] - uy + ux], [a[0] - ux + uy, a[1] - uy - ux], [b[0] + ux + uy, b[1] + uy - ux], [b[0] + ux - uy, b[1] + uy + ux]];
            o.plate(q, 0.003, mat, #{ at: vec3(at) + n * 0.001, rot: facing(y, n) });
        }
        i += 1;
    }
}

// ---- Legs -------------------------------------------------------------------------------

// Coordinates along a leg bone: t from joint a (0) to joint b (1), s meters toward the front,
// x across the leg.
fn bone(a, b) {
    let a = vec3(0, a[1], a[0]); let b = vec3(0, b[1], b[0]);
    let d = b - a; let u = d.normalize(); let f = vec3(0, -u.z, u.y);
    if f.z < 0.0 { f = f * -1.0; }
    |t, s, x| a + d * t + f * s + vec3(x, 0, 0)
}

// Plate in the side plane of a bone, from x0 outward to x1.
fn cheek(o, at, outline, x0, x1, mat, opts) {
    let side = if x1 > x0 { 1.0 } else { -1.0 };
    opts.thick = abs(x1 - x0);
    slab(o, outline.map(|p| at.call(p[0], p[1], x0)), [side, 0, 0], mat, opts)
}

// Bent armor around the front (dir 1) or back (dir -1) of a bone. Rows from top to bottom:
// [t, half width of the face, its s, half width of the sides, their s].
fn shroud(o, at, xc, rows, dir, mat, opts) {
    let mid = at.call(0.5, 0.0, xc);
    let first = mat;
    for i in 0..rows.len() - 1 {
        let a = rows[i]; let b = rows[i + 1];
        let mat = if i > 0 { opt(opts, "second", first) } else { first };
        slab(o, [at.call(a[0], a[2], xc - a[1]), at.call(a[0], a[2], xc + a[1]), at.call(b[0], b[2], xc + b[1]), at.call(b[0], b[2], xc - b[1])],
            at.call(0.5, dir, xc) - mid, mat, opts);
        for s in [-1.0, 1.0] {
            slab(o, [at.call(a[0], a[2], xc + s * a[1]), at.call(a[0], a[4], xc + s * a[3]), at.call(b[0], b[4], xc + s * b[3]), at.call(b[0], b[2], xc + s * b[1])],
                at.call(0.5, 0.6 * dir, xc + s) - mid, mat, opts);
        }
    }
}

fn thigh(o, pel, j, x, s) {
    let at = bone(j[0], j[1]);
    // Hip cylinder from the front of the pelvis to the inside of the thigh.
    let q = at.call(0.62, 0.12, x - s * 0.36);
    piston(pel, o, [s * 0.66, 2.98, 0.34], q, 0.062, 0.55);
    drum(pel, [s * 0.44, 2.98, 0.34], [s, 0, 0], 0.075, 0.2, "cast");
    drum(o, at.call(0.62, 0.12, x - s * 0.38), [s, 0, 0], 0.05, 0.2, "cast");
    // Frame: two cheeks tied by tubes, open in the middle.
    for k in [-1.0, 1.0] {
        cheek(o, at, [[-0.16, 0.2], [0.1, 0.33], [0.62, 0.27], [1.06, 0.2], [1.13, -0.02], [1.02, -0.2], [0.6, -0.2], [0.08, -0.3], [-0.16, -0.16]], x + k * 0.13, x + k * 0.22, "frame", #{ bevel: 0.018 });
    }
    for q in [[0.34, 0.14], [0.36, -0.12], [0.62, 0.12], [0.66, -0.1]] { drum(o, at.call(q[0], q[1], x - 0.15), [1, 0, 0], 0.05, 0.3, "cast"); }
    drum(o, at.call(0.0, 0.0, x - 0.2), [1, 0, 0], 0.34, 0.4, "cast");
    drum(o, at.call(1.0, 0.0, x - 0.36), [1, 0, 0], 0.2, 0.72, "cast");
    for k in [-1.0, 1.0] { bearing(o, at.call(1.0, 0.0, x + k * 0.34), [k, 0, 0], 0.235, "frame"); }
    bearing(o, at.call(0.0, 0.0, x + s * 0.225), [s, 0, 0], 0.4, "paint");
    // Armor: bent front shroud, outer cheek in two layers, lower guard.
    shroud(o, at, x, [[0.14, 0.17, 0.44, 0.3, 0.27], [0.5, 0.19, 0.46, 0.32, 0.27], [0.8, 0.15, 0.36, 0.27, 0.23]], 1, "paint", #{ wear: 0.034, thick: 0.05, bolts: 0.24, r: 0.013 });
    cheek(o, at, [[0.36, 0.25], [0.78, 0.2], [0.8, -0.05], [0.7, -0.22], [0.42, -0.26], [0.33, -0.05]], x + s * 0.225, x + s * 0.3, "paint", #{ bevel: 0.022, bolts: 0.26, r: 0.015 });
    cheek(o, at, [[0.44, 0.12], [0.68, 0.09], [0.68, -0.05], [0.6, -0.14], [0.46, -0.15]], x + s * 0.3, x + s * 0.33, "sand", #{ bevel: 0.01 });
    stencil(o, "07", at.call(0.565, -0.02, x + s * 0.331), at.call(0.0, 0.0, 0.0) - at.call(1.0, 0.0, 0.0), [s, 0, 0], 0.14, "mark");
    shroud(o, at, x, [[0.4, 0.14, -0.3, 0.22, -0.2], [0.78, 0.12, -0.27, 0.2, -0.17]], -1, "paint", #{ thick: 0.04 });
    // Curved guard over the hip bearing.
    let ring = |a, r, dx| vec3(x + dx, j[0][1] + sin(radians(a)) * r, j[0][0] + cos(radians(a)) * r);
    let step = 32.0;
    for i in 0..4 {
        let a = 36.0 + i * step; let r = 0.485;
        let w = if i == 0 { 0.25 } else { 0.29 }; let v = if i == 3 { 0.2 } else { 0.29 };
        slab(o, [ring.call(a, r, -w), ring.call(a, r, w), ring.call(a + step, r, v), ring.call(a + step, r, -v)], ring.call(a + step / 2, 1.0, 0.0) - ring.call(0.0, 0.0, 0.0), if i == 1 { "sand" } else { "paint" }, #{ thick: 0.05, bevel: 0.016, bolts: 0.26, r: 0.013 });
    }
    for a in [60.0, 120.0] { for k in [-1.0, 1.0] { o.tube([ring.call(a, 0.3, k * 0.17), ring.call(a, 0.48, k * 0.2)], 0.035, "cast", #{ segs: 14 }); } }
    // Lines from the hip to the knee.
    for k in [0.0, 0.055] {
        hose(o, [at.call(0.08, -0.3 - k, x - s * 0.24), at.call(0.25, -0.36 - k, x - s * 0.27), at.call(0.6, -0.3 - k, x - s * 0.27), at.call(0.88, -0.12 - k, x - s * 0.27)], 0.021, "rubber", 0.0);
    }
    hose(o, [at.call(0.05, 0.3, x - s * 0.25), at.call(0.3, 0.2, x - s * 0.28), at.call(0.7, 0.16, x - s * 0.28), at.call(0.9, 0.05, x - s * 0.27)], 0.028, "rubber", 0.022);
}

fn shin(o, th, j, x, s) {
    let at = bone(j[1], j[2]); let up = bone(j[0], j[1]);
    for k in [-1.0, 1.0] {
        cheek(o, at, [[-0.09, 0.17], [0.08, 0.24], [0.35, 0.22], [0.8, 0.14], [1.06, 0.13], [1.11, 0.0], [1.05, -0.13], [0.8, -0.13], [0.3, -0.24], [0.06, -0.26], [-0.09, -0.14]], x + k * 0.235, x + k * 0.32, "frame", #{ bevel: 0.016 });
    }
    o.box([0, 0, 0], [0.42, 0.62, 0.2], "cast", #{ bevel: 0.03, at: at.call(0.5, 0.02, x), rot: facing(at.call(0.0, 0.0, 0.0) - at.call(1.0, 0.0, 0.0), at.call(0.0, 1.0, 0.0) - at.call(0.0, 0.0, 0.0)) });
    drum(o, at.call(1.0, 0.0, x - 0.32), [1, 0, 0], 0.15, 0.64, "cast");
    for k in [-1.0, 1.0] { bearing(o, at.call(1.0, 0.0, x + k * 0.32), [k, 0, 0], 0.17, "frame"); }
    // Greave: three bent steps, then calf plates.
    shroud(o, at, x, [[0.17, 0.2, 0.37, 0.38, 0.2], [0.42, 0.23, 0.42, 0.42, 0.18]], 1, "paint", #{ thick: 0.055, bolts: 0.24, r: 0.014 });
    shroud(o, at, x, [[0.43, 0.22, 0.4, 0.41, 0.17], [0.74, 0.17, 0.3, 0.35, 0.12]], 1, "sand", #{ thick: 0.05, bolts: 0.3, r: 0.014 });
    shroud(o, at, x, [[0.75, 0.16, 0.27, 0.34, 0.11], [0.9, 0.13, 0.22, 0.31, 0.09]], 1, "paint", #{ thick: 0.045 });
    for k in [-1.0, 1.0] {
        cheek(o, at, [[0.2, 0.15], [0.44, 0.13], [0.72, 0.07], [0.7, -0.1], [0.42, -0.19], [0.2, -0.23]], x + k * 0.325, x + k * 0.39, "paint", #{ bevel: 0.02, bolts: 0.3, r: 0.014 });
    }
    grille(o, at.call(0.45, -0.03, x + s * 0.392), at.call(1.0, 0.0, 0.0) - at.call(0.0, 0.0, 0.0), [s, 0, 0], 0.15, 0.06, 5);
    blocks(o, [at.call(0.19, 0.43, x - 0.17), at.call(0.19, 0.43, x + 0.17), at.call(0.4, 0.475, x + 0.19), at.call(0.4, 0.475, x - 0.19)], at.call(0.0, 1.0, 0.0) - at.call(0.0, 0.0, 0.0), 2, 2, 0.055, if s > 0.0 { [] } else { [1] });
    // Conduit down the outer corner, held by clips.
    let run = [0.16, 0.24, 0.5, 0.74, 0.8].map(|t| at.call(t, if t < 0.2 || t > 0.78 { 0.02 } else { 0.21 - 0.09 * t }, x + s * 0.44));
    hose(o, run, 0.017, "rubber", 0.0);
    for t in [0.3, 0.5, 0.68] { o.box([0, 0, 0], [0.05, 0.03, 0.07], "cast", #{ bevel: 0.006, at: at.call(t, 0.21 - 0.09 * t, x + s * 0.425), rot: facing(at.call(0.0, 0.0, 0.0) - at.call(1.0, 0.0, 0.0), at.call(0.0, 1.0, 0.0) - at.call(0.0, 0.0, 0.0)) }); }
    // Knee cap around the joint, on two arms.
    shroud(o, at, x, [[-0.17, 0.12, 0.3, 0.26, 0.16], [-0.03, 0.2, 0.39, 0.4, 0.17], [0.16, 0.17, 0.43, 0.36, 0.24]], 1, "paint", #{ second: "sand", wear: 0.034, thick: 0.06, bevel: 0.02, bolts: 0.24, r: 0.013 });
    for k in [-1.0, 1.0] { o.tube([at.call(0.1, 0.18, x + k * 0.26), at.call(0.05, 0.36, x + k * 0.16)], 0.03, "cast", #{ segs: 12 }); }
    // Rungs for the crew.
    for t in [0.56, 0.68] { handle(o, at.call(t, 0.03, x + s * 0.392), at.call(t + 0.012, -0.12, x + s * 0.392), [s, 0, 0], 0.06, 0.013); }
    // Two knee cylinders behind the bone and lines to the hock.
    for k in [-1.0, 1.0] { piston(th, o, up.call(0.3, -0.36, x + k * 0.1), at.call(0.36, -0.24, x + k * 0.1), 0.065, 0.56); }
    for k in [-1.0, 1.0] { drum(o, at.call(0.36, -0.24, x + k * 0.02), [k, 0, 0], 0.045, 0.26, "cast"); }
    loom(o, [at.call(0.06, -0.24, x - s * 0.3), at.call(0.3, -0.3, x - s * 0.36), at.call(0.65, -0.22, x - s * 0.36), at.call(0.93, -0.1, x - s * 0.34)], 0.013, 4);
}

fn hock(o, sh, j, x, s) {
    let at = bone(j[2], j[3]); let up = bone(j[1], j[2]);
    cheek(o, at, [[-0.14, 0.12], [0.1, 0.17], [0.75, 0.13], [1.1, 0.12], [1.14, -0.08], [1.0, -0.14], [0.3, -0.2], [0.0, -0.16], [-0.14, -0.09]], x - 0.13, x + 0.13, "frame", #{ bevel: 0.03 });
    for k in [-1.0, 1.0] {
        cheek(o, at, [[0.0, 0.12], [0.2, 0.13], [0.74, 0.09], [0.8, 0.0], [0.74, -0.09], [0.24, -0.14], [0.0, -0.12]], x + k * 0.13, x + k * 0.2, "cast", #{ bevel: 0.02 });
        cheek(o, at, [[0.26, 0.12], [0.72, 0.09], [0.72, -0.07], [0.3, -0.13]], x + k * 0.2, x + k * 0.25, "paint", #{ bevel: 0.016, bolts: 0.3, r: 0.012 });
    }
    drum(o, at.call(1.0, 0.0, x - 0.26), [1, 0, 0], 0.13, 0.52, "cast");
    for k in [-1.0, 1.0] { bearing(o, at.call(1.0, 0.0, x + k * 0.25), [k, 0, 0], 0.15, "frame"); }
    shroud(o, at, x, [[0.2, 0.12, 0.27, 0.23, 0.14], [0.55, 0.13, 0.26, 0.24, 0.12], [0.8, 0.1, 0.2, 0.2, 0.09]], 1, "paint", #{ wear: 0.036, thick: 0.045, bolts: 0.3, r: 0.012 });
    shroud(o, at, x, [[0.05, 0.1, -0.25, 0.18, -0.15], [0.6, 0.09, -0.21, 0.16, -0.12]], -1, "paint", #{ thick: 0.04 });
    piston(sh, o, up.call(0.62, 0.19, x), at.call(0.3, 0.2, x), 0.05, 0.55);
}

fn foot(o, hk, j, x, s) {
    let a = j[3]; let z = a[0]; let y = a[1];
    let P = |dx, py, dz| vec3(x + dx, py, z + dz);
    // Ankle fork and the arch over the sole.
    for k in [-1.0, 1.0] {
        slab(o, [P.call(k * 0.31, 0.2, -0.32), P.call(k * 0.31, 0.2, 0.34), P.call(k * 0.31, 0.42, 0.17), P.call(k * 0.31, y + 0.15, 0.08), P.call(k * 0.31, y + 0.15, -0.09), P.call(k * 0.31, 0.42, -0.18)], [k, 0, 0], "cast", #{ thick: 0.09, bevel: 0.02 });
        bearing(o, P.call(k * 0.4, y, 0.0), [k, 0, 0], 0.13, "frame");
        slab(o, [P.call(k * 0.44, 0.12, -0.36), P.call(k * 0.44, 0.12, 0.38), P.call(k * 0.44, 0.28, 0.32), P.call(k * 0.44, 0.33, 0.16), P.call(k * 0.44, 0.33, -0.14), P.call(k * 0.44, 0.28, -0.3)], [k, 0, 0], "paint", #{ thick: 0.05, bevel: 0.016, bolts: 0.3, r: 0.012 });
    }
    o.box([0, 0, 0], [0.88, 0.2, 0.84], "frame", #{ bevel: 0.03, at: P.call(0.0, 0.17, 0.0) });
    o.box([0, 0, 0], [0.82, 0.08, 0.8], "rubber", #{ bevel: 0.015, at: P.call(0.0, 0.042, 0.0) });
    slab(o, [P.call(-0.3, 0.27, 0.4), P.call(0.3, 0.27, 0.4), P.call(0.24, 0.4, 0.2), P.call(-0.24, 0.4, 0.2)], [0, 0.8, 1], "sand", #{ thick: 0.05, bolts: 0.25, r: 0.012 });
    slab(o, [P.call(-0.3, 0.27, -0.38), P.call(0.3, 0.27, -0.38), P.call(0.24, 0.4, -0.2), P.call(-0.24, 0.4, -0.2)], [0, 0.8, -1], "paint", #{ thick: 0.05 });
    stripes(o, [P.call(-0.36, 0.1, 0.425), P.call(0.36, 0.1, 0.425), P.call(0.36, 0.23, 0.425), P.call(-0.36, 0.23, 0.425)], [0, 0, 1], 0.02);
    // Ankle cylinder.
    let up = bone(j[2], j[3]);
    piston(hk, o, up.call(0.34, -0.23, x), P.call(0.0, 0.36, -0.3), 0.045, 0.55);
    for k in [-1.0, 1.0] {
        drum(hk, up.call(0.2, -0.06, x + k * 0.2), [k, 0, 0], 0.055, 0.2, "cast");
        piston(hk, o, up.call(0.2, -0.06, x + k * 0.37), P.call(k * 0.47, 0.37, 0.2), 0.036, 0.56);
        drum(o, P.call(k * 0.36, 0.37, 0.2), [k, 0, 0], 0.034, 0.14, "cast");
        // Lines from the ankle to the toes.
        hose(o, [P.call(k * 0.12, 0.36, 0.27), P.call(k * 0.12, 0.44, 0.36), P.call(k * 0.17, 0.38, 0.5), P.call(k * 0.2, 0.25, 0.52)], 0.016, "rubber", 0.014);
    }
    stencil(o, "NO STEP", P.call(0.0, 0.395, 0.345), [0, 1, -1], [0, 0.838, 0.545], 0.05, "black");
}

// A toe with its pivot at the root; it points along yaw in degrees.
fn toe(name, ft, x, j, side, yaw, len, w) {
    let o = object("t");
    let S = |z, y, k| vec3(k, y, z);
    // Core, sole and two armor steps.
    slab(o, [S.call(-0.1, 0.1, -w * 0.4), S.call(-0.1, 0.24, -w * 0.4), S.call(len * 0.5, 0.21, -w * 0.4), S.call(len * 0.92, 0.12, -w * 0.4), S.call(len * 0.92, 0.08, -w * 0.4)], [1, 0, 0], "frame", #{ thick: w * 0.8, bevel: 0.015 });
    drum(o, [-w * 0.5, 0.2, 0.0], [1, 0, 0], 0.095, w, "cast");
    for k in [-1.0, 1.0] { bearing(o, [k * w * 0.47, 0.2, 0.0], [k, 0, 0], 0.095, "frame"); }
    o.box([0, 0, 0], [w * 0.86, 0.07, len * 0.82], "rubber", #{ bevel: 0.014, at: [0, 0.037, len * 0.5] });
    for i in 0..4 { o.box([0, 0, 0], [w * 0.9, 0.03, 0.05], "rubber", #{ bevel: 0.006, at: [0, 0.016, len * (0.2 + i * 0.2)] }); }
    shroud(o, |t, k, q| vec3(q, 0.08 + k, t * len), 0.0, [[0.16, w * 0.34, 0.2, w * 0.54, 0.02], [0.55, w * 0.32, 0.17, w * 0.52, 0.0]], 1, "paint", #{ wear: 0.04, thick: 0.045, bolts: 0.2, r: 0.011 });
    shroud(o, |t, k, q| vec3(q, 0.08 + k, t * len), 0.0, [[0.56, w * 0.3, 0.155, w * 0.5, 0.0], [0.98, w * 0.2, 0.055, w * 0.38, -0.03]], 1, "paint", #{ thick: 0.04, wear: 0.05 });
    // Claw.
    slab(o, [S.call(len * 0.8, 0.13, -w * 0.2), S.call(len * 0.98, 0.115, -w * 0.2), S.call(len * 1.16, 0.0, -w * 0.2), S.call(len * 0.85, 0.02, -w * 0.2)], [1, 0, 0], "bare", #{ thick: w * 0.4, bevel: 0.02 });
    let turn = rot(0, yaw, 0); let z = j[3][0];
    let d = turn * vec3(0, 0, 0.42);
    let root = vec3(x + side + d.x, 0, z + d.z);
    let r = object(name);
    if abs(yaw) < 90 {
        // Toe cylinder on top, from the arch to the first armor step.
        slab(o, [S.call(0.27, 0.3, -0.022), S.call(0.41, 0.3, -0.022), S.call(0.36, 0.39, -0.022), S.call(0.32, 0.39, -0.022)], [1, 0, 0], "cast", #{ thick: 0.044, bevel: 0.008 });
        let rod = object("rod");
        piston(ft, rod, [x + side, 0.45, z + 0.22], root + turn * vec3(0, 0.375, 0.34), 0.034, 0.54);
        slab(ft, [[x + side - 0.024, 0.34, z + 0.14], [x + side - 0.024, 0.34, z + 0.3], [x + side - 0.024, 0.47, z + 0.24], [x + side - 0.024, 0.47, z + 0.2]], [1, 0, 0], "cast", #{ thick: 0.048, bevel: 0.008 });
        r.add(rod, #{ at: root * -1.0 });
    }
    r.add(o, #{ rot: turn });
    r.finish(#{ ao: 0.0, sharp_angle: 28 });
    r.place(root)
}

fn leg(name, pel, j, s) {
    let x = global::LEG_X * s;
    let th = object("a"); let sh = object("b"); let hk = object("c"); let ft = object("d");
    thigh(th, pel, j, x, s);
    shin(sh, th, j, x, s);
    hock(hk, sh, j, x, s);
    foot(ft, hk, j, x, s);
    let at = |k| [x, j[k][1], j[k][0]];
    [
        part(th, name + "_thigh", at.call(0)), part(sh, name + "_shin", at.call(1)),
        part(hk, name + "_hock", at.call(2)), part(ft, name + "_foot", at.call(3)),
        toe(name + "_toe_in", ft, x, j, -s * 0.27, -s * 10, 0.76, 0.42), toe(name + "_toe_out", ft, x, j, s * 0.27, s * 10, 0.76, 0.42),
        toe(name + "_heel", ft, x, j, 0.0, 180, 0.5, 0.5),
    ]
}

// ---- Pelvis -----------------------------------------------------------------------------

fn pelvis(o) {
    let y = 3.35;
    drum(o, [-1.02, y, 0], [1, 0, 0], 0.27, 2.04, "cast");
    for s in [-1.0, 1.0] {
        turned(o, [s * 0.62, y, 0], [s, 0, 0], [[0, 0], [0.4, 0], [0.43, 0.03], [0.43, 0.14], [0.38, 0.19], [0.38, 0.3], [0.34, 0.34], [0, 0.34]], "frame", 64);
        for i in 0..14 { let a = i * 2.0 * PI() / 14.0; bolt(o, [s * 0.96, y + sin(a) * 0.36, cos(a) * 0.36], [s, 0, 0], 0.014); }
    }
    // Side profile of the block, then armor on its faces.
    let prof = [[0.42, 3.62], [0.62, 3.42], [0.56, 3.0], [0.3, 2.78], [-0.3, 2.78], [-0.6, 3.05], [-0.62, 3.42], [-0.42, 3.62]];
    slab(o, prof.map(|p| vec3(-0.5, p[1], p[0])), [1, 0, 0], "frame", #{ thick: 1.0, bevel: 0.03, inset: 0.0 });
    let n = prof.len();
    for i in 0..n - 1 {
        let a = prof[i]; let b = prof[i + 1];
        let w = if i == 1 { 0.5 } else { 0.44 };
        slab(o, [vec3(-w, a[1], a[0]), vec3(w, a[1], a[0]), vec3(w, b[1], b[0]), vec3(-w, b[1], b[0])], vec3(0, (a[1] + b[1]) / 2 - 3.2, (a[0] + b[0]) / 2), if i == 1 { "sand" } else { "paint" }, #{ thick: 0.06, bevel: 0.018, bolts: 0.25, r: 0.015 });
    }
    // Skirt hanging in front, with tow shackles.
    slab(o, [[-0.27, 3.3, 0.71], [0.27, 3.3, 0.71], [0.21, 2.86, 0.67], [0.1, 2.74, 0.66], [-0.1, 2.74, 0.66], [-0.21, 2.86, 0.67]], [0, 0, 1], "paint", #{ thick: 0.06, bevel: 0.02, bolts: 0.2, r: 0.013 });
    for s in [-1.0, 1.0] {
        o.box([s * 0.15, 3.28, 0.69], [0.1, 0.07, 0.1], "cast", #{ bevel: 0.012 });
        shackle(o, [s * 0.38, 3.12, 0.64], [0, -1, 0.1], [0, 0, 1], 0.07);
        shackle(o, [s * 0.3, 3.15, -0.66], [0, -1, -0.1], [0, 0, -1], 0.07);
        // Lines from the waist into the hips.
        hose(o, [[s * 0.3, 3.66, 0.4], [s * 0.45, 3.72, 0.55], [s * 0.7, 3.6, 0.55], [s * 0.82, 3.5, 0.38]], 0.03, "rubber", 0.024);
        hose(o, [[s * 0.34, 3.66, -0.36], [s * 0.5, 3.74, -0.55], [s * 0.72, 3.6, -0.55], [s * 0.82, 3.5, -0.36]], 0.03, "rubber", 0.024);
        hose(o, [[s * 0.4, 3.66, 0.3], [s * 0.6, 3.78, 0.42], [s * 0.76, 3.68, 0.4], [s * 0.84, 3.6, 0.26]], 0.02, "rubber", 0.0);
    }
    // Slewing ring under the torso.
    turned(o, [0, 3.58, 0], [0, 1, 0], [[0.5, 0], [0.62, 0.02], [0.62, 0.1], [0.56, 0.12], [0.56, 0.2], [0, 0.2]], "cast", 72);
    for i in 0..60 { let r = rot(0, i * 6, 0); o.box([0, 0, 0], [0.03, 0.07, 0.03], "bare", #{ at: r * vec3(0, 3.735, 0.56), rot: r }); }
    part(o, "pelvis", [0, y, 0])
}

// ---- Torso ------------------------------------------------------------------------------

// Hull stations: z, bottom, top, half width.
const HULL = [[-1.5, 4.22, 5.0, 0.84], [-0.92, 3.98, 5.32, 1.0], [0.38, 3.98, 5.32, 1.0], [1.12, 4.12, 4.92, 0.74]];

// Corners of a station, bottom to top on the side s.
fn ring(k, s) {
    let h = global::HULL[k];
    let t = h[2] - h[1];
    [vec3(s * h[3] * 0.62, h[1], h[0]), vec3(s * h[3], h[1] + t * 0.27, h[0]), vec3(s * h[3], h[1] + t * 0.63, h[0]), vec3(s * h[3] * 0.7, h[2], h[0])]
}

fn hull(o) {
    let n = global::HULL.len();
    let rows = [];
    for k in 0..n { let l = ring(k, -1.0); l.reverse(); rows.push((ring(k, 1.0) + l).map(|p| (p - vec3(0, 4.6, 0)) * 0.985 + vec3(0, 4.6, 0))); }
    o.rings(rows, "frame");
    let plate = #{ thick: 0.055, bevel: 0.018, bolts: 0.3, r: 0.017 };
    for k in 0..n - 1 {
        for s in [-1.0, 1.0] {
            let a = ring(k, s); let b = ring(k + 1, s);
            for e in 0..3 {
                let out = vec3(s, [-0.8, 0.0, 0.9][e], [-0.4, 0.0, 0.5][k]);
                slab(o, [a[e], b[e], b[e + 1], a[e + 1]], out, if (k == 1 && e == 0) { "sand" } else { "paint" }, plate);
            }
        }
        let a = ring(k, 1.0); let b = ring(k + 1, 1.0); let c = ring(k, -1.0); let d = ring(k + 1, -1.0);
        slab(o, [a[3], b[3], d[3], c[3]], [0, 1, [-0.4, 0, 0.5][k]], "paint", plate);
        slab(o, [a[0], b[0], d[0], c[0]], [0, -1, 0], "frame", #{ thick: 0.04, bolts: 0.3 });
    }
    // Reactive armor on the bow and shoulders of the hull, covers on what is left bare.
    for s in [-1.0, 1.0] {
        let quad = |k, e, u0, u1, v0, v1| {
            let a = ring(k, s); let b = ring(k + 1, s);
            let n = flat([a[e], b[e], b[e + 1], a[e + 1]], vec3(s, [-0.8, 0.0, 0.9][e], [-0.4, 0.0, 0.5][k])).n * 0.056;
            let p = |u, v| lerp(lerp(a[e], b[e], u), lerp(a[e + 1], b[e + 1], u), v) + n;
            [p.call(u0, v0), p.call(u1, v0), p.call(u1, v1), p.call(u0, v1)]
        };
        blocks(o, quad.call(2, 2, 0.06, 0.92, 0.12, 0.9), [s, 0.9, 0.5], 3, 2, 0.07, if s > 0.0 { [4] } else { [] });
        blocks(o, quad.call(1, 2, 0.04, 0.96, 0.1, 0.9), [s, 0.9, 0.0], 5, 2, 0.07, if s > 0.0 { [] } else { [7] });
        let q = quad.call(2, 1, 0.1, 0.86, 0.12, 0.88);
        let m = (q[0] + q[1] + q[2] + q[3]) / 4.0; let n = flat(q, [s, 0, 0.3]).n;
        cover(o, m, (q[1] - q[0]) * -s, n, 0.24, 0.15, "paint");
        stencil(o, "07", m + n * 0.037, [0, 1, 0], n, 0.13, "mark");
        let q = quad.call(2, 0, 0.1, 0.9, 0.2, 0.8);
        cover(o, (q[0] + q[1] + q[2] + q[3]) / 4.0, (q[1] - q[0]) * -s, flat(q, [s, -0.8, 0.4]).n, 0.2, 0.1, "paint");
    }
    // Front bulkhead behind the head.
    let f = ring(3, 1.0); let g = ring(3, -1.0); g.reverse();
    slab(o, f + g, [0, 0, 1], "paint", #{ thick: 0.05, bevel: 0.015, bolts: 0.2, r: 0.014 });
    // Junction boxes and looms on the bulkhead.
    for s in [-1.0, 1.0] {
        o.box([s * 0.46, 4.74, 1.2], [0.2, 0.13, 0.08], "cast", #{ bevel: 0.014 });
        for x in [-0.07, 0.07] { for y in [-0.04, 0.04] { bolt(o, [s * 0.46 + x, 4.74 + y, 1.24], [0, 0, 1], 0.007); } }
        loom(o, [[s * 0.48, 4.68, 1.22], [s * 0.5, 4.56, 1.27], [s * 0.45, 4.44, 1.27], [s * 0.33, 4.40, 1.2]], 0.011, 4);
        hose(o, [[s * 0.4, 4.81, 1.2], [s * 0.38, 4.88, 1.24], [s * 0.2, 4.87, 1.28], [s * 0.12, 4.76, 1.2]], 0.016, "rubber", 0.014);
    }
}

fn hatch(o, c, r) {
    turned(o, c, [0, 1, 0], [[r * 1.16, 0], [r * 1.16, 0.035], [r * 1.1, 0.05], [r * 1.04, 0.05], [r * 1.02, 0.02], [r, 0.02]], "cast", 56);
    turned(o, c, [0, 1, 0], [[r, 0.0], [r, 0.055], [r * 0.95, 0.075], [r * 0.7, 0.085], [r * 0.68, 0.072], [r * 0.64, 0.072], [r * 0.62, 0.088], [0, 0.092]], "paint", 56);
    let c = vec3(c);
    handle(o, c + vec3(-0.09, 0.09, 0.1), c + vec3(0.09, 0.09, 0.1), [0, 1, 0], 0.055, 0.011);
    for x in [-0.12, 0.12] {
        o.box([0, 0, 0], [0.07, 0.03, 0.2], "cast", #{ bevel: 0.008, at: c + vec3(x, 0.095, -r * 0.8) });
        drum(o, c + vec3(x - 0.05, 0.075, -r * 1.14), [1, 0, 0], 0.028, 0.1, "bare");
    }
    for i in 0..5 {
        // Periscopes in front of the hatch.
        let a = (i - 2) * 0.42; let d = vec3(sin(a), 0, cos(a)); let p = c + d * (r * 1.42);
        o.box([0, 0, 0], [0.13, 0.11, 0.09], "cast", #{ bevel: 0.016, at: p + vec3(0, 0.05, 0), rot: facing([0, 1, 0], d) });
        o.box([0, 0, 0], [0.09, 0.045, 0.01], "glass", #{ at: p + vec3(0, 0.062, 0) + d * 0.043, rot: facing([0, 1, 0], d) });
    }
}

fn torso() {
    let o = object("t");
    hull(o);
    turned(o, [0, 3.79, 0], [0, 1, 0], [[0, 0], [0.55, 0], [0.62, 0.03], [0.66, 0.1], [0.66, 0.24]], "frame", 72);
    let top = 5.375;
    hatch(o, [0.2, top, -0.18], 0.25);
    // Bow plates on the slope over the head, layered.
    slab(o, [[-0.5, 5.27, 0.52], [0.5, 5.27, 0.52], [0.42, 5.09, 0.84], [-0.42, 5.09, 0.84]], [0, 0.9, 0.5], "sand", #{ thick: 0.06, lift: 0.055, bevel: 0.02, bolts: 0.22, r: 0.013 });
    // Deck gear: radiators, stowage box, grab rails.
    grille(o, [-0.38, top, -0.42], [1, 0, 0], [0, 1, 0], 0.2, 0.3, 9);
    grille(o, [0.0, 5.21, -1.225], [1, 0, 0], [0, 0.88, -0.48], 0.42, 0.18, 7);
    for s in [-1.0, 1.0] {
        handle(o, [s * 0.62, top, -0.05], [s * 0.62, top, 0.28], [0, 1, 0], 0.07, 0.013);
        // Shoulder sockets.
        turned(o, [s * 0.98, global::SHOULDER_Y, 0.0], [s, 0, 0], [[0, 0], [0.47, 0], [0.47, 0.1], [0.43, 0.14], [0.36, 0.14], [0.36, 0.3], [0, 0.3]], "frame", 72);
        for i in 0..16 { let a = i * 2.0 * PI() / 16.0; bolt(o, [s * 1.12, global::SHOULDER_Y + sin(a) * 0.4, cos(a) * 0.4], [s, 0, 0], 0.015); }
        // Exhaust stacks at the back.
        let p = vec3(s * 0.5, 4.75, -1.52);
        o.tube(smooth_path([p, p + vec3(0, 0.02, -0.16), p + vec3(0, 0.2, -0.22), p + vec3(0, 0.62, -0.24)], 2), 0.075, "cast", #{ segs: 28 });
        turned(o, p + vec3(0, 0.3, -0.236), [0, 1, 0], [[0.08, 0], [0.105, 0.01], [0.105, 0.36], [0.095, 0.38], [0.082, 0.38], [0.075, 0.1], [0, 0.1]], "bare", 36);
        for i in 0..6 { for a in 0..10 { let t = a * 0.6283 + (i % 2) * 0.314; turned(o, p + vec3(sin(t) * 0.104, 0.34 + i * 0.05, -0.236 + cos(t) * 0.104), [sin(t), 0, cos(t)], [[0.013, 0], [0.013, 0.003], [0, 0.003]], "black", 8); } }
        // Side stowage, rungs and lamps.
        if s < 0.0 { for i in 0..3 { handle(o, [s * 1.055, 4.42 + i * 0.2, -0.78], [s * 1.055, 4.42 + i * 0.2, -0.54], [s, 0, 0], 0.08, 0.014); } }
        lamp(o, [s * 0.66, 4.28, 1.22], [s * 0.12, -0.12, 1], 0.055);
        o.box([s * 0.66, 4.28, 1.17], [0.13, 0.15, 0.06], "cast", #{ bevel: 0.012 });
        shackle(o, [s * 0.62, 4.4, -1.5], [0, -1, -0.1], [0, 0, -1], 0.06);
        // Feed lines that leave the hull under the shoulder.
        hose(o, [[s * 0.8, 4.12, 0.3], [s * 1.02, 3.98, 0.36], [s * 1.2, 4.08, 0.28], [s * 1.3, 4.34, 0.12]], 0.032, "rubber", 0.026);
        hose(o, [[s * 0.8, 4.12, 0.2], [s * 1.0, 4.0, 0.2], [s * 1.18, 4.12, 0.14], [s * 1.26, 4.36, 0.02]], 0.022, "rubber", 0.0);
    }
    // Engine door.
    let back = [[-0.48, 4.4], [0.48, 4.4], [0.56, 4.55], [0.56, 4.78], [0.46, 4.92], [-0.46, 4.92], [-0.56, 4.78], [-0.56, 4.55]];
    slab(o, back.map(|p| vec3(p[0], p[1], -1.5)), [0, 0, -1], "paint", #{ thick: 0.06, bevel: 0.02, bolts: 0.22 });
    grille(o, [0, 4.66, -1.56], [-1, 0, 0], [0, 0, -1], 0.3, 0.14, 7);
    stripes(o, [[0.5, 4.26, -1.5], [-0.5, 4.26, -1.5], [-0.5, 4.36, -1.5], [0.5, 4.36, -1.5]], [0, 0, -1], 0.03);
    // Radio base, whip antennas, stowage tube.
    for q in [[-0.6, -0.85, 1.25], [-0.45, -1.0, 0.85]] {
        let p = vec3(q[0], 5.33, q[1]);
        turned(o, p, [0, 1, 0], [[0.065, 0], [0.065, 0.04], [0.045, 0.06], [0.04, 0.1], [0.034, 0.11], [0.034, 0.13], [0.04, 0.14], [0.034, 0.17], [0.02, 0.2], [0.02, 0.26], [0, 0.26]], "cast", 28);
        o.tube([p + vec3(0, 0.2, 0), p + vec3(0, 0.2 + q[2] * 0.5, -0.02), p + vec3(0, 0.2 + q[2], -0.09)], [0.0095, 0.007, 0.004], "rubber", #{ segs: 8 });
    }
    // Smoke dischargers on brackets beside the bow plate.
    for s in [-1.0, 1.0] {
        slab(o, [[s * 0.66, 5.40, 0.40], [s * 0.66, 5.40, 0.10], [s * 0.86, 5.40, 0.10], [s * 0.86, 5.40, 0.40]], [0, 1, 0], "frame", #{ thick: 0.05, bevel: 0.01, lift: -0.06 });
        for i in 0..3 {
            let d = vec3(s * (0.25 + i * 0.22), 0.6, 0.8);
            turned(o, [s * (0.67 + i * 0.09), 5.36, 0.32 - i * 0.06], d, [[0, 0], [0.036, 0], [0.041, 0.01], [0.041, 0.17], [0.036, 0.18], [0.031, 0.17], [0.031, 0.1], [0, 0.1]], "cast", 28);
        }
    }
    // Searchlight on its fork, commander's sight.
    let p = vec3(-0.5, 5.60, 0.18);
    turned(o, [-0.5, 5.37, 0.18], [0, 1, 0], [[0, 0], [0.09, 0], [0.09, 0.03], [0.05, 0.05], [0, 0.05]], "cast", 32);
    o.box([0, 0, 0], [0.34, 0.03, 0.06], "frame", #{ bevel: 0.008, at: p + vec3(0, -0.17, 0) });
    for x in [-0.165, 0.165] {
        o.box([0, 0, 0], [0.02, 0.2, 0.06], "frame", #{ bevel: 0.006, at: p + vec3(x, -0.08, 0) });
        drum(o, p + vec3(x * 1.12, 0, 0), [x, 0, 0], 0.03, 0.03, "bare");
    }
    turned(o, p, [0, -0.08, 1], [[0, -0.13], [0.06, -0.125], [0.12, -0.08], [0.145, 0.0], [0.145, 0.1], [0.155, 0.105], [0.155, 0.13], [0.14, 0.135], [0.13, 0.09]], "paint", 48);
    turned(o, p, [0, -0.08, 1], [[0.132, 0.08], [0.09, 0.095], [0, 0.1]], "glass", 40);
    for k in [-0.07, 0.0, 0.07] { o.box([0, 0, 0], [0.006, 0.27, 0.01], "bare", #{ at: p + vec3(k, -0.01, 0.13) }); }
    o.box([0.62, 5.47, 0.0], [0.2, 0.2, 0.26], "paint", #{ bevel: 0.03 });
    o.box([0.62, 5.485, 0.128], [0.13, 0.09, 0.02], "glass", #{ bevel: 0.004 });
    o.box([0.62, 5.585, 0.02], [0.24, 0.02, 0.32], "frame", #{ bevel: 0.006 });
    // Kit: tarpaulin under the engine door, fuel cans on the flank.
    roll(o, [-0.6, 4.1, -1.36], [0.6, 4.1, -1.36], 0.13);
    for s in [-0.4, 0.4] { o.tube([[s, 4.24, -1.3], [s, 4.1, -1.52], [s, 3.94, -1.34], [s, 4.02, -1.1]], 0.014, "cast", #{ segs: 8 }); }
    for z in [-0.34, -0.7] { can(o, [1.17, 4.44, z], [1, 0, 0], 0.95); }
    o.box([1.12, 4.21, -0.52], [0.22, 0.03, 0.78], "frame", #{ bevel: 0.008 });
    // Bellows of the neck.
    turned(o, [0, 4.42, 1.1], [0, 0, 1], [[0, 0], [0.37, 0], [0.37, 0.06], [0.33, 0.09], [0, 0.09]], "cast", 56);
    let folds = []; for i in 0..=16 { folds.push([if i % 2 == 0 { 0.29 } else { 0.25 }, 0.05 + i * 0.022]); }
    turned(o, [0, 4.42, 1.1], [0, 0, 1], folds, "rubber", 56);
    part(o, "torso", global::TURN)
}

// ---- Head -------------------------------------------------------------------------------

fn head() {
    let o = object("h");
    let y = 4.5;
    // Cross sections along z: [z, bottom, brow, top, half width low, half width brow, half width top].
    let r = [[1.3, 4.24, 4.55, 4.86, 0.3, 0.52, 0.38], [1.78, 4.16, 4.5, 4.84, 0.3, 0.54, 0.36], [2.2, 4.2, 4.42, 4.6, 0.2, 0.4, 0.28]];
    let q = |k, s| { let a = r[k]; [vec3(s * a[4], a[1], a[0]), vec3(s * a[5], a[2], a[0]), vec3(s * a[6], a[3], a[0])] };
    o.rings([0, 1, 2].map(|k| { let l = q.call(k, -1.0); l.reverse(); (q.call(k, 1.0) + l).map(|p| (p - vec3(0, 4.5, 1.7)) * 0.98 + vec3(0, 4.5, 1.7)) }), "frame");
    let plate = #{ thick: 0.05, bevel: 0.016, bolts: 0.24, r: 0.012 };
    for k in 0..2 {
        for s in [-1.0, 1.0] {
            let a = q.call(k, s); let b = q.call(k + 1, s);
            for e in 0..2 { slab(o, [a[e], b[e], b[e + 1], a[e + 1]], [s, [-0.6, 0.8][e], [0, 0.5][k]], "paint", plate); }
        }
        let a = q.call(k, 1.0); let b = q.call(k + 1, 1.0); let c = q.call(k, -1.0); let d = q.call(k + 1, -1.0);
        if k == 0 { slab(o, [a[2], b[2], d[2], c[2]], [0, 1, 0], "sand", plate); }
        slab(o, [a[0], b[0], d[0], c[0]], [0, -1, 0], "frame", #{ thick: 0.04 });
    }
    // Split armored windshield under a brow.
    let a = r[1]; let b = r[2];
    slab(o, [[-0.36, 4.84, 1.78], [0.36, 4.84, 1.78], [0.28, 4.6, 2.2], [-0.28, 4.6, 2.2]], [0, 1, 0.6], "sand", #{ thick: 0.05, bevel: 0.012, bolts: 0.12, r: 0.009 });
    for s in [-1.0, 1.0] {
        slab(o, [[s * 0.03, 4.80, 1.85], [s * 0.3, 4.80, 1.85], [s * 0.245, 4.635, 2.138], [s * 0.03, 4.635, 2.138]], [0, 1, 0.6], "glass", #{ thick: 0.02, lift: 0.045, bevel: 0.006, wear: 0.0 });
    }
    slab(o, [[-0.4, 4.88, 1.62], [0.4, 4.88, 1.62], [0.37, 4.9, 1.93], [-0.37, 4.9, 1.93]], [0, 1, 0], "paint", #{ thick: 0.05, lift: 0.01, bevel: 0.016 });
    // Wipers, a visor rail on the brow, a wire cutter in the middle.
    for s in [-1.0, 1.0] {
        o.tube([[s * 0.17, 4.665, 2.19], [s * 0.2, 4.70, 2.15], [s * 0.1, 4.86, 1.90]], 0.007, "cast", #{ segs: 8 });
        o.tube([[s * 0.06, 4.835, 1.93], [s * 0.18, 4.885, 1.85]], 0.007, "rubber", #{ segs: 8 });
        drum(o, [s * 0.17, 4.63, 2.19], [0, 0.8, 0.6], 0.018, 0.05, "bare");
        for z in [1.68, 1.86] { o.box([s * 0.3, 4.965, z], [0.05, 0.03, 0.06], "cast", #{ bevel: 0.006 }); }
    }
    o.tube([[-0.36, 4.985, 1.94], [0.36, 4.985, 1.94]], 0.013, "bare", #{ segs: 10 });
    for x in [-0.33, 0.0, 0.33] { o.box([x, 4.965, 1.93], [0.03, 0.05, 0.05], "cast", #{ bevel: 0.006 }); }
    // Side armor in a second layer, sensor pods and service covers.
    for s in [-1.0, 1.0] {
        let a = q.call(1, s); let b = q.call(2, s);
        let f = flat([a[1], b[1], b[2], a[2]], [s, 0.8, 0.5]);
        let w = [a[1], b[1], b[2], a[2]].map(|p| f.c + (p - f.c) * vec3(0.74, 0.66, 0.74) + f.n * 0.05);
        slab(o, w, f.n, "paint", #{ thick: 0.03, bevel: 0.01, inset: 0.0 });
        stencil(o, "NO STEP", f.c + f.n * 0.0815 + vec3(0, -0.02, -0.05), [0, 1, 0], f.n, 0.03, "mark");
        let g = flat([a[0], b[0], b[1], a[1]], [s, -0.6, 0.5]);
        cover(o, g.c + g.n * 0.05 + vec3(0, 0, -0.08), (vec3(b[0]) - vec3(a[0])) * -s, g.n, 0.11, 0.07, "paint");
    }
    // Chin gun on a ball mount.
    o.box([0.0, 4.13, 1.98], [0.3, 0.12, 0.3], "cast", #{ bevel: 0.03 });
    turned(o, [0.0, 4.09, 2.0], [0, 1, 0], [[0, -0.12], [0.06, -0.11], [0.1, -0.07], [0.115, 0], [0.1, 0.06], [0, 0.08]], "frame", 40);
    turned(o, [0.0, 4.05, 2.08], [0, 0, 1], [[0, 0], [0.045, 0], [0.045, 0.12], [0.034, 0.13], [0.034, 0.34], [0.02, 0.35], [0.02, 0.6], [0.03, 0.61], [0.03, 0.72], [0.015, 0.72], [0.013, 0.66], [0, 0.66]], "cast", 28);
    for i in 0..6 { turned(o, [0.0, 4.05, 2.22 + i * 0.033], [0, 0, 1], [[0.03, 0], [0.041, 0.002], [0.041, 0.012], [0.03, 0.014]], "bare", 24); }
    // Snout: sensor cluster in a steel block.
    slab(o, [[-0.2, 4.2, 2.2], [0.2, 4.2, 2.2], [0.4, 4.42, 2.2], [0.28, 4.6, 2.2], [-0.28, 4.6, 2.2], [-0.4, 4.42, 2.2]], [0, 0, 1], "paint", #{ thick: 0.07, bevel: 0.022, bolts: 0.17, r: 0.011 });
    let eye = vec3(-0.1, 4.41, 2.26);
    turned(o, eye, [0, 0, 1], [[0, 0], [0.145, 0], [0.145, 0.05], [0.132, 0.065], [0.132, 0.13], [0.12, 0.145], [0.108, 0.13], [0.1, 0.07]], "cast", 56);
    turned(o, eye, [0, 0, 1], [[0.093, 0.06], [0.08, 0.078], [0.055, 0.092], [0, 0.1]], "glass", 48);
    turned(o, eye, [0, 0, 1], [[0.108, 0.05], [0.104, 0.07], [0.094, 0.075], [0.09, 0.066]], "lens", 56);
    turned(o, eye, [0, 0, 1], [[0.05, 0.088], [0.046, 0.1], [0.034, 0.1], [0.032, 0.09]], "bare", 40);
    for i in 0..8 { let t = i * PI() / 4.0; bolt(o, eye + vec3(cos(t) * 0.139, sin(t) * 0.139, 0.05), [0, 0, 1], 0.006); }
    for q in [[0.13, 4.47, 0.05], [0.24, 4.45, 0.035], [0.15, 4.34, 0.035]] {
        let p = vec3(q[0], q[1], 2.26); let k = q[2];
        turned(o, p, [0, 0, 1], [[0, 0], [k * 1.3, 0], [k * 1.3, 0.05], [k * 1.15, 0.06], [k, 0.045]], "cast", 32);
        turned(o, p, [0, 0, 1], [[k * 1.05, 0.03], [k * 0.6, 0.044], [0, 0.048]], "glass", 28);
    }
    // Cheek lamps, side pods and cables back to the neck.
    for s in [-1.0, 1.0] {
        o.box([s * 0.56, 4.5, 1.58], [0.12, 0.2, 0.34], "cast", #{ bevel: 0.03 });
        lamp(o, [s * 0.6, 4.51, 1.79], [0, -0.06, 1], 0.06);
        hose(o, [[s * 0.56, 4.44, 1.42], [s * 0.6, 4.4, 1.3], [s * 0.54, 4.36, 1.2], [s * 0.42, 4.34, 1.14]], 0.02, "rubber", 0.017);
        hose(o, [[s * 0.2, 4.2, 1.7], [s * 0.24, 4.08, 1.55], [s * 0.26, 4.06, 1.3], [s * 0.24, 4.18, 1.14]], 0.024, "rubber", 0.02);
        handle(o, [s * 0.47, 4.78, 1.4], [s * 0.47, 4.77, 1.62], [s, 0.7, 0], 0.05, 0.01);
    }
    // Set low and forward of the hull so that the neck shows.
    let r = object("head");
    r.add(o, #{ at: vec3(0, y, 1.2) * -0.94, scale: [0.94, 0.94, 0.94] });
    r.finish(#{ ao: 0.0, sharp_angle: 28 });
    r.place([0, y - 0.09, 1.4])
}

// ---- Weapons ----------------------------------------------------------------------------

fn cannon() {
    let o = object("c");
    let c = vec3(global::CANNON);
    let x = c.x; let y = c.y;
    // Shoulder drum and yoke.
    drum(o, [-1.24, global::SHOULDER_Y, 0], [-1, 0, 0], 0.34, 0.34, "cast");
    let shell = [[-0.62, 4.36], [-0.7, 4.62], [-0.52, 4.94], [0.42, 4.94], [0.86, 4.78], [0.92, 4.5], [0.78, 4.3], [-0.45, 4.28]];
    slab(o, shell.map(|p| vec3(x + 0.27, p[1], p[0])), [-1, 0, 0], "frame", #{ thick: 0.54, bevel: 0.03, inset: 0.0 });
    let outer = [[-0.5, 4.4], [-0.56, 4.62], [-0.42, 4.86], [0.38, 4.86], [0.76, 4.72], [0.8, 4.52], [0.7, 4.38]];
    slab(o, outer.map(|p| vec3(x - 0.27, p[1], p[0])), [-1, 0, 0], "paint", #{ thick: 0.07, bevel: 0.022, bolts: 0.26 });
    for i in 1..4 {
        let a = shell[i]; let b = shell[i + 1];
        slab(o, [vec3(x - 0.27, a[1], a[0]), vec3(x + 0.27, a[1], a[0]), vec3(x + 0.27, b[1], b[0]), vec3(x - 0.27, b[1], b[0])], [0, 1, [0, -0.6, 0, 0.5, 1][i]], if i == 2 { "sand" } else { "paint" }, #{ thick: 0.055, bevel: 0.018, bolts: 0.26, r: 0.013 });
    }
    slab(o, [[x - 0.34, 4.52, 0.06], [x - 0.34, 4.52, 0.58], [x - 0.34, 4.72, 0.5], [x - 0.34, 4.72, 0.06]], [-1, 0, 0], "sand", #{ thick: 0.025, bevel: 0.007 });
    stencil(o, "DANGER", [x - 0.366, 4.62, 0.3], [0, 1, 0], [-1, 0, 0], 0.065, "mark");
    cover(o, [x - 0.342, 4.62, -0.2], [0, 0, 1], [-1, 0, 0], 0.17, 0.12, "paint");
    // Drive housing in front of the receiver.
    turned(o, [x, y, 0.84], [0, 0, 1], [[0, 0], [0.27, 0], [0.27, 0.06], [0.235, 0.1], [0.235, 0.3], [0.25, 0.31], [0.25, 0.36], [0.22, 0.38], [0, 0.38]], "cast", 64);
    for i in 0..12 { let a = i * PI() / 6.0; bolt(o, [x + cos(a) * 0.25, y + sin(a) * 0.25, 0.9], [0, 0, 1], 0.011); }
    // Ammunition drum behind, and the chute that feeds the receiver.
    let d = vec3(x, 4.5, -0.82);
    drum(o, d + vec3(0.3, 0, 0), [-1, 0, 0], 0.36, 0.6, "paint");
    bearing(o, d + vec3(-0.3, 0, 0), [-1, 0, 0], 0.3, "frame");
    bearing(o, d + vec3(0.3, 0, 0), [1, 0, 0], 0.24, "frame");
    for k in [0.2, -0.16] { turned(o, d + vec3(k, 0, 0), [-1, 0, 0], [[0.355, 0], [0.372, 0.004], [0.372, 0.036], [0.355, 0.04]], "bare", 64); }
    let path = smooth_path([d + vec3(-0.12, 0.33, 0.05), d + vec3(-0.12, 0.52, 0.12), d + vec3(-0.12, 0.64, 0.4), d + vec3(-0.12, 0.62, 0.75), d + vec3(-0.12, 0.42, 0.98)], 3);
    for i in 0..path.len() - 1 {
        let a = vec3(path[i]); let b = vec3(path[i + 1]);
        let e = (b - a).normalize();
        o.box([0, 0, 0], [0.2, (b - a).length() * 0.62, 0.1], "cast", #{ bevel: 0.01, at: (a + b) * 0.5, rot: facing(e, vec3(1, 0, 0).cross(e)) });
        o.box([0, 0, 0], [0.17, (b - a).length() * 1.05, 0.08], "brass", #{ at: (a + b) * 0.5, rot: facing(e, vec3(1, 0, 0).cross(e)) });
    }
    // Lines to the drive.
    for k in [0.0, 0.05] { hose(o, [[x + 0.2 - k, 4.3, 0.3], [x + 0.2 - k, 4.18, 0.48], [x + 0.16 - k, 4.2, 0.82], [x + 0.12 - k, 4.38, 1.0]], 0.018, "rubber", 0.0); }
    handle(o, [x - 0.12, 5.0, -0.2], [x - 0.12, 5.0, 0.12], [0, 1, 0], 0.07, 0.013);

    // Rotor with six barrels.
    let g = object("g");
    drum(g, [x, y, 1.18], [0, 0, 1], 0.2, 0.16, "frame");
    drum(g, [x, y, 1.2], [0, 0, 1], 0.045, 1.6, "cast");
    for i in 0..6 {
        let a = i * PI() / 3.0; let p = vec3(x + cos(a) * 0.125, y + sin(a) * 0.125, 1.3);
        turned(g, p, [0, 0, 1], [[0, 0], [0.05, 0], [0.05, 0.16], [0.042, 0.2], [0.04, 1.42], [0.046, 1.43], [0.046, 1.6], [0.04, 1.61], [0.024, 1.61], [0.022, 1.5], [0, 1.5]], "bare", 28);
        bolt(g, vec3(x + cos(a + 0.52) * 0.15, y + sin(a + 0.52) * 0.15, 1.34), [0, 0, 1], 0.012);
    }
    for z in [1.75, 2.25, 2.68] {
        turned(g, [x, y, z], [0, 0, 1], [[0, 0], [0.175, 0], [0.19, 0.012], [0.19, 0.058], [0.175, 0.07], [0, 0.07]], "cast", 56);
        for i in 0..6 { let a = (i + 0.5) * PI() / 3.0; bolt(g, [x + cos(a) * 0.15, y + sin(a) * 0.15, z + 0.07], [0, 0, 1], 0.011); }
    }
    [part(o, "cannon", [-1.24, global::SHOULDER_Y, 0]), part(g, "barrels", [x, y, 1.2])]
}

fn missile_pod() {
    let o = object("m");
    let c = vec3(global::POD);
    let P = |x, y, z| c + vec3(x, y, z);
    // Arm from the shoulder and trunnions.
    drum(o, [1.24, global::SHOULDER_Y, 0], [1, 0, 0], 0.34, 0.3, "cast");
    o.box([1.72, 4.62, 0.0], [0.5, 0.2, 0.62], "frame", #{ bevel: 0.04 });
    for z in [-0.24, 0.24] { drum(o, [1.5, 4.63, z], [1, 0, 0], 0.06, 0.62, "bare"); }
    // Case with tubes: a frame of bars around nine cells.
    let hw = 0.45; let hh = 0.44; let front = 0.78; let back = -0.72;
    o.box([0, 0, 0], [0.88, 0.86, 1.3], "frame", #{ bevel: 0.02, at: P.call(0.0, 0.0, -0.05) });
    let step = 0.265;
    for i in -1..=1 { for k in -1..=1 {
        let p = P.call(i * step, k * step, 0.0);
        turned(o, p + vec3(0, 0, 0.56), [0, 0, 1], [[0.108, 0], [0.108, 0.2], [0.114, 0.21], [0.124, 0.2], [0.124, 0]], "cast", 40);
        turned(o, p + vec3(0, 0, 0.5), [0, 0, 1], [[0, 0.11], [0.107, 0.11], [0.107, 0.12]], "black", 40);
        if i != 1 || k != -1 {
            turned(o, p + vec3(0, 0, 0.55), [0, 0, 1], [[0.084, 0.0], [0.084, 0.03], [0.081, 0.065], [0.074, 0.105], [0.063, 0.145], [0.05, 0.178]], "sand", 48);
            turned(o, p + vec3(0, 0, 0.55), [0, 0, 1], [[0.05, 0.176], [0.048, 0.183], [0.034, 0.208], [0.017, 0.232], [0.007, 0.243], [0, 0.245]], "cast", 40);
            turned(o, p + vec3(0, 0, 0.55), [0, 0, 1], [[0.076, 0.092], [0.079, 0.093], [0.074, 0.115], [0.069, 0.116]], "red", 48);
        }
    } }
    // Front mask with bars between the tubes.
    for s in [-1.0, 1.0] {
        o.box([0, 0, 0], [0.018, 0.82, 0.06], "frame", #{ bevel: 0.004, at: P.call(s * step * 0.5, 0.0, 0.7) });
        o.box([0, 0, 0], [0.82, 0.018, 0.06], "frame", #{ bevel: 0.004, at: P.call(0.0, s * step * 0.5, 0.7) });
    }
    // Armor: chamfered case, open at the front.
    let e = 0.13;
    let w = hw + 0.02; let h = hh + 0.02;
    let ring = [[w, -h + e], [w, h - e], [w - e, h], [-w + e, h], [-w, h - e], [-w, -h + e], [-w + e, -h], [w - e, -h]];
    for i in 0..8 {
        let a = ring[i]; let b = ring[(i + 1) % 8];
        let out = vec3(a[0] + b[0], a[1] + b[1], 0);
        slab(o, [P.call(a[0], a[1], -0.2), P.call(b[0], b[1], -0.2), P.call(b[0], b[1], front), P.call(a[0], a[1], front)], out, "paint", #{ thick: 0.055, bevel: 0.018, bolts: 0.32, r: 0.013 });
        slab(o, [P.call(a[0], a[1], back), P.call(b[0], b[1], back), P.call(b[0], b[1], -0.21), P.call(a[0], a[1], -0.21)], out, "paint", #{ thick: 0.055, bevel: 0.018, bolts: 0.32, r: 0.013 });
    }
    slab(o, ring.map(|p| P.call(p[0], p[1], back)), [0, 0, -1], "frame", #{ thick: 0.05, bevel: 0.015, bolts: 0.24 });
    for s in [-0.2, 0.2] { turned(o, P.call(s, 0.0, back - 0.05), [0, 0, -1], [[0, 0], [0.15, 0], [0.16, 0.03], [0.14, 0.05], [0.12, 0.04], [0.11, 0.01], [0, 0.01]], "cast", 48); }
    stripes(o, [P.call(0.525, -0.27, -0.62), P.call(0.525, 0.27, -0.62), P.call(0.525, 0.27, -0.5), P.call(0.525, -0.27, -0.5)], [1, 0, 0], 0.012);
    slab(o, [P.call(0.525, -0.2, -0.08), P.call(0.525, 0.2, -0.08), P.call(0.525, 0.2, 0.5), P.call(0.525, -0.2, 0.5)], [1, 0, 0], "sand", #{ thick: 0.022, bevel: 0.007 });
    stencil(o, "W-07", P.call(0.548, 0.03, 0.21), [0, 1, 0], [1, 0, 0], 0.17, "mark");
    stencil(o, "NO STEP", P.call(0.0, 0.516, 0.62), [0, 0, -1], [0, 1, 0], 0.05, "mark");
    // Lifting eyes.
    for z in [-0.5, 0.4] { for s in [-0.22, 0.22] { shackle(o, P.call(s, 0.51, z), [1, 0.15, 0], [0, 1, 0], 0.035); } }
    part(o, "missile_pod", [1.24, global::SHOULDER_Y, 0])
}

// ---- Assembly ---------------------------------------------------------------------------

// Moves a finished piece so that its origin is the joint it turns around.
fn part(o, name, pivot) {
    let r = object(name);
    r.add(o, #{ at: vec3(pivot) * -1.0 });
    r.finish(#{ ao: 0.0, sharp_angle: 28 });
    r.place(pivot)
}

fn build() {
    random_seed(7);
    let pel = object("p");
    let legs = leg("left", pel, global::LEFT, 1.0) + leg("right", pel, global::RIGHT, -1.0);
    legs + [pelvis(pel), torso(), head()] + cannon() + [missile_pod()]
}

// Saved next to the GLB for the animator.
fn data() {
    #{ joint_axis: "legs, cannon and pod turn around X, torso around Y, barrels around Z", muzzle: [-1.86, 4.62, 2.93], lens: [-0.1, 4.41, 2.36] }
}
