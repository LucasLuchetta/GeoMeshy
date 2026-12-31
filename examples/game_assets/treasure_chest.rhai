// Antique treasure chest: aged oak, hand-forged iron, gold inlay, tufted velvet and a settled heap of struck coins.
// geomeshy photo examples/game_assets/treasure_chest.rhai -o chest.png --light studio --yaw 42 --pitch -20 --size 1280x960 --samples 64
// Front is +Z, meters. Objects: chest, lid (turns on X at its hinge), coins, treasure.
const TITLE = "Treasure chest";
const VIEWS = ["front", "side", "24,-20", "150,-20"];
const MATERIALS = #{
    oak_a: #{ color: 0x4a2f1c, roughness: 0.6 }, oak_b: #{ color: 0x3e2716, roughness: 0.6 },
    oak_c: #{ color: 0x553820, roughness: 0.6 }, oak_v: #{ color: 0x4a2f1c, roughness: 0.6 },
    dark:  #{ color: 0x0b0806, roughness: 0.95 },
    velvet: #{ color: 0x4c0f16, roughness: 1.0 },
    iron:  #{ color: 0x2a2a2c, metallic: 1.0, roughness: 0.5 },
    worn:  #{ color: 0x8c8780, metallic: 1.0, roughness: 0.42 },
    inlay: #{ color: 0xa07a40, metallic: 1.0, roughness: 0.34 },
    gold_a: #{ color: 0xa87a34, metallic: 1.0, roughness: 0.3 }, gold_b: #{ color: 0x986a2c, metallic: 1.0, roughness: 0.34 },
    regal: #{ color: 0xb48c4a, metallic: 1.0, roughness: 0.24 },
    ruby:     #{ color: 0x5a0008, roughness: 0.02, clear: 0.05 },
    emerald:  #{ color: 0x00502a, roughness: 0.02, clear: 0.05 },
    sapphire: #{ color: 0x001458, roughness: 0.02, clear: 0.05 },
    steel: #{ color: 0x8d8f94, metallic: 1.0, roughness: 0.22 }, leather: #{ color: 0x24110c, roughness: 0.55 },
    pearl: #{ color: 0xd9ccb8, roughness: 0.16 },
};
const TEXTURES = #{
    "chest/oak_a": #{ material: "Chest Oak A | wood | 0.26 | 0.0022 | grimy | 1b120a 352314 4f3824 | rough=0.5 bands=9 knots=0.4 | oak", turned: true },
    "chest/oak_b": #{ material: "Chest Oak B | wood | 0.22 | 0.0022 | | 21160d 3e2a18 594026 | rough=0.5 bands=8 knots=0.3 | oak", turned: true },
    "chest/oak_c": #{ material: "Chest Oak C | wood | 0.30 | 0.0024 | grimy | 170f08 2f1f10 46301b | rough=0.45 bands=11 knots=0.6 | oak", turned: true },
    "lid/oak_a": #{ material: "Chest Oak A | wood | 0.26 | 0.0022 | grimy | 1b120a 352314 4f3824 | rough=0.5 bands=9 knots=0.4 | oak", turned: true },
    "lid/oak_b": #{ material: "Chest Oak B | wood | 0.22 | 0.0022 | | 21160d 3e2a18 594026 | rough=0.5 bands=8 knots=0.3 | oak", turned: true },
    "lid/oak_c": #{ material: "Chest Oak C | wood | 0.30 | 0.0024 | grimy | 170f08 2f1f10 46301b | rough=0.45 bands=11 knots=0.6 | oak", turned: true },
    "lid/oak_v": #{ material: "Chest Oak A | wood | 0.26 | 0.0022 | grimy | 1b120a 352314 4f3824 | rough=0.5 bands=9 knots=0.4 | oak" },
    "chest/iron": #{ material: "Forged Iron | rough | 0.13 | 0.0016 | | 121214 1c1c1f 28282a 3a3633 | scale=6 detail=4 contrast=0.6 rough=0.35 | forged" },
    "lid/iron": #{ material: "Forged Iron | rough | 0.13 | 0.0016 | | 121214 1c1c1f 28282a 3a3633 | scale=6 detail=4 contrast=0.6 rough=0.35 | forged" },
    "chest/velvet": #{ material: "Worn Velvet | pile | 0.40 | 0.0006 | | 2c060a 460c13 5e151c | cols=120 rough=1 | velvet" },
    "lid/velvet": #{ material: "Worn Velvet | pile | 0.40 | 0.0006 | | 2c060a 460c13 5e151c | cols=120 rough=1 | velvet" },
    "coins/gold_a": #{ material: "Old Gold A | metal | 0.16 | 0.0010 | | 7e6030 a88244 c6a05c | rough=0.3 grime=0.5 | coin" },
    "coins/gold_b": #{ material: "Old Gold B | metal | 0.12 | 0.0010 | | 664822 927036 b48c4c | rough=0.38 grime=0.5 | coin" },
};

const W = 0.92; const D = 0.54;          // box, outside of the boards
const FOOT = 0.078; const TOP = 0.42;    // lower and upper end of the boards
const T = 0.026;                         // board thickness
const RISE = 0.20;                       // height of the barrel lid
const OPEN = 103.0;
const IRON = 0.0045;                     // strap thickness
const R = 0.0185; const THICK = 0.0028;  // coin
const CELL = 0.0045;                     // height map in which the coins settle

// ---------------------------------------------------------------- joinery

