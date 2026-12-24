// Harbor village: a terraced sea island with a lighthouse, on a round cut of water.
// Layout first (tiers, beach, paths), then every prop asks ground(x, z) where to stand.
const TITLE = "Harbor village";
const VIEWS = ["35,-25", "-40,-25", "35,-60"];
const MATERIALS = #{
    grass:      #{ color: 0x86b944 },
    sand:       #{ color: 0xf0d79c },
    rock:       #{ color: 0xb59c86, roughness: 0.95 },
    dirt:       #{ color: 0xd9b57c },
    water:      #{ color: 0xffffff, roughness: 0.18 },
    foam:       #{ color: 0xf4fbfa },
    stone:      #{ color: 0xb9b2a8, roughness: 0.9 },
    plaster:    #{ color: 0xfaeed6 },
    timber:     #{ color: 0x6d452c },
    wood:       #{ color: 0xb98350 },
    roof_red:   #{ color: 0xd9593a, roughness: 0.7 },
    roof_teal:  #{ color: 0x2f8f98, roughness: 0.7 },
    window:     #{ color: 0xffcf6e, glow: 0.6 },
    paint:      #{ color: 0xffffff, roughness: 0.6 },
    foliage:    #{ color: 0x74ab3c },
    palm:       #{ color: 0x74ab3c, double_sided: true },
    pine:       #{ color: 0x2f7a55 },
    blossom:    #{ color: 0xf7a8b8 },
    bark:       #{ color: 0x7b5236 },
    sail:       #{ color: 0xfff3dc, double_sided: true },
    lamp:       #{ color: 0xffd873, glow: 1.0 },
    iron:       #{ color: 0x4c5562, metallic: 0.5, roughness: 0.5 },
};
const RED = 0xd8492f;
const TEAL = 0x2b8c94;
const NAVY = 0x2f4f7c;

// Center x, z, radius, top height, bottom height, noise seed.
const TIERS = [[-2.0, -3.0, 14.5, 3.2, -1.2, 1], [-6.0, -8.0, 7.6, 7.2, 2.6, 5], [-7.2, -10.0, 4.3, 10.8, 6.6, 9]];
const BEACH = [5.5, 7.5, 14.0];
const SEA = [2.5, 1.5, 24.0];
const BAY = 0.96;

// ---------- layout ----------

fn rim(k, a) {
    let t = global::TIERS[k];
    let r = t[2] * (1.0 + 0.1 * perlin3([cos(a) * 1.7, sin(a) * 1.7, t[5]]) + 0.05 * perlin3([cos(a) * 5.0, sin(a) * 5.0, t[5]]));
    if k == 0 {
        let d = atan2(sin(a - global::BAY), cos(a - global::BAY)) / 0.55;
        r -= 5.6 * exp(-d * d);
    }
    r
}
fn beach_rim(a) { global::BEACH[2] * (1.0 + 0.09 * perlin3([cos(a) * 1.6, sin(a) * 1.6, 20.5])) }
fn beach_y(t) { 1.15 - 1.9 * t ** 2.2 }
fn bump(x, z) { 0.22 * perlin3([x * 0.22, 0.5, z * 0.22]) }

// Distance to the rim of tier k, negative inside.
fn tier_edge(k, x, z) {
    let t = global::TIERS[k];
    hypot(x - t[0], z - t[1]) - rim(k, atan2(z - t[1], x - t[0]))
}
fn ground(x, z) {
    for k in [2, 1, 0] { if tier_edge(k, x, z) < 0.0 { return global::TIERS[k][3] + bump(x, z); } }
    let b = global::BEACH;
    let t = hypot(x - b[0], z - b[1]) / beach_rim(atan2(z - b[1], x - b[0]));
    if t < 1.0 { beach_y(t) } else { -0.75 }
}
fn on_ground(x, z) { vec3(x, ground(x, z), z) }

// Rounds a 2D polyline by cutting its corners.
fn soften(pts) {
    for pass in 0..2 {
        let out = [pts[0]];
        for i in 0..pts.len() - 1 {
            let a = pts[i]; let b = pts[i + 1];
            out.push([lerp(a[0], b[0], 0.25), lerp(a[1], b[1], 0.25)]);
            out.push([lerp(a[0], b[0], 0.75), lerp(a[1], b[1], 0.75)]);
        }
        out.push(pts[pts.len() - 1]);
        pts = out;
    }
    pts
}
fn is_free(taken, x, z, r) {
    for t in taken { if hypot(x - t[0], z - t[1]) < t[2] + r { return false; } }
    true
}

// ---------- land and sea ----------

