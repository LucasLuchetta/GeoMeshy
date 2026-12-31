// Sky temple: ruin of a Doric temple on a floating mass of layered rock, with a spring, an old tree and a fire on the altar.
// Picture: geomeshy photo examples/sky_temple/sky_temple.rhai -o out/sky_temple.png --light studio --no-floor --yaw 32 --pitch -21 --zoom 1.02 --exposure 1.3 --bg 0.20,0.25,0.31 --size 1280x960
// Meters; the temple front looks to +Z. The rock is 16 m wide.
const TITLE = "Sky temple";
const VIEWS = ["front", "35,-20", "-40,-20", "35,15"];
const MATERIALS = #{
    rock:   #{ color: 0x8c8276, roughness: 0.95 },
    bed:    #{ color: 0x3d3a30, roughness: 0.6, double_sided: true },
    pebble: #{ color: 0x7d7468, roughness: 0.8 },
    turf:   #{ color: 0x4a4a2a, roughness: 1.0, double_sided: true },
    marble: #{ color: 0xcfc6b4, roughness: 0.8 },
    block:  #{ color: 0xb8ad98, roughness: 0.85 },
    bark:   #{ color: 0x5c5044, roughness: 0.9 },
    leaf:   #{ color: 0xffffff, roughness: 0.6, double_sided: true },
    blade:  #{ color: 0xffffff, roughness: 0.75, double_sided: true },
    aged:   #{ color: 0xa79d8a, roughness: 0.9 },
    lichen: #{ color: 0x9b9678, roughness: 0.95 },
    bronze: #{ color: 0x6a5638, metallic: 0.9, roughness: 0.45 },
    ash:    #{ color: 0x1c1917, roughness: 0.95 },
    coal:   #{ color: 0xff5a14, glow: 0.35 },
    flame:  #{ color: 0xffffff, glow: 0.7 },
    water:  #{ color: 0x3f9086, roughness: 0.04, clear: 0.93 },
    spray:  #{ color: 0xdfe8ea, roughness: 0.35 },
};
const TEXTURES = #{
    "island/rock": #{ material: "layered-cliff", scale: 0.6, tint: 0xdfd8cc, resolution: 1024 },
    "island/turf": #{ material: "Dry Turf | pile | 0.9 | 0.02 | | 2f2c16 4a4524 625a32 7d7244 | cols=70 rough=1 | ground", resolution: 1024 },
    "temple/marble": #{ material: "Old Marble | rough | 2.0 | 0.045 | dusty | 857c6a aaa294 c2bbac d6d0c2 | scale=4 detail=7 | temple", scale: 1.0, tint: 0xf4ecde, resolution: 1024 },
    "temple/block": #{ material: "Old Marble | rough | 2.0 | 0.045 | dusty | 857c6a aaa294 c2bbac d6d0c2 | scale=4 detail=7 | temple", scale: 1.4, tint: 0xd8cab4, resolution: 1024 },
    "temple/aged": #{ material: "Aged Marble | rough | 2.0 | 0.06 | grimy | 6d665a 958c7a ada38e c2b8a2 | scale=4 detail=7 pits=0.6 | temple", tint: 0xeee8dc, resolution: 1024 },
    "temple/lichen": #{ material: "Lichen Marble | rough | 2.0 | 0.05 | mossy | 857c6a aaa294 c2bbac d6d0c2 | scale=4 detail=7 | temple", scale: 0.7, tint: 0xd6ccb6, resolution: 1024 },
    "ruins/aged": #{ material: "Aged Marble | rough | 2.0 | 0.06 | grimy | 6d665a 958c7a ada38e c2b8a2 | scale=4 detail=7 pits=0.6 | temple", tint: 0xeee8dc, resolution: 1024 },
    "ruins/lichen": #{ material: "Lichen Marble | rough | 2.0 | 0.05 | mossy | 857c6a aaa294 c2bbac d6d0c2 | scale=4 detail=7 | temple", scale: 0.7, tint: 0xd6ccb6, resolution: 1024 },
    "ruins/marble": #{ material: "Old Marble | rough | 2.0 | 0.045 | dusty | 857c6a aaa294 c2bbac d6d0c2 | scale=4 detail=7 | temple", scale: 1.0, tint: 0xeadfcb, resolution: 1024 },
    "island/bed": #{ material: "river-stones-mossy", scale: 0.8, tint: 0x8c8a78, resolution: 1024 },
    "ruins/pebble": #{ material: "brown-rock", scale: 0.4, tint: 0x9aa4a8 },
    "tree/bark": #{ material: "oak-bark", scale: 0.6, tint: 0xd8ccbc, resolution: 1024 },
};
const BASE = 0.75;                 // top of the steps
const CX = -0.9; const CZ = -0.7;  // middle of the temple
const COL = 3.9;                   // column with capital
const LEVEL = -0.30;               // water of the spring
const PX = 4.05; const PZ = 4.35;  // middle of the pool
const DX = 0.545; const DZ = 0.839; // where it runs over the rim

// ---------------------------------------------------------------- rock

// Pool coordinates: s toward the outlet, l across it.
fn pool_at(s, l) { vec3(global::PX + s * global::DX + l * global::DZ, global::LEVEL, global::PZ + s * global::DZ - l * global::DX) }
// Below 1 is under water. The outlet is a narrow, crooked notch.
fn pool(x, z) {
    let s = (x - global::PX) * global::DX + (z - global::PZ) * global::DZ; let l = (x - global::PX) * global::DZ - (z - global::PZ) * global::DX;
    let q = sqrt((s / 1.90) ** 2 + (l / 2.60) ** 2) + 0.30 * perlin3([x * 0.9, 5.0, z * 0.9]) + 0.10 * perlin3([x * 3.0, 2.0, z * 3.0]);
    if s > 0.3 { q = min(q, abs(l - 0.12 * sin(s * 3.0)) / 0.50 + 0.35 * perlin3([x * 2.1, 8.0, z * 2.1])); }
    q
}

// Height of the ground: level around the temple, uneven toward the rim, hollow under the spring.
fn ground(x, z) {
    let a = max(abs(x - global::CX) - 3.9, abs(z - global::CZ) - 5.0); let k = smoothstep(-0.2, 2.2, a);
    let g = -0.04 + k * (0.42 * perlin3([x * 0.42, 3.3, z * 0.42]) + 0.10 * perlin3([x * 1.7, 9.1, z * 1.7]) - 0.06);
    let q = pool(x, z); if q > 1.9 { return g; }
    let s = (x - global::PX) * global::DX + (z - global::PZ) * global::DZ;
    let deep = lerp(0.85, 0.10, smoothstep(1.3, 2.0, s));
    let bank = max(g, global::LEVEL + 0.12); let floor = global::LEVEL - deep * (1.0 - q.max(0.0) ** 2) + 0.05 * perlin3([x * 5.0, 1.0, z * 5.0]);
    lerp(lerp(floor, bank, smoothstep(0.85, 1.25, q)), g, smoothstep(1.3, 1.9, q))
}