// One hand-hewn board. `c` is the middle of its outer face; along x across = out.
// Edges are chipped, the face is uneven, and two drying cracks run in from the ends.
fn board(o, c, along, across, out, len, wide, thick, mat, seed) {
    let n = max(12, to_int(len / 0.011)); let hw = wide / 2; let rows = [];
    let crack = [random(-0.32, -0.06) * wide, random(0.06, 0.32) * wide];
    let reach = [random(0.15, 0.55), random(0.08, 0.35)]; let from = [random_pick([-1, 1]), random_pick([-1, 1])];
    for i in 0..=n {
        let s = frac(i, n); let x = (s - 0.5) * len;
        let bite = |side| 0.0022 + 0.018 * (perlin3([x * 26.0, side * 7.3, seed]) - 0.30).max(0.0) + 0.0011 * abs(perlin3([x * 90.0, side * 3.1, seed]));
        let lo = bite.call(1.0); let hi = bite.call(2.0);
        let end = if i == 0 || i == n { 0.0022 } else { 0.0 };
        let face = |y| 0.0012 * perlin3([x * 7.0, y * 24.0, seed]) + 0.0005 * perlin3([x * 30.0, y * 90.0, seed + 4.0]) - end;
        let row = [[-hw + end, -thick], [-hw + end, -lo], [-hw + lo * 0.35 + end, -lo * 0.35], [-hw + lo + end, face.call(-hw) - 0.0002]];
        for k in 0..2 {
            let t = if from[k] > 0 { s } else { 1.0 - s };
            let open = (1.0 - t / reach[k]).max(0.0); let y = crack[k] + 0.006 * perlin3([x * 14.0, k * 5.0, seed]) * (0.4 + t);
            let g = 0.0004 + 0.0018 * open;
            row.push([y - g - 0.0012, face.call(y)]); row.push([y, face.call(y) - 0.008 * open ** 0.6]); row.push([y + g + 0.0012, face.call(y)]);
        }
        row.push([hw - hi - end, face.call(hw) - 0.0002]); row.push([hw - hi * 0.35 - end, -hi * 0.35]); row.push([hw - end, -hi]); row.push([hw - end, -thick]);
        rows.push(row.map(|q| c + along * x + across * q[0] + out * q[1]));
    }
    o.rings(rows, mat, #{});
}

// Quads between rows of points. The winding follows `n`, the outside at the first quad.
fn skin(o, rows, mat, n) {
    let k = rows[0].len(); let v = []; let f = [];
    for r in rows { v += r; }
    let turn = dot(cross(rows[0][1] - rows[0][0], rows[1][0] - rows[0][0]), n) < 0.0;
    for i in 0..rows.len() - 1 { for j in 0..k - 1 {
        let a = i * k + j;
        f.push(if turn { [a, a + k, a + k + 1, a + 1] } else { [a, a + 1, a + k + 1, a + k] });
    } }
    o.raw(v, f, mat, #{});
}

// Forged strap over a line of points: hammered face, filed edge of brighter metal and uneven width.
fn strap(o, pts, nrms, side, width, thick, seed) {
    let last = pts.len() - 1; let left = []; let face = []; let right = []; let sl = []; let sr = [];
    let s = 0.0; let w = width / 2.0;
    for i in 0..=last {
        if i > 0 { s += length(pts[i] - pts[i - 1]); }
        let p = pts[i]; let n = nrms[i];
        let wl = w + 0.0011 * perlin3([s * 22.0, 1.0, seed]); let wr = w + 0.0011 * perlin3([s * 22.0, 9.0, seed]);
        let bl = 0.0014 + 0.0016 * abs(perlin3([s * 40.0, 3.0, seed])); let br = 0.0014 + 0.0016 * abs(perlin3([s * 40.0, 5.0, seed]));
        let at = |x, z| p + side * x + n * z;
        let row = [];
        for k in 0..=6 { let x = -wl + bl + (wl + wr - bl - br) * k / 6.0; row.push(at.call(x, thick + 0.0015 * perlin3([s * 48.0, x * 48.0, seed + 20.0]))); }
        sl.push([at.call(-wl, -0.004), at.call(-wl, thick - bl)]); left.push([at.call(-wl, thick - bl), row[0]]);
        face.push(row);
        right.push([row[6], at.call(wr, thick - br)]); sr.push([at.call(wr, thick - br), at.call(wr, -0.004)]);
    }
    let n = nrms[0];
    skin(o, face, "iron", n); skin(o, sl, "iron", side * -1.0); skin(o, sr, "iron", side);
    skin(o, left, "worn", n - side); skin(o, right, "worn", n + side);
    for e in [0, last] {
        let top = face[e]; let low = top.map(|q| q - nrms[e] * (thick + 0.004));
        skin(o, [top, low], "iron", if e == 0 { pts[0] - pts[1] } else { pts[last] - pts[last - 1] });
    }
}
fn bar(o, a, b, n, width, thick, seed) {
    let k = max(4, to_int(length(b - a) / 0.007)); let pts = []; let ns = [];
    for i in 0..=k { pts.push(lerp(a, b, frac(i, k))); ns.push(n); }
    strap(o, pts, ns, normalize(cross(n, b - a)), width, thick, seed);
}

fn across_of(n) { if abs(n.y) < 0.9 { vec3(0, 1, 0) } else { vec3(1, 0, 0) } }

// Hand-set rivet: an uneven dome with a flattened, worn crown.
fn rivet(o, p, n, r) {
    let e = random(0.92, 1.1) * r; let tip = normalize(n + vec3(random(-0.07, 0.07), random(-0.07, 0.07), random(-0.07, 0.07)));
    let turn = facing(tip, across_of(tip));
    o.lathe([[e * 1.12, -0.002], [e * 1.12, 0.0006], [e, 0.0013], [e * 0.95, e * 0.30], [e * 0.78, e * 0.52], [e * 0.5, e * 0.66]], "iron", #{ segs: 16, wobble: 0.05, at: p, rot: turn });
    o.lathe([[e * 0.52, e * 0.64], [e * 0.3, e * 0.71], [0, e * 0.72]], "worn", #{ segs: 16, at: p, rot: turn });
}

// ---------------------------------------------------------------- ornament

// Spiral in the plane, from the outside to the eye.
fn curl(cx, cy, r, start, turns, dir) {
    let out = []; let n = to_int(16 * turns);
    for i in 0..=n { let t = frac(i, n); let a = start + dir * t * turns * 2.0 * PI(); let q = r * (1.0 - 0.86 * t ** 0.8); out.push([cx + q * cos(a), cy + q * sin(a)]); }
    out
}
// Raised wire along a plane line, thinning to a bead. `put(x, y)` maps the plane to space.
fn wire(o, line, r0, r1, put, mat) {
    let n = line.len() - 1; let pts = line.map(|q| put.call(q[0], q[1])); let radii = [];
    for i in 0..=n { let t = frac(i, n); radii.push(lerp(r0, r1, t) * (0.45 + 0.55 * (t * 12.0).min(1.0))); }
    o.tube(pts, radii, mat, #{ segs: 5 });
    let e = line[n]; let up = normalize(cross(put.call(e[0] + 0.002, e[1]) - pts[n], put.call(e[0], e[1] + 0.002) - pts[n]));
    o.lathe([[r1 * 2.1, -0.0006], [r1 * 1.9, r1 * 0.9], [r1, r1 * 1.6], [0, r1 * 1.8]], mat, #{ segs: 8, at: pts[n], rot: facing(up, across_of(up)) });
}
fn leaf(o, x, y, ang, len, put, mat) {
    let mid = []; let radii = [];
    for i in 0..=6 { let t = i / 6.0; let a = ang + 0.7 * t; mid.push(put.call(x + len * t * cos(a), y + len * t * sin(a))); radii.push(0.0003 + len * 0.13 * sin(PI() * t ** 0.7)); }
    o.tube(mid, radii, mat, #{ segs: 5 });
}
// Running vine along a strap; the plane is length and offset from the middle.
fn vine(o, from, to, half, put) {
    let count = max(1, to_int((to - from) / (half * 2.5) + 0.5)); let u = (to - from) / count;
    for i in 0..count {
        let d = if i % 2 == 0 { 1.0 } else { -1.0 }; let s = from + (i + 0.5) * u;
        let line = [[s - u * 0.5, -d * half * 0.75], [s - u * 0.36, -d * half * 0.92], [s - u * 0.12, -d * half * 0.86]] + curl(s + u * 0.02, 0.0, half * 0.80, -d * PI() / 2, 1.6, d);
        wire(o, line, 0.0013, 0.0008, put, "inlay");
        leaf(o, s - u * 0.42, -d * half * 0.72, d * 1.2, half * 0.9, put, "inlay");
        leaf(o, s + u * 0.30, d * half * 0.45, d * 0.1, half * 0.7, put, "inlay");
    }
}
// Twisted gold cord between two points.
fn cord(o, a, b) {
    let d = normalize(b - a); let u = normalize(cross(d, vec3(0, 1, 0))); let v = cross(d, u); let len = length(b - a); let n = to_int(len / 0.0035);
    for k in 0..2 {
        let pts = []; for i in 0..=n { let s = frac(i, n) * len; let g = s / 0.016 * 2.0 * PI() + k * PI(); pts.push(a + d * s + u * (0.0018 * cos(g)) + v * (0.0018 * sin(g))); }
        o.tube(pts, 0.0021, "inlay", #{ segs: 5 });
    }
}
// Closed outline from its right half, listed from the axis back to the axis.
fn mirrored(half, k) {
    let out = half.map(|p| [p.x * k, p.y * k]);
    for i in 1..half.len() - 1 { let p = half[half.len() - 1 - i]; out.push([-p.x * k, p.y * k]); }
    out
}

// ---------------------------------------------------------------- box

fn oak(i) { ["oak_a", "oak_b", "oak_c"][i % 3] }

fn build_chest() {
    let o = object("chest"); let w = global::W; let d = global::D; let t = global::T; let lo = global::FOOT; let hi = global::TOP; let i = global::IRON;
    let x = vec3(1, 0, 0); let y = vec3(0, 1, 0); let z = vec3(0, 0, 1);
    // Boards on a dark core, so the gaps read as depth.
    let n = 4; let k = (hi - lo) / n;
    for b in 0..n {
        let c = lo + (b + 0.5) * k; let h = k - random(0.003, 0.005);
        board(o, vec3(0, c, d / 2 + random(-0.001, 0.0012)), x, y, z, w - 0.004, h, t, oak(b), 3.0 + b);
        board(o, vec3(0, c, -d / 2), x * -1.0, y, z * -1.0, w - 0.004, h, t, oak(b + 1), 13.0 + b);
        for s in [-1.0, 1.0] { board(o, vec3(s * w / 2, c, 0), z * -s, y, x * s, d - 0.004, h, t, oak(b + 2), 23.0 + b + s); }
    }
    for s in [-1.0, 1.0] {
        o.box([0, (lo + hi) / 2 - 0.004, s * (d / 2 - t - 0.001)], [w - 0.05, hi - lo - 0.012, 0.008], "dark", #{});
        o.box([s * (w / 2 - t - 0.001), (lo + hi) / 2 - 0.004, 0], [0.008, hi - lo - 0.012, d - 0.05], "dark", #{});
    }
    o.box([0, lo + 0.01, 0], [w - 0.03, 0.02, d - 0.03], "dark", #{});
    // Plinth boards and turned feet.
    for s in [-1.0, 1.0] {
        board(o, vec3(0, 0.063, s * (d / 2 + 0.014)), x * s, y, z * s, w + 0.030, 0.050, 0.05, "oak_c", 40.0 + s);
        board(o, vec3(s * (w / 2 + 0.014), 0.063, 0), z * -s, y, x * s, d + 0.026, 0.050, 0.05, "oak_a", 50.0 + s);
        for q in [-1.0, 1.0] {
            o.lathe([[0.020, 0], [0.027, 0.002], [0.036, 0.011], [0.0375, 0.019], [0.034, 0.028], [0.025, 0.033], [0.027, 0.036], [0.034, 0.038], [0.034, 0.046]], "iron", #{ segs: 40, wobble: 0.012, at: [s * (w / 2 - 0.028), 0, q * (d / 2 - 0.028)] });
        }
    }
    // Velvet rolled over the inner edge.
    for s in [-1.0, 1.0] { for side in 0..2 {
        let long = (if side == 0 { w } else { d }) - 0.07; let rows = [];
        for a in 0..=60 { let a = (a / 60.0 - 0.5) * long; let row = [];
            for j in 0..=6 {
                let v = j / 6.0; let puff = 0.007 * sin(v * 2.4) + 0.0035 * perlin3([a * 16.0, v * 1.5, side * 4.0 + s]) + 0.002 * abs(sin(a * 60.0));
                let q = (if side == 0 { d } else { w }) / 2 - t - 0.006 - puff; let up = hi - 0.002 - v * 0.09;
                row.push(if side == 0 { vec3(a, up, s * q) } else { vec3(s * q, up, a) });
            }
            rows.push(row); }
        skin(o, rows, "velvet", if side == 0 { z * -s } else { x * -s });
    } }
    // Iron: rim, corners, plinth shoes and vertical straps.
    for s in [-1.0, 1.0] {
        let f = z * s; let g = x * s;
        bar(o, vec3(-w / 2 - i, hi - 0.013, s * d / 2), vec3(w / 2 + i, hi - 0.013, s * d / 2), f, 0.034, i, 1.0 + s);
        bar(o, vec3(s * w / 2, hi - 0.013, -d / 2 - i + 0.001), vec3(s * w / 2, hi - 0.013, d / 2 + i - 0.001), g, 0.034, i, 5.0 + s);
        bar(o, vec3(-w / 2 - i, hi, s * (d / 2 - t / 2 + 0.003)), vec3(w / 2 + i, hi, s * (d / 2 - t / 2 + 0.003)), y, 0.036, i, 11.0 + s);
        bar(o, vec3(s * (w / 2 - t / 2 + 0.003), hi, -d / 2 + 0.03), vec3(s * (w / 2 - t / 2 + 0.003), hi, d / 2 - 0.03), y, 0.036, i, 15.0 + s);
        for q in [-1.0, 1.0] {
            let u = z * q;
            bar(o, vec3(s * (w / 2 - 0.0245), 0.088, q * d / 2), vec3(s * (w / 2 - 0.0245), hi - 0.031, q * d / 2), u, 0.058, i, 21.0 + s + 3 * q);
            bar(o, vec3(s * w / 2, 0.088, q * (d / 2 - 0.0255)), vec3(s * w / 2, hi - 0.031, q * (d / 2 - 0.0255)), g, 0.058, i, 31.0 + s + 3 * q);
            for h in [0.11, 0.20, 0.29, 0.372] {
                rivet(o, vec3(s * (w / 2 - 0.036), h, q * (d / 2 + i)), u, 0.0062);
                rivet(o, vec3(s * (w / 2 + i), h, q * (d / 2 - 0.036)), g, 0.0062);
            }
            bar(o, vec3(s * (w / 2 + 0.018), 0.063, q * (d / 2 + 0.014)), vec3(s * (w / 2 - 0.07), 0.063, q * (d / 2 + 0.014)), u, 0.044, i, 41.0 + s + 3 * q);
            bar(o, vec3(s * (w / 2 + 0.014), 0.063, q * (d / 2 + 0.017)), vec3(s * (w / 2 + 0.014), 0.063, q * (d / 2 - 0.07)), g, 0.044, i, 51.0 + s + 3 * q);
            rivet(o, vec3(s * (w / 2 - 0.045), 0.063, q * (d / 2 + 0.014 + i)), u, 0.0058);
            rivet(o, vec3(s * (w / 2 + 0.014 + i), 0.063, q * (d / 2 - 0.045)), g, 0.0058);
            // Vertical straps in line with the hinges; inlaid at the front.
            let sx = q * 0.235;
            bar(o, vec3(sx, 0.088, s * d / 2), vec3(sx, hi - 0.031, s * d / 2), f, 0.050, i, 61.0 + s + 3 * q);
            for h in [0.102, 0.375] { for m in [-1, 1] { rivet(o, vec3(sx + m * 0.0165, h, s * (d / 2 + i)), f, 0.0055); } }
            if s > 0.0 { vine(o, 0.122, 0.358, 0.017, |l, a| vec3(sx - a, l, d / 2 + i + 0.0004)); }
        }
        for h in linspace(-w / 2 + 0.07, w / 2 - 0.07, 11) { if s < 0.0 || abs(h) > 0.1 { rivet(o, vec3(h, hi - 0.013, s * (d / 2 + i)), f, 0.0052); } }
        for h in linspace(-d / 2 + 0.07, d / 2 - 0.07, 6) { rivet(o, vec3(s * (w / 2 + i), hi - 0.013, h), g, 0.0052); }
        handle(o, s);
    }
    lock(o, d / 2);
    key(o, vec3(0, 0.312, d / 2 + 0.0105));
    for s in [-1.0, 1.0] { chain(o, s * (w / 2 - 0.014)); }
    hinges(o);
    o.finish(#{ sharp_angle: 42, ao: 0 })
}

// Shield-shaped lock plate in layers, with scrollwork around the keyhole.
fn lock(o, z) {
    let half = catmull_rom([vec3(0, 0.098, 0), vec3(0.022, 0.088, 0), vec3(0.050, 0.094, 0), vec3(0.078, 0.086, 0), vec3(0.076, 0.055, 0), vec3(0.082, 0.020, 0), vec3(0.070, -0.022, 0), vec3(0.046, -0.050, 0), vec3(0.024, -0.066, 0), vec3(0.0, -0.092, 0)], 6);
    let y = 0.300; let face = z + 0.0105; let put = |a, b| vec3(a, y + b, face + 0.0003);
    o.plate(mirrored(half, 1.0), 0.010, "worn", #{ bevel: 0.0022, at: [0, y, z + 0.004] });
    o.plate(mirrored(half, 0.955), 0.008, "iron", #{ bevel: 0.0012, at: [0, y, z + 0.0065] });
    let edge = mirrored(half, 0.88).map(|q| put.call(q[0], q[1])); edge.push(edge[0]);
    o.tube(edge, 0.0016, "inlay", #{ segs: 8 });
    for m in [-1.0, 1.0] {
        let flip = |a, b| put.call(a * m, b);
        wire(o, [[0.004, -0.066], [0.018, -0.054], [0.034, -0.040]] + curl(0.036, -0.016, 0.0225, -PI() / 2, 1.9, 1.0), 0.0022, 0.0010, flip, "inlay");
        wire(o, [[0.057, 0.000], [0.061, 0.016]] + curl(0.044, 0.030, 0.017, 0.0, 1.7, 1.0), 0.0019, 0.0009, flip, "inlay");
        wire(o, [[0.005, 0.075], [0.018, 0.070]] + curl(0.034, 0.063, 0.0125, PI(), 1.5, -1.0), 0.0018, 0.0009, flip, "inlay");
        for q in [[0.010, -0.052, 1.0, 0.020], [0.058, 0.004, 1.9, 0.018], [0.028, 0.044, 2.6, 0.016], [0.050, 0.060, 0.2, 0.015]] { leaf(o, q[0], q[1], q[2], q[3], flip, "inlay"); }
        for q in [[0.066, 0.075], [0.063, -0.020]] { rivet(o, vec3(m * q[0], y + q[1], face), vec3(0, 0, 1), 0.0060); }
    }
    // Keyhole and its collar.
    o.lathe([[0.0165, -0.001], [0.0165, 0.0018], [0.0145, 0.0034], [0.0125, 0.0030], [0.0115, 0.0006]], "inlay", #{ segs: 48, at: [0, y + 0.012, face], rot: [90, 0, 0] });
    o.lathe([[0.0055, -0.0004], [0.0055, 0.0004], [0, 0.0004]], "dark", #{ segs: 28, at: [0, y + 0.0155, face], rot: [90, 0, 0] });
    o.plate([[-0.0022, 0.012], [0.0022, 0.012], [0.0040, -0.002], [-0.0040, -0.002]], 0.0008, "dark", #{ at: [0, y + 0.0045, face] });
}

// Key left in the lock: collared shaft and a trefoil bow.
fn key(o, p) {
    let turn = [90, 0, 0];
    o.lathe([[0.0036, -0.004], [0.0036, 0.006], [0.0058, 0.0075], [0.0058, 0.0095], [0.0038, 0.011], [0.0034, 0.026], [0.0060, 0.0275], [0.0066, 0.030], [0.0060, 0.0325], [0.0030, 0.034], [0, 0.034]], "worn", #{ segs: 24, at: p, rot: turn });
    for a in [-90.0, 0.0, 90.0] {
        let c = p + vec3(0, 0, 0.044) + vec3(0, 0.0125 * sin(radians(a)), 0.0125 * cos(radians(a)) + if a == 0.0 { 0.002 } else { 0.0 });
        let ring = []; for k in 0..=24 { let b = k / 24.0 * 2.0 * PI(); ring.push(c + vec3(0, 0.0095 * sin(b), 0.0095 * cos(b))); }
        o.tube(ring, 0.0024, "worn", #{ segs: 10 });
    }
}

// Stay chain from the rim of the box to the rim of the open lid.
fn chain(o, x) {
    let a = vec3(x, global::TOP + global::IRON, 0.02); let reach = 0.29;
    let b = vec3(x, global::TOP + 0.006, -global::D / 2 - 0.009) + rot(-global::OPEN, 0, 0) * vec3(0, -global::IRON, reach);
    for q in [[a, vec3(0, 1, 0)], [b, rot(-global::OPEN, 0, 0) * vec3(0, -1, 0)]] {
        o.lathe([[0.012, -0.001], [0.012, 0.002], [0.009, 0.0035], [0.004, 0.004], [0.004, 0.007], [0, 0.007]], "iron", #{ segs: 24, at: q[0], rot: facing(q[1], vec3(1, 0, 0)) });
        let eye = []; for k in 0..=18 { let g = k / 18.0 * 2.0 * PI(); eye.push(q[0] + q[1] * (0.011 + 0.006 * sin(g)) + vec3(0.006 * cos(g), 0, 0)); }
        o.tube(eye, 0.0020, "worn", #{ segs: 8 });
    }
    a += vec3(0, 0.011, 0); b += rot(-global::OPEN, 0, 0) * vec3(0, -0.011, 0);
    let hang = |t| lerp(a, b, t) - vec3(0, 0.10 * t * (1.0 - t), 0);
    let n = to_int(length(b - a) * 1.02 / 0.0138);
    for i in 0..n {
        let p = hang.call((i + 0.5) / n); let d = normalize(hang.call((i + 0.6) / n) - hang.call((i + 0.4) / n));
        let u = if i % 2 == 0 { vec3(1, 0, 0) } else { normalize(cross(d, vec3(1, 0, 0))) }; let link = [];
        for k in 0..=16 { let g = k / 16.0 * 2.0 * PI(); let c = cos(g); link.push(p + d * (0.0055 * sin(g) + 0.0030 * (if sin(g) >= 0.0 { 1.0 } else { -1.0 }) * abs(sin(g)) ** 0.3) + u * (0.0052 * c)); }
        o.tube(link, 0.0016, "worn", #{ segs: 7 });
    }
}

// Twisted drop handle in two forged eyes.
fn handle(o, s) {
    let x = s * (global::W / 2); let y = 0.285; let n = vec3(s, 0, 0); let shield = [];
    for k in 0..36 { let a = k / 36.0 * 2.0 * PI(); let r = 0.030 + 0.006 * cos(4.0 * a); shield.push([r * cos(a), r * sin(a) * 1.15]); }
    for q in [-1.0, 1.0] {
        o.plate(shield, 0.007, "iron", #{ bevel: 0.0016, at: vec3(x + s * 0.0015, y, q * 0.070), rot: [0, s * 90, 0] });
        for m in [-1, 1] { rivet(o, vec3(x + s * 0.005, y + m * 0.026, q * 0.070), n, 0.0045); }
        let eye = []; for k in 0..=24 { let a = k / 24.0 * 2.0 * PI(); eye.push(vec3(x + s * (0.016 + 0.013 * cos(a)), y + 0.013 * sin(a), q * 0.070)); }
        o.tube(eye, 0.0048, "worn", #{ segs: 10 });
        o.lathe([[0, -0.007], [0.005, -0.005], [0.0075, 0], [0.005, 0.005], [0, 0.007]], "worn", #{ segs: 16, at: [x + s * 0.016, y + 0.006, q * 0.090] });
    }
    // Bail: round at the eyes, square and twisted in the grip.
    let path = catmull_rom([vec3(0.016, 0.006, -0.088), vec3(0.016, 0.001, -0.072), vec3(0.019, -0.008, -0.060), vec3(0.024, -0.042, -0.054), vec3(0.027, -0.062, -0.034), vec3(0.028, -0.068, 0), vec3(0.027, -0.062, 0.034), vec3(0.024, -0.042, 0.054), vec3(0.019, -0.008, 0.060), vec3(0.016, 0.001, 0.072), vec3(0.016, 0.006, 0.088)], 12);
    let m = path.len() - 1; let rows = [];
    for i in 0..=m {
        let p = path[i]; let t = frac(i, m); let dir = normalize(path[min(i + 1, m)] - path[max(i - 1, 0)]);
        let a = normalize(cross(dir, vec3(1, 0.2, 0))); let b = cross(dir, a);
        let mid = smoothstep(0.26, 0.32, t) * (1.0 - smoothstep(0.68, 0.74, t)); let twist = t * 34.0 * mid; let row = [];
        for k in 0..16 {
            let g = k / 16.0 * 2.0 * PI(); let sq = 1.0 / (abs(cos(g)) ** 5 + abs(sin(g)) ** 5) ** 0.2;
            let r = 0.0056 * lerp(1.0, sq, mid) * (0.75 + 0.45 * sin(PI() * t));
            let q = p + a * (r * cos(g + twist)) + b * (r * sin(g + twist)); row.push(vec3(x + s * q.x, y + q.y, q.z));
        }
        rows.push(row);
    }
    o.rings(rows, "worn", #{});
}

// Three hinges: interleaved barrels on a pin with turned ends.
fn hinges(o) {
    let z = -global::D / 2 - 0.009; let y = global::TOP + 0.006;
    for h in [-0.235, 0.0, 0.235] {
        for k in 0..5 { o.lathe([[0.0065, -0.0062], [0.0082, -0.0056], [0.0085, 0.0], [0.0082, 0.0056], [0.0065, 0.0062]], if k % 2 == 0 { "worn" } else { "iron" }, #{ segs: 24, at: [h + (k - 2) * 0.0128, y, z], rot: [0, 0, 90] }); }
        for q in [-1, 1] { o.lathe([[0, -0.005], [0.0045, -0.003], [0.0058, 0], [0.0045, 0.003], [0, 0.005]], "worn", #{ segs: 16, at: [h + q * 0.035, y, z], rot: [0, 0, 90] }); }
    }
}

// ---------------------------------------------------------------- lid

// Barrel section of the closed lid from the back (z = 0) to the front (z = D) at equal distances:
// points moved outward by `off`, their normals and the length.
fn arch(off, n) {
    let d = global::D; let raw = [vec3(0, 0, 0)]; let len = [0.0];
    for i in 0..=240 {
        let a = i / 240.0 * PI(); let c = cos(a); let s = sin(a).max(0.0);
        raw.push(vec3(0, 0.012 + global::RISE * s ** 0.72, d / 2 - d / 2 * (if c < 0.0 { -1.0 } else { 1.0 }) * abs(c) ** 0.86));
    }
    raw.push(vec3(0, 0, d));
    for i in 1..raw.len() { len.push(len[i - 1] + length(raw[i] - raw[i - 1])); }
    let total = len[len.len() - 1]; let pts = []; let j = 0;
    for i in 0..=n {
        let s = total * i / n; while j < raw.len() - 2 && len[j + 1] < s { j += 1; }
        pts.push(lerp(raw[j], raw[j + 1], ((s - len[j]) / (len[j + 1] - len[j]).max(0.000001)).min(1.0)));
    }
    let nrm = []; for i in 0..=n { let t = pts[min(i + 1, n)] - pts[max(i - 1, 0)]; nrm.push(normalize(vec3(0, t.z, -t.y))); }
    let moved = []; for i in 0..=n { moved.push(pts[i] + nrm[i] * off); }
    #{ p: moved, n: nrm, len: total }
}

fn build_lid() {
    let o = object("closed"); let w = global::W; let d = global::D; let t = global::T; let i = global::IRON;
    let x = vec3(1, 0, 0); let y = vec3(0, 1, 0); let z = vec3(0, 0, 1);
    // Staves on a dark core.
    let n = 9; let a = arch(0.0, n * 2);
    for k in 0..n {
        let p = a.p[k * 2]; let q = a.p[k * 2 + 2]; let up = normalize(cross(q - p, x));
        if dot(up, a.n[k * 2 + 1]) < 0.0 { up *= -1.0; }
        let c = (p + q) * 0.5; c += up * (dot(a.p[k * 2 + 1] - c, up) * 0.6);
        board(o, c, x, normalize(cross(up, x)), up, w - 0.004, length(q - p) - 0.0025, t, oak(k * 2 + k / 3), 70.0 + k);
    }
    let core = arch(-0.012, 40); skin(o, core.p.map(|p| [p - x * (w / 2 - 0.01), p + x * (w / 2 - 0.01)]), "dark", core.n[0]);
    let cut = arch(-0.006, 160).p; let level = [0.0, 0.074, 0.142, global::RISE + 0.004];
    let reach = |h| { let r = 0.01; for p in cut { if p.z < d / 2 && p.y >= h { r = d / 2 - p.z; break; } } r };
    for s in [-1.0, 1.0] {
        // End panel: three boards cut to the arch.
        for k in 0..3 {
            let line = []; for j in 0..=10 { let h = lerp(level[k] + 0.0015, level[k + 1] - 0.0015, j / 10.0); line.push([reach.call(h), h]); }
            let back = []; for j in 0..=10 { let q = line[10 - j]; back.push([-q[0], q[1]]); }
            o.plate(line + back, 0.020, "oak_v", #{ bevel: 0.0025, at: vec3(s * (w / 2 - 0.014 + random(-0.001, 0.001)), 0, d / 2), rot: [0, 90, 0] });
        }
        // Hoop on the edge and its leaf on the end panel.
        let h = arch(0.0, 90); strap(o, h.p.map(|p| p + x * (s * (w / 2 - 0.020))), h.n, x, 0.050, i, 80.0 + s);
        let e = arch(-0.018, 90); strap(o, e.p.map(|p| p + x * (s * w / 2)), e.p.map(|p| x * s), y, 0.030, i, 84.0 + s);
        let e2 = arch(-0.013, 26); for k in 1..13 { rivet(o, e2.p[k * 2] + x * (s * (w / 2 + i)), x * s, 0.0050); }
        let h2 = arch(i, 28); for k in 1..14 { rivet(o, h2.p[k * 2] + x * (s * (w / 2 - 0.026)), h2.n[k * 2], 0.0058); }
        // Inlaid straps in line with those of the box.
        let sx = s * 0.235; strap(o, h.p.map(|p| p + x * sx), h.n, x, 0.050, i, 90.0 + s);
        let fine = arch(i + 0.0004, 400);
        vine(o, 0.05, fine.len - 0.05, 0.017, |q, a| { let k = min(399, max(0, to_int(q / fine.len * 400))); lerp(fine.p[k], fine.p[k + 1], q / fine.len * 400 - k) + x * (sx + a) });
        for k in [12, 388] { for m in [-1, 1] { rivet(o, fine.p[k] + x * (sx + m * 0.0165), fine.n[k], 0.0055); } }
    }
    // Rim: outer band, flat band on the edge of the staves, studs along the velvet.
    let down = y * -1.0;
    for q in [0.0, 1.0] {
        let side = q * 2.0 - 1.0; let e = d * q - side * 0.014;
        bar(o, vec3(-w / 2 - i, 0.013, d * q), vec3(w / 2 + i, 0.013, d * q), z * side, 0.030, i + 0.001, 96.0 + q);
        bar(o, vec3(-w / 2 - i, 0, e), vec3(w / 2 + i, 0, e), down, 0.036, i, 98.0 + q);
        bar(o, vec3(side * (w / 2 - 0.014), 0, 0.031), vec3(side * (w / 2 - 0.014), 0, d - 0.031), down, 0.036, i, 100.0 + q);
        for h in linspace(0.06, d - 0.06, 8) { rivet(o, vec3(side * (w / 2 - 0.014), -i, h), down, 0.0048); }
        cord(o, vec3(-w / 2 + 0.036, -0.003, d * q - side * 0.036), vec3(w / 2 - 0.036, -0.003, d * q - side * 0.036));
        cord(o, vec3(side * (w / 2 - 0.036), -0.003, 0.036), vec3(side * (w / 2 - 0.036), -0.003, d - 0.036));
    }
    for h in linspace(-w / 2 + 0.03, w / 2 - 0.03, 15) { rivet(o, vec3(h, -i, d - 0.014), down, 0.0048); }
    lining(o);
    hasp(o);
    o.finish(#{ sharp_angle: 42, ao: 0 });
    let lid = object("lid"); lid.add(o, #{ rot: [-global::OPEN, 0, 0] });
    lid.place([0, global::TOP + 0.006, -global::D / 2 - 0.009])
}

// Velvet over padding, tufted in diamonds with gilt buttons.
fn lining(o) {
    let w = global::W - 0.062; let t = global::T; let nu = 120; let nv = 84;
    let inner = arch(-t - 0.004, nv); let x = vec3(1, 0, 0); let step = 0.098; let rows = [];
    for i in 0..=nu {
        let a = (frac(i, nu) - 0.5) * w; let row = [];
        for j in 0..=nv {
            let s = (frac(j, nv) - 0.5) * inner.len; let hem = min(1.0, min(j, nv - j) / 5.0);
            let puff = 0.024 * (abs(sin(PI() * (a + s) / step)) * abs(sin(PI() * (a - s) / step))) ** 0.5 + 0.0022 * perlin3([a * 28.0, s * 28.0, 2.0]);
            row.push(inner.p[j] + x * a - inner.n[j] * (puff * hem));
        }
        rows.push(row);
    }
    skin(o, rows, "velvet", inner.n[0] * -1.0);
    for i in -9..=9 { for j in -9..=9 {
        let a = i * step / 2; let s = j * step / 2;
        if (i + j) % 2 != 0 || abs(a) > w / 2 - 0.012 || abs(s) > inner.len / 2 - 0.02 { continue; }
        let k = to_int((s / inner.len + 0.5) * nv + 0.5); let n = inner.n[k] * -1.0;
        o.lathe([[0.0062, 0.0], [0.0060, 0.0024], [0.0042, 0.0042], [0, 0.0048]], "inlay", #{ segs: 16, at: inner.p[k] + x * a + n * 0.0005, rot: facing(n, x) });
    } }
    // Padded ends.
    let e = arch(-t - 0.002, 60).p; let mid = vec3(0, 0.06, global::D / 2);
    for s in [-1.0, 1.0] {
        let rows = [];
        for k in 0..=8 { let f = 1.0 - k / 8.0; rows.push(e.map(|p| { let q = mid + (p - mid) * f; vec3(s * (w / 2 + 0.004 - 0.012 * (1.0 - f ** 6) - 0.002 * perlin3([q.y * 22.0, q.z * 22.0, s])), q.y.max(0.0), q.z) })); }
        skin(o, rows, "velvet", x * -s);
    }
}

// Hasp hanging from the raised front edge: built upright, turned against the lid.
fn hasp(o) {
    let h = object("hasp"); let half = catmull_rom([vec3(0.0, 0.0, 0), vec3(0.022, -0.002, 0), vec3(0.024, -0.018, 0), vec3(0.017, -0.040, 0), vec3(0.020, -0.070, 0), vec3(0.027, -0.090, 0), vec3(0.020, -0.112, 0), vec3(0, -0.126, 0)], 5);
    h.plate(mirrored(half, 1.0), 0.006, "worn", #{ bevel: 0.0018 });
    h.plate(mirrored(half, 0.92), 0.0066, "iron", #{ bevel: 0.0008, at: [0, -0.004, 0.0006] });
    h.plate([[-0.0045, -0.078], [0.0045, -0.078], [0.0045, -0.102], [-0.0045, -0.102]], 0.0078, "dark", #{ at: [0, 0, 0.0003] });
    for m in [-1.0, 1.0] { wire(h, [[0.001, -0.012], [0.003, -0.030]] + curl(0.0085, -0.034, 0.0062, PI(), 1.3, 1.0), 0.0011, 0.0007, |a, b| vec3(a * m, b, 0.0042), "inlay"); }
    for k in -1..=1 { h.lathe([[0.0055, -0.0068], [0.0068, -0.006], [0.0068, 0.006], [0.0055, 0.0068]], "worn", #{ segs: 20, at: [k * 0.0142, 0.002, 0], rot: [0, 0, 90] }); }
    o.add(h, #{ at: [0, -0.0145, global::D + 0.004], rot: [global::OPEN, 0, 0] });
}

// ---------------------------------------------------------------- settling

// Height map, one number per cell. Things that settle on it read it and leave their own height.
fn terrain(x0, z0, nx, nz, height) {
    let h = []; for j in 0..nz { for i in 0..nx { h.push(height.call(x0 + (i + 0.5) * global::CELL, z0 + (j + 0.5) * global::CELL)); } }
    let top = h.map(|v| -1); #{ x: x0, z: z0, nx: nx, nz: nz, h: h, top: top }
}
// Cells under a disc: [dx, dz, height, index].
fn under(x, z, r) {
    let c = global::CELL; let out = []; let r2 = r * r;
    let i0 = max(0, to_int((x - r - this.x) / c)); let i1 = min(this.nx - 1, to_int((x + r - this.x) / c));
    let j0 = max(0, to_int((z - r - this.z) / c)); let j1 = min(this.nz - 1, to_int((z + r - this.z) / c));
    for j in j0..=j1 {
        let dz = this.z + (j + 0.5) * c - z;
        for i in i0..=i1 { let dx = this.x + (i + 0.5) * c - x; if dx * dx + dz * dz <= r2 { let k = j * this.nx + i; out.push([dx, dz, this.h[k], k]); } }
    }
    out
}
// Lowest plane y = c + a dx + b dz that touches the cells from above: where a dropped disc comes to rest.
fn rest(cells, r) {
    let a = 0.0; let b = 0.0; let step = 0.42; let best = #{ c: 1000000.0, a: 0.0, b: 0.0, gap: 0.0 };
    for k in 0..20 {
        let m = -1000000.0; let mx = 0.0; let mz = 0.0;
        for q in cells { let v = q[2] - a * q[0] - b * q[1]; if v > m { m = v; mx = q[0]; mz = q[1]; } }
        if m < best.c { best.c = m; best.a = a; best.b = b; }
        a += step * mx / r; b += step * mz / r; step *= 0.80;
    }
    for q in cells { best.gap += best.c + best.a * q[0] + best.b * q[1] - q[2]; }
    best.gap /= cells.len(); best.up = normalize(vec3(-best.a, 1, -best.b)); best
}
// Leave coin `id` on the map; `top` keeps who is seen from above in each cell.
fn cover(cells, f, id) {
    let up = f.c + global::THICK / f.up.y;
    for q in cells { this.h[q[3]] = up + f.a * q[0] + f.b * q[1]; this.top[q[3]] = id; }
}

// ---------------------------------------------------------------- treasure

// Raised shape on a coin: outline in the plane, sloping sides, no underside.
fn emboss(o, shape, y, h, mat) {
    let n = shape.len(); let mx = 0.0; let mz = 0.0; for q in shape { mx += q[0] / n; mz += q[1] / n; }
    let v = shape.map(|q| vec3(q[0], y - 0.0002, -q[1])) + shape.map(|q| vec3(lerp(mx, q[0], 0.86), y + h, -lerp(mz, q[1], 0.86)));
    let area = 0.0; for i in 0..n { let a = shape[i]; let b = shape[(i + 1) % n]; area += a[0] * b[1] - b[0] * a[1]; }
    let top = []; let faces = [];
    for i in 0..n { let j = (i + 1) % n; faces.push(if area > 0.0 { [i, j, n + j, n + i] } else { [i, n + i, n + j, j] }); top.push(n + if area > 0.0 { i } else { n - 1 - i }); }
    faces.push(top); o.raw(v, faces, mat, #{});
}

// Struck coin: raised rim, legend, ring and a device in relief. `kind` 0 to 3; 4 is a blank for buried layers.
fn coin(kind, mat) {
    let o = object("coin"); let r = global::R; let t = global::THICK;
    o.lathe([[r * 0.96, 0], [r, 0.0006], [r, t - 0.0005], [r * 0.955, t + 0.0001], [r * 0.90, t - 0.0006], [0, t - 0.0005]], mat, #{ segs: if kind == 4 { 20 } else { 28 }, wobble: 0.012 });
    if kind == 4 { return o; }
    let y = t - 0.0006;
    for k in 0..22 {
        if (k * 7 + kind * 3) % 11 == 0 { continue; }
        let a = k * 360.0 / 22;
        let p = rot(0, a, 0) * vec3(0, 0, r * 0.775); let turn = rot(0, a + ((k * 3) % 5 - 2) * 9, 0); let e = 0.00035 + 0.00018 * ((k * 5 + kind) % 3);
        emboss(o, [[-e, -0.0012], [e, -0.0012], [e, 0.0012], [-e, 0.0012]].map(|q| { let v = p + turn * vec3(q[0], 0, q[1]); [v.x, -v.z] }), y, 0.0007, mat);
    }
    let line = []; for k in 0..=20 { let a = k / 20.0 * 2.0 * PI(); line.push(vec3(cos(a) * r * 0.64, y, sin(a) * r * 0.64)); } o.tube(line, 0.0005, mat, #{ segs: 3, cap: false });
    let relief = |shape, k| emboss(o, shape.map(|q| [q[0] * r * 0.60, q[1] * r * 0.60]), y, 0.0008 + k, mat);
    let block = |x, z, w, h, k| relief.call([[x - w, z - h], [x + w, z - h], [x + w, z + h], [x - w, z + h]], k);
    if kind == 0 {
        // Laureate head in profile.
        relief.call([[0.30, 0.86], [0.02, 0.98], [-0.35, 0.86], [-0.58, 0.55], [-0.60, 0.15], [-0.42, -0.22], [-0.46, -0.52], [-0.72, -0.82], [-0.2, -0.98], [0.42, -0.86], [0.18, -0.55], [0.20, -0.36], [0.46, -0.34], [0.50, -0.20], [0.44, -0.10], [0.54, -0.04], [0.50, 0.08], [0.68, 0.18], [0.52, 0.42], [0.50, 0.66]], 0.0002);
        for k in 0..6 { let a = 0.5 + k * 0.42; let p = vec3(cos(a) * 0.50 - 0.02, 0, -sin(a) * 0.50 - 0.26) * (r * 0.6); o.lathe([[0.0011, 0], [0.0007, 0.0007], [0, 0.0009]], mat, #{ segs: 6, at: [p.x, y + 0.001, p.z] }); }
    } else if kind == 1 {
        // Cross potent with four pellets.
        block.call(0.0, 0.0, 0.13, 0.9, 0.0002); block.call(0.0, 0.0, 0.9, 0.13, 0.00021);
        for s in [-0.92, 0.92] { block.call(0.0, s, 0.38, 0.10, 0.0003); block.call(s, 0.0, 0.10, 0.38, 0.0003);
            for q in [-0.92, 0.92] { o.lathe([[0.0019, 0], [0.0014, 0.0009], [0, 0.0012]], mat, #{ segs: 8, at: [s * r * 0.31, y, q * r * 0.31] }); } }
    } else if kind == 2 {
        // Quartered shield under a crown.
        relief.call([[-0.55, 0.32], [0.55, 0.32], [0.55, -0.3], [0.32, -0.72], [0, -0.95], [-0.32, -0.72], [-0.55, -0.3]], 0.0);
        block.call(0.0, -0.26, 0.06, 0.54, 0.0006); block.call(0.0, -0.18, 0.5, 0.06, 0.00061);
        relief.call([[-0.45, 0.42], [0.45, 0.42], [0.58, 0.88], [0.26, 0.66], [0, 0.98], [-0.26, 0.66], [-0.58, 0.88]], 0.0001);
    } else {
        // Sun with sixteen rays.
        let star = []; for k in 0..32 { let a = k / 32.0 * 2.0 * PI(); let q = if k % 2 == 0 { 0.98 } else { 0.55 }; star.push([q * cos(a), q * sin(a)]); }
        relief.call(star, 0.0); o.lathe([[r * 0.25, 0], [r * 0.23, 0.0012], [r * 0.12, 0.0019], [0, 0.0021]], mat, #{ segs: 14, at: [0, y, 0] });
    }
    o
}

// Closed convex stone from its facets.
fn cut_stone(facets, mat) {
    let o = object("stone"); let v = []; let faces = [];
    for f in facets {
        let c = vec3(0, 0, 0); for p in f { c += p; }
        let out = dot(cross(f[1] - f[0], f[2] - f[0]), c) > 0.0; let n = f.len(); let face = [];
        for i in 0..n { face.push(v.len() + if out { i } else { n - 1 - i }); }
        v += f; faces.push(face);
    }
    o.raw(v, faces, mat, #{ flat: true }); o
}
// Brilliant cut of radius 1, `sx` wide: table, stars, kites, girdle, pavilion.
fn brilliant(mat, sx) {
    let at = |r, a, y| vec3(sx * r * cos(radians(a)), y, r * sin(radians(a))); let f = []; let table = [];
    for i in 0..8 { table.push(at.call(0.58, i * 45.0, 0.36)); }
    f.push(table); let culet = vec3(0, -0.86, 0); let dn = vec3(0, 0.07, 0);
    for i in 0..8 {
        let a = i * 45.0; let t0 = at.call(0.58, a, 0.36); let t1 = at.call(0.58, a + 45, 0.36); let s = at.call(0.80, a + 22.5, 0.215); let p = at.call(0.80, a - 22.5, 0.215);
        let g = at.call(1.0, a, 0.03); let g1 = at.call(1.0, a + 22.5, 0.03); let g2 = at.call(1.0, a + 45, 0.03);
        let m = at.call(0.34, a + 22.5, -0.60); let m0 = at.call(0.34, a - 22.5, -0.60);
        f += [[t0, t1, s], [t0, s, g], [t0, p, g], [s, g, g1], [s, g1, g2], [g, g1, g1 - dn, g - dn], [g1, g2, g2 - dn, g1 - dn]];
        f += [[g - dn, g1 - dn, m], [g1 - dn, g2 - dn, m], [g - dn, m, culet], [g - dn, m0, culet]];
    }
    cut_stone(f, mat)
}
// Emerald cut: steps around a rectangle 1 deep and `sx` wide, corners cut.
fn step_cut(mat, sx) {
    let ring = |k, y| { let a = sx * k; let c = 0.30 * k; [vec3(a, y, c - k), vec3(a, y, k - c), vec3(a - c, y, k), vec3(c - a, y, k), vec3(-a, y, k - c), vec3(-a, y, c - k), vec3(c - a, y, -k), vec3(a - c, y, -k)] };
    let rs = [[0.60, 0.34], [0.75, 0.27], [0.89, 0.16], [1.0, 0.02], [1.0, -0.05], [0.78, -0.33], [0.50, -0.56], [0.14, -0.72]].map(|q| ring.call(q[0], q[1]));
    let f = [rs[0], rs[7]];
    for k in 0..7 { for i in 0..8 { let j = (i + 1) % 8; f.push([rs[k][i], rs[k][j], rs[k + 1][j], rs[k + 1][i]]); } }
    cut_stone(f, mat)
}
fn bezel(o, stone, p, n, r) {
    let turn = facing(n, across_of(n));
    o.lathe([[r * 1.35, -0.001], [r * 1.35, r * 0.18], [r * 1.18, r * 0.50], [r * 1.02, r * 0.52], [r * 0.96, r * 0.30]], "regal", #{ segs: 28, at: p, rot: turn });
    o.add(stone, #{ at: p + n * (r * 0.38), rot: turn, scale: r });
}
fn pearl() {
    let o = object("pearl"); let line = []; for i in 0..=8 { let a = i / 8.0 * PI(); line.push([sin(a).max(0.0), -cos(a)]); }
    line[8] = [0.0, 1.0]; o.lathe(line, "pearl", #{ segs: 14 }); o
}

// Open crown: band with beaded edges and stones, fleurs-de-lis and pearls.
fn crown(gems) {
    let o = object("crown"); let r = 0.078; let h = 0.030; let bead = pearl();
    o.lathe([[r - 0.0015, 0], [r + 0.0015, 0], [r + 0.0015, h], [r - 0.0015, h], [r - 0.0015, 0]], "regal", #{ segs: 96 });
    for y in [0.0005, h - 0.0005] {
        let line = []; for k in 0..=96 { let a = k / 96.0 * 2.0 * PI(); line.push(vec3((r + 0.001) * cos(a), y, (r + 0.001) * sin(a))); } o.tube(line, 0.0023, "regal", #{ segs: 8 });
        let inset = if y < 0.01 { 0.0042 } else { -0.0042 };
        for k in 0..72 { let a = k / 72.0 * 2.0 * PI(); o.lathe([[0.0021, -0.0002], [0.0016, 0.0012], [0, 0.0019]], "regal", #{ segs: 8, at: [(r + 0.0014) * cos(a), y + inset, (r + 0.0014) * sin(a)], rot: facing([cos(a), 0, sin(a)], [0, 1, 0]) }); }
    }
    let half = catmull_rom([vec3(0.0075, 0, 0), vec3(0.0042, 0.010, 0), vec3(0.0060, 0.0155, 0), vec3(0.0120, 0.0130, 0), vec3(0.0185, 0.0150, 0), vec3(0.0205, 0.0215, 0), vec3(0.0160, 0.0275, 0), vec3(0.0110, 0.0265, 0), vec3(0.0105, 0.0225, 0), vec3(0.0065, 0.0230, 0), vec3(0.0085, 0.0330, 0), vec3(0.0070, 0.0430, 0), vec3(0.0, 0.0560, 0)], 4);
    let fleur = mirrored(half, 1.0); fleur.push([-half[0].x, 0.0]);
    for k in 0..8 {
        let a = k * 45.0; let n = rot(0, a, 0) * vec3(0, 0, 1);
        o.plate(fleur, 0.0034, "regal", #{ bevel: 0.0012, at: n * r + vec3(0, h, 0), rot: [0, a, 0] });
        bezel(o, gems[k % 2], n * (r + 0.0015) + vec3(0, h / 2, 0), n, if k % 2 == 0 { 0.0080 } else { 0.0065 });
        bezel(o, gems[1 - k % 2], n * (r + 0.0014) + vec3(0, h + 0.0205, 0), n, 0.0036);
        o.add(bead, #{ at: n * r + vec3(0, h + 0.0585, 0), scale: 0.0044 });
        let m = rot(0, a + 22.5, 0) * vec3(0, 0, 1); let side = cross(m, vec3(0, 1, 0));
        for q in [-1.0, 1.0] {
            o.tube([m * r + vec3(0, h - 0.002, 0) + side * (q * 0.012), m * r + vec3(0, h + 0.008, 0) + side * (q * 0.005), m * r + vec3(0, h + 0.021, 0)], [0.0022, 0.0020, 0.0014], "regal", #{ segs: 8 });
            o.add(bead, #{ at: m * (r + 0.003) + vec3(0, h / 2 + q * 0.0042, 0), scale: 0.0030 });
        }
        o.add(bead, #{ at: m * r + vec3(0, h + 0.0245, 0), scale: 0.0042 });
    }
    o
}

// Lobed foot and knop, calyx of leaves, bowl with set stones and scrolls.
fn chalice(gems) {
    let o = object("chalice"); let n = 80;
    // Radius, height, depth of the lobes.
    let line = [[0.046, 0.0, 0.10], [0.047, 0.003, 0.10], [0.044, 0.0055, 0.10], [0.0435, 0.008, 0.10], [0.038, 0.012, 0.14], [0.028, 0.018, 0.16], [0.018, 0.027, 0.12], [0.0115, 0.038, 0.05], [0.0095, 0.048, 0], [0.0135, 0.0495, 0], [0.0135, 0.052, 0], [0.0095, 0.0535, 0], [0.012, 0.057, 0.04], [0.018, 0.062, 0.08], [0.0195, 0.067, 0.08], [0.018, 0.072, 0.08], [0.012, 0.077, 0.04], [0.0095, 0.0805, 0], [0.0135, 0.082, 0], [0.0135, 0.0845, 0], [0.010, 0.086, 0], [0.012, 0.091, 0.05], [0.022, 0.097, 0.10], [0.032, 0.106, 0.10], [0.038, 0.117, 0.06], [0.0405, 0.127, 0.0], [0.0412, 0.128, 0], [0.0412, 0.1305, 0], [0.0405, 0.1315, 0], [0.0425, 0.148, 0], [0.0450, 0.1625, 0], [0.0470, 0.1640, 0], [0.0475, 0.1665, 0], [0.0462, 0.1685, 0], [0.0445, 0.1675, 0], [0.041, 0.148, 0], [0.038, 0.125, 0], [0.028, 0.107, 0], [0.012, 0.099, 0]];
    o.rings(line.map(|q| { let row = []; for k in 0..n { let a = k * 2.0 * PI() / n; let r = q[0] * (1.0 - q[2] * (1.0 - abs(cos(4.0 * a)) ** 0.7)); row.push(vec3(r * cos(a), q[1], r * sin(a))); } row }), "regal", #{});
    for k in 0..8 {
        let a = k * 45.0; let m = rot(0, a, 0) * vec3(0, 0, 1);
        if k % 2 == 0 {
            bezel(o, gems[(k / 2) % 2], m * 0.0415 + vec3(0, 0.146, 0), normalize(m - vec3(0, 0.1, 0)), 0.0058);
            bezel(o, gems[1 - (k / 2) % 2], m * 0.0190 + vec3(0, 0.067, 0), m, 0.0036);
        } else {
            let put = |x, y| rot(0, a + degrees(x / 0.042), 0) * vec3(0, 0, 0.0408 + (y - 0.131) * 0.13) + vec3(0, y, 0);
            for q in [-1.0, 1.0] { wire(o, curl(q * 0.0076, 0.1465, 0.0064, if q > 0.0 { PI() } else { 0.0 }, 1.4, q), 0.0011, 0.0007, put, "regal"); }
        }
        let tip = rot(0, a + 22.5, 0) * vec3(0, 0, 1);
        o.sweep([tip * 0.013 + vec3(0, 0.090, 0), tip * 0.0245 + vec3(0, 0.0965, 0), tip * 0.0345 + vec3(0, 0.106, 0), tip * 0.0405 + vec3(0, 0.118, 0), tip * 0.045 + vec3(0, 0.1265, 0)], [[0.002, 0.0012], [0.0065, 0.0014], [0.0080, 0.0014], [0.0055, 0.0012], [0.0008, 0.0008]], "regal", #{ front: tip, segs: 10 });
    }
    o
}

// Dagger standing in the heap: `y` 0 is the guard, the blade points down.
fn dagger(gem) {
    let o = object("dagger");
    let blade = []; let wide = []; for i in 0..=10 { let t = i / 10.0; blade.push([0, -0.004 - 0.19 * t, 0]); wide.push([0.0145 * (1.0 - t ** 2.5) + 0.0005, 0.0034 * (1.0 - t * 0.7)]); }
    o.sweep(blade, wide, "steel", #{ front: [0, 0, 1], segs: 4, flat: true });
    o.lathe([[0.012, -0.007], [0.014, -0.004], [0.012, 0.0], [0.0105, 0.006], [0.0085, 0.008]], "regal", #{ segs: 32 });
    for s in [-1.0, 1.0] {
        let arm = catmull_rom([vec3(0, -0.002, 0), vec3(s * 0.018, -0.003, 0), vec3(s * 0.034, -0.008, 0), vec3(s * 0.046, -0.018, 0)], 6); let n = arm.len() - 1; let radii = [];
        for i in 0..=n { radii.push(0.0062 - 0.0028 * i / n); }
        o.tube(arm, radii, "regal", #{ segs: 14 });
        o.lathe([[0, -0.0066], [0.0048, -0.0046], [0.0066, 0], [0.0048, 0.0046], [0, 0.0066]], "regal", #{ segs: 18, at: [s * 0.048, -0.020, 0] });
        bezel(o, gem, vec3(0, -0.001, s * 0.0115), vec3(0, 0, s), 0.0068);
    }
    // Leather grip bound with twisted wire.
    o.lathe([[0.0075, 0.006], [0.0092, 0.020], [0.0098, 0.040], [0.0085, 0.062], [0.0070, 0.076]], "leather", #{ segs: 24 });
    for k in 0..2 { let wind = []; for i in 0..=150 { let t = i / 150.0; let g = t * 7.0 * 2.0 * PI() + k * PI(); let q = 0.0076 + 0.0024 * sin(PI() * t * 0.95) - 0.0006 * t; wind.push(vec3(q * cos(g), 0.008 + t * 0.067, q * sin(g))); } o.tube(wind, 0.0008, "regal", #{ segs: 5 }); }
    o.lathe([[0.0085, 0.074], [0.0115, 0.076], [0.0115, 0.079], [0.0080, 0.081], [0.0125, 0.085], [0.0160, 0.093], [0.0135, 0.101], [0.0105, 0.104]], "regal", #{ segs: 32 });
    o.add(gem, #{ at: [0, 0.1035, 0], scale: 0.0102 });
    o
}

fn build_treasure() {
    let o = object("coins"); let props = object("treasure"); let w = global::W; let d = global::D; let rim = global::TOP + global::IRON; let r = global::R; let c = global::CELL;
    let ix = w / 2 - global::T - 0.016; let iz = d / 2 - global::T - 0.016;
    let mound = |x, z| rim - 0.044 + 0.125 * exp(0.0 - ((x + 0.02) / 0.30) ** 2 - ((z + 0.09) / 0.19) ** 2) + 0.012 * perlin3([x * 9.0, 1.0, z * 9.0]);
    // Dark bed far below the last layer of coins.
    let rows = []; for i in 0..=30 { let row = []; for j in 0..=20 { let x = (i / 15.0 - 1.0) * (ix + 0.008); let z = (j / 10.0 - 1.0) * (iz + 0.008); row.push(vec3(x, mound.call(x, z) - 0.022, z)); } rows.push(row); }
    skin(o, rows, "dark", vec3(0, 1, 0));
    let nx = to_int(w / c); let land = terrain(-w / 2, -d / 2, nx, to_int(d / c), |x, z| if abs(x) > ix || abs(z) > iz { rim } else { mound.call(x, z) - 0.020 });

    let coins = []; for m in ["gold_a", "gold_b"] { for k in 0..4 { coins.push(coin(k, m)); } }
    let blanks = [coin(4, "gold_a"), coin(4, "gold_b")];
    let jewels = [brilliant("ruby", 1.0), brilliant("sapphire", 1.0)];
    let laid = 0; let tries = 0; let lie = [];
    while laid < 850 && tries < 6000 {
        tries += 1;
        // A coin looks at four places, falls on the one that lacks most, and settles there.
        let x = 0.0; let z = 0.0; let lack = -1000000.0;
        for k in 0..4 {
            let px = random(-ix + r * 0.7, ix - r * 0.7); let pz = random(-iz + r * 0.7, iz - r * 0.7);
            let v = mound.call(px, pz) + random(0.0, 0.006) - land.h[to_int((pz + d / 2) / c) * nx + to_int((px + w / 2) / c)];
            if v > lack { lack = v; x = px; z = pz; }
        }
        let cells = land.under(x, z, r); let f = rest(cells, r);
        if f.c > 5.0 || f.gap > 0.009 || f.up.y < 0.72 { continue; }
        lie.push(#{ at: [x, f.c, z], rot: facing(f.up, normalize(vec3(random(-1, 1), 0.01, random(-1, 1)))) });
        land.cover(cells, f, laid); laid += 1;
        if laid == 510 {
            // Crown and chalice rest on the first layers; later coins gather around them.
            for thing in [[0.125, -0.065, 0.100], [-0.215, -0.080, 0.058]] {
                let cells = land.under(thing[0], thing[1], thing[2]); let f = rest(cells, thing[2]); let round = thing[2] > 0.08;
                props.add(if round { crown(jewels) } else { chalice(jewels) }, #{ at: [thing[0], f.c - 0.003, thing[1]], rot: facing(f.up, [0.3, 0, 1]), scale: 1.25 });
                for q in cells { if !round || q[0] * q[0] + q[1] * q[1] > 0.090 ** 2 { land.h[q[3]] = 10.0; land.top[q[3]] = -1; } }
            }
        }
    }
    // Buried coins are left out, those that barely show are plain.
    let seen = lie.map(|q| 0); for k in land.top { if k >= 0 { seen[k] += 1; } }
    for k in 0..lie.len() { if seen[k] > 0 { o.add(if seen[k] < 21 { blanks[k % 2] } else { coins[to_int(random(0, 7.99))] }, lie[k]); } }
    // Loose stones lie on the pavilion, table half turned to the viewer: x, z, size, cut, pitch, yaw.
    let cut = [brilliant("ruby", 1.0), step_cut("emerald", 0.72), brilliant("sapphire", 1.22), step_cut("sapphire", 0.72), brilliant("emerald", 1.0)];
    for q in [[-0.030, 0.145, 0.029, 0, 38, -8], [0.090, 0.140, 0.030, 1, 42, 16], [0.330, 0.150, 0.022, 2, 36, 24], [-0.345, 0.020, 0.022, 0, 30, 10], [0.005, 0.060, 0.022, 3, 32, -20], [0.23, 0.190, 0.017, 4, 38, -10]] {
        let f = rest(land.under(q[0], q[1], q[2] * 0.8), q[2] * 0.8);
        if f.c < 5.0 { props.add(cut[q[3]], #{ at: [q[0], f.c + q[2] * 0.52, q[1]], rot: rot(0, q[5], 0) * rot(q[4], 0, 0) * rot(0, 20, 0), scale: q[2] }); }
    }
    let spot = rest(land.under(0.335, 0.03, 0.02), 0.02);
    props.add(dagger(cut[0]), #{ at: [0.335, spot.c + 0.052, 0.03], rot: rot(0, 24, 0) * rot(14, 0, -24), scale: 1.2 });
    pearls(props, land);
    // Coins that rolled out, settled on the floor by the same rule, and one stone.
    let floor = terrain(-0.62, 0.30, 280, 74, |x, z| 0.0);
    for q in [[-0.33, 0.355], [-0.295, 0.375], [-0.315, 0.366], [-0.255, 0.345], [-0.38, 0.385], [-0.21, 0.39], [0.10, 0.365], [0.128, 0.378], [0.31, 0.35], [0.335, 0.338], [0.322, 0.344], [0.39, 0.38], [-0.42, 0.345], [0.02, 0.40], [0.22, 0.40], [-0.27, 0.36], [0.115, 0.37]] {
        let cells = floor.under(q[0], q[1], r); let f = rest(cells, r);
        o.add(coins[to_int(random(0, 7.99))], #{ at: [q[0], f.c, q[1]], rot: facing(f.up, normalize(vec3(random(-1, 1), 0.01, random(-1, 1)))) });
        floor.cover(cells, f, 0);
    }
    props.add(cut[0], #{ at: [-0.155, 0.0155, 0.385], rot: rot(0, -20, 0) * rot(47, 0, 0), scale: 0.022 });
    [o.finish(#{ sharp_angle: 35, ao: 0 }), props.finish(#{ sharp_angle: 35, ao: 0 })]
}

// Rope of pearls over the heap and the front rim.
fn pearls(o, land) {
    let r = 0.0064; let front = global::D / 2 + global::IRON + r; let rim = global::TOP + global::IRON + r;
    let on = |x, z| { let m = 0.0; for q in land.under(x, z, r * 1.3) { if q[2] < 5.0 && q[2] > m { m = q[2]; } } vec3(x, m + r * 0.85, z) };
    let line = catmull_rom([vec3(-0.118, 0, 0.014), vec3(-0.145, 0, 0.05), vec3(-0.18, 0, 0.105), vec3(-0.25, 0, 0.09), vec3(-0.33, 0, 0.12), vec3(-0.375, 0, 0.19), vec3(-0.385, 0, 0.228)], 9).map(|q| on.call(q.x, q.z));
    line += [vec3(-0.385, rim, 0.243), vec3(-0.384, rim, 0.262)];
    for i in 0..=20 { let t = i / 20.0; line.push(vec3(lerp(-0.383, -0.265, t), rim - 0.010 - 0.125 * (1.0 - (1.0 - 2.0 * t) ** 2) ** 0.85, front + 0.0005)); }
    line += [vec3(-0.263, rim, 0.262), vec3(-0.262, rim, 0.243)];
    line += catmull_rom([vec3(-0.262, 0, 0.226), vec3(-0.235, 0, 0.17), vec3(-0.17, 0, 0.170), vec3(-0.105, 0, 0.165), vec3(-0.088, 0, 0.115), vec3(-0.080, 0, 0.065), vec3(-0.098, 0, 0.022)], 8).map(|q| on.call(q.x, q.z));
    let ball = pearl(); let gap = 0.0; let last = line[0];
    for p in line {
        let seg = length(p - last); let k = 0.0;
        while seg > 0.000001 && gap + seg - k >= r * 2.02 { k += r * 2.02 - gap; gap = 0.0; o.add(ball, #{ at: lerp(last, p, k / seg), scale: r * random(0.95, 1.02) }); }
        gap += seg - k; last = p;
    }
    // Clasp.
    bezel(o, brilliant("ruby", 1.0), last + vec3(-0.010, 0.001, -0.004), normalize(vec3(0.1, 1, 0.7)), 0.0085);
}

fn build() { random_seed(12); [build_chest(), build_lid()] + build_treasure() }
fn data() { #{ lid_axis: [1, 0, 0], lid_open: global::OPEN } }
