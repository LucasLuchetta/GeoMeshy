// Neon ramen shop: a back-street noodle counter at night on a cut square of wet city.
// Photo: geomeshy photo examples/neon_ramen/neon_ramen.rhai -o neon_ramen.png --light studio --yaw 27 --pitch -7 --exposure 1.5 --bg 0.05,0.06,0.09 --sun 0.1,-1,0.1
// Meters, Y up, the shop front looks to +Z. The road surface is y = 0, the sidewalk y = WALK.
const TITLE = "Neon ramen shop";
const VIEWS = ["front", "27,-9", "-30,-10", "150,-20"];
const WALK = 0.14;

const MATERIALS = #{
    // Replaced by library materials (see TEXTURES); the colors are for viewers without them.
    asphalt: #{ color: 0x2a2a2d, roughness: 0.5 },   gravel: #{ color: 0x4a4640, roughness: 1.0 },   soil: #{ color: 0x2c231b, roughness: 1.0 },
    concrete: #{ color: 0x77756f, roughness: 0.9 },  paving: #{ color: 0x5c5a56, roughness: 0.4 },  brick: #{ color: 0x6e4436, roughness: 0.9 },    plaster: #{ color: 0x8d8576, roughness: 0.9 },
    timber: #{ color: 0x3f2a1c, roughness: 0.7 },   beam: #{ color: 0x3f2a1c, roughness: 0.7 },
    counter: #{ color: 0x8a5a34, roughness: 0.4 },   kawara: #{ color: 0x2c3138, roughness: 0.5 },   corrugated: #{ color: 0x6e6058, metallic: 0.5, roughness: 0.6 },
    rust: #{ color: 0x5a3422, metallic: 0.3, roughness: 0.8 }, galv: #{ color: 0x80868a, metallic: 0.9, roughness: 0.45 }, inox: #{ color: 0xa8acb0, metallic: 1.0, roughness: 0.3 },
    iron: #{ color: 0x2c2c2e, metallic: 0.8, roughness: 0.6 },  casing: #{ color: 0xaeaca2, roughness: 0.5 },  board: #{ color: 0x14161a, metallic: 0.3, roughness: 0.4 },
    redpaint: #{ color: 0x7e1a18, roughness: 0.4 },  tiles: #{ color: 0xc8c4b4, roughness: 0.2 },    noren: #{ color: 0x16233f, roughness: 0.95, double_sided: true },
    crate: #{ color: 0xa87a1c, roughness: 0.5 },     card: #{ color: 0x8c6c48, roughness: 0.95 },
    // Plain surfaces.
    water: #{ color: 0x8a8f86, roughness: 0.02, clear: 0.97 },   rubber: #{ color: 0x101012, roughness: 0.65 },  paint: #{ color: 0x9a978c, roughness: 0.7 },
    paper: #{ color: 0xd8c8a0, roughness: 0.95 },    ink: #{ color: 0x16100e, roughness: 0.8 },      cream: #{ color: 0xd9cfb8, roughness: 0.9 },
    porcelain: #{ color: 0xe6e2d8, roughness: 0.12 }, lacquer: #{ color: 0x7c1512, roughness: 0.15 }, glass: #{ color: 0x5f9a70, roughness: 0.03, clear: 0.9 },
    brown: #{ color: 0x9a5420, roughness: 0.03, clear: 0.9 }, beer: #{ color: 0x2c1408, roughness: 0.08 }, pane: #{ color: 0xe8f0f0, roughness: 0.02, clear: 0.98 },    broth: #{ color: 0x9a4c14, roughness: 0.08 },   noodle: #{ color: 0xe8c878, roughness: 0.35 },
    meat: #{ color: 0x9c5a42, roughness: 0.4 },      yolk: #{ color: 0xf08a1c, roughness: 0.25 },    green: #{ color: 0x3f6b2a, roughness: 0.6 },
    leaf: #{ color: 0x2c4a26, roughness: 0.55, double_sided: true }, copper: #{ color: 0xb06a42, metallic: 1.0, roughness: 0.35 }, vinyl: #{ color: 0x6a1614, roughness: 0.35 },
    can: #{ color: 0xffffff, metallic: 0.3, roughness: 0.3 }, enamel: #{ color: 0x1d3a30, roughness: 0.2 }, bag: #{ color: 0x0c0c0f, roughness: 0.28 }, frame: #{ color: 0x1f3b36, metallic: 0.2, roughness: 0.25 },
    // Light sources.
    panel: #{ color: 0xffb368, glow: 1.0 },          bulb: #{ color: 0xffd9a0, glow: 1.0 },          lantern: #{ color: 0xffffff, glow: 0.35 },
    shoji: #{ color: 0xffffff, glow: 0.06 },         red: #{ color: 0xff2a3c, glow: 1.0 },  spill: #{ color: 0xc02030, glow: 0.4 },           cyan: #{ color: 0x28d8f0, glow: 1.0 },
    tube_white: #{ color: 0xa8c4d4, glow: 0.12 },    led: #{ color: 0x40ff70, glow: 0.8 },           display: #{ color: 0x8a9aa0, glow: 0.10 },
};

const TEXTURES = textures();
fn textures() {
    let wood = "Old Dark Timber | wood | 1.0 | 0.008 | grimy | 3a2618 442d1d 543826 | rough=0.6 | timber";
    let render = "Stained City Plaster | rough | 2.0 | 0.008 | worn | 5e574b 7a7162 978d7a aaa08b | scale=4 detail=6 contrast=0.9 rough=0.95 | wall";
    // Painted or galvanized sheet with rust breaking through.
    let sheet = |name, a, b, amount| `${name} | rust | 1.0 | 0.010 | dusty | ${a} ${b} 3c1a0c 6e3a1c 9a5a2c | amount=${amount} rough=0.45 | metal`;
    let library = #{
        asphalt: #{ material: "asphalt-wet", scale: 1.2 }, gravel: #{ material: "dark-gravel", scale: 0.35 }, soil: #{ material: "dark-soil", scale: 0.5, tint: 0x8C857C },
        concrete: #{ material: "concrete-dusty", scale: 0.7, tint: 0xA09C94 }, paving: #{ material: "concrete-wet", scale: 0.8 }, brick: #{ material: "old-brick-grimy", scale: 1.0, tint: 0xC8B8B0 },
        plaster: #{ material: render, scale: 1.1, tint: 0xC8BEB0 },
        timber: #{ material: wood, scale: 0.6 }, beam: #{ material: wood, scale: 0.6, turned: true }, counter: #{ material: "oak-wood-worn", scale: 0.8, turned: true, tint: 0xC09070 },
        kawara: #{ material: "Kawara Clay | rough | 0.6 | 0.004 | grimy | 23272c 30363d 3b424a 4a525b | scale=4 detail=6 contrast=0.6 rough=0.88 | roof", scale: 0.8 },
        corrugated: #{ material: sheet.call("Faded Green Sheet", "5e7168", "7b8a82", 0.5), scale: 1.3 }, rust: #{ material: "rusted-iron", scale: 0.4 }, galv: #{ material: sheet.call("Dull Zinc", "8a9092", "a2a8a8", 0.35), scale: 0.9, tint: 0x8C9294 },
        inox: #{ material: "brushed-steel", scale: 0.6 }, iron: #{ material: "cast-iron", scale: 0.5 }, casing: #{ material: sheet.call("Yellowed Enamel", "b9b4a2", "a29c8a", 0.35), scale: 0.8, tint: 0xB8B8B0 },
        board: #{ material: "dark-steel-scratched", scale: 0.7, tint: 0x505660 }, redpaint: #{ material: "Vending Red | smooth | 0.5 | 0.0006 |  | 5c0f0e 6e1412 7c1a17 | rough=0.3 | metal", scale: 1.2 },
        tiles: #{ material: "subway-tile", scale: 0.8, tint: 0xD8C8A8 }, noren: #{ material: "Indigo Noren | weave | 0.12 | 0.0018 | worn | 1a2c58 22376a 2a437c | cols=52 rough=0.95 | cloth" },
        crate: #{ material: "yellow-plastic-grimy", tint: 0xC8A878 }, card: #{ material: "cardboard-grimy" },
    };
    let used = #{
        ground: ["asphalt", "paving", "gravel", "soil", "concrete", "iron", "rust"],
        building: ["concrete", "brick", "plaster", "timber", "beam", "corrugated", "galv", "iron"],
        roof: ["kawara", "timber", "beam", "galv", "iron"],
        interior: ["counter", "timber", "beam", "inox", "iron", "tiles", "plaster"],
        front: ["timber", "beam", "noren", "iron", "galv"],
        signs: ["board", "iron", "galv"],
        side: ["casing", "galv", "inox", "iron", "rust", "redpaint", "board", "crate", "concrete", "card"],
        street: ["timber", "beam", "iron", "inox"],
    };
    let out = #{};
    for name in used.keys() { for m in used[name] { out[name + "/" + m] = library[m]; } }
    out
}

// ---------------------------------------------------------------- helpers