// Beds of unequal thickness, slightly tilted, cut by joints into blocks.
fn sculpt(p, n) {
    let side = 1.0 - n.y.max(0.0) ** 2;
    let h = p.y + 0.10 * p.x - 0.05 * p.z + 0.35 * perlin3(p * 0.22);
    let u = h * 1.55 + 0.45 * sin(h * 2.1);
    let bed = floor(u); let f = u - bed;
    let big = voronoi3([p.x * 0.50, p.y * 0.30, p.z * 0.50]);
    let small = voronoi3([p.x * 1.25 + bed * 3.7, bed * 1.3, p.z * 1.25]);
    let ledge = perlin3([p.x * 0.38, bed * 4.37 + 0.5, p.z * 0.38]);
    let joint = smoothstep(0.09, 0.0, min(f, 1.0 - f));
    let crack = smoothstep(0.05, 0.0, big.d2 - big.d1);
    let split = smoothstep(0.045, 0.0, small.d2 - small.d1);
    let block = perlin3(small.cell * 3.7 + vec3(0.3, bed * 1.9, 0.7));
    side * (0.75 * perlin3(big.cell * 5.3) + 0.62 * ledge + 0.34 * block + 0.20 * f
        - 0.20 * joint - 0.34 * crack - 0.12 * split) + 0.06 * perlin3(p * 2.7) + 0.025 * perlin3(p * 8.0)
}