fn cliff(o, k) {
    let t = global::TIERS[k];
    let n = [104, 66, 44][k]; let m = [7, 7, 6][k];
    let rows = []; let colors = [];
    for j in 0..=m {
        let v = frac(j, m); let y = lerp(t[3] - 0.1, t[4], v);
        let row = [];
        for i in 0..=n {
            let a = (i % n) * 2.0 * PI() / n;
            let r = rim(k, a);
            let p = vec3(t[0] + cos(a) * r, y, t[1] + sin(a) * r);
            // Voronoi cells push whole blocks in and out, ledges widen toward the foot.
            let c = voronoi3([p.x * 0.5, y * 0.42, p.z * 0.5]);
            let block = 0.75 * perlin3(c.cell * 4.7) - 0.45 * smoothstep(0.16, 0.0, c.d2 - c.d1);
            let out = r - 0.15 + v * 0.9 + if j == 0 { -0.3 } else { block };
            row.push([t[0] + cos(a) * out, y, t[1] + sin(a) * out]);
            let band = if (y * 0.9 + perlin3([p.x * 0.3, 0, p.z * 0.3])).floor().to_int() % 2 == 0 { 1.0 } else { 0.86 };
            let wet = smoothstep(0.0, 0.7, y);
            colors.push(shade([1.0, 0.97, 0.94], band * (0.94 + 0.2 * perlin3(c.cell * 2.3)) * (0.55 + 0.45 * wet)));
        }
        rows.push(row);
    }
    o.grid(rows, "rock", #{ away: [t[0], (t[3] + t[4]) / 2, t[1]], colors: colors, flat: true });
}
fn lawn(o, k) {
    let t = global::TIERS[k];
    let n = [104, 66, 44][k]; let m = [9, 6, 4][k];
    let rows = []; let colors = [];
    for j in 0..=m + 2 {
        let row = [];
        for i in 0..=n {
            let a = (i % n) * 2.0 * PI() / n;
            let f = fmin(1.0, frac(j, m));
            let r = rim(k, a) * f + if j > m { 0.28 } else { 0.0 };
            let x = t[0] + cos(a) * r; let z = t[1] + sin(a) * r;
            // The last two rows hang over the cliff as a ragged grass lip.
            let drop = if j == m + 1 { 0.22 } else if j == m + 2 { 0.75 + 0.7 * perlin3([x * 1.3, 2.5, z * 1.3]) } else { 0.0 };
            row.push([x, t[3] + bump(x, z) - drop, z]);
            let tone = 0.93 + 0.22 * perlin3([x * 0.2, 4, z * 0.2]) + 0.12 * perlin3([x * 0.9, 9, z * 0.9]) - drop * 0.18;
            colors.push([tone * (1.0 + 0.16 * perlin3([x * 0.16, 7, z * 0.16])), tone, tone * 0.9]);
        }
        rows.push(row);
    }
    o.grid(rows, "grass", #{ away: [t[0], -30, t[1]], colors: colors });
}
fn beach(o) {
    let b = global::BEACH; let n = 64; let rows = []; let colors = [];
    for j in 0..=12 {
        let row = []; let f = j / 12.0;
        for i in 0..=n {
            let a = (i % n) * 2.0 * PI() / n; let r = beach_rim(a) * f;
            let p = vec3(b[0] + cos(a) * r, beach_y(f), b[1] + sin(a) * r);
            row.push(p + [0, 0.05 * perlin3(p * 0.8), 0]);
            colors.push(mix([0.72, 0.62, 0.5], [1, 1, 1], smoothstep(0.05, 0.4, p.y)));
        }
        rows.push(row);
    }
    o.grid(rows, "sand", #{ away: [b[0], -30, b[1]], colors: colors });
}
fn shore_distance(x, z) {
    let b = global::BEACH; let a = atan2(z - b[1], x - b[0]);
    fmin(tier_edge(0, x, z), hypot(x - b[0], z - b[1]) - beach_rim(a) * 0.8)
}
fn sea(o) {
    let s = global::SEA; let n = 96; let rows = []; let colors = [];
    let deep = hx(0x1b6f9c); let mid = hx(0x2ba3b8); let shallow = hx(0x7fdccb);
    for j in 0..=13 {
        let row = [];
        for i in 0..=n {
            let a = (i % n) * 2.0 * PI() / n; let r = lerp(9.0, s[2], j / 13.0);
            let x = s[0] + cos(a) * r; let z = s[1] + sin(a) * r;
            row.push([x, 0.16 * perlin3([x * 0.55, 1, z * 0.55]) * smoothstep(s[2], s[2] - 3, r), z]);
            let d = shore_distance(x, z) + 1.6 * perlin3([x * 0.3, 3, z * 0.3]);
            colors.push(mix(mix(shallow, mid, smoothstep(0, 3.0, d)), deep, smoothstep(3.0, 9.0, d)));
        }
        rows.push(row);
    }
    o.grid(rows, "water", #{ away: [s[0], -30, s[1]], colors: colors });
    // Cut edge: water column, then the seabed.
    let at = [s[0], 0, s[1]]; let r = s[2];
    o.lathe([[r, -2.6], [r + 0.02, -1.2], [r, 0]], "water", #{ segs: n, at: at, colors: [hx(0x124d78), hx(0x1a6892), hx(0x46b3c6)] });
    o.lathe([[0, -4.3], [r - 0.5, -4.3], [r - 0.1, -3.9], [r - 0.1, -3.3]], "rock", #{ segs: n, at: at, color: [0.75, 0.7, 0.7] });
    o.lathe([[r - 0.1, -3.3], [r + 0.05, -3.1], [r + 0.05, -2.6], [r - 0.1, -2.55]], "sand", #{ segs: n, at: at, color: [0.95, 0.9, 0.85] });
}
// Foam follows an outline |a| [x, z] given at a distance from the shore.
fn foam(o, outline, off, width, gaps) {
    let n = 120; let run = [];
    for i in 0..=n {
        let a = i * 2.0 * PI() / n;
        let w = width * (1.0 + 0.9 * perlin3([cos(a) * 9.0, sin(a) * 9.0, off]));
        let p = outline.call(a, off - w * 0.5); let q = outline.call(a, off + w * 0.5);
        let open = gaps && perlin3([cos(a) * 4.0, sin(a) * 4.0, off * 3.0]) < 0.02;
        if !open { run.push([[p[0], 0.1, p[1]], [q[0], 0.1, q[1]]]); }
        if (open || i == n) && run.len() > 1 { o.grid(run, "foam", #{ along: [0, 1, 0] }); }
        if open { run = []; }
    }
}
fn shoreline(o) {
    let around_cliff = |a, off| { let t = global::TIERS[0]; let r = rim(0, a) + 0.9 + off; [t[0] + cos(a) * r, t[1] + sin(a) * r] };
    let around_beach = |a, off| { let b = global::BEACH; let r = beach_rim(a) * 0.8 + off; [b[0] + cos(a) * r, b[1] + sin(a) * r] };
    foam(o, around_cliff, 0.0, 0.9, false);
    foam(o, around_beach, 0.1, 0.5, false);
    foam(o, around_beach, 1.5, 0.22, true);
    foam(o, around_cliff, 1.7, 0.22, true);
}

// ---------- paths and water on land ----------

fn ribbon(o, pts, width, lift, material, color) {
    let rows = []; let n = pts.len(); let colors = [];
    for i in 0..n {
        let a = pts[if i > 0 { i - 1 } else { 0 }]; let b = pts[if i < n - 1 { i + 1 } else { n - 1 }];
        let l = hypot(b[0] - a[0], b[1] - a[1]); let nx = -(b[1] - a[1]) / l; let nz = (b[0] - a[0]) / l;
        let row = [];
        for s in [-1.0, -0.8, 0.0, 0.8, 1.0] {
            let w = s * width * 0.5 * (1.0 + 0.35 * perlin3([pts[i][0] * 1.1, s, pts[i][1] * 1.1]));
            let x = pts[i][0] + nx * w; let z = pts[i][1] + nz * w;
            row.push([x, ground(x, z) + if abs(s) > 0.9 { -0.03 } else { lift }, z]);
            colors.push(shade(color, if abs(s) > 0.9 { 0.8 } else { 0.95 + 0.25 * perlin3([x, 5, z]) }));
        }
        rows.push(row);
    }
    o.grid(rows, material, #{ along: [0, 1, 0], colors: colors });
}
fn path(o, taken, pts) {
    let line = soften(pts);
    ribbon(o, line, 1.25, 0.07, "dirt", [1, 1, 1]);
    for p in line {
        taken.push([p[0], p[1], 0.75]);
        if random(0, 1) < 0.6 {
            let x = p[0] + random(-0.4, 0.4); let z = p[1] + random(-0.4, 0.4);
            o.lathe([[0.24, -0.03], [0, 0.07]], "stone", #{ segs: 5, wobble: 0.1, at: [x, ground(x, z) + 0.07, z], color: shade([1, 0.98, 0.94], random(0.9, 1.1)) });
        }
    }
    taken
}
// Steps run down from the rim along direction a.
fn stairs(o, x, z, a, top, bottom, width) {
    let n = ((top - bottom) / 0.3).round().to_int(); let run = 0.36; let deg = 90 - degrees(a);
    for i in 0..n {
        let y = top - i * (top - bottom) / n; let d = i * run;
        o.box([x + cos(a) * d, (y + bottom - 0.3) / 2, z + sin(a) * d], [width, y - bottom + 0.3, run + 0.02], "stone", #{ bevel: 0.03, rot: [0, deg, 0], color: shade([1, 0.97, 0.92], random(0.92, 1.08)) });
    }
    for s in [-1, 1] {
        for i in [0, n / 2, n - 1] {
            let y = top - i * (top - bottom) / n; let d = i * run; let w = s * (width / 2 + 0.16);
            let px = x + cos(a) * d - sin(a) * w; let pz = z + sin(a) * d + cos(a) * w;
            o.box([px, (y + bottom - 0.3) / 2 + 0.3, pz], [0.34, y - bottom + 0.9, 0.34], "stone", #{ bevel: 0.05, rot: [0, deg, 0], color: [0.86, 0.84, 0.82] });
        }
    }
}
// Water sheet from a rim down to a lower level, bulging outward.
fn waterfall(o, x, z, a, top, bottom, width) {
    let rows = []; let colors = [];
    for j in 0..=9 {
        let v = j / 9.0; let out = -0.7 + 1.9 * v.sqrt(); let row = [];
        for i in 0..=8 {
            let s = (i / 8.0 - 0.5) * width * (1.0 + 0.25 * v); let ridge = 0.1 * (i % 2);
            row.push([x + cos(a) * (out + ridge) - sin(a) * s, lerp(top, bottom, v ** 1.7), z + sin(a) * (out + ridge) + cos(a) * s]);
            colors.push(mix(hx(0x62c9d8), [1, 1, 1], if i % 2 == 1 { 0.75 } else { 0.15 + 0.5 * v }));
        }
        rows.push(row);
    }
    o.grid(rows, "water", #{ along: [cos(a), 0.3, sin(a)], colors: colors });
    for i in 0..9 {
        let s = random(-0.6, 0.6) * width; let d = random(1.0, 1.7);
        o.lathe([[0, -0.2], [0.32, 0], [0.2, 0.2], [0, 0.26]], "foam", #{ segs: 7, wobble: 0.1, at: [x + cos(a) * d - sin(a) * s, bottom, z + sin(a) * d + cos(a) * s] });
    }
}
fn bank_stones(o, pts, width) {
    for i in 0..pts.len() - 1 {
        for s in [-1, 1] {
            let l = hypot(pts[i + 1][0] - pts[i][0], pts[i + 1][1] - pts[i][1]);
            let x = pts[i][0] - (pts[i + 1][1] - pts[i][1]) / l * width * s; let z = pts[i][1] + (pts[i + 1][0] - pts[i][0]) / l * width * s;
            boulder(o, x, z, random(0.16, 0.34));
        }
    }
}
fn stream(o, taken) {
    let upper = soften([[-7.3, -5.4], [-7.6, -3.2], [-7.2, -0.6]]);
    ribbon(o, upper, 1.0, 0.09, "water", hx(0x55c3d6));
    bank_stones(o, upper, 0.62);
    // Pond below the first fall, then on to the sea.
    let pond = [];
    for i in 0..18 { let a = i * PI() / 9; pond.push([1.9 * cos(a) - 7.3, 1.5 * sin(a) + 1.9]); }
    let v = pond.map(|p| vec3(p[0], global::TIERS[0][3] + 0.12, p[1])); let face = []; for i in 0..18 { face.push(17 - i); }
    o.raw(v, [face], "water", #{ color: hx(0x4fbfd2) });
    for p in pond { if abs(p[0] + 7.6) > 0.9 || p[1] < 2.0 { boulder(o, p[0], p[1], random(0.24, 0.42)); } }
    let lower = soften([[-7.5, 2.9], [-8.4, 5.2], [-7.4, 7.4], [-7.9, 9.9]]);
    ribbon(o, lower, 1.3, 0.1, "water", hx(0x55c3d6));
    bank_stones(o, lower, 0.78);
    waterfall(o, -7.25, -0.35, 1.72, 7.25, 3.4, 1.1);
    waterfall(o, -7.9, 9.7, 2.0, 3.25, 0.1, 1.4);
    for p in upper + lower { taken.push([p[0], p[1], 1.0]); }
    taken.push([-7.3, 1.9, 2.3]);
    taken
}

// ---------- nature ----------

fn boulder(o, x, z, r) {
    let small = r < 0.45;
    let profile = if small { [[r, -0.3 * r], [0.75 * r, 0.6 * r], [0, 0.8 * r]] } else { [[0.9 * r, -0.4 * r], [r, 0.2 * r], [0.6 * r, 0.75 * r], [0, 0.85 * r]] };
    o.lathe(profile, "rock", #{ segs: if small { 6 } else { 8 }, wobble: 0.14 * r, flat: true, at: [x, fmax(ground(x, z), -0.1) + 0.1 * r, z], rot: [random(-12, 12), random(0, 360), random(-12, 12)], color: shade([1, 1, 1.02], random(0.82, 1.08)) });
}
fn broadleaf(name, material, tint) {
    let o = object(name);
    o.tube([[0, -0.2, 0], [0.05, 0.7, 0], [-0.04, 1.6, 0.03]], [0.2, 0.13, 0.1], "bark", #{ segs: 6 });
    let balls = [[[0, 2.0, 0], [0.7, 0.6, 0.7]], [[0.1, 2.75, -0.05], [0.62, 0.55, 0.62]]];
    for i in 0..5 {
        let a = i * 1.257 + random(-0.25, 0.25);
        balls.push([[cos(a) * 0.82, 1.75 + random(-0.1, 0.35), sin(a) * 0.82], random(0.4, 0.56)]);
    }
    for i in 0..3 { let a = i * 2.1 + 0.6; balls.push([[cos(a) * 0.5, 2.45, sin(a) * 0.5], random(0.36, 0.46)]); }
    o.mesh(blob(balls, 0.13, #{ smooth: 0, triangles: 260 }), material, #{ color: |p, n| shade(tint, 0.62 + 0.17 * (p.y - 1.3) + 0.16 * n.y) });
    o
}
fn pine_tree(name, tint) {
    let o = object(name);
    o.tube([[0, -0.2, 0], [0, 0.8, 0]], 0.13, "bark", #{ segs: 6 });
    for i in 0..4 {
        let r = 0.95 - i * 0.2; let y = 0.55 + i * 0.6;
        let k = 0.8 + i * 0.1;
        o.lathe([[0.1, y + 0.12], [r, y], [r * 0.62, y + 0.38], [0.04, y + 1.0]], "pine", #{ segs: 9, wobble: 0.07, flat: true, rot: [0, i * 23, 0], colors: [shade(tint, 0.5), shade(tint, k * 1.12), shade(tint, k), shade(tint, k * 0.95)] });
    }
    o
}
fn palm_tree() {
    let o = object("palm");
    o.tube([[0, -0.3, 0], [0.12, 0.9, 0], [0.4, 1.9, 0], [0.85, 2.8, 0]], [0.2, 0.14, 0.12, 0.1], "bark", #{ segs: 7, color: [1.3, 1.2, 1.1] });
    for i in 0..8 {
        let a = i * PI() / 4; let l = 1.5;
        let rows = [];
        for j in 0..=4 {
            let t = j / 4.0; let r = l * t; let y = 2.85 + 0.55 * sin(t * 2.6) - 0.95 * t * t; let w = 0.27 * sin(PI() * fmin(1.0, 0.16 + 0.84 * t)) + 0.02;
            rows.push([-1, 0, 1].map(|s| [0.85 + cos(a) * r - sin(a) * w * s, y - 0.12 * abs(s), sin(a) * r + cos(a) * w * s]));
        }
        o.grid(rows, "palm", #{ along: [0, 1, 0], color: shade([1, 1, 0.8], random(0.85, 1.0)) });
    }
    for i in 0..3 { o.lathe([[0, -0.12], [0.12, 0], [0, 0.12]], "bark", #{ segs: 6, at: [0.85 + 0.15 * cos(i * 2.1), 2.72, 0.15 * sin(i * 2.1)] }); }
    o
}
fn plant_trees(o, taken) {
    let green = [broadleaf("oak", "foliage", [1, 1, 1]), broadleaf("lime", "foliage", [1.18, 1.1, 0.85]), broadleaf("dark_oak", "foliage", [0.8, 0.95, 0.95])];
    let pink = broadleaf("cherry", "blossom", [1.12, 1.08, 1.08]);
    let pines = [pine_tree("pine", [1.05, 1.05, 1]), pine_tree("fir", [1.3, 1.25, 1.0])];
    let count = 0;
    for i in 0..1600 {
        if count >= 34 { break; }
        let k = random_pick([0, 0, 0, 1, 2]); let t = global::TIERS[k];
        let a = random(0, 2 * PI()); let r = t[2] * random(0.2, 0.97);
        let x = t[0] + cos(a) * r; let z = t[1] + sin(a) * r;
        if tier_edge(k, x, z) > -0.75 || (k < 2 && tier_edge(k + 1, x, z) < 1.5) { continue; }
        // Clearings where the noise is low keep the woods in groups.
        if perlin3([x * 0.2, 31, z * 0.2]) < -0.2 || !is_free(taken, x, z, 0.7) { continue; }
        let kind = if hypot(x + 3.0, z - 8.5) < 3.4 || hypot(x - 9, z + 4) < 3.0 { pink } else if k > 0 || z < -9 || x < -12 { random_pick(pines) } else { random_pick(green) };
        let s = random(0.85, 1.35);
        o.add(kind, #{ at: on_ground(x, z), rot: [0, random(0, 360), 0], scale: [s, s * random(0.95, 1.2), s] });
        taken.push([x, z, 0.75 * s]); count += 1;
    }
    let palm = palm_tree();
    for p in [[0.8, 14.6, 200, 1.2], [2.3, 15.8, 320, 1.0], [15.8, 3.4, 20, 1.15], [11.6, 15.2, 60, 0.95]] {
        o.add(palm, #{ at: on_ground(p[0], p[1]), rot: [0, p[2], 0], scale: p[3] });
    }
    taken
}
fn undergrowth(o, taken) {
    let n = 0;
    for i in 0..1200 {
        if n >= 85 { break; }
        let k = random_pick([0, 0, 0, 1, 2]); let t = global::TIERS[k];
        let a = random(0, 2 * PI()); let r = t[2] * random(0.1, 1.0).sqrt();
        let x = t[0] + cos(a) * r; let z = t[1] + sin(a) * r;
        if tier_edge(k, x, z) > -0.3 || (k < 2 && tier_edge(k + 1, x, z) < 0.9) || !is_free(taken, x, z, 0.1) { continue; }
        let p = on_ground(x, z); n += 1;
        if n % 6 == 0 { boulder(o, x, z, random(0.2, 0.45)); continue; }
        if n % 3 == 0 {
            let c = random_pick([hx(0xffe066), hx(0xffffff), hx(0xf27d9a), hx(0x9a86e0)]);
            for j in 0..4 { let q = p + [random(-0.35, 0.35), 0, random(-0.35, 0.35)]; o.crystal(q, 0.11, 0.3, "paint", #{ sides: 4, color: c }); }
        } else {
            for j in 0..4 { let b = j * 1.6 + n; o.feather(p, [cos(b) * 0.5, 1, sin(b) * 0.5], [cos(b), -0.4, sin(b)], random(0.3, 0.5), 0.12, "grass", #{ color: [0.75, 0.85, 0.7], to: [1.2, 1.15, 0.8], steps: 2 }); }
        }
    }
    // Rocks at the foot of the cliffs break the line between rock and water.
    for i in 0..34 {
        let a = i * 0.185 + random(-0.08, 0.08) + 1.4;
        if abs(atan2(sin(a - global::BAY), cos(a - global::BAY))) < 0.3 { continue; }
        let r = rim(0, a) + random(0.9, 2.3);
        boulder(o, global::TIERS[0][0] + cos(a) * r, global::TIERS[0][1] + sin(a) * r, random(0.35, 0.95));
    }
    for s in [[-15.5, 12.5, 1.5], [-14.0, 13.6, 0.8], [-17.0, 11.6, 0.7], [18.5, -9.5, 1.3], [19.6, -8.2, 0.7]] { boulder(o, s[0], s[1], s[2]); }
}

// ---------- buildings ----------

// Window on the +Z face, centered at p.
fn window(o, p, shutter) {
    let q = vec3(p);
    o.box(q, [0.66, 0.8, 0.1], "timber", #{});
    o.box(q + [0, 0, 0.03], [0.5, 0.64, 0.1], "window");
    o.box(q + [0, 0, 0.06], [0.05, 0.64, 0.09], "timber");
    o.box(q + [0, 0, 0.06], [0.5, 0.05, 0.09], "timber");
    for s in [-1, 1] { o.box(q + [s * 0.47, 0, 0.03], [0.24, 0.8, 0.07], "paint", #{ color: shutter }); }
    o.box(q + [0, -0.5, 0.13], [0.8, 0.16, 0.24], "wood");
    for s in [-0.24, 0, 0.24] { o.crystal(q + [s, -0.44, 0.14], 0.13, 0.2, "blossom", #{ sides: 3, color: if s == 0 { [1, 1, 0.6] } else { [1, 0.7, 0.7] } }); }
}
fn door(o, p, color) {
    let q = vec3(p);
    o.box(q + [0, 0.72, 0], [0.98, 1.5, 0.12], "timber");
    o.box(q + [0, 0.68, 0.05], [0.76, 1.32, 0.1], "paint", #{ color: color });
    o.box(q + [0, 0.02, 0.35], [1.1, 0.2, 0.6], "stone", #{ bevel: 0.03 });
    o.box(q + [0.25, 0.68, 0.12], [0.08, 0.08, 0.06], "lamp");
    o.box(q + [0, 1.62, 0.28], [1.2, 0.08, 0.6], "timber", #{ rot: [18, 0, 0] });
}
// Gable roof with separate tiles; the ridge runs along X at height top.
fn tiled_roof(o, w, d, eave, rise, material) {
    let slope = atan2(rise, d / 2); let deg = degrees(slope);
    let length = hypot(rise, d / 2) + 0.42; let courses = (length / 0.48).round().to_int(); let cols = ((w + 0.7) / 0.56).round().to_int();
    let step = length / courses; let tile = (w + 0.7) / cols;
    for s in [-1, 1] {
        let on = |u, lift| vec3(0, eave + rise - u * sin(slope) + lift * cos(slope), s * (u * cos(slope) + lift * sin(slope)));
        o.box(on.call(length / 2 - 0.04, 0.0), [w + 0.55, 0.1, length], "timber", #{ rot: [s * deg, 0, 0] });
        for i in 0..courses {
            for j in 0..cols {
                let p = on.call((i + 0.5) * step, 0.13) + [(j + 0.5 - cols / 2.0) * tile, 0, 0];
                o.box(p, [tile * 0.95, 0.09, step * 1.18], material, #{ rot: [s * (deg - 7), 0, 0], color: shade([1, 1, 1], random(0.8, 1.12)) });
            }
        }
        // Barge boards close the tile edge at both gables.
        for x in [-1, 1] { o.box(on.call(length / 2, 0.06) + [x * (w / 2 + 0.36), 0, 0], [0.09, 0.24, length + 0.05], "timber", #{ rot: [s * deg, 0, 0] }); }
    }
    let caps = cols - 1;
    for j in 0..caps { o.box([(j + 0.5 - caps / 2.0) * (w + 0.75) / caps, eave + rise + 0.2, 0], [(w + 0.75) / caps * 1.04, 0.16, 0.34], material, #{ color: shade([1, 1, 1], random(0.75, 0.95)) }); }
}
// spec: w, d, h, roof, wall, trim, floors
fn house(name, spec) {
    let o = object(name);
    let w = spec.w; let d = spec.d; let h = spec.h; let rise = d * 0.55;
    o.box([0, -0.1, 0], [w + 0.24, 0.9, d + 0.24], "stone", #{ bevel: 0.05, color: [0.9, 0.88, 0.86] });
    o.plate([[-d / 2, 0.2], [d / 2, 0.2], [d / 2, h], [0, h + rise], [-d / 2, h]], w, "plaster", #{ rot: [0, 90, 0], color: spec.wall });
    for x in [-1, 1] {
        for z in [-1, 1] { o.box([x * w / 2, h / 2 + 0.15, z * d / 2], [0.2, h - 0.2, 0.2], "timber"); }
        // Gable framing: tie beam, king post, braces.
        o.box([x * w / 2, h, 0], [0.16, 0.18, d + 0.1], "timber");
        o.box([x * w / 2, h + rise * 0.45, 0], [0.14, rise * 0.9, 0.16], "timber");
        for s in [-1, 1] { o.box([x * w / 2, h * 0.5, s * d * 0.3], [0.12, 0.14, d * 0.42], "timber", #{ rot: [s * 38, 0, 0] }); }
    }
    for z in [-1, 1] { for y in spec.beams { o.box([0, y, z * d / 2], [w, 0.16, 0.16], "timber"); } }
    let face = d / 2 + 0.04;
    door(o, [spec.door, 0.3, face], spec.trim);
    for q in spec.windows { window(o, [q[0], q[1], face], spec.trim); }
    // Side windows, turned to face +X and -X.
    let side = object("side"); window(side, [0, h * 0.55, w / 2 + 0.05], spec.trim);
    for a in [90, -90] { o.add(side, #{ rot: [0, a, 0] }); }
    tiled_roof(o, w, d, h, rise, spec.roof);
    let cx = -w * 0.28; let top = h + rise + 0.55;
    o.box([cx, top - 0.75, -d * 0.2], [0.55, 1.7, 0.55], "stone", #{ bevel: 0.04, color: [0.92, 0.82, 0.76] });
    o.box([cx, top + 0.1, -d * 0.2], [0.7, 0.16, 0.7], "stone", #{ bevel: 0.03 });
    o.lathe([[0.15, 0.15], [0.17, 0.42], [0.1, 0.42]], "roof_red", #{ segs: 8, at: [cx, top, -d * 0.2], color: [0.8, 0.8, 0.8] });
    o
}
fn village(o, taken) {
    let cream = [1, 1, 1]; let rose = [1, 0.86, 0.8]; let butter = [1, 0.93, 0.7]; let sky = [0.82, 0.93, 0.95];
    let small = |name, roof, wall, trim| house(name, #{ w: 3.0, d: 2.5, h: 2.0, roof: roof, wall: wall, trim: trim, beams: [2.0], door: -0.55, windows: [[0.7, 1.25]] });
    let tall = |name, roof, wall, trim| house(name, #{ w: 3.4, d: 2.8, h: 3.5, roof: roof, wall: wall, trim: trim, beams: [1.95, 3.5], door: 0.0, windows: [[-1.05, 1.15], [1.05, 1.15], [-0.85, 2.7], [0.85, 2.7]] });
    let red = hx(global::RED); let teal = hx(global::TEAL); let navy = hx(global::NAVY);
    let lots = [
        [tall.call("inn", "roof_red", cream, teal), 6.9, -3.6, 25],
        [small.call("bakery", "roof_teal", rose, red), 9.7, -0.9, 32],
        [tall.call("hall", "roof_teal", butter, navy), 3.4, -6.7, 15],
        [small.call("weaver", "roof_red", sky, navy), 10.2, -7.0, 40],
        [small.call("fisher", "roof_red", butter, teal), -3.4, 4.6, 20],
        [small.call("potter", "roof_teal", cream, red), -11.9, 5.0, 45],
        [tall.call("mill", "roof_red", rose, teal), -12.6, -0.4, 50],
        [small.call("shepherd", "roof_red", cream, navy), -10.9, -4.9, 35],
    ];
    for l in lots {
        o.add(l[0], #{ at: on_ground(l[1], l[2]), rot: [0, l[3], 0] });
        taken.push([l[1], l[2], 2.35]);
    }
    taken
}
fn lighthouse() {
    let o = object("tower");
    let r = |y| 1.65 - 0.075 * y;
    o.lathe([[2.3, -0.6], [2.2, 0.35], [1.9, 0.45], [1.85, 0.8], [1.6, 0.85]], "stone", #{ segs: 20 });
    for i in 0..6 {
        let y = 0.8 + i * 1.35;
        o.lathe([[r.call(y), y], [r.call(y + 1.35), y + 1.35]], "paint", #{ segs: 20, color: if i % 2 == 0 { [0.98, 0.96, 0.9] } else { hx(global::RED) } });
    }
    // Gallery with brackets and rail.
    o.lathe([[1.05, 8.7], [1.6, 9.1], [1.7, 9.1], [1.7, 9.3], [0.8, 9.3]], "stone", #{ segs: 20, color: [0.95, 0.93, 0.9] });
    for i in 0..12 { let a = i * PI() / 6; o.tube([[cos(a) * 1.58, 9.25, sin(a) * 1.58], [cos(a) * 1.58, 9.85, sin(a) * 1.58]], 0.04, "iron", #{ segs: 4 }); }
    for y in [9.58, 9.85] { let ring = []; for i in 0..=24 { let a = i * PI() / 12; ring.push([cos(a) * 1.58, y, sin(a) * 1.58]); } o.tube(ring, 0.04, "iron", #{ segs: 4, cap: false }); }
    o.lathe([[0.95, 9.3], [0.95, 9.6], [0.85, 9.65]], "paint", #{ segs: 16, color: hx(global::RED) });
    o.lathe([[0.62, 9.6], [0.7, 10.2], [0.62, 10.9]], "lamp", #{ segs: 12 });
    for i in 0..8 { let a = i * PI() / 4; o.tube([[cos(a) * 0.86, 9.6, sin(a) * 0.86], [cos(a) * 0.86, 10.95, sin(a) * 0.86]], 0.05, "iron", #{ segs: 4 }); }
    o.lathe([[0.7, 10.85], [1.2, 10.85], [1.15, 11.0], [0.75, 11.5], [0.2, 11.85], [0.12, 12.1], [0, 12.15]], "paint", #{ segs: 16, color: hx(global::RED) });
    o.tube([[0, 12.1, 0], [0, 12.9, 0]], [0.05, 0.02], "iron", #{ segs: 5 });
    door(o, [0, 0.45, 1.62], hx(global::TEAL));
    for y in [3.6, 6.3] { o.box([0, y, r.call(y) - 0.02], [0.5, 0.8, 0.16], "timber"); o.box([0, y, r.call(y) + 0.03], [0.32, 0.6, 0.14], "window"); }
    o
}

// ---------- harbor ----------

fn hull_point(u, v, l, k) {
    let beam = l * 0.17 * k * (1.0 - fmax(0.0, (u - 0.45) / 0.55) ** 2.2) * (0.78 + 0.22 * smoothstep(0, 0.4, u));
    let sheer = l * (0.13 + 0.12 * fmax(0.0, u - 0.35) ** 2 * 2.0);
    let a = v * PI() / 2;
    vec3((u - 0.5) * l, sheer - (sheer + l * 0.06) * sin(a) ** 1.3, beam * fmax(0.0, cos(a)) ** 0.6)
}
// Bow at +X, waterline at y = 0.
fn boat(name, l, color, sail) {
    let o = object(name); let us = linspace(0, 1, 11);
    let band = |a, b, m, c| o.grid([us.map(|u| hull_point(u, a, l, 1.0)), us.map(|u| hull_point(u, (a + b) / 2, l, 1.0)), us.map(|u| hull_point(u, b, l, 1.0))], m, #{ along: [0, -0.2, 1], color: c });
    band.call(0.0, 0.3, "paint", [0.97, 0.95, 0.88]);
    band.call(0.3, 1.0, "paint", color);
    let floor = l * 0.05;
    o.grid([us.map(|u| hull_point(u, 0, l, 0.88)), us.map(|u| { let p = hull_point(u, 0, l, 0.8); vec3(p.x, floor, p.z) }), us.map(|u| vec3((u - 0.5) * l, floor, 0))], "wood", #{ along: [0, 1, -0.6], color: [0.85, 0.85, 0.85] });
    o.tube(us.map(|u| hull_point(u, 0, l, 0.95)), l * 0.018, "timber", #{ segs: 5 });
    o.mirror("z");
    let ring = linspace(0, 1, 6).map(|v| hull_point(0, v, l, 1.0)); let back = linspace(1, 0, 6).map(|v| { let p = hull_point(0, v, l, 1.0); vec3(p.x, p.y, -p.z) }); back.remove(0);
    let edge = ring + back; let face = []; for i in 0..edge.len() { face.push(i); }
    o.raw(edge, [face], "wood", #{ color: [0.8, 0.8, 0.8] });
    for x in [-0.24, 0.02] { o.box([x * l, l * 0.1, 0], [l * 0.07, 0.06, l * 0.29], "wood"); }
    if sail {
        let m = l * 0.95;
        o.tube([[l * 0.1, 0, 0], [l * 0.1, m, 0]], [0.09, 0.05], "timber", #{ segs: 6 });
        o.tube([[l * 0.12, l * 0.27, 0], [-l * 0.42, l * 0.24, 0]], 0.05, "timber", #{ segs: 5 });
        // Mainsail and jib, both bellied to one side.
        let rows = [];
        for j in 0..=5 { let v = j / 5.0; let row = []; for i in 0..=5 { let s = i / 5.0; row.push([l * 0.085 - s * l * 0.48 * (1.0 - v * 0.93), l * 0.29 + v * l * 0.6, l * 0.09 * sin(s * PI()) * (1.0 - v * 0.6)]); } rows.push(row); }
        let colors = []; for j in 0..=5 { for i in 0..=5 { colors.push(if j == 2 || j == 3 { mix(color, [1, 1, 1], 0.1) } else { [1, 1, 1] }); } }
        o.grid(rows, "sail", #{ along: [0, 0, 1], colors: colors });
        let jib = []; for j in 0..=4 { let v = j / 4.0; jib.push([0.0, 0.5, 1.0].map(|s| vec3(lerp(l * 0.49, l * 0.12, v) - s * l * 0.33 * (1.0 - v), lerp(l * 0.24, l * 0.85, v), l * 0.05 * sin(s * PI())))); }
        o.grid(jib, "sail", #{ along: [0, 0, 1], color: [1, 0.95, 0.85] });
        o.plate([[0, 0], [0, 0.3], [-0.6, 0.15]], 0.03, "paint", #{ at: [l * 0.1, m - 0.3, 0], color: color });
    } else {
        for s in [-1, 1] { o.tube([[-0.25 * l, l * 0.15, s * l * 0.1], [0.25 * l, l * 0.16, s * l * 0.06]], 0.035, "wood", #{ segs: 4 }); }
    }
    o
}
fn barrel(o, x, y, z, s) {
    o.lathe([[0, 0], [0.24 * s, 0], [0.31 * s, 0.35 * s], [0.24 * s, 0.7 * s], [0.2 * s, 0.7 * s], [0, 0.66 * s]], "wood", #{ segs: 9, at: [x, y, z] });
    for k in [0.17, 0.5] { o.lathe([[0.28 * s, k * s], [0.32 * s, (k + 0.02) * s], [0.32 * s, (k + 0.06) * s], [0.28 * s, (k + 0.08) * s]], "iron", #{ segs: 9, at: [x, y, z] }); }
}
fn crate(o, x, y, z, s, a) {
    let c = object("crate");
    c.box([0, 0.3, 0], [0.56, 0.56, 0.56], "wood", #{ color: [1.1, 1.05, 0.95] });
    for q in [0.05, 0.55] { c.box([0, q, 0], [0.62, 0.09, 0.62], "timber", #{ color: [1.3, 1.25, 1.2] }); }
    o.add(c, #{ at: [x, y, z], rot: [0, a, 0], scale: s });
}
fn lantern(o, x, y, z) {
    o.tube([[x, y - 0.1, z], [x, y + 1.7, z], [x + 0.32, y + 1.85, z]], [0.07, 0.05, 0.04], "timber", #{ segs: 5 });
    o.lathe([[0.1, 0], [0.13, 0.26], [0.03, 0.3]], "lamp", #{ segs: 6, at: [x + 0.32, y + 1.42, z] });
    o.lathe([[0.18, 0.26], [0.03, 0.42], [0, 0.42]], "iron", #{ segs: 6, at: [x + 0.32, y + 1.42, z] });
}
// Plank deck from a to b on piles.
fn pier(o, a, b, width, y) {
    let l = hypot(b[0] - a[0], b[1] - a[1]); let dx = (b[0] - a[0]) / l; let dz = (b[1] - a[1]) / l;
    let deg = -degrees(atan2(dz, dx)); let n = (l / 0.42).round().to_int();
    for i in 0..n {
        let d = (i + 0.5) * l / n;
        o.box([a[0] + dx * d, y + random(-0.015, 0.015), a[1] + dz * d], [l / n * 0.88, 0.12, width * random(0.96, 1.04)], "wood", #{ rot: [0, deg + random(-1.5, 1.5), 0], color: shade([1, 0.97, 0.92], random(0.78, 1.08)) });
    }
    for s in [-1, 1] {
        let ox = -dz * s * width * 0.42; let oz = dx * s * width * 0.42;
        o.box([(a[0] + b[0]) / 2 + ox, y - 0.16, (a[1] + b[1]) / 2 + oz], [l, 0.2, 0.18], "timber", #{ rot: [0, deg, 0] });
        let posts = (l / 2.4).round().to_int();
        for i in 0..=posts {
            let d = 0.2 + i * (l - 0.4) / posts; let k = 1.22; let x = a[0] + dx * d + ox * k; let z = a[1] + dz * d + oz * k;
            o.tube([[x, -1.3, z], [x, y + 0.42, z]], [0.17, 0.14], "timber", #{ segs: 7, color: [1.15, 1.1, 1.05] });
            o.lathe([[0.17, 0], [0.17, 0.08], [0, 0.12]], "paint", #{ segs: 7, at: [x, y + 0.4, z], color: [0.95, 0.93, 0.88] });
        }
    }
}
fn harbor(o) {
    pier(o, [14.2, 8.4], [22.2, 5.4], 1.7, 0.85);
    pier(o, [21.0, 2.6], [23.2, 8.6], 1.6, 0.87);
    pier(o, [4.6, 17.2], [3.4, 21.4], 1.3, 0.75);
    crate(o, 21.6, 0.93, 3.4, 1.0, 20); crate(o, 22.2, 0.93, 4.2, 0.85, -15); crate(o, 21.75, 1.5, 3.55, 0.7, 45);
    barrel(o, 22.9, 0.93, 7.9, 1.0); barrel(o, 22.35, 0.93, 8.0, 0.9);
    lantern(o, 22.7, 0.93, 6.6); lantern(o, 14.4, 0.95, 7.6); lantern(o, 3.0, 0.8, 21.0);
    let sloop = boat("sloop", 5.6, hx(global::RED), true); let cutter = boat("cutter", 4.4, hx(global::NAVY), true); let dinghy = boat("dinghy", 2.7, hx(global::TEAL), false);
    o.add(sloop, #{ at: [17.4, 0.12, 11.2], rot: [2, 20, 0] });
    o.add(cutter, #{ at: [18.2, 0.12, 2.6], rot: [-2, 200, 0] });
    o.add(cutter, #{ at: [-3.6, 0.12, 20.6], rot: [3, 150, 0], scale: 0.95 });
    o.add(dinghy, #{ at: [5.7, 0.1, 20.4], rot: [0, 100, 0] });
    o.add(dinghy, #{ at: [8.4, ground(8.4, 15.2) + 0.12, 15.2], rot: [14, 35, 4] });
    // Boathouse, fish rack and cargo on the sand.
    let shed = house("boathouse", #{ w: 3.2, d: 2.6, h: 2.1, roof: "roof_teal", wall: [0.86, 0.92, 0.95], trim: hx(global::RED), beams: [2.1], door: -0.6, windows: [[0.75, 1.3]] });
    o.add(shed, #{ at: [12.4, ground(12.4, 5.2) + 0.1, 5.2], rot: [0, 28, 0] });
    for c in [[10.6, 8.3, 1.0, 10], [11.3, 8.6, 0.85, 50], [14.0, 6.9, 0.9, 30]] { crate(o, c[0], ground(c[0], c[1]), c[1], c[2], c[3]); }
    barrel(o, 10.2, ground(10.2, 7.6), 7.6, 1.1); barrel(o, 14.4, ground(14.4, 6.2), 6.2, 1.0);
    campfire(o, 2.4, 11.6);
    nets(o, 11.2, 12.2, -35);
    let y = ground(7.2, 11.8);
    for x in [6.2, 8.2] { for s in [-1, 1] { o.tube([[x, y - 0.1, 11.8 + s * 0.4], [x, y + 1.35, 11.8 - s * 0.06]], 0.05, "timber", #{ segs: 5 }); } }
    o.tube([[6.0, y + 1.25, 11.8], [8.4, y + 1.25, 11.8]], 0.045, "timber", #{ segs: 5 });
    for i in 0..6 { o.lathe([[0.02, -0.5], [0.09, -0.42], [0.02, -0.33], [0.08, -0.2], [0, 0]], "iron", #{ segs: 5, at: [6.4 + i * 0.32, y + 1.23, 11.8], color: [1.6, 1.7, 1.8] }); }
}

fn campfire(o, x, z) {
    let p = on_ground(x, z);
    for i in 0..8 { let a = i * PI() / 4; boulder(o, x + cos(a) * 0.5, z + sin(a) * 0.5, 0.17); }
    for i in 0..3 { o.tube([p + [cos(i * 2.1) * 0.4, 0.05, sin(i * 2.1) * 0.4], p + [0, 0.45, 0]], 0.07, "bark", #{ segs: 5 }); }
    o.crystal(p, 0.2, 0.75, "lamp", #{ sides: 5, color: [1, 0.6, 0.3] });
    for i in 0..3 {
        let a = i * 2.1 + 0.4; let c = p + [cos(a) * 1.35, 0.15, sin(a) * 1.35]; let t = vec3(-sin(a) * 0.6, 0, cos(a) * 0.6);
        o.tube([c - t, c + t], 0.19, "bark", #{ segs: 7, color: [1.2, 1.15, 1.1] });
    }
}
// Fishing net hung between poles, with floats along the top line.
fn nets(o, x, z, a) {
    let s = object("net"); let sag = |t| 1.5 - 0.35 * sin(t * PI());
    for px in [-1.3, 1.3] { s.tube([[px, -0.2, 0], [px, 1.7, 0]], 0.07, "timber", #{ segs: 5 }); }
    for i in 0..=8 { let t = i / 8.0; s.tube([[t * 2.6 - 1.3, sag.call(t), 0], [t * 2.6 - 1.3, 0.35, 0.12 * sin(i * 2.0)]], 0.018, "sail", #{ segs: 3 }); }
    for k in [0.0, 0.33, 0.66, 1.0] { s.tube(linspace(0, 1, 9).map(|t| [t * 2.6 - 1.3, lerp(sag.call(t), 0.35, k), 0.12 * k * sin(t * 16.0)]), if k == 0.0 { 0.04 } else { 0.018 }, "sail", #{ segs: 3 }); }
    for i in 1..6 { let t = i / 6.0; s.lathe([[0, -0.1], [0.11, 0], [0, 0.1]], "paint", #{ segs: 6, at: [t * 2.6 - 1.3, sag.call(t), 0], color: hx(global::RED) }); }
    o.add(s, #{ at: on_ground(x, z), rot: [0, a, 0] });
}
fn gulls(o) {
    for g in [[2.6, 18.6, -10.0, 20, 1.1], [4.6, 20.4, -12.0, 60, 0.8], [-13.5, 15.5, -5.0, -30, 0.95]] {
        let b = object("gull");
        b.lathe([[0, -0.5], [0.12, -0.2], [0.13, 0.1], [0.05, 0.42], [0, 0.55]], "paint", #{ segs: 6, rot: [90, 0, 0] });
        for s in [-1, 1] { for up in [1, -1] {
            b.grid([[[0, 0.05, -0.18], [0, 0.05, 0.2]], [[s * 0.6, 0.32, -0.12], [s * 0.6, 0.32, 0.2]], [[s * 1.25, 0.2, -0.2], [s * 1.25, 0.2, -0.05]]], "paint", #{ along: [0, up, 0], colors: [[1, 1, 1], [1, 1, 1], [0.85, 0.88, 0.92], [0.85, 0.88, 0.92], [0.3, 0.32, 0.36], [0.3, 0.32, 0.36]] });
        } }
        o.add(b, #{ at: [g[0], g[1], g[2]], rot: [0, g[3], 14], scale: g[4] });
    }
}

// ---------- village props ----------

fn fence(o, pts) {
    for i in 0..pts.len() - 1 {
        let a = pts[i]; let b = pts[i + 1]; let n = (hypot(b[0] - a[0], b[1] - a[1]) / 0.95).ceiling().to_int();
        for j in 0..=n {
            let p = on_ground(lerp(a[0], b[0], frac(j, n)), lerp(a[1], b[1], frac(j, n)));
            o.box(p + [0, 0.32, 0], [0.13, 0.85, 0.13], "wood", #{ color: [1.25, 1.2, 1.1] });
        }
        for h in [0.28, 0.56] { o.tube([on_ground(a[0], a[1]) + [0, h, 0], on_ground(b[0], b[1]) + [0, h, 0]], 0.05, "wood", #{ segs: 4, color: [1.2, 1.15, 1.05] }); }
    }
}
fn garden(o, x, z) {
    o.box([x, ground(x, z) + 0.02, z], [3.6, 0.16, 2.6], "dirt", #{ color: [0.55, 0.45, 0.4] });
    for i in 0..4 { for j in 0..7 {
        let p = vec3(x - 1.5 + j * 0.5, ground(x, z) + 0.08, z - 0.96 + i * 0.64);
        if i % 2 == 0 { o.lathe([[0.05, 0], [0.2, 0.1], [0.14, 0.25], [0, 0.3]], "foliage", #{ segs: 6, at: p, color: [1.1, 1.15, 0.8] }); }
        else { o.crystal(p, 0.12, 0.55, "paint", #{ sides: 5, color: hx(0xf0c04a) }); }
    } }
    let a = 2.15; let b = 1.65;
    fence(o, [[x - a, z + b], [x - a, z - b], [x + a, z - b], [x + a, z + b], [x + 0.6, z + b]]);
}
fn well(o, x, z) {
    let y = ground(x, z);
    o.lathe([[0.78, -0.2], [0.75, 0.62], [0.82, 0.62], [0.82, 0.76], [0.55, 0.76], [0.55, 0.4], [0, 0.4]], "stone", #{ segs: 12, at: [x, y, z], flat: true });
    for s in [-1, 1] { o.box([x + s * 0.68, y + 1.2, z], [0.13, 1.6, 0.13], "timber"); }
    for s in [-1, 1] { o.box([x, y + 2.12, z + s * 0.36], [1.9, 0.09, 0.92], "roof_red", #{ rot: [s * 36, 0, 0] }); }
    o.tube([[x - 0.7, y + 1.6, z], [x + 0.7, y + 1.6, z]], 0.07, "wood", #{ segs: 6 });
    o.tube([[x, y + 1.6, z], [x, y + 1.0, z]], 0.02, "wood", #{ segs: 4 });
    o.lathe([[0.12, 0], [0.17, 0.28], [0.1, 0.26]], "wood", #{ segs: 8, at: [x, y + 0.76, z] });
}
fn stall(o, x, z, a, color) {
    let s = object("stall");
    s.box([0, 0.45, 0], [1.7, 0.9, 0.7], "wood", #{ bevel: 0.02 });
    for px in [-0.85, 0.85] { s.box([px, 0.8, 0.5], [0.09, 1.6, 0.09], "timber"); s.box([px, 1.0, -0.45], [0.09, 2.0, 0.09], "timber"); }
    for i in 0..6 { s.box([-0.8 + i * 0.32, 1.83, 0.05], [0.32, 0.06, 1.35], "paint", #{ rot: [20, 0, 0], color: if i % 2 == 0 { color } else { [0.97, 0.94, 0.86] } }); }
    for i in 0..6 { for j in 0..2 { s.lathe([[0, 0], [0.11, 0.08], [0, 0.18]], "paint", #{ segs: 6, at: [-0.65 + i * 0.26, 0.9, -0.14 + j * 0.28], color: hx([0xe8642c, 0x9dc23c, 0xf2c53d][i / 2]) }); } }
    o.add(s, #{ at: on_ground(x, z), rot: [0, a, 0] });
}
fn bridge(o, x, z) {
    let b = object("bridge");
    for i in 0..9 { let t = i / 8.0 - 0.5; b.box([t * 2.9, 0.42 - 1.1 * t * t, 0], [0.34, 0.1, 1.25], "wood", #{ rot: [0, 0, -t * 40], color: shade([1, 1, 1], random(0.85, 1.1)) }); }
    for s in [-0.6, 0.6] {
        b.tube([-0.5, -0.25, 0.0, 0.25, 0.5].map(|t| [t * 2.9, 0.98 - 1.1 * t * t, s]), 0.06, "timber", #{ segs: 5 });
        for t in [-0.5, -0.17, 0.17, 0.5] { b.box([t * 2.9, 0.6 - 1.1 * t * t, s], [0.12, 0.85, 0.12], "timber"); }
    }
    o.add(b, #{ at: on_ground(x, z), rot: [0, 8, 0] });
}
fn dress_village(o, taken) {
    well(o, 3.7, -0.4);
    stall(o, 6.2, 1.7, -20, hx(global::RED)); stall(o, 0.6, 2.7, 60, hx(global::TEAL));
    garden(o, 6.4, -12.0);
    bridge(o, -8.2, 4.8);
    for p in [[2.0, 3.9], [5.2, 3.4], [5.8, -1.2], [-0.2, 0.9]] { lantern(o, p[0], ground(p[0], p[1]), p[1]); taken.push([p[0], p[1], 0.5]); }
    barrel(o, 9.6, ground(9.6, -4.2), -4.2, 0.9); crate(o, 5.4, ground(5.4, -4.6), -4.6, 0.9, 30); barrel(o, -1.5, ground(-1.5, 4.2), 4.2, 0.9);
    fence(o, [[8.8, 2.0], [11.0, 1.6], [12.6, -1.6]]);
    for t in [[3.7, -0.4, 1.6], [6.2, 1.7, 1.4], [0.6, 2.7, 1.4], [6.4, -12.0, 2.7], [-8.2, 4.8, 1.8], [10.8, 1.2, 1.2]] { taken.push(t); }
    taken
}

fn build() {
    random_seed(21);
    let o = object("harbor_village");
    sea(o); beach(o); shoreline(o);
    for k in 0..3 { cliff(o, k); lawn(o, k); }

    // Later steps avoid every circle [x, z, radius] in this list.
    let taken = [];
    taken = stream(o, taken);
    for p in [
        [[3.0, 4.0], [3.2, 1.6], [2.0, -0.6], [2.8, -1.6]],
        [[3.2, 1.6], [6.4, 0.2], [9.3, 1.2]],
        [[6.4, 0.2], [7.2, -0.9], [7.6, -2.0]],
        [[2.0, -0.6], [-1.6, 1.6], [-5.2, 6.8], [-8.2, 4.8], [-11.0, 3.0], [-10.6, 1.4]],
        [[0.0, -4.0], [-1.8, -5.2], [-3.4, -3.4]],
        [[-6.0, -7.2], [-6.8, -8.2]],
        [[4.5, 6.3], [8.2, 9.8], [12.0, 9.2], [14.4, 8.4]],
        [[4.5, 6.3], [5.2, 12.0], [4.6, 17.4]],
    ] { taken = path(o, taken, p); }
    stairs(o, 3.0, 4.2, 0.96, 3.2, 1.0, 1.7);
    stairs(o, -0.5, -3.7, 0.72, 7.2, 3.2, 1.5);
    stairs(o, -5.1, -6.7, 1.05, 10.8, 7.2, 1.3);
    for s in [[-0.5, -3.7, 0.72, 5], [-5.1, -6.7, 1.05, 4]] { for i in 0..=s[3] { taken.push([s[0] + cos(s[2]) * i, s[1] + sin(s[2]) * i, 1.1]); } }

    taken = village(o, taken);
    o.add(lighthouse(), #{ at: on_ground(-7.4, -10.4), rot: [0, 35, 0] });
    taken.push([-7.4, -10.4, 2.6]);
    taken = dress_village(o, taken);
    harbor(o);
    taken = plant_trees(o, taken);
    undergrowth(o, taken);
    gulls(o);
    o.finish(#{ ao: 0.7, ao_distance: 2.2, ao_scale: #{ water: 0.35, foam: 0.2, lamp: 0, window: 0.3, plaster: 0.5 } })
}