// Rounded corners for wires, pipes and glass tubes: every inner point becomes a small arc.
fn bend(points, radius) {
    let p = points.map(|q| if type_of(q) == "array" { vec3(q[0], q[1], if q.len() > 2 { q[2] } else { 0 }) } else { q });
    let out = [p[0]];
    for i in 1..p.len() - 1 {
        let a = p[i - 1] - p[i]; let b = p[i + 1] - p[i];
        let r = min(radius, min(length(a), length(b)) * 0.45);
        let s = p[i] + normalize(a) * r; let e = p[i] + normalize(b) * r;
        for k in 0..=5 { let t = k / 5.0; out.push(s * ((1 - t) * (1 - t)) + p[i] * (2 * t * (1 - t)) + e * (t * t)); }
    }
    out.push(p[p.len() - 1]); out
}
fn pipe(o, points, r, mat) { o.tube(bend(points, r * 3.5), r, mat, #{ segs: 12 }); }
fn wire(o, a, b, sag, r) {
    let pts = []; for k in 0..=18 { let t = k / 18.0; pts.push([lerp(a[0], b[0], t), lerp(a[1], b[1], t) - sag * 4 * t * (1 - t), lerp(a[2], b[2], t)]); }
    o.tube(pts, r, "rubber", #{ segs: 6 });
}
fn bolt(o, at, rot, r, mat) { o.lathe([[r, 0], [r, r * 0.5], [r * 0.7, r * 0.8], [0, r * 0.8]], mat, #{ segs: 6, at: at, rot: rot }); }
fn disc(r, h) { [[0, 0], [r, 0], [r, h * 0.7], [r - h * 0.3, h], [0, h]] }
fn arc(cx, cy, rx, ry, a0, a1, n) { let out = []; for i in 0..=n { let a = radians(lerp(a0, a1, i * 1.0 / n)); out.push([cx + cos(a) * rx, cy + sin(a) * ry]); } out }

// Signs of the shop as brush strokes in a box from -0.5 to 0.5.
const INK = #{
    "ラ": [[[-0.3, 0.4], [0.3, 0.4]], [[-0.4, 0.12], [0.4, 0.12], [0.28, -0.2], [-0.15, -0.45]]],
    "|": [[[0, 0.42], [0, -0.42]]],
    "メ": [[[0.3, 0.42], [0.02, -0.1], [-0.38, -0.42]], [[-0.25, 0.18], [0.35, -0.3]]],
    "ン": [[[-0.38, 0.36], [-0.1, 0.18]], [[-0.36, -0.38], [0.05, -0.22], [0.4, 0.28]]],
    "大": [[[-0.42, 0.15], [0.42, 0.15]], [[0, 0.45], [0, 0.12], [-0.15, -0.2], [-0.42, -0.44]], [[0.02, 0.1], [0.18, -0.22], [0.42, -0.44]]],
    "中": [[[-0.35, 0.25], [0.35, 0.25], [0.35, -0.15], [-0.35, -0.15], [-0.35, 0.25]], [[0, 0.47], [0, -0.47]]],
    "円": [[[-0.36, -0.45], [-0.36, 0.4], [0.36, 0.4], [0.36, -0.45]], [[0, 0.4], [0, 0]], [[-0.36, 0], [0.36, 0]]],
    "五": [[[-0.38, 0.4], [0.38, 0.4]], [[-0.05, 0.4], [-0.15, -0.4]], [[-0.3, 0.05], [0.25, 0.05], [0.22, -0.4]], [[-0.44, -0.4], [0.44, -0.4]]],
    "百": [[[-0.42, 0.42], [0.42, 0.42]], [[0, 0.42], [-0.08, 0.22]], [[-0.28, 0.2], [0.28, 0.2], [0.28, -0.44], [-0.28, -0.44], [-0.28, 0.2]], [[-0.28, -0.12], [0.28, -0.12]]],
    "千": [[[0.28, 0.44], [-0.25, 0.34]], [[-0.42, 0.08], [0.42, 0.08]], [[0, 0.38], [0, -0.46]]],
    "本": [[[-0.4, 0.2], [0.4, 0.2]], [[0, 0.46], [0, -0.46]], [[0, 0.2], [-0.15, -0.1], [-0.42, -0.3]], [[0, 0.2], [0.15, -0.1], [0.42, -0.3]], [[-0.18, -0.25], [0.18, -0.25]]],
    "日": [[[-0.28, 0.42], [0.28, 0.42], [0.28, -0.42], [-0.28, -0.42], [-0.28, 0.42]], [[-0.28, 0], [0.28, 0]]],
    "玉": [[[-0.36, 0.36], [0.36, 0.36]], [[-0.3, 0.02], [0.3, 0.02]], [[-0.42, -0.4], [0.42, -0.4]], [[0, 0.36], [0, -0.4]], [[0.16, -0.12], [0.28, -0.25]]],
    "子": [[[-0.28, 0.38], [0.26, 0.38], [0.02, 0.14]], [[0.02, 0.14], [0.02, -0.4], [-0.14, -0.34]], [[-0.42, 0.02], [0.42, 0.02]]],
    "丼": [[[-0.4, 0.25], [0.4, 0.25]], [[-0.42, -0.08], [0.42, -0.08]], [[-0.16, 0.45], [-0.18, 0], [-0.36, -0.42]], [[0.16, 0.45], [0.16, -0.45]], [[0, 0.12], [0.03, 0.02]]],
    "ビ": [[[0.25, 0.25], [-0.25, 0.08]], [[-0.28, 0.42], [-0.28, -0.3], [-0.15, -0.4], [0.35, -0.4]], [[0.28, 0.46], [0.34, 0.34]], [[0.4, 0.5], [0.46, 0.38]]],
    "ル": [[[-0.15, 0.4], [-0.17, -0.05], [-0.42, -0.4]], [[0.1, 0.42], [0.1, -0.4], [0.42, -0.05]]],
};
// Paint one sign with a flat brush. `on` maps the box of the sign to the surface it is painted on.
fn brush(o, key, on, front, width, mat) {
    for s in global::INK[key] {
        let path = [];
        for i in 0..s.len() - 1 { for k in 0..5 { let t = k / 5.0; path.push(on.call(lerp(s[i][0], s[i + 1][0], t), lerp(s[i][1], s[i + 1][1], t))); } }
        path.push(on.call(s[s.len() - 1][0], s[s.len() - 1][1]));
        o.sweep(path, [width / 2, 0.0012], mat, #{ front: front, segs: 6, square: 0.4 });
    }
}
// Vertical line of signs on a flat face looking to +Z.
fn column(o, text, top, size, width, mat) {
    let i = 0;
    for c in text { let y = top[1] - (i + 0.5) * size * 1.08; brush(o, c.to_string(), |a, b| vec3(top[0] + a * size, y + b * size, top[2]), [0, 0, 1], width, mat); i += 1; }
}

// Neon: bent glass on standoffs, both ends turned back into black electrode boots.
fn neon(o, strokes, at, k, r, mat) {
    for s in strokes {
        let closed = length(vec3(s[0][0] - s[s.len() - 1][0], s[0][1] - s[s.len() - 1][1], 0)) < 0.001;
        let q = s.map(|p| vec3(at[0] + p[0] * k, at[1] + p[1] * k, at[2]));
        if closed { let mid = (q[0] + q[1]) * 0.5; let e = normalize(q[1] - q[0]) * r * 1.6; q.remove(0); q.insert(0, mid + e); q.push(mid - e); }
        let back = vec3(0, 0, -0.045); let path = [q[0] + back] + q + [q[q.len() - 1] + back];
        o.tube(bend(path, 0.035), r, mat, #{ segs: 9 });
        for e in [q[0], q[q.len() - 1]] { o.tube([e + back * 1.3, e + back * 0.45], r * 1.5, "rubber", #{ segs: 10 }); }
        for i in 0..q.len() - 1 { let m = (q[i] + q[i + 1]) * 0.5; if length(q[i + 1] - q[i]) > 0.16 && !closed { o.tube([m + back * 1.3, m + back * 0.2], 0.0035, "porcelain", #{ segs: 6 }); } }
    }
}
const LETTERS = #{
    R: [[[0, 0], [0, 1], [0.45, 1], [0.62, 0.86], [0.62, 0.66], [0.45, 0.52], [0.08, 0.52]], [[0.32, 0.46], [0.64, 0]]],
    A: [[[0, 0], [0.33, 1], [0.66, 0]], [[0.17, 0.34], [0.49, 0.34]]],
    M: [[[0, 0], [0, 1], [0.37, 0.36], [0.74, 1], [0.74, 0]]],
    E: [[[0.55, 1], [0, 1], [0, 0], [0.55, 0]], [[0.08, 0.52], [0.46, 0.52]]],
    N: [[[0, 0], [0, 1], [0.6, 0], [0.6, 1]]],
};
fn word(o, text, at, k, r, mat) {
    let width = #{ R: 0.64, A: 0.66, M: 0.74, E: 0.55, N: 0.6 }; let total = -0.28;
    for c in text { total += width[c.to_string()] + 0.28; }
    let x = at[0] - total * k / 2;
    for c in text { neon(o, global::LETTERS[c.to_string()], [x, at[1], at[2]], k, r, mat); x += (width[c.to_string()] + 0.28) * k; }
}

// Slope of clay pantiles, tile by tile, from the ridge line down to the eave.
fn tiled_slope(o, x0, x1, top, foot, courses) {
    let n = round((x1 - x0) / 0.235).to_int(); let w = (x1 - x0) / n;
    let run = vec3(0, foot[0] - top[0], foot[1] - top[1]); let len = length(run); let down = normalize(run);
    let up = normalize(cross(down, vec3(1, 0, 0))); if up.y < 0 { up = up * -1.0; }
    let start = vec3(0, top[0], top[1]);
    let wave = |u| if u > 0.6 { 0.042 * sin((u - 0.6) / 0.4 * PI()) } else { 0.0 - 0.014 * sin(u / 0.6 * PI()) };
    for c in 0..courses { for i in 0..n {
        let a = c * len / courses - 0.03; let b = (c + 1) * len / courses + random(-0.004, 0.007);
        let lift = random(0.030, 0.037); let tip = random(-0.004, 0.004); let rows = [[], [], []];
        for k in 0..=12 {
            let u = k / 12.0; let h = wave.call(u); let x = vec3(x0 + (i + u) * w * 0.996, 0, 0);
            rows[0].push(start + x + down * a + up * (h + 0.004));
            rows[1].push(start + x + down * b + up * (h + lift + tip * u));
            rows[2].push(start + x + down * (b - 0.003) + up * (h + lift - 0.024));
        }
        o.grid(rows, "kawara", #{ along: up + down * 0.4 });
        if c == courses - 1 { o.lathe([[0, 0], [0.047, 0], [0.047, 0.010], [0.038, 0.014], [0.034, 0.008], [0, 0.008]], "kawara", #{ segs: 18, at: start + vec3(x0 + (i + 0.8) * w, 0, 0) + down * (b - 0.004) + up * (lift + 0.012), rot: facing(down, up) }); }
    } }
    // Deck below the tiles.
    let mid = start + down * (len / 2) - up * 0.035;
    o.box([(x0 + x1) / 2, mid.y, mid.z], [x1 - x0 - 0.02, 0.03, len - 0.02], "beam", #{ rot: facing(up, down) });
}

// Sheet of corrugated iron in the plane x = at, over z0..z1 and y0..y1.
fn corrugated_wall(o, at, z0, z1, y0, y1) {
    let sheets = ((z1 - z0) / 0.72 + 0.99).to_int(); let w = (z1 - z0) / sheets;
    for s in 0..sheets {
        let n = (w / 0.0762 * 8).to_int(); let out = random(0.0, 0.006); let drop = random(-0.03, 0.012); let rows = [[], []];
        for k in 0..=n { let z = z0 + s * w + k * (w + 0.03) / n; let x = at + out + 0.010 * sin(k * PI() / 4); rows[0].push([x, y0 + drop, min(z, z1)]); rows[1].push([x, y1, min(z, z1)]); }
        o.grid(rows, "corrugated", #{ along: [1, 0, 0] });
        for y in [y0 + 0.12, (y0 + y1) / 2, y1 - 0.12] { for k in 0..3 { bolt(o, [at + out + 0.010, y, z0 + s * w + 0.0191 + 0.0762 * (1 + k * 3)], [0, 0, -90], 0.010, "iron"); } }
    }
}
// Ragged outline of a coat of plaster that has fallen off in places: broken edge from a to b.
fn ragged(a, b, bite, steps) {
    let out = []; let d = [b[0] - a[0], b[1] - a[1]];
    for i in 0..=steps { let t = i * 1.0 / steps; let k = bite * sin(t * PI()) * (0.75 + 0.5 * perlin3([t * 7.0, a[0] * 3, a[1] * 5])) + (if i == 0 || i == steps { 0 } else { random(-0.014, 0.014) });
        let l = sqrt(d[0] * d[0] + d[1] * d[1]); out.push([a[0] + d[0] * t - d[1] / l * k, a[1] + d[1] * t + d[0] / l * k]); }
    out
}

// ---------------------------------------------------------------- ground

// Tired asphalt: flat around the manhole, sagging into shallow basins along the kerb and the wheel track.
fn road_height(x, z) {
    let dip = 0.0;
    for q in [[0.75, 2.72, 0.95, 0.34], [-2.45, 2.62, 0.55, 0.28], [2.50, 2.50, 0.52, 0.20], [-0.35, 3.05, 0.55, 0.16], [0.2, 2.18, 1.3, 0.08]] { dip += exp(0.0 - ((x - q[0]) / q[2]) ** 2 - ((z - q[1]) / q[3]) ** 2); }
    let rough = 0.008 * perlin3([x * 2.3, 0.5, z * 2.3]) + 0.003 * perlin3([x * 11, 2.5, z * 11]) + 0.0012 * perlin3([x * 31, 4.5, z * 31]);
    let calm = min(1.0, max(0.0, (sqrt((x + 1.35) ** 2 + (z - 2.72) ** 2) - 0.32) / 0.12));
    0.002 + (rough - 0.017 * dip) * calm
}

fn ground() {
    let o = object("ground"); let g = global::WALK;
    // The cut block: road, sidewalk slab and the layers below them.
    o.box([0, -0.085, 2.62], [6.4, 0.07, 1.36], "asphalt", #{});
    let road = []; for i in 0..=200 { let r = []; for j in 0..=46 { let x = -3.2 + i * 0.032; let z = 1.92 + j * 1.38 / 46; r.push([x, road_height(x, z), z]); } r.push([-3.2 + i * 0.032, -0.06, 3.3]); road.push(r); }
    o.grid(road, "asphalt", #{ along: [0, 1, 0.4] });
    for s in [-1, 1] { let r = []; for j in 0..=46 { let z = 1.92 + j * 1.38 / 46; r.push([s * 3.2, road_height(s * 3.2, z), z]); } o.grid([r, r.map(|p| vec3(p[0], -0.06, p[2]))], "asphalt", #{ along: [s, 0, 0] }); }
    // Rain water: one level sheet, cut along the line where the road rises out of it.
    let level = -0.005; let shore = level - 0.0012;
    for i in 0..200 { for j in 1..46 {
        let c = [road[i][j], road[i][j + 1], road[i + 1][j + 1], road[i + 1][j]]; let wet = [];
        for k in 0..4 { let p = c[k]; let q = c[(k + 1) % 4];
            if p[1] < shore { wet.push(vec3(p[0], level, p[2])); }
            if (p[1] < shore) != (q[1] < shore) { let t = (shore - p[1]) / (q[1] - p[1]); wet.push(vec3(lerp(p[0], q[0], t), level, lerp(p[2], q[2], t))); } }
        if wet.len() > 2 { let face = []; for k in 0..wet.len() { face.push(k); } o.raw(wet, [face], "water", #{}); }
    } }
    o.box([0, 0.01, -0.25], [6.4, 0.24, 4.10], "concrete", #{});
    o.box([0, -0.21, 0.5], [6.36, 0.18, 5.56], "gravel", #{});
    o.box([0, -0.40, 0.5], [6.38, 0.20, 5.58], "soil", #{});
    for p in [[2.1, -0.25, 0.075], [2.45, -0.30, 0.05], [-2.3, -0.27, 0.06]] { o.lathe([[p[2], 0], [p[2], 0.05], [p[2] * 0.8, 0.05], [p[2] * 0.8, 0.005], [0, 0.005]], "rust", #{ segs: 24, at: [p[0], p[1], 3.28], rot: [90, 0, 0] }); }
    // Paving slabs with open joints, curb stones and a gutter with an iron grate.
    for i in 0..11 { for j in 0..3 {
        let w = 6.4 / 11; o.box([-3.2 + (i + 0.5) * w, g - 0.02 + random(-0.004, 0.004), 0.62 + (j + 0.5) * 0.36], [w - 0.012, 0.055, 0.348], "paving", #{ bevel: 0.006, rot: [random(-0.35, 0.35), 0, random(-0.35, 0.35)] });
    } }
    for i in 0..7 { let w = 6.4 / 7; o.box([-3.2 + (i + 0.5) * w, 0.045, 1.83], [w - 0.01, 0.26, 0.18], "paving", #{ bevel: 0.022, rot: [0, random(-0.3, 0.3), 0] }); }
    o.box([0, 0.004, 2.02], [6.38, 0.03, 0.18], "concrete", #{ bevel: 0.008 });
    o.box([1.0, 0.021, 2.02], [0.62, 0.006, 0.17], "rubber", #{});
    for i in 0..17 { o.box([0.71 + i * 0.036, 0.026, 2.02], [0.014, 0.012, 0.165], "iron", #{ bevel: 0.002 }); }
    for s in [-1, 1] { o.box([1.0, 0.026, 2.02 + s * 0.08], [0.62, 0.014, 0.012], "iron", #{ bevel: 0.002 }); }
    // Manhole cover: ring, plate and a pattern of studs.
    let m = vec3(-1.35, 0.0, 2.72);
    o.lathe([[0, 0.004], [0.27, 0.004], [0.27, 0.0], [0.278, 0.0], [0.278, 0.009], [0.32, 0.007], [0.33, 0]], "iron", #{ segs: 56, at: m });
    for r in 0..4 { let n = 6 + r * 6; for k in 0..n { let a = k * 2 * PI() / n; let q = 0.06 + r * 0.058; o.box(m + vec3(cos(a) * q, 0.007, sin(a) * q), [0.030, 0.010, 0.014], "iron", #{ rot: [0, -degrees(a), 0], bevel: 0.002 }); } }
    // Worn edge line of the road: flakes of paint left on the high spots of the asphalt.
    for i in 0..400 { for j in 0..8 {
        let x = -3.18 + i * 0.0159; let z = 2.275 + j * 0.0125; let wear = perlin3([x * 5, 1.5, z * 5]) + 0.55 * perlin3([x * 17, 7.5, z * 17]);
        if wear > 0.30 - (if j == 0 || j == 7 { 0.18 } else { 0 }) || road_height(x, z) < -0.004 { continue; }
        let q = [[x, z], [x, z + 0.0125], [x + 0.0159, z + 0.0125], [x + 0.0159, z]].map(|p| vec3(p[0], road_height(p[0], p[1]) + 0.0016, p[1]));
        o.raw(q, [[0, 1, 2, 3]], "paint", #{});
    } }
    o.finish(#{ ao: 0, sharp_angle: 50 }); o.place([0, 0.5, 0]); o
}

// ---------------------------------------------------------------- building

// The quiet wall on the left: barred window, drain, meter, vent hood and old handbills.
fn left_wall(o) {
    let w = -2.318;
    o.box([w, 1.75, -0.85], [0.03, 0.80, 0.92], "shoji", #{ color: [0.30, 0.20, 0.10] });
    for s in [-1, 1] { o.box([w - 0.012, 1.75, -0.85 + s * 0.48], [0.07, 0.94, 0.07], "timber", #{ bevel: 0.008 }); o.box([w - 0.016, 1.75 + s * 0.42, -0.85], [0.09, 0.07, 1.08], "beam", #{ bevel: 0.008 }); o.box([w - 0.07, 1.75 + s * 0.30, -0.85], [0.012, 0.03, 0.98], "iron", #{ bevel: 0.003 }); }
    o.box([w - 0.01, 1.75, -0.85], [0.05, 0.80, 0.04], "timber", #{}); for i in 0..8 { o.box([w - 0.085, 1.75, -1.27 + i * 0.12], [0.016, 0.86, 0.016], "iron", #{}); }
    pipe(o, [[w - 0.10, 4.86, 0.80], [w - 0.10, 4.72, 0.76], [w - 0.055, 4.58, 0.20], [w - 0.055, 0.30, 0.20], [w - 0.12, 0.18, 0.20]], 0.032, "galv");
    for y in [4.2, 3.1, 1.9, 0.8] { o.box([w - 0.03, y, 0.20], [0.06, 0.025, 0.09], "iron", #{ bevel: 0.004 }); }
    o.box([w - 0.12, 2.72, -0.85], [0.26, 0.24, 0.40], "galv", #{ bevel: 0.012 }); for i in 0..4 { o.box([w - 0.252, 2.65 + i * 0.045, -0.85], [0.008, 0.012, 0.32], "iron", #{}); }
    pipe(o, [[w - 0.02, 2.82, -1.45], [w - 0.02, 3.60, -1.45], [w - 0.02, 3.60, 0.05], [w - 0.02, 4.80, 0.05]], 0.013, "galv"); o.box([w - 0.04, 2.70, -1.45], [0.09, 0.26, 0.18], "galv", #{ bevel: 0.008 });
    o.box([w - 0.012, 3.92, -0.80], [0.03, 0.10, 2.12], "beam", #{ bevel: 0.008 }); o.box([w - 0.012, 2.98, -0.80], [0.05, 0.12, 2.20], "beam", #{ bevel: 0.008 });
    for q in [[1.62, -0.12, 0.34, 0.24, 3], [1.36, -0.10, 0.22, 0.30, -4], [1.70, -1.60, 0.42, 0.30, 2]] { o.box([w + 0.003, q[0], q[1]], [0.004, q[2], q[3]], "paper", #{ rot: [q[4], 0, 0], color: shade([0.9, 0.84, 0.70], random(0.5, 0.9)) }); for i in 0..4 { o.box([w, q[0] + q[2] * (0.32 - i * 0.18), q[1]], [0.003, q[2] * (if i == 0 { 0.16 } else { 0.05 }), q[3] * (0.74 - 0.12 * (i % 3))], if i == 0 { "lacquer" } else { "ink" }, #{ rot: [q[4], 0, 0] }); } }
}

fn building() {
    let o = object("building"); let g = global::WALK;
    // Ground floor: brick core with a coat of plaster that is coming off.
    o.box([-2.24, 1.55, -0.75], [0.11, 2.8, 2.28], "brick", #{}); o.box([1.62, 1.55, -0.75], [0.13, 2.8, 2.28], "brick", #{});
    o.box([-0.3, 1.55, -1.84], [4.0, 2.8, 0.1], "brick", #{});
    o.box([1.575, 1.55, 0.35], [0.24, 2.8, 0.10], "brick", #{});
    // Side coat, seen from +X: outline in (depth, height) turned to the side.
    let side = [[-0.41, 2.95], [-0.41, 2.15]] + ragged([-0.41, 2.15], [-0.41, 1.25], 0.16, 14) + ragged([-0.41, 1.0], [0.35, g], -0.22, 18) + ragged([1.0, g], [1.75, g], 0.34, 16) + [[1.9, g], [1.9, 2.95]];
    o.plate(side, 0.022, "plaster", #{ at: [1.695, 0, 0], rot: [0, 90, 0], bevel: 0.004 });
    let front = [[-0.125, 2.95], [-0.125, 0.9]] + ragged([-0.125, 0.9], [0.0, g], -0.05, 10) + ragged([0.125, 0.55], [0.125, 1.5], 0.09, 12) + [[0.125, 2.95]];
    o.plate(front, 0.022, "plaster", #{ at: [1.575, 0, 0.41], bevel: 0.004 });
    o.box([-2.305, 1.55, -0.75], [0.022, 2.8, 2.30], "plaster", #{ bevel: 0.004 });
    // Foundation course, sill and floor plate.
    o.box([1.70, g + 0.07, -0.75], [0.07, 0.14, 2.34], "concrete", #{ bevel: 0.012 }); o.box([-2.31, g + 0.07, -0.75], [0.07, 0.14, 2.34], "concrete", #{ bevel: 0.012 });
    // Upper floor: timber frame, plaster in front, corrugated iron on the side.
    o.box([-0.3, 3.92, -0.80], [3.96, 1.96, 2.10], "plaster", #{});
    for x in [-2.26, -1.35, 0.28, 1.60] { o.box([x, 3.92, 0.265], [0.13, 1.98, 0.09], "timber", #{ bevel: 0.010, jitter: 0.002 }); }
    for y in [3.02, 3.38, 4.86] { o.box([-0.3, y, 0.262], [4.06, 0.12, 0.08], "beam", #{ bevel: 0.010, jitter: 0.002 }); }
    corrugated_wall(o, 1.70, -1.88, 0.30, 2.93, 4.98); corrugated_wall(o, 1.70, -1.55, -0.05, 4.95, 5.35);
    o.box([1.705, 2.94, -0.79], [0.05, 0.05, 2.22], "galv", #{ bevel: 0.006 }); o.box([1.71, 3.95, 0.315], [0.055, 2.0, 0.035], "galv", #{ bevel: 0.005 });
    // Gable ends.
    for s in [-1, 1] { o.plate([[-1.05, 0], [1.05, 0], [0, 0.72]], 0.08, "timber", #{ at: [-0.3 + s * 1.95, 4.88, -0.75], rot: [0, 90, 0] }); }
    left_wall(o);
    // Louvred vent on the front.
    o.box([-1.80, 4.52, 0.262], [0.40, 0.28, 0.03], "galv", #{ bevel: 0.006 });
    for i in 0..6 { o.box([-1.80, 4.42 + i * 0.041, 0.285], [0.35, 0.035, 0.008], "galv", #{ rot: [-38, 0, 0], bevel: 0.002 }); }
    o.finish(#{ ao: 0, sharp_angle: 40 }); o.place([0, 0.5, 0]); o
}

// Window of the flat above: paper light, lattice, rail and plants.
fn upstairs(o) {
    let c = vec3(0.94, 4.12, 0.27); let rows = []; let tone = [];
    for j in 0..=10 { let r = []; for i in 0..=12 { let x = (i / 12.0 - 0.5) * 0.98; let y = (j / 10.0 - 0.5) * 1.06; r.push(c + vec3(x, y, 0.004));
        let k = 0.34 + 0.55 * exp(0.0 - ((x + 0.16) / 0.42) ** 2 - ((y - 0.18) / 0.45) ** 2); tone.push([0.98 * k, 0.66 * k, 0.36 * k]); } rows.push(r); }
    o.grid(rows, "shoji", #{ along: [0, 0, 1], colors: tone });
    for s in [-1, 1] { o.box(c + vec3(s * 0.52, 0, 0.02), [0.07, 1.20, 0.09], "timber", #{ bevel: 0.008 }); o.box(c + vec3(0, s * 0.565, 0.02), [1.10, 0.07, 0.10], "beam", #{ bevel: 0.008 }); o.box(c + vec3(s * 0.025, 0, 0.026), [0.040, 1.06, 0.03], "timber", #{ bevel: 0.005 }); }
    for i in 0..8 { let x = -0.42 + i * 0.12; o.box(c + vec3(x, 0, 0.016), [0.012, 1.06, 0.016], "timber", #{}); }
    for j in 0..6 { o.box(c + vec3(0, -0.40 + j * 0.16, 0.014), [0.98, 0.012, 0.014], "beam", #{}); }
    // Small balcony rail on brackets with pots.
    for y in [3.56, 3.80, 3.98] { o.box([0.94, y, 0.60], [1.24, 0.028, 0.028], "iron", #{ bevel: 0.004 }); }
    for i in 0..13 { o.box([0.34 + i * 0.1, 3.77, 0.60], [0.013, 0.42, 0.013], "iron", #{}); }
    for s in [-1, 1] { o.box([0.94 + s * 0.61, 3.98, 0.45], [0.026, 0.026, 0.32], "iron", #{}); o.box([0.94 + s * 0.61, 3.56, 0.45], [0.03, 0.04, 0.34], "iron", #{}); o.tube([[0.94 + s * 0.61, 3.36, 0.30], [0.94 + s * 0.61, 3.55, 0.56]], 0.012, "iron", #{}); }
    for i in 0..5 { o.box([0.94, 3.585, 0.36 + i * 0.055], [1.20, 0.016, 0.035], "beam", #{ bevel: 0.003 }); }
    for p in [[0.52, 0.46, 0.30], [0.80, 0.49, 0.20], [1.36, 0.47, 0.36]] { plant(o, vec3(p[0], 3.593, p[1]), 0.6, p[2], 16); }
}
fn plant(o, at, k, height, n) {
    o.lathe([[0, 0], [0.085 * k, 0], [0.115 * k, 0.19 * k], [0.130 * k, 0.20 * k], [0.130 * k, 0.225 * k], [0.110 * k, 0.225 * k], [0.10 * k, 0.17 * k], [0, 0.17 * k]], "vinyl", #{ segs: 24, at: at });
    for i in 0..n { let a = i * 2.4; let e = random(0.5, 2.4); let q = random(0.6, 1.0); o.feather(at + vec3(cos(a) * 0.03 * k, 0.17 * k, sin(a) * 0.03 * k), [cos(a), e, sin(a)], [0.0 - cos(a) * e, 1.0, 0.0 - sin(a) * e], height * q, 0.055 * (0.5 + k), "leaf", #{ droop: random(0.15, 0.4), steps: 7, color: shade([1, 1, 1], random(0.6, 1.0)) }); }
}

// ---------------------------------------------------------------- roof and awning

fn roof() {
    let o = object("roof");
    tiled_slope(o, -2.58, 1.98, [5.74, -0.72], [4.93, 0.74], 7);
    tiled_slope(o, -2.58, 1.98, [5.74, -0.78], [4.93, -2.20], 7);
    // Ridge: three courses of flat tiles and a round cap, closed by ornaments.
    for i in 0..3 { for k in 0..16 { o.box([-2.45 + k * 0.287, 5.775 + i * 0.035, -0.75], [0.280, 0.026, 0.30 - i * 0.045], "kawara", #{ bevel: 0.006 }); } }
    for k in 0..16 { let x = -2.45 + k * 0.287; o.lathe([[0, -0.145], [0.078, -0.145], [0.078, 0.11], [0.088, 0.112], [0.088, 0.145], [0, 0.145]], "kawara", #{ segs: 20, at: [x, 5.895, -0.75], rot: [0, 0, 90] }); }
    for s in [-1, 1] { let x = -0.3 + s * 2.31; o.plate(arc(0, 0.06, 0.17, 0.20, -25, 205, 22) + [[-0.22, -0.13], [0.22, -0.13]], 0.05, "kawara", #{ at: [x, 5.86, -0.75], rot: [0, 90, 0], bevel: 0.010 }); o.lathe(disc(0.085, 0.03), "kawara", #{ segs: 24, at: [x + s * 0.025, 5.93, -0.75], rot: [0, 0, -s * 90] }); }
    // Barge boards, rafters and gutter.
    for s in [-1, 1] { for f in [[0.74, 4.93], [-2.20, 4.93]] { let a = vec3(0, 5.70, -0.75); let b = vec3(0, f[1] - 0.045, f[0]); let m = (a + b) * 0.5; o.box([-0.3 + s * 2.25, m.y, m.z], [0.035, 0.13, length(b - a)], "beam", #{ rot: facing(cross(b - a, vec3(if f[0] > 0 { 1 } else { -1 }, 0, 0)), b - a), bevel: 0.006 }); } }
    for i in 0..15 { o.box([-2.40 + i * 0.30, 4.955, 0.42], [0.055, 0.07, 0.62], "timber", #{ rot: [29, 0, 0], bevel: 0.006 }); }
    let half_round = |x| arc(0, 0, 0.055, 0.055, 180, 360, 10).map(|p| vec3(x, 4.90 + p[1], 0.80 + p[0]));
    o.sheet([half_round.call(-2.60), half_round.call(2.0)], 0.004, "galv", #{ along: [0, -1, 0] });
    for i in 0..6 { o.sweep(arc(0, 0, 0.060, 0.060, 170, 370, 10).map(|p| vec3(-2.4 + i * 0.85, 4.90 + p[1], 0.80 + p[0])), [0.010, 0.002], "iron", #{ front: [0, 1, 0] }); }
    pipe(o, [[1.88, 4.86, 0.80], [1.88, 4.72, 0.78], [1.78, 4.58, 0.36], [1.78, 0.30, 0.36], [1.80, 0.20, 0.44]], 0.032, "galv");
    for y in [4.2, 3.1, 1.9, 0.8] { o.lathe([[0.036, -0.014], [0.040, -0.014], [0.040, 0.014], [0.036, 0.014]], "iron", #{ segs: 18, at: [1.78, y, 0.36] }); o.box([1.74, y, 0.345], [0.05, 0.02, 0.02], "iron", #{}); }
    // Awning over the counter on timber brackets.
    tiled_slope(o, -2.50, 1.90, [3.32, 0.32], [2.84, 1.24], 4);
    o.box([-0.3, 3.36, 0.335], [4.42, 0.05, 0.09], "galv", #{ bevel: 0.008, rot: [25, 0, 0] });
    o.box([-0.3, 2.735, 1.13], [4.34, 0.10, 0.08], "beam", #{ bevel: 0.010 });
    for i in 0..15 { o.box([-2.40 + i * 0.30, 2.96, 0.80], [0.05, 0.065, 0.96], "timber", #{ rot: [27.5, 0, 0], bevel: 0.006 }); }
    for x in [-2.22, -1.07, 1.55] { o.box([x, 2.735, 0.74], [0.09, 0.09, 0.80], "beam", #{ bevel: 0.008 }); let a = vec3(x, 2.18, 0.44); let b = vec3(x, 2.70, 1.00); let m = (a + b) * 0.5; o.box(m, [0.07, 0.07, length(b - a)], "timber", #{ rot: facing(cross(b - a, vec3(1, 0, 0)), b - a), bevel: 0.008 }); }
    // Water tank, antenna and vent cowl.
    o.box([-1.30, 5.42, -1.40], [0.9, 0.05, 0.7], "iron", #{}); for s in [-1, 1] { for q in [-1, 1] { o.box([-1.3 + s * 0.40, 5.40, -1.40 + q * 0.30], [0.045, 0.62, 0.045], "iron", #{}); } }
    let tank = [[0, 0], [0.34, 0], [0.35, 0.02]]; for i in 0..5 { let y = 0.05 + i * 0.15; tank.push([0.35, y]); tank.push([0.365, y + 0.02]); tank.push([0.365, y + 0.05]); tank.push([0.35, y + 0.07]); } tank += [[0.35, 0.80], [0.30, 0.88], [0.12, 0.94], [0.12, 0.97], [0, 0.97]];
    o.lathe(tank, "galv", #{ segs: 48, at: [-1.30, 5.73, -1.40] });
    pipe(o, [[-0.95, 5.85, -1.40], [-0.80, 5.85, -1.40], [-0.80, 5.20, -1.40]], 0.022, "galv");
    o.tube([[0.35, 5.3, -1.1], [0.35, 6.55, -1.1]], 0.016, "galv", #{ segs: 10 });
    o.tube([[-0.15, 6.45, -1.1], [0.85, 6.45, -1.1]], 0.009, "galv", #{});
    for i in 0..9 { let w = 0.14 + i * 0.016; o.tube([[-0.12 + i * 0.115, 6.45, -1.1 - w], [-0.12 + i * 0.115, 6.45, -1.1 + w]], 0.005, "galv", #{ segs: 6 }); }
    for q in [[1.4, -1.9], [-0.6, -1.9], [0.35, 0.1]] { o.tube([[0.35, 6.10, -1.1], [q[0], if q[1] > 0 { 5.35 } else { 5.12 }, q[1]]], 0.003, "iron", #{ segs: 5 }); }
    o.finish(#{ ao: 0, sharp_angle: 42 }); o.place([0, 0.5, 0]); o
}

// ---------------------------------------------------------------- inside

fn bowl(o, at, mat, turn) {
    let r = rot(0, turn, 0);
    o.lathe([[0, 0.012], [0.040, 0.012], [0.040, 0], [0.050, 0], [0.052, 0.014], [0.085, 0.034], [0.108, 0.075], [0.112, 0.088], [0.108, 0.089], [0.100, 0.072], [0, 0.070]], mat, #{ segs: 40, at: at });
    o.lathe([[0, 0.074], [0.102, 0.074]], "broth", #{ segs: 32, at: at });
    for i in 0..9 { let a = random(0, 6.28); let pts = []; for k in 0..9 { let t = k / 8.0 - 0.5; pts.push(at + r * vec3(cos(a) * t * 0.13 + sin(a) * 0.014 * sin(t * 9 + i) + (i - 4) * 0.006, 0.076 + 0.007 * cos(t * 7 + i), sin(a) * t * 0.13 + cos(a) * 0.014 * sin(t * 9 + i) - 0.012)); } o.tube(pts, 0.0026, "noodle", #{ segs: 6 }); }
    for i in 0..2 { o.lathe(disc(0.030, 0.007), "meat", #{ segs: 20, at: at + r * vec3(0.048, 0.080 + i * 0.006, 0.030 - i * 0.030), rot: r * rot(12, 0, -14) }); }
    for i in 0..2 { let q = at + r * vec3(-0.030 + i * 0.045, 0.082, 0.058 - i * 0.012); o.mesh(sphere(1.0).scale(0.022, 0.010, 0.017), "porcelain", #{ at: q }); o.mesh(sphere(1.0).scale(0.012, 0.006, 0.010), "yolk", #{ at: q + vec3(0, 0.0065, 0) }); }
    o.box(at + r * vec3(-0.062, 0.098, -0.035), [0.055, 0.075, 0.0015], "ink", #{ rot: r * rot(-14, 35, 6) });
    for i in 0..22 { o.lathe([[0.0045, 0], [0.0045, 0.004], [0.002, 0.004]], "green", #{ segs: 7, at: at + r * vec3(random(-0.045, 0.03), 0.085, random(-0.05, 0.03)), rot: [random(-40, 40), 0, random(-40, 40)] }); }
}
fn bottle(o, at, mat, k, label) {
    o.lathe([[0, 0], [0.034, 0], [0.037, 0.006], [0.037, 0.15], [0.030, 0.185], [0.014, 0.215], [0.013, 0.262], [0.016, 0.264], [0.016, 0.278], [0, 0.278]].map(|p| [p[0] * k, p[1] * k]), mat, #{ segs: 24, at: at });
    if label { o.lathe([[0.0376 * k, 0.045 * k], [0.0376 * k, 0.12 * k]], "paper", #{ segs: 24, at: at }); }
}
fn pot(o, at, r, h) {
    o.lathe([[0, 0], [r - 0.008, 0], [r, 0.010], [r, h - 0.01], [r + 0.012, h - 0.006], [r + 0.012, h + 0.002], [r - 0.006, h + 0.002], [r - 0.010, h - 0.06], [0, h - 0.06]], "inox", #{ segs: 48, at: at });
    for s in [-1, 1] { o.tube(bend([at + vec3(s * r, h * 0.78, -0.05), at + vec3(s * (r + 0.045), h * 0.78, -0.05), at + vec3(s * (r + 0.045), h * 0.78, 0.05), at + vec3(s * r, h * 0.78, 0.05)], 0.02), 0.007, "inox", #{ segs: 8 }); }
}
fn pendant(o, at, wire) {
    o.lathe([[0.020, 0.115], [0.024, 0.075], [0.055, 0.060], [0.135, 0.004], [0.140, 0], [0.133, 0.000], [0.052, 0.052], [0, 0.060]], "enamel", #{ segs: 40, at: at });
    o.mesh(sphere(1.0).scale(0.030, 0.036, 0.030), "bulb", #{ at: at + vec3(0, 0.012, 0) });
    o.tube([at + vec3(0, 0.11, 0), at + vec3(0, wire, 0)], 0.004, "rubber", #{ segs: 6 });
}

fn interior() {
    let o = object("interior"); let g = global::WALK;
    o.box([-0.3, g + 0.02, -0.75], [3.8, 0.06, 2.1], "timber", #{});
    // Back and side walls: tiles below, smoky plaster above; ceiling with hidden light panels.
    o.box([-0.3, 1.25, -1.765], [3.8, 2.2, 0.03], "tiles", #{}); o.box([-0.3, 2.62, -1.765], [3.8, 0.55, 0.03], "plaster", #{});
    o.box([1.545, 1.55, -0.70], [0.02, 2.75, 2.1], "tiles", #{}); o.box([-1.07, 1.55, -0.95], [0.05, 2.75, 1.6], "plaster", #{});
    o.box([-0.3, 2.90, -0.75], [3.9, 0.04, 2.2], "beam", #{});
    for x in [-0.45, 0.85] { o.box([x, 2.80, -0.42], [0.95, 0.05, 1.05], "inox", #{ bevel: 0.006 }); o.box([x, 2.772, -0.42], [0.88, 0.006, 0.98], "panel", #{}); }
    // Range with stock pots under a steel hood.
    o.box([0.25, 0.66, -1.42], [2.35, 0.92, 0.62], "inox", #{ bevel: 0.008 }); o.box([0.25, 1.135, -1.42], [2.40, 0.03, 0.66], "iron", #{ bevel: 0.006 });
    for q in [[-0.55, 0.215, 0.44], [0.02, 0.215, 0.44], [0.55, 0.16, 0.24]] { pot(o, vec3(q[0], 1.15, -1.38), q[1], q[2]); }
    o.lathe([[0, 0.0], [0.20, 0.0], [0.21, 0.012], [0.05, 0.05], [0.02, 0.055], [0.02, 0.07], [0.03, 0.09], [0, 0.092]], "inox", #{ segs: 40, at: [0.02, 1.59, -1.38] });
    for q in [[-0.60, 14, 0.52], [-0.48, -10, 0.56], [0.58, 16, 0.40]] { let r = rot(6, 0, q[1]); o.tube([vec3(q[0], 1.36, -1.38), vec3(q[0], 1.36, -1.38) + r * vec3(0, q[2], 0)], 0.007, "inox", #{ segs: 8 }); }
    // Noodle strainers on the rim of the second range.
    for i in 0..3 { let c = vec3(0.98 + i * 0.15, 1.17, -1.36); o.lathe([[0.050, 0.0], [0.060, 0.13], [0.064, 0.135], [0.056, 0.13], [0.046, 0.004], [0, 0.0]], "inox", #{ segs: 24, at: c }); o.tube([c + vec3(0, 0.13, 0.06), c + vec3(0, 0.20, 0.26)], 0.008, "timber", #{}); }
    let hood = [[-1.0, 0], [1.42, 0], [1.42, 0.09], [1.10, 0.40], [-0.70, 0.40], [-1.0, 0.09]];
    o.plate(hood, 0.62, "inox", #{ at: [0.05, 2.08, -1.42], bevel: 0.008 });
    o.box([0.26, 2.072, -1.44], [2.1, 0.012, 0.46], "panel", #{}); // work light of the hood, out of sight from the street
    for i in 0..9 { let x = -0.85 + i * 0.24; o.tube([[x, 2.06, -1.10], [x, 2.02, -1.10], [x, 2.00, -1.085]], 0.004, "inox", #{ segs: 6 }); if i % 3 != 1 { o.tube([[x, 2.00, -1.09], [x, 1.76, -1.09]], 0.005, "inox", #{ segs: 6 }); if i % 2 == 0 { o.mesh(sphere(1.0).scale(0.042, 0.024, 0.042), "inox", #{ at: [x, 1.74, -1.09] }); } else { o.box([x, 1.70, -1.09], [0.07, 0.11, 0.003], "inox", #{ bevel: 0.001 }); } } }
    // Shelves on the tiled wall: bowls in stacks, bottles, tins.
    for y in [1.62, 1.93] { o.box([-0.65, y, -1.64], [0.75, 0.028, 0.23], "counter", #{ bevel: 0.004 }); }
    for i in 0..3 { for k in 0..5 { o.lathe([[0.03, 0], [0.075, 0.03], [0.090, 0.058], [0.084, 0.058], [0.068, 0.032], [0, 0.02]], if i == 1 { "lacquer" } else { "porcelain" }, #{ segs: 32, at: [-0.90 + i * 0.22, 1.635 + k * 0.020, -1.63] }); } }
    for i in 0..6 { bottle(o, vec3(-0.95 + i * 0.115, 1.945, -1.62), ["glass", "brown", "glass", "brown", "brown", "glass"][i], random(0.8, 0.95), i % 2 == 0); }
    // Menu: strips of paper pasted on the header, prices below.
    let menu = ["ラ|メン五百円", "中丼千円", "玉子百円", "ビ|ル五百円", "大ラ|メン千円", "日本ラ|メン"];
    for i in 0..6 { let x = 1.38 - i * 0.135; let tilt = random(-1.5, 1.5); o.box([x, 2.02, -1.090], [0.105, 0.62, 0.0012], "paper", #{ rot: [0, 0, tilt], color: shade([1, 0.96, 0.86], random(0.75, 1.0)) }); column(o, menu[i], [x, 2.315, -1.0880], 0.068, 0.009, if i % 3 == 1 { "lacquer" } else { "ink" }); }
    o.box([1.04, 2.02, -1.10], [0.92, 0.70, 0.014], "beam", #{ bevel: 0.004 });
    // Counter: thick slab, raised pass, condiments and bowls.
    o.box([0.22, 0.62, 0.36], [2.46, 0.96, 0.08], "timber", #{});
    for i in 0..17 { o.box([-0.93 + i * 0.1438, 0.60, 0.410], [0.136, 0.90, 0.028], "timber", #{ bevel: 0.006, jitter: 0.001 }); }
    o.box([0.22, g + 0.05, 0.43], [2.46, 0.10, 0.06], "inox", #{ bevel: 0.006 });
    o.box([0.22, 1.105, 0.62], [2.62, 0.055, 0.52], "counter", #{ bevel: 0.010 });
    for x in [-0.85, 0.22, 1.30] { o.box([x, 1.0, 0.58], [0.05, 0.05, 0.34], "beam", #{ bevel: 0.006 }); let a = vec3(x, 0.74, 0.44); let b = vec3(x, 0.98, 0.72); o.box((a + b) * 0.5, [0.04, 0.04, length(b - a)], "timber", #{ rot: facing(cross(b - a, vec3(1, 0, 0)), b - a) }); }
    o.box([0.22, 1.19, 0.30], [2.46, 0.14, 0.05], "beam", #{ bevel: 0.006 }); o.box([0.22, 1.275, 0.27], [2.46, 0.035, 0.24], "counter", #{ bevel: 0.008 });
    for q in [[-0.60, 0.70, "lacquer", 20], [0.28, 0.72, "porcelain", 140], [0.98, 0.69, "lacquer", 250]] { let at = vec3(q[0], 1.1325, q[1]); bowl(o, at, q[2], q[3]);
        for k in 0..2 { o.tube([at + vec3(0.135 + k * 0.012, 0.012, -0.10), at + vec3(0.150 + k * 0.010, 0.007, 0.11)], [0.0035, 0.0022], "timber", #{ segs: 8 }); } o.box(at + vec3(0.150, 0.004, -0.06), [0.05, 0.008, 0.016], "porcelain", #{ bevel: 0.003 }); }
    for q in [[-0.18, 0.47], [0.62, 0.47]] {
        bottle(o, vec3(q[0], 1.1325, q[1]), "brown", 0.55, true); bottle(o, vec3(q[0] + 0.065, 1.1325, q[1] + 0.01), "glass", 0.5, false);
        o.lathe([[0, 0], [0.030, 0], [0.034, 0.09], [0.030, 0.09], [0.028, 0.02], [0, 0.02]], "lacquer", #{ segs: 24, at: [q[0] + 0.145, 1.1325, q[1]] });
        for k in 0..9 { let a = k * 0.7; o.tube([[q[0] + 0.145, 1.15, q[1]], [q[0] + 0.145 + cos(a) * 0.026, 1.33, q[1] + sin(a) * 0.026]], 0.0028, "noodle", #{ segs: 6 }); }
        o.box([q[0] - 0.09, 1.18, q[1]], [0.085, 0.09, 0.07], "inox", #{ bevel: 0.006 }); o.box([q[0] - 0.09, 1.226, q[1]], [0.05, 0.014, 0.03], "cream", #{ jitter: 0.004 });
    }
    for i in 0..4 { for k in 0..(3 + i % 2) { o.lathe([[0.03, 0], [0.070, 0.028], [0.085, 0.052], [0.080, 0.052], [0.064, 0.030], [0, 0.02]], if i % 2 == 0 { "porcelain" } else { "lacquer" }, #{ segs: 32, at: [0.42 + i * 0.20, 1.293 + k * 0.018, 0.25] }); } }
    for i in 0..4 { bottle(o, vec3(-0.92 + i * 0.09, 1.293, 0.25), if i % 2 == 0 { "glass" } else { "brown" }, 0.85, i != 2); }
    // Strip light below the pass: it faces the range, so the street only sees what it lights.
    o.box([0.22, 1.19, 0.262], [2.3, 0.10, 0.012], "panel", #{});
    // Lamps over the counter.
    for x in [-0.62, 0.22, 1.06] { pendant(o, vec3(x, 2.02, 0.12), 0.86); }
    o.finish(#{ ao: 0, sharp_angle: 40 }); o.place([0, 0.5, 0]); o
}

// ---------------------------------------------------------------- shop front

fn lantern(o, at, k, text) {
    // Paper over bamboo hoops: bright around the bulb, darker at the hoops and at both ends.
    let n = 66; let prof = []; let tone = [];
    for i in 0..=n { let t = i * 1.0 / n; let a = t * PI(); let rib = abs(sin(t * PI() * 11)) ** 0.6; prof.push([k * (0.055 + 0.085 * sin(a) ** 0.62 - 0.0045 * (1 - rib)), k * (t - 0.5) * 0.40]);
        let b = (0.16 + 0.84 * sin(a) ** 1.6) * (0.55 + 0.45 * rib); tone.push([0.93 * b, 0.33 * b * b, 0.11 * b * b]); }
    o.lathe(prof, "lantern", #{ segs: 48, at: at, colors: tone });
    for s in [-1, 1] { o.lathe([[0, -0.018], [0.060, -0.018], [0.064, -0.012], [0.064, 0.012], [0.060, 0.018], [0, 0.018]].map(|p| [p[0] * k, p[1] * k]), "rubber", #{ segs: 32, at: at + vec3(0, s * 0.207 * k, 0) }); }
    let i = 0; let size = 0.30 / text.len() * k;
    for c in text { let y = (0.15 - (i + 0.5) * 0.30 / text.len()) * k; let mid = at; brush(o, c.to_string(), |a, b| { let h = (y + b * size) / (0.40 * k) + 0.5; let q = k * (0.0565 + 0.085 * sin(h * PI()) ** 0.62); let turn = a * size / q; mid + vec3(sin(turn) * q, y + b * size, cos(turn) * q) }, [0, 0, 1], 0.017 * k, "ink"); i += 1; }
    o.tube([at + vec3(0, 0.22 * k, 0), at + vec3(0, 0.30 * k, 0)], 0.004, "iron", #{ segs: 6 });
    for q in 0..7 { let a = q * 0.9; o.tube([at + vec3(cos(a) * 0.008, -0.22 * k, sin(a) * 0.008), at + vec3(cos(a) * 0.014, -0.34 * k, sin(a) * 0.014)], 0.0035, "lacquer", #{ segs: 5 }); }
}

fn shop_front() {
    let o = object("front"); let g = global::WALK;
    // Posts, lintel and the frame of the opening.
    for x in [-2.23, -1.07, 1.49] { o.box([x, 1.50, 0.40], [0.13, 2.72, 0.13], "timber", #{ bevel: 0.012, jitter: 0.002 }); }
    o.box([-0.37, 2.63, 0.40], [3.85, 0.16, 0.14], "beam", #{ bevel: 0.012, jitter: 0.002 }); o.box([-0.37, 2.82, 0.36], [3.85, 0.24, 0.05], "beam", #{});
    // Sliding door: lattice over lit paper, with a gap at the bottom rail.
    let c = vec3(-1.65, 1.36, 0.36); let rows = []; let tone = [];
    for j in 0..=12 { let r = []; for i in 0..=10 { let x = (i / 10.0 - 0.5) * 1.02; let y = j / 12.0 * 1.55 - 0.42; r.push(c + vec3(x, y, 0)); let k = (0.20 + 0.70 * j / 12.0) * (0.75 + 0.25 * cos(x * 3 - 0.5)); tone.push([1.0 * k, 0.66 * k, 0.33 * k]); } rows.push(r); }
    o.grid(rows, "shoji", #{ along: [0, 0, 1], colors: tone });
    for d in [[-1.92, 0.385], [-1.38, 0.415]] {
        for s in [-1, 1] { o.box([d[0] + s * 0.245, 1.32, d[1]], [0.05, 2.32, 0.030], "timber", #{ bevel: 0.005 }); }
        for y in [0.19, 0.92, 2.45] { o.box([d[0], y, d[1]], [0.46, 0.08, 0.028], "beam", #{ bevel: 0.005 }); }
        o.box([d[0], 0.56, d[1] - 0.004], [0.46, 0.66, 0.012], "timber", #{});
        for i in 0..7 { o.box([d[0] - 0.18 + i * 0.06, 1.68, d[1] + 0.002], [0.011, 1.50, 0.014], "timber", #{}); }
        for y in [1.30, 1.68, 2.06] { o.box([d[0], y, d[1] - 0.004], [0.46, 0.011, 0.012], "beam", #{}); }
    }
    o.box([-1.17, 1.22, 0.434], [0.030, 0.16, 0.012], "iron", #{ bevel: 0.004 }); o.box([-1.65, g + 0.012, 0.41], [1.06, 0.03, 0.12], "galv", #{ bevel: 0.004 });
    // Noren on a bamboo rod: four split panels, one sign on each.
    o.tube([[-1.04, 2.50, 0.53], [1.46, 2.50, 0.53]], 0.014, "timber", #{ segs: 12 });
    for x in [-1.0, 0.22, 1.42] { o.box([x, 2.51, 0.49], [0.02, 0.05, 0.09], "iron", #{ bevel: 0.003 }); }
    let text = ["ラ", "|", "メ", "ン"];
    for i in 0..4 {
        let x0 = -0.96 + i * 0.602; let w = 0.590; let phase = i * 1.7; let swing = random(-0.03, 0.05);
        let on = |u, v| vec3(x0 + u * w + 0.012 * v * sin(u * 5 + phase), 2.512 - v * 0.44 - 0.012 * v * sin(u * PI()), 0.535 + swing * v * v + 0.026 * (0.25 + v) * sin(u * 13.0 + phase + v * 0.8) + 0.010 * v * sin(u * 27.0 + phase * 2));
        let cloth = []; for j in 0..=14 { let r = []; for k in 0..=36 { r.push(on.call(k / 36.0, j / 14.0)); } cloth.push(r); }
        o.sheet(cloth, 0.003, "noren", #{ along: [0, 0, 1] });
        for k in 0..3 { o.lathe([[0.017, -0.022], [0.020, -0.022], [0.020, 0.022], [0.017, 0.022]], "noren", #{ segs: 14, at: [x0 + 0.09 + k * 0.205, 2.50, 0.53], rot: [0, 0, 90] }); }
        brush(o, text[i], |a, b| on.call(0.5 + a * 0.50, 0.52 - b * 0.66) + vec3(0, 0, 0.0035), [0, 0, 1], 0.036, "cream");
    }
    // Light tray under the rafters, hidden by the eave: it washes the counter, the stools and the wet pavement.
    o.box([0.24, 2.775, 0.80], [2.50, 0.03, 0.56], "galv", #{ bevel: 0.006 }); o.box([0.24, 2.755, 0.80], [2.42, 0.012, 0.48], "panel", #{});
    // Lanterns under the eave.
    lantern(o, vec3(-2.28, 2.28, 1.13), 1.28, "ラ|メン"); lantern(o, vec3(1.68, 2.28, 1.13), 1.28, "ラ|メン");
    for x in [-0.72, 0.22, 1.02] { o.tube([[x, 2.69, 1.13], [x, 2.60, 1.13]], 0.004, "iron", #{ segs: 6 }); }
    lantern(o, vec3(-1.07, 2.40, 1.13), 0.85, "大"); 
    // Menu board by the door, stickers and a small light over it.
    upstairs(o);
    o.finish(#{ ao: 0, sharp_angle: 40 }); o.place([0, 0.5, 0]); o
}

// ---------------------------------------------------------------- signs

fn signs() {
    let o = object("signs");
    // Main sign: folded sheet-metal tray on iron arms, tubes in front, feed cables behind.
    let c = vec3(-0.82, 4.02, 0.52); let w = 2.10; let h = 0.72;
    o.box(c, [w, h, 0.05], "board", #{ bevel: 0.006 });
    for s in [-1, 1] { o.box(c + vec3(0, s * h / 2, 0.02), [w + 0.05, 0.035, 0.11], "iron", #{ bevel: 0.006 }); o.box(c + vec3(s * w / 2, 0, 0.02), [0.035, h + 0.05, 0.11], "iron", #{ bevel: 0.006 });
        for q in [-1, 1] { o.box(c + vec3(s * 0.8, q * 0.24, -0.13), [0.035, 0.035, 0.24], "iron", #{}); bolt(o, c + vec3(s * 1.00, q * 0.31, 0.025), [90, 0, 0], 0.012, "galv"); } }
    word(o, "RAMEN", [c.x, c.y - 0.205, c.z + 0.085], 0.41, 0.0095, "red");
    neon(o, [[[-0.97, -0.285], [0.97, -0.285], [0.97, 0.285], [-0.97, 0.285], [-0.97, -0.285]]], [c.x, c.y, c.z + 0.075], 1.0, 0.006, "tube_white");
    o.box(c + vec3(0.55, 0.45, -0.02), [0.30, 0.13, 0.14], "galv", #{ bevel: 0.008 }); // transformer
    for i in 0..5 { let x = -0.8 + i * 0.36; pipe(o, [c + vec3(x, 0.0, -0.04), c + vec3(x, 0.40, -0.06), c + vec3(0.42, 0.42 + i * 0.012, -0.05)], 0.005, "rubber"); }
    pipe(o, [c + vec3(0.68, 0.45, -0.02), c + vec3(0.92, 0.45, -0.05), c + vec3(1.02, 0.60, -0.20), c + vec3(1.02, 0.92, -0.21)], 0.011, "galv");
    o.box(c + vec3(0, -0.30, -0.032), [w - 0.10, 0.030, 0.008], "spill", #{});
    // Blade sign on the corner: katakana in cyan.
    let b = vec3(2.10, 3.62, 0.36);
    o.box(b, [0.46, 1.92, 0.10], "board", #{ bevel: 0.008 });
    for s in [-1, 1] { o.box(b + vec3(s * 0.225, 0, 0), [0.03, 1.97, 0.17], "iron", #{ bevel: 0.006 }); o.box(b + vec3(0, s * 0.965, 0), [0.48, 0.03, 0.17], "iron", #{ bevel: 0.006 }); o.box([1.80, b.y + s * 0.62, 0.27], [0.30, 0.045, 0.045], "iron", #{ bevel: 0.004 }); o.box([1.725, b.y + s * 0.62, 0.24], [0.02, 0.16, 0.16], "iron", #{ bevel: 0.004 }); }
    o.box(b + vec3(-0.236, 0, -0.03), [0.006, 1.80, 0.03], "cyan", #{});
    let kana = ["ラ", "|", "メ", "ン"];
    for i in 0..4 { neon(o, global::INK[kana[i]], [b.x, b.y + 0.69 - i * 0.46, b.z + 0.095], 0.34, 0.0095, "cyan"); }
    pipe(o, [b + vec3(-0.1, 0.96, 0), b + vec3(-0.1, 1.08, 0), [1.74, 4.72, 0.28]], 0.009, "rubber");
    o.finish(#{ ao: 0, sharp_angle: 40 }); o.place([0, 0.5, 0]); o
}

// ---------------------------------------------------------------- right side: machines and pipes

// Outdoor unit of an air conditioner, back at z = 0, front to +Z.
fn condenser() {
    let o = object("ac");
    o.box([0, 0.29, 0.16], [0.80, 0.56, 0.28], "casing", #{ bevel: 0.018 });
    o.lathe([[0.232, 0], [0.232, 0.018], [0.222, 0.022], [0.215, 0.004], [0, 0.004]], "casing", #{ segs: 56, at: [-0.10, 0.29, 0.298], rot: [90, 0, 0] });
    o.lathe([[0, 0], [0.212, 0]], "ink", #{ segs: 40, at: [-0.10, 0.29, 0.3035], rot: [90, 0, 0] });
    for k in 0..4 { let a = k * 90 + 20; o.box(vec3(-0.10, 0.29, 0.309) + rot(0, 0, a) * vec3(0.11, 0, 0), [0.17, 0.085, 0.004], "board", #{ rot: rot(0, 0, a) * rot(18, 0, 0), bevel: 0.001 }); }
    for k in 1..9 { o.tube(arc(-0.10, 0.29, k * 0.026, k * 0.026, 0, 360, 36).map(|p| vec3(p[0], p[1], 0.320)), 0.0022, "iron", #{ segs: 5 }); }
    for k in 0..6 { let r = rot(0, 0, k * 60 + 15); o.tube([vec3(-0.10, 0.29, 0.318) + r * vec3(0.02, 0, 0), vec3(-0.10, 0.29, 0.318) + r * vec3(0.225, 0, 0)], 0.0035, "iron", #{ segs: 6 }); }
    o.lathe(disc(0.03, 0.012), "casing", #{ segs: 20, at: [-0.10, 0.29, 0.318], rot: [90, 0, 0] });
    for i in 0..7 { o.box([0.27, 0.40 + i * 0.022, 0.302], [0.17, 0.008, 0.006], "ink", #{}); }
    o.box([0.27, 0.14, 0.303], [0.15, 0.09, 0.002], "cream", #{}); for i in 0..4 { o.box([0.27, 0.165 - i * 0.016, 0.3045], [0.12 - i % 2 * 0.03, 0.004, 0.001], "ink", #{}); }
    o.box([0.415, 0.16, 0.16], [0.03, 0.16, 0.12], "casing", #{ bevel: 0.008 });
    for s in [-1, 1] { o.box([s * 0.28, -0.012, 0.13], [0.045, 0.024, 0.40], "rust", #{ bevel: 0.004 }); o.box([s * 0.28, -0.11, -0.055], [0.045, 0.24, 0.02], "rust", #{ bevel: 0.003 }); o.tube([[s * 0.28, -0.20, -0.05], [s * 0.28, -0.02, 0.24]], 0.010, "rust", #{ segs: 8 }); }
    o
}
fn vending() {
    let o = object("machine"); let w = 0.96; let h = 1.83; let d = 0.66;
    o.box([0, 0.05, -0.02], [w - 0.06, 0.10, d - 0.08], "board", #{ bevel: 0.008 });
    // Body as a frame, so the display is a real recess.
    o.box([0, 0.10 + h / 2, -0.07], [w, h, d - 0.14], "redpaint", #{ bevel: 0.016 });
    for s in [-1, 1] { o.box([s * (w / 2 - 0.035), 0.10 + h / 2, d / 2 - 0.07], [0.07, h, 0.14], "redpaint", #{ bevel: 0.014 }); }
    o.box([0, 0.47, d / 2 - 0.07], [w - 0.14, 0.72, 0.136], "redpaint", #{ bevel: 0.008 }); o.box([0, h + 0.01, d / 2 - 0.07], [w - 0.14, 0.17, 0.136], "redpaint", #{ bevel: 0.008 });
    o.box([0, 1.375, 0.195], [w - 0.15, 1.06, 0.004], "display", #{});
    let tint = [[0.55, 0.05, 0.05], [0.08, 0.16, 0.38], [0.12, 0.30, 0.14], [0.70, 0.48, 0.10], [0.20, 0.10, 0.06], [0.75, 0.75, 0.72]];
    for r in 0..4 {
        let y = 0.90 + r * 0.262;
        o.box([0, y - 0.012, 0.245], [w - 0.15, 0.018, 0.10], "inox", #{}); o.box([0, y - 0.030, 0.297], [w - 0.15, 0.048, 0.006], "cream", #{});
        for i in 0..9 {
            let x = -0.365 + i * 0.0912; let q = if r % 2 == 1 { 1.38 } else { 1.0 };
            o.lathe([[0, 0], [0.026, 0], [0.031, 0.006], [0.031, 0.108 * q], [0.026, 0.118 * q], [0.027, 0.121 * q], [0, 0.119 * q]], "can", #{ segs: 22, at: [x, y - 0.002, 0.245], color: tint[(i / 2 + r * 2) % 6] });
            o.lathe([[0.0314, 0.030], [0.0314, 0.075]], "can", #{ segs: 22, at: [x, y, 0.245], color: tint[(i / 2 + r * 2 + 2) % 6] });
            o.box([x, y - 0.024, 0.301], [0.045, 0.014, 0.004], if (i + r) % 4 == 0 { "led" } else { "ink" }, #{ bevel: 0.001 }); o.box([x, y - 0.043, 0.301], [0.05, 0.012, 0.003], "paper", #{});
        }
    }
    // Window pane and its trim, coin slot, flap and vents.
    o.box([0, 1.38, 0.316], [w - 0.15, 1.06, 0.006], "pane", #{});
    for s in [-1, 1] { o.box([s * 0.412, 1.38, 0.322], [0.014, 1.09, 0.020], "inox", #{ bevel: 0.003 }); o.box([0, 1.38 + s * 0.538, 0.322], [0.83, 0.014, 0.020], "inox", #{ bevel: 0.003 }); }
    o.box([0.30, 0.68, 0.334], [0.17, 0.21, 0.010], "inox", #{ bevel: 0.004 }); o.box([0.27, 0.73, 0.341], [0.006, 0.05, 0.004], "ink", #{}); o.box([0.335, 0.73, 0.341], [0.05, 0.030, 0.004], "led", #{}); o.lathe(disc(0.016, 0.008), "board", #{ segs: 18, at: [0.335, 0.66, 0.339], rot: [90, 0, 0] });
    o.box([-0.08, 0.30, 0.330], [0.50, 0.20, 0.012], "board", #{ bevel: 0.006 }); o.box([-0.08, 0.31, 0.342], [0.42, 0.13, 0.010], "ink", #{ bevel: 0.004 }); o.box([-0.08, 0.375, 0.350], [0.42, 0.012, 0.014], "inox", #{ bevel: 0.003 });
    for i in 0..30 { o.box([-0.18 + i * 0.012, 0.150, 0.3375], [0.004, 0.05, 0.003], "ink", #{}); }
    column(o, "日本", [-0.30, 0.79, 0.3355], 0.11, 0.013, "cream");
    for q in [[0.14, 0.60, 5], [0.10, 0.70, -4]] { o.box([q[0], q[1], 0.3365], [0.09, 0.065, 0.001], "paper", #{ rot: [0, 0, q[2]], color: [0.8, 0.76, 0.62] }); }
    o
}

// Utility pole of concrete with cross arms, insulators, a transformer and climbing steps.
fn pole(o, x, z) {
    let g = global::WALK;
    o.tube([[x, g - 0.05, z], [x, 6.05, z]], [0.135, 0.095], "concrete", #{ segs: 36 });
    for i in 0..9 { let y = 2.2 + i * 0.42; let s = if i % 2 == 0 { 1 } else { -1 }; o.tube([[x, y, z], [x + s * 0.22, y, z], [x + s * 0.22, y + 0.03, z]], 0.008, "iron", #{ segs: 8 }); }
    for y in [5.45, 5.85] {
        o.box([x, y, z + 0.12], [1.30, 0.07, 0.07], "galv", #{ bevel: 0.006 });
        o.lathe([[0.115, -0.02], [0.122, -0.02], [0.122, 0.02], [0.115, 0.02]], "iron", #{ segs: 28, at: [x, y, z] });
        for q in [-0.56, -0.28, 0.28, 0.56] { o.lathe([[0.012, 0], [0.012, 0.05], [0.034, 0.05], [0.038, 0.062], [0.020, 0.074], [0.036, 0.085], [0.034, 0.10], [0.016, 0.12], [0, 0.122]], "porcelain", #{ segs: 20, at: [x + q, y + 0.03, z + 0.12] }); }
    }
    let t = vec3(x - 0.02, 4.15, z + 0.36);
    o.lathe([[0, 0], [0.17, 0], [0.18, 0.02], [0.18, 0.58], [0.195, 0.59], [0.195, 0.61], [0.15, 0.65], [0, 0.66]], "casing", #{ segs: 40, at: t });
    for i in 0..14 { let a = i * 2 * PI() / 14; o.box(t + vec3(cos(a) * 0.19, 0.29, sin(a) * 0.19), [0.035, 0.42, 0.006], "casing", #{ rot: [0, -degrees(a), 0] }); }
    for y in [4.28, 4.62] { o.box([x, y, z + 0.14], [0.07, 0.05, 0.16], "iron", #{}); }
    for q in [-0.07, 0.07] { o.lathe([[0.02, 0], [0.028, 0.02], [0.018, 0.035], [0.026, 0.05], [0.014, 0.07], [0.010, 0.11], [0, 0.11]], "lacquer", #{ segs: 18, at: t + vec3(q, 0.65, 0) }); }
    wire(o, [x - 0.09, 4.90, z + 0.36], [x - 0.28, 5.58, z + 0.12], 0.05, 0.006); wire(o, [x + 0.05, 4.90, z + 0.36], [x + 0.28, 5.58, z + 0.12], 0.05, 0.006);
    o.tube([[x - 0.15, g, z + 0.05], [x - 0.13, 4.2, z + 0.05]], 0.022, "galv", #{ segs: 14 });
    for y in [0.9, 1.9, 2.9, 3.9] { let r = 0.160 - y * 0.006; o.lathe([[r - 0.004, -0.012], [r, -0.012], [r, 0.012], [r - 0.004, 0.012]], "galv", #{ segs: 28, at: [x - 0.012, y, z + 0.005] }); }
}

fn crate(o, at, turn, full) {
    let r = rot(0, turn, 0); let w = 0.46; let d = 0.35; let h = 0.30;
    for s in [-1, 1] {
        for y in [0.03, 0.155, 0.275] { o.box(at + r * vec3(0, y, s * d / 2), [w, 0.045, 0.014], "crate", #{ rot: r, bevel: 0.004 }); o.box(at + r * vec3(s * w / 2, y, 0), [0.014, 0.045, d], "crate", #{ rot: r, bevel: 0.004 }); }
        for i in 0..5 { o.box(at + r * vec3(-w / 2 + i * w / 4, h / 2, s * d / 2), [0.022, h, 0.018], "crate", #{ rot: r, bevel: 0.004 }); }
        for i in 1..4 { o.box(at + r * vec3(s * w / 2, h / 2, -d / 2 + i * d / 4), [0.018, h, 0.022], "crate", #{ rot: r, bevel: 0.004 }); }
        o.box(at + r * vec3(0, 0.215, s * d / 2), [0.22, 0.075, 0.010], "crate", #{ rot: r });
    }
    o.box(at + vec3(0, 0.012, 0), [w, 0.014, d], "crate", #{ rot: r });
    if full { for i in 0..5 { for j in 0..4 { if (i * 3 + j * 5) % 7 != 0 { bottle(o, at + r * vec3(-0.175 + i * 0.0875, 0.02, -0.125 + j * 0.083), "beer", 1.12, false); } } } }
}

fn side() {
    let o = object("side"); let g = global::WALK; let wall = 1.72;
    o.add(vending(), #{ at: [2.34, g, 0.02] });
    // Condensers on brackets, their insulated lines and drain hoses.
    let ac = condenser();
    for q in [[2.62, -0.66], [3.62, -0.78]] {
        o.add(ac, #{ at: [wall + 0.10, q[0], q[1]], rot: [0, 90, 0] });
        pipe(o, [[wall + 0.26, q[0] + 0.16, q[1] - 0.42], [wall + 0.26, q[0] + 0.10, q[1] - 0.54], [wall + 0.04, q[0] - 0.05, q[1] - 0.58], [wall + 0.04, 2.45, q[1] - 0.58]], 0.022, "cream");
        pipe(o, [[wall + 0.24, q[0] + 0.03, q[1] + 0.1], [wall + 0.10, q[0] - 0.10, q[1] + 0.12], [wall + 0.03, q[0] - 0.30, q[1] + 0.14], [wall + 0.03, 1.4, q[1] + 0.14]], 0.009, "rubber");
    }
    // Kitchen exhaust: square duct with flanges up to a cowl above the roof.
    let dz = -1.62; let dx = 2.10;
    o.box([1.90, 2.18, dz], [0.38, 0.32, 0.32], "galv", #{ bevel: 0.006 }); o.box([dx, 3.95, dz], [0.32, 3.86, 0.32], "galv", #{ bevel: 0.006 });
    for y in [2.35, 3.15, 3.95, 4.75, 5.55] { o.box([dx, y, dz], [0.37, 0.035, 0.37], "galv", #{ bevel: 0.004 }); for s in [-1, 0, 1] { bolt(o, [dx + s * 0.12, y, dz + 0.187], [90, 0, 0], 0.009, "iron"); bolt(o, [dx + 0.187, y, dz + s * 0.12], [0, 0, -90], 0.009, "iron"); } }
    for y in [2.75, 4.35] { for s in [-1, 1] { o.box([1.85, y, dz + s * 0.18], [0.26, 0.035, 0.035], "iron", #{}); } }
    o.lathe([[0.15, 0], [0.158, 0], [0.158, 0.30], [0.15, 0.30]], "galv", #{ segs: 36, at: [dx, 5.86, dz] }); o.lathe([[0, 0.15], [0.25, 0.01], [0.265, 0], [0.26, 0.02], [0, 0.17]], "galv", #{ segs: 40, at: [dx, 6.24, dz] });
    for i in 0..4 { let a = i * PI() / 2; o.box([dx + cos(a) * 0.155, 6.20, dz + sin(a) * 0.155], [0.018, 0.22, 0.018], "galv", #{}); }
    // Meters and conduits.
    for i in 0..2 {
        let z = -1.02 + i * 0.30; o.box([wall + 0.05, 1.72, z], [0.12, 0.34, 0.22], "casing", #{ bevel: 0.014 });
        o.lathe([[0, 0.055], [0.05, 0.048], [0.078, 0.02], [0.082, 0], [0, 0]], "pane", #{ segs: 32, at: [wall + 0.122, 1.78, z], rot: [0, 0, -90] }); o.lathe(disc(0.092, 0.014), "cream", #{ segs: 32, at: [wall + 0.105, 1.78, z], rot: [0, 0, -90] });
        pipe(o, [[wall + 0.04, 1.90, z], [wall + 0.04, 2.30 + i * 0.05, z], [wall + 0.04, 2.35 + i * 0.05, -1.35 + i * 0.03], [wall + 0.04, 4.80, -1.35 + i * 0.03]], 0.014, "galv"); pipe(o, [[wall + 0.04, 1.56, z], [wall + 0.04, g, z]], 0.014, "galv");
    }
    for y in [2.7, 3.4, 4.1, 4.6] { o.box([wall + 0.03, y, -1.335], [0.03, 0.02, 0.10], "iron", #{ bevel: 0.002 }); }
    pipe(o, [[wall + 0.06, g, -0.30], [wall + 0.06, 0.52, -0.30], [wall + 0.06, 0.52, -1.80]], 0.024, "rust"); for z in [-0.6, -1.2, -1.7] { o.lathe([[0.024, -0.012], [0.031, -0.012], [0.031, 0.012], [0.024, 0.012]], "galv", #{ segs: 16, at: [wall + 0.06, 0.52, z], rot: [90, 0, 0] }); }
    // Gas cylinders with collars and hoses.
    for i in 0..2 {
        let c = vec3(1.98 + i * 0.33, g, -0.66 - i * 0.05);
        o.lathe([[0, 0], [0.125, 0], [0.125, 0.04], [0.135, 0.05], [0.150, 0.09], [0.152, 0.12], [0.152, 0.93], [0.135, 1.02], [0.08, 1.09], [0.035, 1.105], [0.035, 1.13], [0, 1.13]], "casing", #{ segs: 40, at: c });
        o.tube(arc(0, 0, 0.085, 0.085, 0, 300, 24).map(|p| c + vec3(p[0], 1.22, p[1])), 0.010, "casing", #{ segs: 8 }); for a in [0, 120, 240] { let q = rot(0, a, 0) * vec3(0.085, 0, 0); o.tube([c + q + vec3(0, 1.06, 0), c + q + vec3(0, 1.22, 0)], 0.008, "casing", #{ segs: 8 }); }
        o.box(c + vec3(0, 1.17, 0), [0.04, 0.09, 0.04], "iron", #{ bevel: 0.006 }); pipe(o, [c + vec3(0.02, 1.18, 0), c + vec3(-0.12, 1.30, 0), [wall + 0.02, 1.40, c.z]], 0.008, "lacquer");
    }
    // Beer crates with bottles, and cartons.
    for q in [[2.80, 0, -0.95, 6], [2.82, 1, -0.93, -5], [2.78, 2, -0.96, 3]] { crate(o, vec3(q[0], g + q[1] * 0.305, q[2]), q[3], q[1] == 2); }
    for q in [[2.66, 0.17, -1.50, 0.34, -12], [2.69, 0.46, -1.52, 0.24, 9]] { let r = rot(0, q[4], 0); let c = vec3(q[0], g + q[1], q[2]); o.box(c, [0.46, q[3], 0.36], "card", #{ rot: r, bevel: 0.006, jitter: 0.004 }); o.box(c + vec3(0, q[3] / 2 + 0.002, 0), [0.47, 0.002, 0.05], "paint", #{ rot: r }); o.box(c + r * vec3(0, q[3] / 2 - 0.05, 0.183), [0.05, 0.10, 0.002], "paint", #{ rot: r }); }
    pole(o, 2.92, -1.98);
    // Service cables: from the pole to a bracket on the gable, then along the wall.
    o.box([1.80, 5.18, 0.02], [0.22, 0.04, 0.04], "iron", #{}); for i in 0..3 { o.lathe([[0.010, 0], [0.026, 0.02], [0.014, 0.035], [0.024, 0.05], [0, 0.06]], "porcelain", #{ segs: 16, at: [1.80 + i * 0.045, 5.20, 0.02] }); }
    let k = 0; for q in [[-0.56, 5.58, 0.12], [-0.28, 5.58, 0.18], [-0.56, 5.98, 0.24]] { wire(o, [2.92 + q[0], q[1], -1.86], [1.80 + k * 0.045, 5.25, 0.02], q[2], 0.007); k += 1; }
    wire(o, [2.92, 3.9, -1.86], [1.74, 4.55, -0.1], 0.22, 0.010); wire(o, [2.92, 3.8, -1.86], [1.74, 4.30, 0.24], 0.30, 0.007);
    pipe(o, [[1.86, 5.22, 0.02], [1.76, 5.02, 0.02], [1.745, 4.55, -0.1], [1.745, 4.05, -0.12], [1.745, 3.50, -0.20], [1.745, 2.46, -0.20], [1.745, 1.3, -0.2]], 0.010, "rubber");
    o.finish(#{ ao: 0, sharp_angle: 40 }); o.place([0, 0.5, 0]); o
}

// ---------------------------------------------------------------- street furniture

fn stool(o, at, turn) {
    o.lathe([[0, 0], [0.185, 0], [0.190, 0.006], [0.185, 0.016], [0.10, 0.030], [0.035, 0.050], [0.028, 0.070], [0.028, 0.56], [0.05, 0.575], [0.05, 0.585], [0, 0.585]], "inox", #{ segs: 48, at: at });
    o.lathe([[0, 0.585], [0.150, 0.585], [0.156, 0.59], [0.158, 0.625], [0.150, 0.655], [0.11, 0.668], [0, 0.672]], "vinyl", #{ segs: 48, at: at }); o.lathe([[0.156, 0.596], [0.162, 0.598], [0.162, 0.612], [0.156, 0.614]], "inox", #{ segs: 48, at: at });
    o.tube(arc(0, 0, 0.13, 0.13, 0, 360, 40).map(|p| at + vec3(p[0], 0.22, p[1])), 0.009, "inox", #{ segs: 10 });
    for k in 0..3 { let a = radians(turn + k * 120); let d = vec3(cos(a), 0, sin(a)); o.tube([at + d * 0.02 + vec3(0, 0.22, 0), at + d * 0.13 + vec3(0, 0.22, 0)], 0.007, "inox", #{ segs: 8 }); }
}
fn trash_bag(o, b, s, seed) {
    let rows = [];
    for j in 0..=20 {
        let t = j / 20.0; let ring = []; let rad = s * (if t < 0.8 { sin((0.16 + t * 1.05) * PI() * 0.86) } else { lerp(0.30, 0.16, (t - 0.8) * 5) });
        for k in 0..48 { let a = k * 2 * PI() / 48; let f = 1 + 0.10 * perlin3([cos(a) * 1.5 + seed, t * 3, sin(a) * 1.5]) + 0.07 * (0.3 + t) * abs(sin(a * 6 + 4 * perlin3([cos(a), t * 2, sin(a) + seed]))); ring.push(b + vec3(cos(a) * rad * f, t * s * 1.55, sin(a) * rad * f)); }
        rows.push(ring);
    }
    o.rings(rows, "bag", #{}); for k in 0..2 { o.feather(b + vec3(0, s * 1.5, 0), [k * 2 - 1, 1.3, 0.3], [0, 0, 1], s * 0.5, s * 0.25, "bag", #{}); }
}

// Old city bicycle, wheels in the XY plane, front to +X, tyres on y = 0.
fn bicycle() {
    let o = object("bicycle"); let hub = 0.33; let rear = vec3(-0.53, hub, 0); let front = vec3(0.55, hub, 0);
    for c in [rear, front] {
        let ring = |r| arc(0, 0, r, r, 0, 360, 56).map(|p| c + vec3(p[0], p[1], 0));
        o.tube(ring.call(0.312), 0.018, "rubber", #{ segs: 10 }); o.tube(ring.call(0.290), 0.011, "inox", #{ segs: 8 });
        o.tube([c + vec3(0, 0, -0.045), c + vec3(0, 0, 0.045)], 0.020, "inox", #{ segs: 14 });
        for i in 0..28 { let a = i * 2 * PI() / 28; let b = a + (if i % 4 < 2 { 0.35 } else { -0.35 }); let z = if i % 2 == 0 { 0.03 } else { -0.03 }; o.tube([c + vec3(cos(b) * 0.02, sin(b) * 0.02, z), c + vec3(cos(a) * 0.285, sin(a) * 0.285, 0)], 0.0014, "inox", #{ segs: 4 }); }
        let guard = if c.x < 0 { arc(0, 0, 0.348, 0.348, 20, 205, 30) } else { arc(0, 0, 0.348, 0.348, 15, 165, 30) };
        o.sweep(guard.map(|p| c + vec3(p[0], p[1], 0)), [0.026, 0.003], "frame", #{ front: normalize(vec3(0, 1, 0)), segs: 8 });
        for a in (if c.x < 0 { [190, 60] } else { [155] }) { let q = radians(a); for z in [-0.03, 0.03] { o.tube([c + vec3(0, 0, z), c + vec3(cos(q) * 0.345, sin(q) * 0.345, z * 0.8)], 0.003, "inox", #{ segs: 5 }); } }
    }
    let crank = vec3(-0.08, 0.30, 0); let seat = vec3(-0.25, 0.76, 0); let head = vec3(0.36, 0.84, 0); let neck = vec3(0.405, 0.66, 0);
    for t in [[crank, seat, 0.016], [crank, neck, 0.018], [seat - (seat - crank) * 0.22, neck + (head - neck) * 0.35, 0.014], [neck, head + vec3(-0.01, 0.05, 0), 0.020], [seat, seat + (seat - crank) * 0.22, 0.012]] { o.tube([t[0], t[1]], t[2], "frame", #{ segs: 14 }); }
    for z in [-0.045, 0.045] { o.tube([crank + vec3(0, 0, z * 0.6), rear + vec3(0, 0, z)], 0.009, "frame", #{ segs: 8 }); o.tube([seat + vec3(0, -0.04, z * 0.4), rear + vec3(0, 0, z)], 0.008, "frame", #{ segs: 8 }); o.tube(bend([neck, neck + vec3(0.02, -0.04, z), front + vec3(-0.03, 0.12, z), front + vec3(0, 0, z)], 0.05), 0.011, "frame", #{ segs: 10 }); }
    // Chain case, cranks, stand.
    o.plate([[-0.55, 0.38], [-0.08, 0.41], [0.03, 0.36], [0.03, 0.25], [-0.08, 0.20], [-0.55, 0.28]], 0.022, "frame", #{ at: [0, 0, 0.05], bevel: 0.006 });
    for s in [-1, 1] { let e = crank + vec3(0.11 * s, -0.12 * s, 0.075 * s); o.tube([crank + vec3(0, 0, 0.07 * s), e], 0.008, "inox", #{}); o.box(e + vec3(0, 0, 0.05 * s), [0.085, 0.022, 0.07], "rubber", #{ bevel: 0.004 }); o.tube([rear + vec3(0.04, -0.02, 0.055 * s), rear + vec3(-0.06, -hub + 0.008, 0.10 * s)], 0.008, "inox", #{}); }
    // Saddle, rack, handlebar with grips, basket and lamp.
    let sad = seat + (seat - crank) * 0.22; o.sweep([sad + vec3(0.17, 0.015, 0), sad + vec3(0.08, 0.025, 0), sad + vec3(-0.03, 0.022, 0), sad + vec3(-0.11, 0.035, 0)], [[0.016, 0.014], [0.028, 0.022], [0.075, 0.028], [0.082, 0.030]], "rubber", #{ front: [0, 1, 0], segs: 18 });
    for z in [-0.05, 0, 0.05] { o.tube([[-0.80, 0.72, z], [-0.32, 0.72, z]], 0.005, "inox", #{ segs: 6 }); } for x in [-0.80, -0.56, -0.34] { o.tube([[x, 0.72, -0.055], [x, 0.72, 0.055]], 0.005, "inox", #{ segs: 6 }); } for z in [-0.05, 0.05] { o.tube([[-0.72, 0.72, z], rear + vec3(0, 0, z)], 0.005, "inox", #{ segs: 6 }); }
    let top = head + vec3(-0.02, 0.13, 0); o.tube([head, top], 0.012, "inox", #{ segs: 12 });
    o.tube(bend([top + vec3(-0.20, 0.03, -0.27), top + vec3(-0.02, 0.05, -0.23), top + vec3(0.02, 0, -0.04), top + vec3(0.02, 0, 0.04), top + vec3(-0.02, 0.05, 0.23), top + vec3(-0.20, 0.03, 0.27)], 0.09), 0.010, "inox", #{ segs: 10 });
    for s in [-1, 1] { o.tube([top + vec3(-0.20, 0.03, 0.27 * s), top + vec3(-0.10, 0.041, 0.25 * s)], 0.015, "rubber", #{ segs: 12 }); pipe(o, [top + vec3(-0.09, 0.03, 0.23 * s), top + vec3(0.08, 0.05, 0.12 * s), top + vec3(0.05, -0.12, 0.02 * s), neck], 0.0035, "rubber"); }
    let bc = head + vec3(0.21, 0.02, 0); for j in 0..7 { let y = -0.10 + j * 0.038; let k = 0.86 + j * 0.022; o.tube([[-0.13, -0.16], [0.13, -0.16], [0.13, 0.16], [-0.13, 0.16], [-0.13, -0.16]].map(|p| bc + vec3(p[0] * k, y, p[1] * k)), if j == 6 { 0.006 } else { 0.0025 }, "inox", #{ segs: 6 }); }
    for i in 0..9 { let u = -0.13 + i * 0.0325; for s in [-1, 1] { o.tube([bc + vec3(u * 0.86, -0.10, 0.16 * 0.86 * s), bc + vec3(u, 0.128, 0.16 * s)], 0.0022, "inox", #{ segs: 5 }); o.tube([bc + vec3(0.13 * 0.86 * s, -0.10, u * 1.23 * 0.86), bc + vec3(0.13 * s, 0.128, u * 1.23)], 0.0022, "inox", #{ segs: 5 }); o.tube([bc + vec3(u * 0.86, -0.10, -0.137), bc + vec3(u * 0.86, -0.10, 0.137)], 0.0022, "inox", #{ segs: 5 }); } }
    o.tube([neck + vec3(0.02, 0.02, 0), bc + vec3(0, -0.10, 0)], 0.007, "inox", #{}); o.lathe([[0, 0], [0.02, 0.005], [0.036, 0.05], [0.038, 0.06], [0.034, 0.058], [0, 0.055]], "inox", #{ segs: 24, at: neck + vec3(0.05, -0.05, 0), rot: [0, 0, -90] });
    o.lathe(disc(0.022, 0.012), "lacquer", #{ segs: 16, at: [-0.885, 0.46, 0], rot: [0, 0, 90] });
    o
}

fn street() {
    let o = object("street"); let g = global::WALK + 0.008;
    for q in [[-0.60, 1.10, 4], [0.20, 1.16, 40], [1.02, 1.08, 80]] { stool(o, vec3(q[0], g, q[1]), q[2]); }
    // Folding menu board.
    let r = rot(-13, 22, 0); let c = vec3(1.66, g + 0.46, 1.36);
    for s in [-1, 1] { o.box(c + r * vec3(s * 0.24, 0, 0), [0.045, 0.96, 0.028], "timber", #{ rot: r, bevel: 0.005 }); o.box(c + rot(0, 22, 0) * vec3(s * 0.24, 0, -0.22) + vec3(0, -0.01, 0), [0.040, 0.94, 0.024], "timber", #{ rot: rot(0, 22, 0) * rot(13, 0, 0), bevel: 0.005 }); }
    for y in [-0.36, 0.45] { o.box(c + r * vec3(0, y, 0), [0.48, 0.045, 0.026], "beam", #{ rot: r, bevel: 0.005 }); }
    o.box(c + r * vec3(0, 0.045, -0.002), [0.45, 0.80, 0.012], "ink", #{ rot: r });
    for q in [["ラ|メン", 0.14, 0.33, 0.125, 0.014, "cream"], ["五百円", 0.035, 0.30, 0.070, 0.007, "yolk"], ["玉子丼", -0.055, 0.34, 0.080, 0.008, "cream"], ["中百円", -0.125, 0.30, 0.055, 0.006, "yolk"], ["ビ|ル", -0.185, 0.34, 0.075, 0.008, "cream"]] {
        let i = 0; for ch in q[0] { let k = i; let size = q[3]; brush(o, ch.to_string(), |a, b| c + r * vec3(q[1] + a * size, q[2] - k * size * 1.08 + b * size, 0.0055), r * vec3(0, 0, 1), q[4], q[5]); i += 1; }
    }
    o.add(bicycle(), #{ at: [-2.26, g, 1.42], rot: [-4, -7, 0] });
    // Umbrella stand and pots by the door.
    let u = vec3(-2.06, g, 0.72); o.lathe([[0, 0], [0.10, 0], [0.105, 0.01], [0.115, 0.40], [0.120, 0.405], [0.112, 0.40], [0.10, 0.02], [0, 0.02]], "iron", #{ segs: 36, at: u });
    for q in [[0.03, 0.02, 8, 5, "ink"], [-0.04, 0.03, -7, -8, "lacquer"], [0.0, -0.05, 9, -4, "enamel"]] {
        let t = rot(q[2], 0, q[3]); let b = u + vec3(q[0], 0.03, q[1]); o.tube([b, b + t * vec3(0, 0.10, 0), b + t * vec3(0, 0.50, 0), b + t * vec3(0, 0.62, 0)], [0.008, 0.020, 0.032, 0.010], q[4], #{ segs: 9, flat: true });
        let hook = [b + t * vec3(0, 0.6, 0), b + t * vec3(0, 0.76, 0)]; for k in 0..=8 { let a = PI() * (1 - k / 8.0); hook.push(b + t * vec3(0.035 + cos(a) * 0.035, 0.78 + sin(a) * 0.035, 0)); } o.tube(hook, 0.009, "timber", #{ segs: 8 });
    }
    plant(o, vec3(-2.68, g, 0.62), 1.5, 0.62, 30); plant(o, vec3(-2.95, g, 0.98), 1.1, 0.42, 22);
    trash_bag(o, vec3(-2.72, g, 0.05), 0.25, 3.0); trash_bag(o, vec3(-2.90, g, -0.34), 0.22, 8.0); trash_bag(o, vec3(-2.62, g, -0.42), 0.20, 5.0);
    o.finish(#{ ao: 0, sharp_angle: 40 }); o.place([0, 0.5, 0]); o
}

fn build() { random_seed(31); [ground(), building(), roof(), interior(), shop_front(), signs(), side(), street()] }