fn rock_mass() {
    let balls = [[[0, -1.1, 0], [7.4, 1.5, 6.9]], [[-0.6, -2.4, -0.4], [6.0, 1.9, 5.4]], [[3.7, -1.25, 3.2], [4.4, 1.5, 4.4]], [[-4.6, -1.2, -1.8], [3.6, 1.3, 3.9]]];
    // Hanging part: leaning buttresses, longest left of the middle.
    for q in [[-1.2, -0.6, 4.3, 2.9], [1.6, 0.8, 3.2, 2.4], [-3.2, 1.2, 2.7, 1.9], [0.6, -2.6, 3.4, 2.2], [3.6, -0.9, 2.3, 1.8], [-0.2, 2.9, 2.3, 1.9], [-3.6, -2.4, 2.4, 1.8], [2.9, 3.0, 1.6, 1.5], [-1.9, 0.4, 5.2, 1.5], [0.3, 0.2, 4.6, 1.5]] {
        balls.push([[q[0], -1.9 - q[2] * 0.52, q[1]], [q[3], q[2], q[3] * 0.9], rot(q[1] * -3.0, q[0] * 20.0, q[0] * 3.0)]);
    }
    let m = blob(balls, 0.085, #{ smooth: 2, triangles: 240000 }).displace(|p, n| sculpt(p, n));
    // Level the top, leaving outcrops near the rim.
    m = m.map_vertices(|p| {
        if p.y < -1.2 { return p; }
        let g = ground(p.x, p.z) - 0.05;
        if p.y > g { vec3(p.x, g + (p.y - g) * 0.08, p.z) } else { p }
    });
    m
}

// Where turf covers the rock: 0 bare, 1 covered.
fn cover(p, n) {
    let dry = if p.y < global::LEVEL + 0.12 && pool(p.x, p.z) < 1.3 { 0.0 } else { 1.0 };
    dry * smoothstep(0.55, 0.85, n.y) * smoothstep(-0.9, -0.5, p.y) * smoothstep(-0.30, -0.08, perlin3([p.x * 0.7, 1.7, p.z * 0.7]) + 0.10 * perlin3(p * 3.0))
}
fn mossy(p, n) { smoothstep(0.42, 0.70, n.y) * smoothstep(-0.02, 0.18, perlin3(p * 0.8 + vec3(4, 0, 2)) + 0.5 * perlin3(p * 2.9)) }

// A skin of `mask` laid over the rock; it dives under the surface where it ends.
fn skin(rock, tree, thick, mask) {
    rock.drop_where(|c| { let s = tree.nearest_surface(c, 0.3); s == () || mask.call(c, s.normal) < 0.10 })
        .displace(|p, n| { let k = mask.call(p, n); -0.02 + thick * smoothstep(0.1, 0.45, k) * (1.0 + 0.7 * perlin3(p * 4.0) + 0.5 * perlin3(p * 9.0)) })
}

fn on_rock(tree, x, z) { tree.raycast([x, 6, z], [0, -1, 0], 14.0, false) }

// ---------------------------------------------------------------- water

fn spring(tree) {
    random_seed(4);
    let o = object("spring"); let q = 0.06;
    // The lip: where the notch leaves the rock.
    let lip = 1.9; while lip < 5.0 { let p = pool_at(lip, 0); let h = on_rock(tree, p.x, p.z); if h == () || h.point.y < global::LEVEL - 0.22 { break; } lip += 0.04; }
    lip -= 0.22;
    let v = []; let f = []; let ids = #{};
    let ripple = |s, l| { let k = smoothstep(lip - 0.5, lip + 0.1, s); 0.010 * perlin3([s * 3.2, 0.3, l * 4.5]) + 0.004 * perlin3([s * 9.0, 2.3, l * 7.0]) + 0.004 * sin(sqrt((s - 0.2) ** 2 + (l + 0.7) ** 2) * 16.0) - 0.16 * k * k };
    let rows = (lip / q).to_int() + 1;
    let put = |i, j| { let key = `${i},${j}`; if key in ids { ids[key] } else { let s = i * q; let l = j * q; let p = pool_at(s, l); v.push(p + vec3(0, ripple.call(s, l), 0)); ids[key] = v.len() - 1; v.len() - 1 } };
    for i in -34..rows { for j in -52..52 { let c = pool_at((i + 0.5) * q, (j + 0.5) * q); if pool(c.x, c.z) > 1.22 || (i * q > 1.95 && abs(j * q) > 0.80) { continue; } let under = on_rock(tree, c.x, c.z); if under == () || under.point.y < global::LEVEL - 1.1 { continue; } let a = put.call(i, j); let b = put.call(i + 1, j); let d = put.call(i + 1, j + 1); let e = put.call(i, j + 1); f.push([a, b, d]); f.push([a, d, e]); } }
    o.raw(v, f, "water", #{ flip: true });
    // The fall: every strand runs over the ledges it meets, thins out and breaks into drops.
    let out = vec3(global::DX, 0, global::DZ); let across = vec3(global::DZ, 0, 0.0 - global::DX); let drops = [];
    for i in 0..62 {
        let l = 0.50 * (random(-1, 1) * 0.6 + random(-1, 1) * 0.4); let p = pool_at(lip - 0.25, l) - vec3(0, 0.04, 0); let speed = out * random(1.0, 1.5) + across * (l * 0.25); let v = vec3(speed.x, 0, speed.z);
        let path = [p]; let hits = 0; let steps = random_pick([46, 54, 62, 70]);
        for k in 0..steps {
            let dt = 0.022; v.y -= 9.8 * dt; let q = p + v * dt; let h = tree.raycast([q.x, p.y + 0.35, q.z], [0, -1, 0], 3.0, false);
            if h != () && h.point.y + 0.02 > q.y { q = vec3(q.x, h.point.y + 0.02, q.z); if v.y < -1.5 { drops.push([q, 9]); } v = vec3(speed.x, max(v.y * 0.1, -0.5), speed.z) * random(0.85, 1.05); }
            p = q; path.push(p); if p.y < -5.0 { break; }
        }
        let n = path.len(); let from = if i < 30 { 0 } else { random_pick([6, 12, 20]) }; let some = path.extract(from); let seed = random(0, 9); let wide = random(0.014, 0.066); let w = []; let m = some.len();
        for k in 0..m { let u = k / (m - 1.0); let e = min(1.0, (1.0 - u) * 4.0) * (if from == 0 { 1.0 } else { min(1.0, u * 6.0 + 0.02) }); w.push([wide * e * (0.8 + 0.9 * perlin3([seed, u * 9.0, 0.5])) * (1.0 - 0.35 * u) + 0.0015, 0.010 * e * (1.0 - 0.4 * u) + 0.0012]); }
        o.sweep(some, w, "water", #{ front: out, segs: 8 });
        for k in n / 3..n { let t = k / (n * 1.0); if random(0, 1) < t * 0.6 { drops.push([path[k], 1 + (t * 2.0).to_int()]); } }
        for k in 0..9 { let t = random(0, 0.22); drops.push([p + v * t - vec3(0, 4.9 * t * t, 0), 2]); }
    }
    // Drops around the strands, more where they strike a ledge.
    let dv = []; let df = [];
    for d in drops { if d[0].y < -5.6 { continue; } for k in 0..d[1] {
        let c = d[0] + away() * (random(0, 1) ** 2 * 0.22); let r = 0.0025 + 0.007 * random(0, 1) ** 3; let i = dv.len();
        for e in [[r, 0, 0], [0, 0, r], [0.0 - r, 0, 0], [0, 0, 0.0 - r], [0, r * 1.8, 0], [0, r * -1.3, 0]] { dv.push(c + vec3(e[0], e[1], e[2])); }
        for q in 0..4 { let a = i + q; let b = i + (q + 1) % 4; df.push([a, i + 4, b]); df.push([b, i + 5, a]); } } }
    o.raw(dv, df, "spray");
    o.finish(#{ ao: 0, sharp_angle: 70 })
}

// ---------------------------------------------------------------- stone

// Not every block has weathered alike.
fn weathered(mat) { if mat != "marble" { return mat; } let k = random(0, 1); if k < 0.58 { "marble" } else if k < 0.86 { "aged" } else { "lichen" } }

// Hewn block with rounded, chipped edges. rough: length of the broken end on +X.
fn stone(o, at, size, turn, mat, wear, rough) {
    let h = vec3(size[0], size[1], size[2]) * 0.5; let b = min(0.03, h.y * 0.35); let seed = random(0, 90);
    let step = 0.27; let nx = max(2, (size[0] / step).to_int()); let ny = max(1, (size[1] / step).to_int()); let nz = max(1, (size[2] / step).to_int());
    let sec = [];
    for i in 0..=nz { sec.push([h.y, lerp(0.0 - h.z + b, h.z - b, i / (nz * 1.0))]); }
    for i in 0..=ny { sec.push([lerp(h.y - b, b - h.y, i / (ny * 1.0)), h.z]); }
    for i in 0..=nz { sec.push([0.0 - h.y, lerp(h.z - b, b - h.z, i / (nz * 1.0))]); }
    for i in 0..=ny { sec.push([lerp(b - h.y, h.y - b, i / (ny * 1.0)), 0.0 - h.z]); }
    let xs = [[0.0 - h.x, b]]; for i in 0..=nx { xs.push([lerp(b - h.x, h.x - b, i / (nx * 1.0)), 0.0]); } xs.push([h.x, b]);
    if rough > 0 { xs.push([h.x + 0.01, h.y * 0.45]); xs.push([h.x + 0.02, h.y * 0.8]); }
    let rows = [];
    for x in xs {
        let row = [];
        for s in sec {
            let y = s[0] * (1.0 - x[1] / h.y).max(0.05); let z = s[1] * (1.0 - x[1] / h.z).max(0.05);
            let p = vec3(x[0], y, z); let q = p + vec3(seed, seed * 0.7, 0);
            // How many faces meet here: edges chip, faces stay.
            let edge = smoothstep(0.07, 0.0, h.x - abs(p.x)) + smoothstep(0.07, 0.0, h.y - abs(y)) + smoothstep(0.07, 0.0, h.z - abs(z));
            let chip = smoothstep(1.2, 2.0, edge) * smoothstep(0.05, 0.45, perlin3(q * 2.3)) * wear * 3.2; chip = min(chip, h.y * 0.40);
            let d = wear * 0.35 * perlin3(q * 4.5);
            p = vec3(p.x * (1.0 - chip / h.x * 0.6), p.y * (1.0 - (chip - d) / h.y), p.z * (1.0 - (chip - d) / h.z));
            if rough > 0 { let k = smoothstep(h.x * 0.55, h.x, x[0]); p.x += k * rough * (perlin3([seed, y * 3.0, z * 3.0]) + 0.5 * perlin3([seed, y * 9.0, z * 9.0]) - 0.6); }
            row.push(p);
        }
        rows.push(row);
    }
    o.rings(rows, weathered(mat), #{ at: at, rot: turn });
}

// Fluted drum standing on `at`; broken gives a torn top.
fn drum(o, at, turn, r0, r1, h, broken, mat) {
    let seed = random(0, 90); let n = max(3, (h / 0.23).to_int()); let rows = []; let levels = [[0.0, 0.035], [0.02, 0.0]];
    for i in 1..n { levels.push([i / (n * 1.0), 0.0]); }
    if broken { levels.push([1.0, 0.0]); levels.push([1.0, 0.06]); levels.push([1.0, 0.14]); levels.push([1.0, 0.24]); } else { levels.push([0.98, 0.0]); levels.push([1.0, 0.035]); }
    for l in levels {
        let row = []; let r = lerp(r0, r1, l[0]);
        for j in 0..80 {
            let a = j / 80.0 * 2.0 * PI(); let k = (j % 4) / 4.0;
            let q = [cos(a) * 1.3 + seed, l[0] * h * 1.8, sin(a) * 1.3];
            // Flutes are shallow arcs between sharp arrises; the weather eats the arrises first.
            let worn = smoothstep(0.02, 0.40, perlin3(q)); let flute = 0.085 * sin(k * PI()) ** 0.8;
            let bite = smoothstep(0.30, 0.55, perlin3([q[0] * 1.9, q[1] * 2.1 + 5.0, q[2] * 1.9])) * 0.10;
            let w = r * (1.0 - max(flute, worn * 0.075) - bite) - l[1] + 0.004 * perlin3([q[0] * 7.0, q[1] * 9.0, q[2] * 7.0]);
            let y = l[0] * h;
            if broken { let c = [seed + cos(a) * w * 3.2, 1.0, sin(a) * w * 3.2]; y -= l[0] ** 3 * h.min(0.9) * (0.36 + 0.20 * perlin3(c) + 0.12 * perlin3([c[0] * 3.0, 4.0, c[2] * 3.0]) + 0.85 * w * cos(a + seed)); }
            row.push([cos(a) * w, y, sin(a) * w]);
        }
        rows.push(row);
    }
    o.rings(rows, weathered(mat), #{ at: at, rot: turn });
}

fn capital(o, at, turn, r, mat) {
    let c = object("capital");
    c.lathe([[r * 0.98, 0], [r * 1.0, 0.03], [r * 1.05, 0.035], [r * 1.05, 0.05], [r * 1.09, 0.055], [r * 1.09, 0.07], [r * 1.22, 0.12], [r * 1.40, 0.18], [r * 1.48, 0.23], [r * 1.44, 0.26], [0, 0.26]], mat, #{ segs: 56 });
    stone(c, [0, 0.35, 0], [r * 3.1, 0.18, r * 3.1], [0, 0, 0], mat, 0.02, 0);
    o.add(c, #{ at: at, rot: turn });
}

// Column of drums. height below COL leaves a stump.
fn column(o, x, z, height) {
    let whole = height >= global::COL; let top = if whole { global::COL - 0.44 } else { height }; let y = 0.0; let count = max(1, (top / 0.72 + 0.5).to_int()); let h = top / count;
    let r = |t| 0.37 * (1.0 - 0.20 * t + 0.035 * sin(t * PI()));
    for i in 0..count {
        drum(o, [x + random(-0.012, 0.012), global::BASE + y, z + random(-0.012, 0.012)], [0, random(-4, 4), 0], r.call(y / 3.46), r.call((y + h) / 3.46), h - 0.004, !whole && i == count - 1, "marble");
        y += h;
    }
    if whole { capital(o, [x, global::BASE + top, z], [0, random(-1.5, 1.5), 0], 0.30, "marble"); }
}

// One bay of the entablature: architrave, frieze with triglyphs, cornice. X along, +Z outside.
fn bay(len, broken) {
    let o = object("bay"); let r = if broken { 0.55 } else { 0.0 };
    stone(o, [0, 0.23, 0], [len - 0.014, 0.46, 0.70], [0, 0, random(-0.4, 0.4)], "marble", 0.03, r);
    let l = if broken { len - 0.45 } else { len - 0.02 }; let m = (l - len) * 0.5;
    stone(o, [m, 0.49, 0.03], [l, 0.06, 0.74], [0, 0, 0], "marble", 0.02, 0);
    stone(o, [m, 0.75, 0], [l, 0.46, 0.64], [0, random(-0.5, 0.5), 0], "marble", 0.03, r);
    for x in [-0.5, -0.0, 0.5] {
        let c = x * len + (if x < -0.1 { 0.16 } else if x > 0.1 { -0.16 } else { 0.0 });
        if broken && x > 0.1 { continue; }
        for i in -1..=1 { o.box([c + i * 0.105, 0.74, 0.335], [0.085, 0.42, 0.05], "marble", #{ bevel: 0.022, jitter: 0.004 }); }
        o.box([c, 0.945, 0.345], [0.33, 0.045, 0.075], "marble", #{ bevel: 0.01 });
        for i in 0..5 { o.box([c - 0.13 + i * 0.065, 0.44, 0.365], [0.035, 0.04, 0.035], "marble", #{ bevel: 0.008 }); }
    }
    if broken { stone(o, [m * 1.6, 1.05, 0.10], [l * 0.8, 0.14, 0.96], [0, 0, 0], "marble", 0.05, 0.5); return o; }
    stone(o, [0, 1.05, 0.12], [l, 0.14, 1.00], [0, 0, 0], "marble", 0.045, 0);
    for i in 0..6 { o.box([(i - 2.5) * len / 6.0, 0.965, 0.47], [0.17, 0.035, 0.24], "marble", #{ bevel: 0.01 }); }
    stone(o, [0, 1.165, 0.16], [l - 0.02, 0.09, 1.10], [0, 0, 0], "marble", 0.05, 0);
    o
}

// ---------------------------------------------------------------- temple

fn wall(o, a, b, top) {
    let d = b - a; let len = length(d); let u = d / len; let turn = degrees(atan2(0.0 - u.z, u.x));
    for c in 0..9 {
        let s = if c % 2 == 0 { 0.0 } else { -0.45 };
        while s < len - 0.05 {
            let l = 0.90 * random(0.9, 1.1); let e = min(s + l, len); let from = max(s, 0.0); let mid = (from + e) * 0.5;
            if e - from > 0.12 && c * 0.40 + 0.2 < top.call(mid / len) + random(-0.12, 0.12) {
                let p = a + u * mid; let loose = if (c + 1) * 0.40 + 0.2 > top.call(mid / len) { 1.0 } else { 0.0 };
                stone(o, [p.x, global::BASE + 0.20 + c * 0.40, p.z] , [e - from - 0.012, 0.392, 0.42 + random(-0.015, 0.015)], [0, turn + loose * random(-5, 5), 0], "block", 0.035 + loose * 0.03, 0);
            }
            s = e;
        }
    }
}

fn steps(o) {
    for i in 0..3 {
        let hx = 3.20 + (2 - i) * 0.32; let hz = 4.20 + (2 - i) * 0.32; let y = 0.125 + i * 0.25;
        o.box([0, y - 0.02, 0], [hx * 2 - 0.9, 0.23, hz * 2 - 0.9], "block");
        for side in 0..4 {
            let along = if side % 2 == 0 { hx } else { hz }; let out = if side % 2 == 0 { hz } else { hx }; let s = 0.0 - along;
            while s < along - 0.1 {
                let l = random(0.8, 1.35); let e = if along - s - l < 0.5 { along } else { s + l }; let m = (s + e) * 0.5;
                // The right front corner has sunk and lost some blocks.
                let ruin = if (side == 0 && m > 1.2) || (side == 1 && m > 1.4) { 1.0 } else { 0.0 };
                if ruin > 0 && i > 0 && random(0, 1) < 0.34 { s = e; continue; }
                let w = 0.62; let q = out - w * 0.5; let sign = if side < 2 { 1.0 } else { -1.0 };
                let at = if side % 2 == 0 { [m, y, q * sign] } else { [q * sign, y, m] };
                let t = if side % 2 == 0 { 0.0 } else { 90.0 };
                stone(o, [at[0], at[1] - ruin * random(0, 0.05), at[2]], [e - s - 0.014, 0.25, w], [ruin * random(-4, 4), t + random(-0.6, 0.6) + ruin * random(-5, 5), ruin * random(-3, 3)], "marble", 0.05 + ruin * 0.02, 0);
                s = e;
            }
        }
    }
    for i in 0..6 { for k in 0..8 { let x = -2.17 + i * 0.868; let z = -3.12 + k * 0.89; if random(0, 1) < 0.07 { continue; } o.box([x, global::BASE - 0.03 + random(-0.012, 0.012), z], [0.85, 0.08, 0.875], "marble", #{ bevel: 0.014, jitter: 0.008, rot: [random(-0.8, 0.8), random(-0.8, 0.8), random(-0.8, 0.8)] }); } }
}

fn altar(o) {
    let y = global::BASE;
    stone(o, [0.35, y + 0.08, -0.35], [1.25, 0.16, 0.95], [0, 0, 0], "marble", 0.03, 0);
    stone(o, [0.35, y + 0.48, -0.35], [0.95, 0.66, 0.68], [0, 0, 0], "marble", 0.03, 0);
    stone(o, [0.35, y + 0.86, -0.35], [1.15, 0.12, 0.86], [0, 0, 0], "marble", 0.03, 0);
    for i in 0..9 { o.box([0.35 - 0.44 + i * 0.11, y + 0.775, -0.0], [0.06, 0.05, 0.06], "marble", #{ bevel: 0.01 }); }
    // Bronze fire bowl on three feet.
    let c = vec3(0.35, y + 0.92, -0.35);
    for i in 0..3 { let a = i * 2.094 + 0.5; o.tube([c + vec3(cos(a) * 0.20, 0, sin(a) * 0.20), c + vec3(cos(a) * 0.23, 0.05, sin(a) * 0.23), c + vec3(cos(a) * 0.17, 0.14, sin(a) * 0.17)], [0.03, 0.02, 0.022], "bronze", #{ segs: 10 }); }
    o.lathe([[0, 0.07], [0.12, 0.08], [0.25, 0.14], [0.34, 0.24], [0.375, 0.26], [0.375, 0.285], [0.34, 0.285], [0.24, 0.20], [0, 0.17]], "bronze", #{ segs: 48, at: c });
    for i in 0..34 { let a = i * 2.4; let r = 0.27 * sqrt(i / 34.0); o.mesh(icosphere(0.045, 1, 0xffffff).displace_noise(0.012, 14.0, i), if i % 3 == 0 { "coal" } else { "ash" }, #{ at: c + vec3(cos(a) * r, 0.225 + random(0, 0.03), sin(a) * r) }); }
    // Tongues of flame: pale at the root, red at the torn tips.
    for i in 0..26 {
        let a = i * 2.4; let r = 0.21 * sqrt(i / 26.0); let h = (0.80 - r * 2.4) * random(0.5, 1.15); let rows = []; let cols = []; let seed = random(0, 9);
        for k in 0..=12 {
            let t = k / 12.0; let w = 0.036 * (1.0 - t) ** 0.8 * (0.6 + 1.8 * t) + 0.0008; let q = 1.0 - 0.75 * smoothstep(0, 1, t);
            let p = c + vec3(cos(a) * r * q + 0.10 * t * perlin3([seed, t * 2.6, 0.5]), 0.22 + h * t, sin(a) * r * q + 0.10 * t * perlin3([0.5, t * 2.6, seed]));
            rows.push(linspace(0, 5.4978, 8).map(|b| p + vec3(cos(b + t * 2.0) * w, 0, sin(b + t * 2.0) * w * 0.5))); cols.push(mix(mix([1.0, 0.78, 0.36], [1.0, 0.50, 0.12], smoothstep(0.0, 0.45, t)), [0.80, 0.16, 0.03], smoothstep(0.4, 1.0, t)));
        }
        o.rings(rows, "flame", #{ colors: cols });
    }
}

fn temple() {
    let o = object("temple"); let y = global::BASE + global::COL;
    steps(o);
    // Left row and back row stand; the right front has fallen.
    for z in [-3.6, -1.8, 0.0, 1.8, 3.6] { column(o, -2.62, z, 9); }
    column(o, -0.873, -3.6, 9); column(o, 0.873, -3.6, 9); column(o, -0.873, 3.6, 9); column(o, 0.873, 3.6, 9);
    column(o, 2.62, -3.6, 9); column(o, 2.62, -1.8, 9); column(o, 2.62, 0.0, 2.35); column(o, 2.62, 1.8, 0.95); column(o, 2.62, 3.6, 1.55);
    for i in 0..4 { o.add(bay(1.8, false), #{ at: [-2.62, y, -2.7 + i * 1.8], rot: [0, -90, 0] }); }
    for i in 0..3 { o.add(bay(1.747, false), #{ at: [-1.747 + i * 1.747, y, -3.6], rot: [0, 180, 0] }); }
    o.add(bay(1.8, true), #{ at: [2.62, y, -2.7], rot: [0, 90, 0] });
    o.add(bay(1.747, false), #{ at: [-1.747, y, 3.6] }); o.add(bay(1.747, false), #{ at: [0, y, 3.6] });
    // Corner blocks and what is left of the gables.
    for q in [[-2.86, 3.84], [-2.86, -3.84], [2.86, -3.84]] { stone(o, [q[0], y + 0.5, q[1]], [0.5, 0.99, 0.5], [0, 0, 0], "marble", 0.03, 0); stone(o, [q[0], y + 1.09, q[1]], [1.05, 0.22, 1.05], [0, 0, 0], "marble", 0.05, 0); }
    for g in [[3.6, 0.75], [-3.6, 1.7]] {
        let x = -2.9;
        while x < g[1] { let l = random(0.7, 0.95); let m = x + l * 0.5; let h = 0.95 * (1.0 - abs(m) / 3.3); if h > 0.12 { stone(o, [m, y + 1.21 + h * 0.5, g[0]], [l - 0.012, h, 0.40], [0, 0, 0], "marble", 0.03, 0); } x += l; }
        let slope = 16.0; for i in 0..5 { let m = -2.95 + i * 0.86; if m > g[1] - 0.2 { break; } let up = if m < 0 { 1.0 } else { -1.0 }; if abs(m) < 0.35 { m = 0.0 - 0.42; up = 1.0; }
            stone(o, [m, y + 1.33 + 0.95 * (1.0 - abs(m) / 3.3), g[0] * 1.035], [0.88, 0.15, 1.0], [0, 0, slope * up], "marble", 0.05, 0); }
    }
    // Cella.
    wall(o, vec3(-1.55, 0, 1.6), vec3(-1.55, 0, -2.6), |t| 3.2 + 0.5 * sin(t * 9.0) - 1.5 * smoothstep(0.35, 0.0, t));
    wall(o, vec3(-1.55, 0, -2.6), vec3(1.75, 0, -2.6), |t| 3.4 + 0.4 * sin(t * 7.0 + 1.0) - 2.2 * smoothstep(0.6, 1.0, t));
    wall(o, vec3(1.55, 0, -2.3), vec3(1.55, 0, 1.6), |t| 1.3 - 1.1 * t + 0.35 * sin(t * 15.0));
    wall(o, vec3(-1.35, 0, 1.6), vec3(-0.6, 0, 1.6), |t| 1.9 - 0.8 * t);
    altar(o);
    ivy_on_temple(o);
    o.finish(#{ ao: 0, sharp_angle: 34 })
}

fn ruins(tree) {
    random_seed(3);
    let o = object("ruins");
    let put = |x, z| { let h = on_rock(tree, x, z); if h == () { vec3(x, 0, z) } else { h.point } };
    // Fallen drums and a capital; [x, z, lift, rx, ry, rz, length]
    for q in [[4.35, 1.9, 0.30, 90, 24, 0, 0.72], [5.35, 1.05, 0.29, 90, -38, 0, 0.66], [4.15, 0.25, 0.0, 7, 0, 5, 0.55], [3.05, 4.55, 0.26, 78, 70, 0, 0.74], [5.9, 2.3, 0.24, 70, 110, 0, 0.60], [0.9, 5.35, 0.31, 90, -15, 0, 0.70]] {
        let p = put.call(q[0], q[1]); drum(o, [p.x, p.y + q[2], p.z], [q[3], q[4], q[5]], 0.36, 0.33, q[6], q[6] < 0.67, "marble"); }
    let p = put.call(1.95, 5.9); capital(o, [p.x, p.y + 0.30, p.z], [118, 25, 0], 0.30, "marble");
    // Beam that slid from the steps, slabs, and splinters.
    stone(o, [3.2, 0.50, 2.9], [1.9, 0.44, 0.62], [4, -40, -19], "marble", 0.05, 0.6);
    let p = put.call(5.5, -0.4); stone(o, p + vec3(0, 0.16, 0), [1.25, 0.42, 0.6], [6, 35, 9], "marble", 0.06, 0.5);
    let p = put.call(-0.8, 5.9); stone(o, p + vec3(0, 0.10, 0), [1.0, 0.30, 0.7], [-7, -20, 5], "marble", 0.06, 0.4);
    let p = put.call(-3.6, 5.3); stone(o, p + vec3(0, 0.12, 0), [0.9, 0.35, 0.6], [5, 40, -8], "marble", 0.06, 0.4);
    for i in 0..70 {
        let x = random(0.8, 6.4); let z = random(-1.0, 6.4); if x < 3.0 && z < 4.4 { continue; }
        let p = put.call(x, z); let k = random(0.08, 0.30); stone(o, [p.x, p.y + k * 0.2, p.z], [k * 1.5, k * 0.7, k], [random(-25, 25), random(0, 360), random(-25, 25)], "marble", 0.06 * k * 3.0, 0);
    }
    for i in 0..16 { let k = random(0.07, 0.2); stone(o, [random(-0.3, 1.5), global::BASE + k * 0.3, random(0.4, 2.5)], [k * 1.5, k * 0.7, k], [random(-20, 20), random(0, 360), random(-20, 20)], "marble", 0.05 * k * 3.0, 0); }
    // Round stones on the bed and the bank of the spring.
    for i in 0..100 { let p = pool_at(random(-1.5, 2.0), random(-2.5, 2.5)); if pool(p.x, p.z) > 1.35 { continue; } let h = put.call(p.x, p.z); let k = 0.04 + 0.13 * random(0, 1) ** 2; o.mesh(icosphere(1.0, 2, 0xffffff).displace_noise(0.22, 1.1, i).scale(k * 1.3, k * 0.7, k), "pebble", #{ at: h + vec3(0, k * 0.3, 0), rot: [random(-15, 15), random(0, 360), 0] }); }
    o.finish(#{ ao: 0, sharp_angle: 34 })
}

// ---------------------------------------------------------------- plants

// Fold of two triangles along the midrib, added to `this`: #{ v, f, c }.
fn leaf(at, dir, up, len, wide, col) {
    let s = normalize(cross(dir, up)); let u = cross(s, dir); let i = this.v.len();
    this.v.push(at); this.v.push(at + dir * (len * 0.45) + s * wide + u * (wide * 0.45)); this.v.push(at + dir * len - u * (len * 0.16)); this.v.push(at + dir * (len * 0.45) - s * wide + u * (wide * 0.45));
    this.f.push([i, i + 1, i + 2]); this.f.push([i, i + 2, i + 3]);
    let d = shade(col, 0.72); this.c.push(d); this.c.push(col); this.c.push(shade(col, 1.12)); this.c.push(shade(col, 0.9));
}

fn away() { normalize(vec3(random(-1, 1), random(-1, 1), random(-1, 1)) + vec3(0, 0.01, 0)) }

// Twig along +Y with leaves around it.
fn sprig(name, count, long, size, palette) {
    let o = object(name); let m = #{ v: [], f: [], c: [] }; let tint = random(0.8, 1.15);
    let bow = vec3(random(-0.3, 0.3), 0, random(-0.3, 0.3)) * long;
    o.tube([[0, 0, 0], bow * 0.3 + vec3(0, long * 0.55, 0), bow + vec3(0, long, 0)], [0.007, 0.005, 0.002], "leaf", #{ segs: 4, cap: false, color: 0x4a4034 });
    for i in 0..count {
        let t = random(0.12, 1.0); let a = i * 2.4; let out = vec3(cos(a), random(-0.15, 0.75), sin(a));
        let at = bow * t * t + vec3(0, long * t, 0) + out * random(0.0, long * 0.30);
        m.leaf(at, normalize(out + away() * 0.4), normalize(vec3(0, 1, 0) + away() * 0.6), size * random(0.7, 1.2), size * random(0.24, 0.34), shade(random_pick(palette), tint * random(0.8, 1.15)));
    }
    o.raw(m.v, m.f, "leaf", #{ colors: m.c }); o
}

fn tuft(name, count, high, wide, palette) {
    let o = object(name); let v = []; let f = []; let c = [];
    for i in 0..count {
        let a = random(0, 6.28); let lean = random(0.05, 0.75); let h = high * random(0.45, 1.1); let r = random(0, 0.07); let d = vec3(cos(a), 0, sin(a)); let s = vec3(0.0 - sin(a), 0, cos(a)) * (wide * random(0.7, 1.2));
        let col = shade(random_pick(palette), random(0.8, 1.15)); let b = d * r; let k = v.len();
        v.push(b - s - vec3(0, 0.03, 0)); v.push(b + s - vec3(0, 0.03, 0)); v.push(b + d * (h * lean * 0.30) - s * 0.8 + vec3(0, h * 0.55, 0)); v.push(b + d * (h * lean * 0.30) + s * 0.8 + vec3(0, h * 0.55, 0)); v.push(b + d * (h * lean) + vec3(0, h * (1.0 - lean * 0.35), 0));
        f.push([k, k + 1, k + 3]); f.push([k, k + 3, k + 2]); f.push([k + 2, k + 3, k + 4]);
        let low = shade(col, 0.45); c.push(low); c.push(low); c.push(col); c.push(col); c.push(shade(col, 1.25));
    }
    o.raw(v, f, "blade", #{ colors: c }); o
}

const IVY = [0x3f4f26, 0x4c5c2c, 0x35431f, 0x5f6a34, 0x6b6334];

// Creeper on a surface given as spot(u, v) -> [point, normal]; it wanders up or down by `rise`.
fn creeper(o, spot, u, v, rise, long) {
    let m = #{ v: [], f: [], c: [] }; let path = []; let a = 0.0; let n = (long / 0.05).to_int();
    for i in 0..n {
        a = a * 0.86 + random(-0.42, 0.42); u += sin(a) * 0.05; v += cos(a) * 0.05 * rise; let s = spot.call(u, v); path.push(s[0] + s[1] * 0.014);
        let t = i / (n * 1.0); let side = normalize(cross(s[1], vec3(0.01, 1, 0)));
        for k in 0..2 { let q = random(0, 6.28); let d = normalize(side * cos(q) + vec3(0, sin(q) - 0.45, 0) + s[1] * random(0.1, 0.5)); let big = random(0.055, 0.105) * (1.0 - 0.5 * t);
            m.leaf(s[0] + side * random(-0.07, 0.07) + vec3(0, random(-0.05, 0.05), 0) + s[1] * random(0.015, 0.06), d, normalize(s[1] + away() * 0.45), big, big * 0.42, shade(random_pick(global::IVY), random(0.75, 1.2))); }
    }
    if n > 3 { o.tube(path, linspace(0.011, 0.004, n), "leaf", #{ segs: 5, color: 0x4a4032 }); o.raw(m.v, m.f, "leaf", #{ colors: m.c }); }
}

fn ivy_on_temple(o) {
    let round = |x, z| |u, v| { let a = u / 0.36; [vec3(x + cos(a) * 0.36, v, z + sin(a) * 0.36), vec3(cos(a), 0, sin(a))] };
    let left = |u, v| [vec3(-1.33, v, u), vec3(1, 0, 0)]; let back = |u, v| [vec3(u, v, -2.38), vec3(0, 0, 1)]; let beam = |u, v| [vec3(u, v, 3.98), vec3(0, 0, 1)];
    for q in [[0.873, 3.6, 7], [2.62, 1.8, 5], [2.62, 0.0, 6], [2.62, 3.6, 5], [-2.62, 3.6, 6]] { for i in 0..q[2] { creeper(o, round.call(q[0], q[1]), random(0, 2.2), global::BASE + 0.02, 1.0, random(0.5, 1.0) * (if q[0] == 0.873 { 3.4 } else if q[1] == 0.0 { 2.2 } else { 1.2 })); } }
    for i in 0..12 { creeper(o, left, random(-2.2, 0.2), global::BASE, 1.0, random(1.0, 3.0)); creeper(o, back, random(-1.2, 1.4), global::BASE, 1.0, random(0.8, 2.4)); }
    for i in 0..9 { creeper(o, beam, random(-0.1, 0.85), global::BASE + 4.9, -1.0, random(0.3, 1.3)); }
}

// Creepers that hang from the rim of the rock.
fn hanging(o, rock) {
    for i in 0..60 {
        let a = random(0, 6.2832); let d = vec3(cos(a), 0, sin(a)); let y = random(-1.1, -0.35); let h = rock.raycast(d * 13.0 + vec3(0, y, 0), d * -1.0, 13.0, false); if h == () { continue; }
        let p = h.point + d * 0.04; let sway = random(0, 6); creeper(o, |u, v| [p + vec3(0.0 - d.z, 0, d.x) * u + vec3(0, v, 0) + d * (0.06 * sin(v * 3.0 + sway)), d], 0.0, 0.0, -1.0, random(0.4, 2.0));
    }
}

// Patch of short blades, one triangle each.
fn lawn(name, count, high, wide, palette) {
    let o = object(name); let v = []; let f = []; let c = [];
    for i in 0..count {
        let a = random(0, 6.28); let r = 0.11 * sqrt(random(0, 1)); let b = vec3(cos(i * 2.4) * r, -0.015, sin(i * 2.4) * r); let s = vec3(cos(a), 0, sin(a)) * wide; let h = high * random(0.5, 1.2); let k = v.len(); let col = shade(random_pick(palette), random(0.8, 1.2));
        v.push(b - s); v.push(b + s); v.push(b + vec3(random(-0.5, 0.5) * h, h, random(-0.5, 0.5) * h)); f.push([k, k + 1, k + 2]); let low = shade(col, 0.55); c.push(low); c.push(low); c.push(shade(col, 1.2));
    }
    o.raw(v, f, "blade", #{ colors: c }); o
}

// Knotted limb: lobed section that turns along the path.
fn limb(o, path, radii, segs, knots) {
    let seed = random(0, 90); let rows = []; let n = vec3(0.31, 0.2, 0.93);
    for i in 0..path.len() {
        let t = normalize(path[min(i + 1, path.len() - 1)] - path[max(i - 1, 0)]); n = normalize(n - t * dot(n, t)); let b = cross(t, n); let row = [];
        for j in 0..segs { let a = j / (segs * 1.0) * 2.0 * PI(); let q = radii[i] * (1.0 + knots * (0.16 * sin(a * 3.0 + i * 0.22 + seed) + 0.10 * sin(a * 7.0 - i * 0.30) + 0.55 * perlin3([cos(a) + seed, i * 0.24, sin(a)]))); row.push(path[i] + n * (cos(a) * q) + b * (sin(a) * q)); }
        rows.push(row);
    }
    o.rings(rows, "bark");
}

fn resample(r, n) { let out = []; for i in 0..n { let t = i * (r.len() - 1.0) / (n - 1.0); let k = min(t.to_int(), r.len() - 2); out.push(lerp(r[k], r[k + 1], t - k)); } out }

fn branch(o, tips, at, dir, len, r, level) {
    let n = 7; let path = [at]; let radii = [r]; let p = at; let d = dir;
    for i in 1..=n { d = normalize(d + away() * (0.30 + 0.05 * level) + vec3(0, if level > 1 { 0.06 } else { 0.02 }, 0)); p += d * (len / n); path.push(p); radii.push(r * (1.0 - 0.52 * i / n)); }
    let fine = catmull_rom(path, 2); limb(o, fine, resample(radii, fine.len()), if level == 1 { 14 } else { 6 }, if level < 2 { 0.6 } else { 0.3 });
    if level >= 2 { for i in 2..=n { tips.push([path[i], normalize(path[i] - path[i - 1])]); } }
    if level >= 3 { return tips; }
    for i in 0..4 { let k = min(n, 3 + i); let dd = normalize(path[k] - path[k - 1]); let side = away(); side = normalize(side - dd * dot(side, dd)); let spread = if i == 3 { 0.35 } else { 0.95 };
        tips = branch(o, tips, path[k], normalize(dd + side * spread), len * random(0.55, 0.75), radii[k] * 0.72, level + 1); }
    tips
}

fn tree(rock, seed) {
    random_seed(seed);
    let o = object("tree"); let hit = on_rock(rock, 5.0, -3.1); let b = hit.point - vec3(0, 0.15, 0); let tips = [];
    let path = catmull_rom([b, b + vec3(0.18, 0.55, 0.05), b + vec3(-0.08, 1.15, 0.12), b + vec3(-0.42, 1.75, 0.02), b + vec3(-0.30, 2.35, -0.12)], 8);
    limb(o, path, resample([0.62, 0.42, 0.36, 0.38, 0.27], path.len()), 40, 1.0);
    let top = path[path.len() - 1] - vec3(0, 0.1, 0); let n = path.len();
    for q in [[n - 1, -0.55, 0.8, 0.25, 2.0, 0.22], [n - 1, 0.75, 0.65, 0.05, 2.2, 0.21], [n - 10, 0.55, 0.4, 0.75, 2.0, 0.17], [n - 7, -0.1, 0.6, -0.8, 1.9, 0.17]] { tips = branch(o, tips, path[q[0]], normalize(vec3(q[1], q[2], q[3])), q[4], q[5], 1); }
    // Roots crawl over the ground and down the cliff.
    for i in 0..11 {
        let a = i * 0.571 + 0.2; let p = b + vec3(cos(a) * 0.35, 0.42, sin(a) * 0.35); let pts = [b + vec3(cos(a) * 0.16, 0.75, sin(a) * 0.16), p]; let rr = [0.15, 0.13]; let len = random_pick([9, 12, 15]);
        for k in 1..len { a += random(-0.32, 0.32); let q = p + vec3(cos(a) * 0.20, 0, sin(a) * 0.20); let h = on_rock(rock, q.x, q.z); if h == () { break; } p = vec3(q.x, max(h.point.y + 0.03, p.y - 0.28), q.z); pts.push(p); rr.push(0.12 * (1.0 - k / (len * 1.0)) + 0.012); }
        limb(o, pts, rr, 9, 0.4);
    }
    let green = [0x5b6b34, 0x68763a, 0x4c5c2e, 0x77803f, 0x8a8644]; let kinds = [];
    for i in 0..9 { kinds.push(sprig(`s${i}`, 34, 0.36, 0.105, green)); }
    for t in tips { for k in 0..3 { if k == 2 && random(0, 1) < 0.65 { continue; } let d = normalize(t[1] + away() * 0.9 + vec3(0, 0.25, 0)); o.add(random_pick(kinds), #{ at: t[0], rot: facing(d, away()), scale: random(0.75, 1.25) }); } }
    o.finish(#{ ao: 0, sharp_angle: 60 })
}

fn meadow(rock) {
    random_seed(8);
    let o = object("plants"); let dry = [0x8a7f4c, 0x9c8e58, 0x6f7040, 0xa89a66]; let fresh = [0x55642e, 0x66723a, 0x47552a, 0x7a7c42];
    let grass = []; let hay = []; let herb = []; let reed = []; let fuzz = []; let cushion = [];
    for i in 0..4 { grass.push(tuft(`g${i}`, 26, 0.30, 0.011, fresh)); } for i in 0..3 { cushion.push(lawn(`c${i}`, 22, 0.05, 0.013, [0x3a4720, 0x475628, 0x55602e, 0x323d1c])); fuzz.push(lawn(`m${i}`, 13, 0.085, 0.009, [0x4c5528, 0x5d6430, 0x6f6e3a, 0x434d24])); hay.push(tuft(`d${i}`, 24, 0.42, 0.009, dry)); herb.push(sprig(`h${i}`, 26, 0.16, 0.085, fresh)); reed.push(tuft(`r${i}`, 22, 0.75, 0.012, fresh)); }
   
    for i in 0..6200 {
        let a = random(0, 6.2832); let r = 8.2 * sqrt(random(0, 1)); let x = cos(a) * r; let z = sin(a) * r;
        if abs(x - global::CX) < 3.9 && abs(z - global::CZ) < 4.9 { continue; }
        let h = on_rock(rock, x, z); if h == () { continue; }
        let wet = pool(x, z); if wet < 1.4 && h.point.y < global::LEVEL + 0.02 { continue; }
        let near = (x - global::PX) * global::DX + (z - global::PZ) * global::DZ > -0.3;
        if !near && wet < 1.55 && wet > 1.1 && random(0, 1) < 0.35 { o.add(random_pick(reed), #{ at: h.point, rot: [0, random(0, 360), 0], scale: random(0.5, 1.0) }); continue; }
        if near && wet < 2.1 && random(0, 1) < 0.75 { continue; }
        let k = max(cover(h.point, h.normal), 0.5 * mossy(h.point, h.normal)); if random(0, 1) > k * (0.55 + 0.9 * perlin3([x * 1.1, 0.3, z * 1.1])) { continue; }
        let n = perlin3([x * 0.6, 7.7, z * 0.6]) + random(-0.25, 0.25); let kind = if random(0, 1) < 0.12 { random_pick(herb) } else if n > 0.08 { random_pick(hay) } else { random_pick(grass) };
        o.add(kind, #{ at: h.point, rot: [random(-8, 8), random(0, 360), random(-8, 8)], scale: random(0.55, 1.25) });
    }
    // Low growth that breaks the edges of turf and moss.
    for i in 0..12000 {
        let a = random(0, 6.2832); let r = 8.4 * sqrt(random(0.2, 1)); let h = on_rock(rock, cos(a) * r, sin(a) * r); if h == () || h.point.y > 0.3 { continue; }
        let k = cover(h.point, h.normal); let m = mossy(h.point, h.normal);
        if k < 0.3 && m > random(0.1, 0.9) && pool(h.point.x, h.point.z) > 1.15 { o.add(random_pick(cushion), #{ at: h.point, rot: facing(h.normal, away()), scale: random(0.7, 1.4) }); }
        if k > 0.04 && k * 0.8 < random(0, 1) { o.add(random_pick(fuzz), #{ at: h.point, rot: facing(h.normal, away()), scale: random(0.8, 1.6) }); }
    }
    // Tufts in the joints of the steps and the paving.
    for i in 0..130 { let s = random_pick([0, 1, 2]); let e = 0.02 + s * 0.32; let hx = 3.20 + e; let hz = 4.20 + e; let y = global::BASE - s * 0.25; let q = random_pick([0, 1, 2]);
        let p = if q == 0 { [random(0.0 - hx, hx), y, hz] } else if q == 1 { [hx, y, random(0.0 - hz, hz)] } else { [random(-2.4, 2.6), global::BASE, random(-1.8, 3.4)] };
        o.add(random_pick(if i % 3 == 0 { herb } else { grass }), #{ at: [p[0] + global::CX, p[1], p[2] + global::CZ], rot: [0, random(0, 360), 0], scale: random(0.3, 0.6) }); }
    hanging(o, rock);
    o.finish(#{ ao: 0 })
}

fn build() {
    random_seed(17);
    let rock = rock_mass(); let index = rock.bvh();
    let island = object("island"); island.mesh(rock.decimate_qem(100000), "rock");
    island.mesh(skin(rock, index, 0.05, |p, n| cover(p, n)), "turf");
    island.mesh(skin(rock.drop_where(|p| p.y > global::LEVEL + 0.05 || p.y < -1.3), index, 0.09, |p, n| if pool(p.x, p.z) < 1.4 && (p.x - global::PX) * global::DX + (p.z - global::PZ) * global::DZ < 2.0 { smoothstep(0.1, 0.4, n.y) } else { 0.0 }), "bed");
    island.finish(#{ ao: 0, sharp_angle: 36 });
    [island, temple().place([global::CX, 0, global::CZ]), ruins(index), spring(index), tree(index, 3), meadow(index)]
}
