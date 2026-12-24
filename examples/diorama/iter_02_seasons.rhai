// Four seasons: one layout, four biome tables, four square blocks of terrain.
// Every block shares the hill, river, waterfall and paths; BIOMES and the hero props differ.
const TITLE = "Four seasons";
const VIEWS = ["35,-30"];
const MATERIALS = #{
    ground:  #{ color: 0xffffff },
    strata:  #{ color: 0xffffff, roughness: 0.95 },
    water:   #{ color: 0xffffff, roughness: 0.15 },
    foam:    #{ color: 0xf6fcfd },
    snow:    #{ color: 0xf7fbff },
    stone:   #{ color: 0xb7afa6, roughness: 0.9 },
    plaster: #{ color: 0xffffff },
    timber:  #{ color: 0x6d452c },
    wood:    #{ color: 0xb98350 },
    bark:    #{ color: 0x7b5236 },
    roof:    #{ color: 0xffffff, roughness: 0.7 },
    foliage: #{ color: 0xffffff },
    palm:    #{ color: 0xffffff, double_sided: true },
    paint:   #{ color: 0xffffff, roughness: 0.6 },
    cloth:   #{ color: 0xffffff, double_sided: true },
    window:  #{ color: 0xffcf6e, glow: 0.6 },
    lamp:    #{ color: 0xffd873, glow: 1.0 },
};
const HALF = 8.0;
const DEPTH = 4.6;
const PITCH = 20.5;
const LIFT = 4.5; // The back row stands higher, so its waterfalls stay in view.
// strata: soil to bedrock. trees: crown colors.
const BIOMES = #{
    spring: #{ at: [-1, -1], ground: 0x86bd45, tint: 0xa9d05a, bank: 0xd8c088, path: 0xdcb87e, cliff: 0xa8978a, water: 0x4fc3d9, deep: 0x2b93bd,
        strata: [0x8a5a36, 0x6f4730, 0xb08a5c, 0x8f8a86, 0x6d6b72], trees: [0xf6a5ba, 0xf9bccb, 0x7fb53f], roof: 0xd9593a, wall: 0xfaeed6, trim: 0x2b8c94 },
    autumn: #{ at: [1, -1], ground: 0xc2a544, tint: 0xd9b653, bank: 0xb98d58, path: 0xb98a58, cliff: 0x9a8576, water: 0x4aa9bd, deep: 0x2a7793,
        strata: [0x74452a, 0x5a3626, 0x9c6a42, 0x857a74, 0x625c62], trees: [0xe8732c, 0xd4452b, 0xf2b134], roof: 0x3f6f78, wall: 0xf0d9b4, trim: 0xb8402c },
    winter: #{ at: [-1, 1], ground: 0xf1f6fb, tint: 0xdce9f5, bank: 0xc9dcec, path: 0xc3ccd8, cliff: 0x8e97a8, water: 0xa9e0f0, deep: 0x74bbdc,
        strata: [0x75594b, 0x5b4a48, 0x8a8a94, 0x6f7688, 0x565d74], trees: [0x2f6f5c, 0x3a7f66, 0x2a6253], roof: 0x8c3b34, wall: 0xeadfce, trim: 0x2f5f86 },
    desert: #{ at: [1, 1], ground: 0xf0cd88, tint: 0xf8dda0, bank: 0x9fb552, path: 0xdca765, cliff: 0xcf7a48, water: 0x3cc6c4, deep: 0x1a94a2,
        strata: [0xe0a45c, 0xc9743f, 0xe3b070, 0xb45a36, 0x8a4632], trees: [0x6fae45, 0x7dbb4c, 0x5f9f45], roof: 0x2f9aa0, wall: 0xf2d3a0, trim: 0x2b7f94 },
};

// ---------- layout ----------

fn river_x(z) { 1.8 + 1.5 * sin(z * 0.42 + 2.4) }
fn river_level(z) { -0.32 + 1.1 * smoothstep(-2.9, -3.7, z) }
fn height(x, z) {
    let n = 0.5 * perlin3([x * 0.4, 0.5, z * 0.4]);
    let back = 1.1 * smoothstep(-2.7 + n, -3.7 + n, z);
    let hill = 1.7 * smoothstep(5.2, 4.2, hypot(x + 4.9, z + 4.9) + n);
    let land = back + hill + 0.18 * perlin3([x * 0.28, 7, z * 0.28]);
    let d = abs(x - river_x(z));
    lerp(river_level(z) - 0.55, land, smoothstep(0.55, 1.35, d))
}
fn on_ground(x, z) { vec3(x, height(x, z), z) }
fn is_free(taken, x, z, r) {
    if abs(x - river_x(z)) < 1.3 + r { return false; }
    for t in taken { if hypot(x - t[0], z - t[1]) < t[2] + r { return false; } }
    true
}

// ---------- block ----------

fn turf(o, b) {
    let n = 38; let h = global::HALF; let rows = []; let colors = [];
    let base = hx(b.ground); let tint = hx(b.tint); let bank = hx(b.bank); let cliff = hx(b.cliff);
    for i in 0..=n {
        let row = []; let x = lerp(-h, h, frac(i, n));
        for j in 0..=n {
            let z = lerp(-h, h, frac(j, n)); let y = height(x, z);
            row.push([x, y, z]);
            let steep = hypot(height(x + 0.2, z) - height(x - 0.2, z), height(x, z + 0.2) - height(x, z - 0.2)) / 0.4;
            let c = mix(base, tint, smoothstep(-0.25, 0.35, perlin3([x * 0.5, 3, z * 0.5])));
            c = mix(c, bank, smoothstep(1.75, 1.1, abs(x - river_x(z)) + 0.4 * perlin3([x, 5, z])));
            c = mix(c, shade(cliff, 0.95 + 0.4 * perlin3([x * 1.5, y * 3.0, z * 1.5])), smoothstep(0.85, 1.15, steep));
            colors.push(shade(c, 1.0 + 0.12 * perlin3([x * 1.7, 11, z * 1.7])));
        }
        rows.push(row);
    }
    o.grid(rows, "ground", #{ along: [0, 1, 0], colors: colors });
}
// Point k of n on the square outline, pushed out by off.
fn outline(k, n, off) {
    let side = (k / n) % 4; let t = -1.0 + 2.0 * (k % n) / n; let h = global::HALF; let e = h + off;
    let p = [[t, 1.0], [1.0, -t], [-t, -1.0], [-1.0, t]][side];
    [p[0] * e, p[1] * e, p[0] * h, p[1] * h]
}
fn strata(o, b) {
    let cuts = [0.0, 0.75, 1.35, 2.2, 3.2, 9.0]; let outs = [0.05, -0.1, 0.04, -0.07, 0.08];
    for l in 0..5 {
        let n = if l == 0 { 38 } else { 21 }; let rows = [[], [], [], [], []]; let colors = [[], [], [], [], []]; let c = hx(b.strata[l]);
        for k in 0..=4 * n {
            let p = outline(k, n, 0.0); let top = height(p[2], p[3]);
            // Layers dip with the surface, less and less with depth.
            let edge = |i| if i == 0 { top } else { fmax(-global::DEPTH, lerp(top, 0.2, 0.55 + 0.1 * i) - cuts[i] + 0.35 * perlin3([p[2] * 0.35, i * 3.1, p[3] * 0.35])) };
            let y0 = fmin(top, edge.call(l)); let y1 = fmin(y0, if l == 4 { -global::DEPTH } else { edge.call(l + 1) - 0.03 });
            // The first and last rows tuck inward, so no gap shows between layers.
            for r in 0..5 {
                let rough = if l == 0 && r < 2 { 0.0 } else if r == 0 || r == 4 { -0.4 } else { outs[l] + 0.09 * perlin3([p[2] * 1.1, l * 5.0 + r, p[3] * 1.1]) };
                let q = outline(k, n, rough);
                rows[r].push([q[0], [y0, y0, lerp(y0, y1, 0.5), y1, y1 - 0.05][r], q[1]]);
                colors[r].push(shade(c, (if r < 2 { 1.08 } else { 1.06 - r * 0.06 }) + 0.22 * perlin3([p[2] * 0.9, l * 2.0 + r, p[3] * 0.9])));
            }
        }
        o.grid(rows, "strata", #{ away: [0, -2, 0], colors: colors[0] + colors[1] + colors[2] + colors[3] + colors[4], flat: l > 1 });
    }
    let e = global::HALF - 0.05;
    o.box([0, -global::DEPTH - 0.1, 0], [e * 2, 0.25, e * 2], "strata", #{ color: shade(hx(b.strata[4]), 0.7) });
    // Stones set in the cut faces, ragged turf lip on top.
    for i in 0..34 {
        let q = outline(random(0, 4 * 24).to_int(), 24, 0.0); let y = random(-3.9, -0.9);
        if abs(q[0]) > 7.6 && abs(q[1]) > 7.6 || (q[1] > 7.0 && abs(q[0] - river_x(8.0)) < 1.6) { continue; }
        rock(o, vec3(q[0], y, q[1]), random(0.14, 0.34), mix(hx(b.strata[3]), [1, 1, 1], random(0.05, 0.3)));
    }
    let n = 48; let lip = [[], [], []]; let colors = [[], [], []];
    for k in 0..=4 * n {
        let p = outline(k, n, 0.0); let y = height(p[2], p[3]); let bed = smoothstep(1.6, 1.1, abs(p[2] - river_x(p[3])));
        if abs(p[3]) < 7.9 { bed = 0.0; }
        let drop = lerp(0.3 + 0.32 * perlin3([p[2] * 2.3, 4, p[3] * 2.3]), 0.03, bed);
        for r in 0..3 {
            let q = outline(k, n, [-0.05, 0.15, 0.13][r] * (1.0 - bed * 0.8));
            lip[r].push([q[0], y + [0.02, -0.03, -drop][r], q[1]]);
            colors[r].push(shade(mix(hx(b.ground), hx(b.bank), bed), [1.0, 1.0, 0.72][r]));
        }
    }
    o.grid(lip, "ground", #{ away: [0, -4, 0], colors: colors[0] + colors[1] + colors[2] });
}
fn river(o, b, frozen) {
    let rows = []; let colors = []; let n = 72; let light = hx(b.water); let deep = hx(b.deep); let h = global::HALF;
    for i in 0..=n {
        let z = lerp(-h, h + 0.2, frac(i, n)); let row = []; let fall = smoothstep(0.1, 0.8, river_level(z)) * smoothstep(1.0, 0.7, river_level(z) + 0.24);
        for s in [-1.0, -0.6, -0.2, 0.2, 0.6, 1.0] {
            let x = river_x(z) + s * 1.08;
            row.push([x, river_level(z) + 0.05 * perlin3([x * 1.4, 2, z * 1.4]), z]);
            let c = mix(deep, light, smoothstep(0.2, 1.0, abs(s) + 0.5 * perlin3([x * 1.3, 8, z * 0.7])));
            colors.push(mix(c, [1, 1, 1], fmax(fall * 0.75, smoothstep(0.3, 0.5, perlin3([x * 2.2, 13, z * 0.8])) * 0.7)));
        }
        rows.push(row);
    }
    o.grid(rows, "water", #{ along: [0, 1, 0], colors: colors });
    // The river leaves the block as a fall down the front face.
    let x0 = river_x(h); let top = river_level(h); let sheet = []; let tones = [];
    for j in 0..=10 {
        let v = j / 10.0; let row = [];
        for i in 0..=10 {
            let s = i / 5.0 - 1.0;
            row.push([x0 + s * (1.0 + 0.12 * v), lerp(top - 0.05, -global::DEPTH + 0.05, v ** 1.6), h + 0.06 + 0.55 * v.sqrt() + 0.07 * (i % 2)]);
            tones.push(mix(light, [1, 1, 1], if i % 2 == 1 { 0.65 } else { 0.05 + 0.45 * v }));
        }
        sheet.push(row);
    }
    o.grid(sheet, "water", #{ along: [0, 0.4, 1], colors: tones });
    for s in [-1, 1] { o.grid([sheet.map(|r| r[if s < 0 { 0 } else { 10 }]), sheet.map(|r| { let p = vec3(r[if s < 0 { 0 } else { 10 }]); vec3(p.x, p.y, h - 0.05) })], "water", #{ along: [s, 0, 0], color: light }); }
    if frozen {
        for i in 0..13 { o.crystal([x0 - 1.15 + i * 0.19, top - random(0.0, 0.2), h + 0.3 + random(0, 0.25)], random(0.09, 0.16), random(1.0, 3.0), "water", #{ sides: 5, rot: [180, 0, 0], color: mix(light, [1, 1, 1], random(0.2, 0.7)) }); }
        for i in 0..9 { let z = random(-7, 7); let x = river_x(z) + random(-0.6, 0.6); o.lathe([[random(0.3, 0.5), 0], [0.26, 0.09], [0, 0.09]], "snow", #{ segs: 6, wobble: 0.08, at: [x, river_level(z), z] }); }
    }
    for i in 0..14 {
        let r = random(0.16, 0.42);
        puff(o, [x0 + random(-1.35, 1.35), -global::DEPTH + 0.02, h + random(0.55, 1.2)], r, "foam");
    }
    for i in 0..6 { puff(o, [river_x(-2.7) + random(-0.8, 0.8), -0.3, -2.65 + random(-0.1, 0.35)], random(0.12, 0.24), "foam"); }
    // Stones along both banks.
    for i in 0..26 {
        let z = random(-7.6, 7.5); let s = random_pick([-1, 1]); let x = river_x(z) + s * random(0.95, 1.35);
        rock(o, vec3(x, fmax(height(x, z), river_level(z) - 0.05) + 0.03, z), random(0.13, 0.34), mix(hx(b.cliff), [1, 1, 1], random(0.1, 0.35)));
    }
}
fn trail(o, b, pts, width) {
    for pass in 0..2 {
        let out = [pts[0]];
        for i in 0..pts.len() - 1 { for t in [0.25, 0.75] { out.push([lerp(pts[i][0], pts[i + 1][0], t), lerp(pts[i][1], pts[i + 1][1], t)]); } }
        out.push(pts[pts.len() - 1]); pts = out;
    }
    let n = pts.len(); let rows = []; let colors = []; let c = hx(b.path);
    for i in 0..n {
        let p = pts[fmax(0, i - 1).to_int()]; let q = pts[fmin(n - 1, i + 1).to_int()]; let l = hypot(q[0] - p[0], q[1] - p[1]); let row = [];
        for s in [-1.0, -0.8, 0.0, 0.8, 1.0] {
            let w = s * width * 0.5 * (1.0 + 0.4 * perlin3([pts[i][0] * 1.3, s, pts[i][1] * 1.3]));
            let x = pts[i][0] - (q[1] - p[1]) / l * w; let z = pts[i][1] + (q[0] - p[0]) / l * w;
            row.push([x, height(x, z) + if abs(s) > 0.9 { -0.04 } else { 0.05 }, z]);
            colors.push(shade(c, 0.95 + 0.25 * perlin3([x, 5, z])));
        }
        rows.push(row);
        if i % 2 == 0 { let x = pts[i][0] + random(-0.25, 0.25); let z = pts[i][1] + random(-0.25, 0.25); o.lathe([[0.22, 0], [0.17, 0.05], [0, 0.05]], "stone", #{ segs: 6, wobble: 0.12, at: on_ground(x, z) + [0, 0.05, 0], color: mix([1, 1, 1], c, 0.35) }); }
    }
    o.grid(rows, "ground", #{ along: [0, 1, 0], colors: colors });
    pts.map(|p| [p[0], p[1], 0.5])
}
// Steps cut into the hill between the lower path and the hero.
fn hill_steps(o, b) {
    let a = vec3(-2.7, 0, 0.1); let e = vec3(-3.7, 0, -2.7); let n = 12; let y0 = height(a.x, a.z); let y1 = height(e.x, e.z);
    let deg = degrees(atan2(a.x - e.x, a.z - e.z));
    for i in 0..n {
        let t = frac(i, n - 1); let p = lerp(a, e, t); let y = fmax(lerp(y0 + 0.1, y1 + 0.06, t), height(p.x, p.z) + 0.08);
        o.box([p.x, y - 0.5, p.z], [1.15, 1.0, 0.42], "stone", #{ bevel: 0.03, rot: [0, deg, 0], color: mix(shade([1, 1, 1], random(0.88, 1.0)), hx(b.path), 0.25) });
    }
}

// ---------- shared props ----------

fn rock(o, p, r, color) {
    o.lathe([[0.85 * r, -0.4 * r], [r, 0.15 * r], [0.6 * r, 0.7 * r], [0, 0.8 * r]], "stone", #{ segs: 6, wobble: 0.13 * r, flat: true, at: p, rot: [random(-14, 14), random(0, 360), random(-14, 14)], color: color });
}
fn puff(o, p, r, material) { o.lathe([[r, -0.3 * r], [0.9 * r, 0.4 * r], [0.45 * r, 0.85 * r], [0, r]], material, #{ segs: 7, wobble: 0.08 * r, at: p }); }
fn ball(o, p, r, material, color) { o.lathe([[0, -r], [0.75 * r, -0.66 * r], [r, 0], [0.75 * r, 0.66 * r], [0, r]], material, #{ segs: 8, at: p, color: color }); }
fn window(o, p, shutter) {
    let q = vec3(p);
    o.box(q, [0.62, 0.74, 0.1], "timber"); o.box(q + [0, 0, 0.03], [0.48, 0.6, 0.1], "window");
    o.box(q + [0, 0, 0.06], [0.05, 0.6, 0.09], "timber"); o.box(q + [0, 0, 0.06], [0.48, 0.05, 0.09], "timber");
    for s in [-1, 1] { o.box(q + [s * 0.43, 0, 0.03], [0.22, 0.74, 0.07], "paint", #{ color: shutter }); }
}
fn door(o, p, color) {
    let q = vec3(p);
    o.box(q + [0, 0.7, 0], [0.92, 1.45, 0.12], "timber"); o.box(q + [0, 0.66, 0.05], [0.7, 1.28, 0.1], "paint", #{ color: color });
    o.box(q + [0, 0.0, 0.32], [1.05, 0.2, 0.6], "stone", #{ bevel: 0.03 }); o.box(q + [0.22, 0.66, 0.12], [0.08, 0.08, 0.06], "lamp");
    o.box(q + [0, 1.56, 0.25], [1.15, 0.08, 0.55], "timber", #{ rot: [18, 0, 0] });
}
// Gable roof with separate tiles; the ridge runs along X. snow adds a thick white blanket.
fn tiled_roof(o, w, d, eave, rise, color, snow) {
    let slope = atan2(rise, d / 2); let deg = degrees(slope); let length = hypot(rise, d / 2) + 0.4;
    let courses = (length / 0.4).round().to_int(); let cols = ((w + 0.6) / 0.46).round().to_int(); let step = length / courses; let tile = (w + 0.6) / cols;
    for s in [-1, 1] {
        let on = |u, lift| vec3(0, eave + rise - u * sin(slope) + lift * cos(slope), s * (u * cos(slope) + lift * sin(slope)));
        o.box(on.call(length / 2 - 0.04, 0.0), [w + 0.45, 0.1, length], "timber", #{ rot: [s * deg, 0, 0] });
        for i in (if snow { courses - 2 } else { 0 })..courses { for j in 0..cols {
            o.box(on.call((i + 0.5) * step, 0.13) + [(j + 0.5 - cols / 2.0) * tile, 0, 0], [tile * 0.95, 0.09, step * 1.18], "roof", #{ rot: [s * (deg - 7), 0, 0], color: shade(color, random(0.82, 1.12)) });
        } }
        for x in [-1, 1] { o.box(on.call(length / 2, 0.06) + [x * (w / 2 + 0.31), 0, 0], [0.09, 0.22, length + 0.05], "timber", #{ rot: [s * deg, 0, 0] }); }
        if snow {
            for j in 0..5 { let l = length * random(0.72, 0.92); let sw = (w + 0.62) / 5; o.box(on.call(l / 2 - 0.05, 0.2) + [(j - 2) * sw, 0, 0], [sw * 1.06, 0.26, l], "snow", #{ bevel: 0.09, rot: [s * deg, 0, 0] }); }
            for j in 0..9 { o.crystal(on.call(length - 0.03, 0.0) + [(j - 4) * w / 8.5, 0, 0], 0.04, random(0.2, 0.45), "water", #{ sides: 4, rot: [180, 0, 0], color: [0.8, 0.94, 1] }); }
        }
    }
    if snow { o.box([0, eave + rise + 0.26, 0], [w + 0.6, 0.24, 0.5], "snow", #{ bevel: 0.09 }); }
    else { for j in 0..cols { o.box([(j + 0.5 - cols / 2.0) * tile, eave + rise + 0.19, 0], [tile * 1.03, 0.15, 0.32], "roof", #{ color: shade(color, random(0.75, 0.92)) }); } }
}
fn house(name, w, d, h, b, snow) {
    let o = object(name); let rise = d * 0.58; let trim = hx(b.trim);
    o.box([0, -0.1, 0], [w + 0.22, 0.8, d + 0.22], "stone", #{ bevel: 0.05 });
    o.plate([[-d / 2, 0.2], [d / 2, 0.2], [d / 2, h], [0, h + rise], [-d / 2, h]], w, "plaster", #{ rot: [0, 90, 0], color: hx(b.wall) });
    for x in [-1, 1] {
        for z in [-1, 1] { o.box([x * w / 2, h / 2 + 0.12, z * d / 2], [0.18, h - 0.2, 0.18], "timber"); }
        o.box([x * w / 2, h, 0], [0.15, 0.17, d + 0.1], "timber"); o.box([x * w / 2, h + rise * 0.45, 0], [0.13, rise * 0.9, 0.15], "timber");
    }
    for z in [-1, 1] { o.box([0, h, z * d / 2], [w, 0.15, 0.15], "timber"); }
    door(o, [-w * 0.2, 0.3, d / 2 + 0.04], trim); window(o, [w * 0.24, 1.2, d / 2 + 0.04], trim);
    let side = object("side"); window(side, [0, 1.2, w / 2 + 0.05], trim);
    for a in [90, -90] { o.add(side, #{ rot: [0, a, 0] }); }
    tiled_roof(o, w, d, h, rise, hx(b.roof), snow);
    let top = h + rise + 0.5; let cx = -w * 0.28;
    o.box([cx, top - 0.7, -d * 0.2], [0.5, 1.6, 0.5], "stone", #{ bevel: 0.04, color: [0.92, 0.82, 0.76] });
    o.box([cx, top + 0.1, -d * 0.2], [0.64, 0.15, 0.64], if snow { "snow" } else { "stone" }, #{ bevel: 0.04 });
    o
}
fn bridge(o, z, deck) {
    let x0 = river_x(z); let c = vec3(x0, 0, z); let arch = |t| 0.55 - 1.7 * t * t;
    let y = 0.05;
    for i in 0..11 { let t = i / 10.0 - 0.5; o.box(c + [t * 3.3, y + arch.call(t), 0], [0.31, 0.1, 1.25], deck, #{ rot: [0, 0, -t * 55], color: shade([1, 1, 1], random(0.85, 1.0)) }); }
    for s in [-0.6, 0.6] {
        o.tube(linspace(-0.5, 0.5, 7).map(|t| c + [t * 3.3, y + arch.call(t) + 0.6, s]), 0.06, "timber", #{ segs: 5 });
        for t in [-0.5, -0.17, 0.17, 0.5] { o.box(c + [t * 3.3, y + arch.call(t) + 0.2, s], [0.12, 0.85, 0.12], "timber"); }
    }
}
fn fence(o, pts, material) {
    for i in 0..pts.len() - 1 {
        let a = on_ground(pts[i][0], pts[i][1]); let b = on_ground(pts[i + 1][0], pts[i + 1][1]); let n = (hypot(b.x - a.x, b.z - a.z) / 0.8).ceiling().to_int();
        for j in 0..=n { o.box(lerp(a, b, frac(j, n)) + [0, 0.25, 0], [0.11, 0.75, 0.11], material); }
        for h in [0.22, 0.46] { o.tube([a + [0, h, 0], b + [0, h, 0]], 0.045, material, #{ segs: 4 }); }
    }
}
fn lantern(o, x, z) {
    let p = on_ground(x, z);
    o.tube([p - [0, 0.1, 0], p + [0, 1.45, 0], p + [0.3, 1.6, 0]], [0.06, 0.05, 0.04], "timber", #{ segs: 5 });
    o.lathe([[0.09, 0], [0.12, 0.24], [0.03, 0.28]], "lamp", #{ segs: 6, at: p + [0.3, 1.2, 0] }); o.lathe([[0.17, 0.24], [0, 0.4]], "timber", #{ segs: 6, at: p + [0.3, 1.2, 0] });
}

// ---------- plants ----------

fn broadleaf(name, color) {
    let o = object(name);
    o.tube([[0, -0.2, 0], [0.05, 0.6, 0], [-0.03, 1.4, 0.03]], [0.17, 0.11, 0.08], "bark", #{ segs: 6 });
    let balls = [[[0, 1.75, 0], [0.62, 0.52, 0.62]], [[0.08, 2.4, -0.05], [0.52, 0.48, 0.52]]];
    for i in 0..5 { let a = i * 1.257 + random(-0.25, 0.25); balls.push([[cos(a) * 0.7, 1.55 + random(-0.1, 0.3), sin(a) * 0.7], random(0.34, 0.48)]); }
    for i in 0..3 { let a = i * 2.1 + 0.6; balls.push([[cos(a) * 0.42, 2.15, sin(a) * 0.42], random(0.3, 0.4)]); }
    o.mesh(blob(balls, 0.12, #{ smooth: 0, triangles: 250 }), "foliage", #{ color: |p, n| shade(color, 0.7 + 0.16 * (p.y - 1.1) + 0.14 * n.y) });
    o
}
fn pine_tree(name, color, snow) {
    let o = object(name); o.tube([[0, -0.2, 0], [0, 0.7, 0]], 0.12, "bark", #{ segs: 6 });
    for i in 0..4 {
        let r = 0.84 - i * 0.17; let y = 0.45 + i * 0.52; let c = shade(color, 0.85 + i * 0.09);
        o.lathe([[0.1, y + 0.1], [r, y], [r * 0.66, y + 0.3], [0.04, y + 0.86]], "foliage", #{ segs: 9, wobble: 0.06, flat: true, rot: [0, i * 23, 0], colors: [shade(c, 0.55), c, c, c] });
        if snow { o.lathe([[r * 0.86, y + 0.12], [r * 0.7, y + 0.36], [0.03, y + 0.94]], "snow", #{ segs: 9, wobble: 0.07, flat: true, rot: [0, i * 23, 0] }); }
    }
    o
}
fn palm_tree(color) {
    let o = object("palm");
    o.tube([[0, -0.3, 0], [0.1, 0.8, 0], [0.32, 1.7, 0], [0.7, 2.5, 0]], [0.18, 0.13, 0.11, 0.09], "bark", #{ segs: 7, color: [1.3, 1.2, 1.1] });
    for i in 0..8 {
        let a = i * PI() / 4; let rows = [];
        for j in 0..=4 {
            let t = j / 4.0; let r = 1.35 * t; let y = 2.55 + 0.5 * sin(t * 2.6) - 0.85 * t * t; let w = 0.25 * sin(PI() * fmin(1.0, 0.16 + 0.84 * t)) + 0.02;
            rows.push([-1, 0, 1].map(|s| [0.7 + cos(a) * r - sin(a) * w * s, y - 0.11 * abs(s), sin(a) * r + cos(a) * w * s]));
        }
        o.grid(rows, "palm", #{ along: [0, 1, 0], color: shade(color, random(0.9, 1.15)) });
    }
    for i in 0..3 { ball(o, [0.7 + 0.14 * cos(i * 2.1), 2.42, 0.14 * sin(i * 2.1)], 0.1, "bark", [1, 1, 1]); }
    o
}
fn cactus(name, color) {
    let o = object(name); let ribs = |k| shade(color, k);
    let arm = |pts, r| o.tube(pts, r, "foliage", #{ segs: 9, color: color });
    arm.call([[0, -0.2, 0], [0, 0.8, 0], [0, 1.75, 0], [0, 2.0, 0], [0, 2.1, 0]], [0.24, 0.27, 0.25, 0.17, 0.04]);
    arm.call([[0, 0.85, 0], [0.5, 0.88, 0], [0.62, 1.05, 0], [0.62, 1.5, 0], [0.62, 1.62, 0]], [0.13, 0.15, 0.16, 0.14, 0.04]);
    arm.call([[0, 0.6, 0], [-0.42, 0.63, 0], [-0.54, 0.8, 0], [-0.54, 1.1, 0], [-0.54, 1.2, 0]], [0.12, 0.14, 0.15, 0.13, 0.04]);
    for p in [[0, 2.12, 0], [0.62, 1.63, 0]] { o.crystal(p, 0.1, 0.18, "paint", #{ sides: 5, color: hx(0xf0548c) }); }
    o
}
fn bare_tree() {
    let o = object("bare"); o.tube([[0, -0.2, 0], [0.06, 0.8, 0], [-0.05, 1.7, 0], [0.05, 2.4, 0.05]], [0.15, 0.11, 0.07, 0.02], "bark", #{ segs: 6 });
    for i in 0..6 { let a = i * 2.4; let y = 0.95 + i * 0.2; let l = 0.85 - i * 0.08;
        o.tube([[0, y, 0], [cos(a) * l * 0.6, y + 0.35, sin(a) * l * 0.6], [cos(a) * l, y + 0.8, sin(a) * l]], [0.06, 0.045, 0.015], "bark", #{ segs: 4 });
        o.tube([[cos(a) * l * 0.25, y + 0.21, sin(a) * l * 0.25], [cos(a) * l * 0.62, y + 0.41, sin(a) * l * 0.62]], [0.05, 0.03], "snow", #{ segs: 4 }); }
    o
}
fn scatter(o, taken, kinds, want, size) {
    let n = 0;
    for i in 0..1500 {
        if n >= want { break; }
        let x = random(-7.2, 7.2); let z = random(-7.2, 7.2);
        if perlin3([x * 0.33, 31, z * 0.33]) < -0.12 || !is_free(taken, x, z, 0.55) || abs(height(x + 0.4, z) - height(x - 0.4, z)) + abs(height(x, z + 0.4) - height(x, z - 0.4)) > 0.6 { continue; }
        let s = size * random(0.8, 1.2);
        o.add(random_pick(kinds), #{ at: on_ground(x, z), rot: [0, random(0, 360), 0], scale: [s, s * random(0.92, 1.15), s] });
        taken.push([x, z, 0.7 * s]); n += 1;
    }
    taken
}
// Small ground cover: flowers, leaves, snow lumps or pebbles.
fn litter(o, taken, want, draw) {
    let n = 0;
    for i in 0..want * 6 {
        if n >= want { break; }
        let x = random(-7.7, 7.7); let z = random(-7.7, 7.7);
        if is_free(taken, x, z, 0.1) { draw.call(on_ground(x, z)); n += 1; }
    }
}
fn tuft(o, p, color) { for j in 0..4 { let a = j * 1.6 + p.x * 7.0; o.feather(p, [cos(a) * 0.5, 1, sin(a) * 0.5], [cos(a), -0.4, sin(a)], random(0.25, 0.45), 0.1, "foliage", #{ color: shade(color, 0.7), to: shade(color, 1.15), steps: 2 }); } }

// ---------- heroes ----------

fn windmill(b) {
    let o = object("windmill");
    o.lathe([[1.5, -0.5], [1.45, 0.4], [1.3, 0.5]], "stone", #{ segs: 12, flat: true });
    o.lathe([[1.25, 0.45], [0.82, 3.7]], "plaster", #{ segs: 12, color: hx(b.wall) });
    o.lathe([[1.08, 1.75], [1.16, 1.8], [1.14, 1.95], [1.03, 1.98]], "timber", #{ segs: 12 });
    o.lathe([[0.75, 3.65], [1.05, 3.65], [1.0, 3.8], [0.55, 4.4], [0, 4.75]], "roof", #{ segs: 12, color: hx(b.roof) });
    door(o, [0, 0.35, 1.18], hx(b.trim)); window(o, [0, 2.6, 0.93], hx(b.trim));
    o.tube([[0, 3.85, 0.5], [0, 3.85, 1.5]], [0.16, 0.13], "timber", #{ segs: 8 }); ball(o, [0, 3.85, 1.5], 0.2, "paint", hx(b.trim));
    for k in 0..4 {
        let s = object("sail");
        s.box([0, 1.45, 0], [0.11, 2.9, 0.1], "timber");
        for i in 0..7 { s.box([0.32, 0.7 + i * 0.35, 0.02], [0.72, 0.05, 0.05], "timber"); }
        s.box([0.68, 1.75, 0.02], [0.05, 2.15, 0.05], "timber"); s.box([0.35, 1.75, -0.03], [0.6, 2.05, 0.035], "cloth", #{ color: [1, 0.96, 0.86] });
        o.add(s, #{ at: [0, 3.85, 1.38], rot: [0, 0, k * 90 + 28] });
    }
    o
}
fn sheep(o, x, z, a) {
    let s = object("sheep");
    let wool = blob([[[0, 0.52, 0], [0.3, 0.28, 0.42]], [[0.12, 0.62, 0.2], 0.2], [[-0.12, 0.62, -0.05], 0.22], [[0.08, 0.6, -0.25], 0.2]], 0.08, #{ smooth: 1, triangles: 140 });
    s.mesh(wool, "paint", #{ color: [1, 0.98, 0.93] });
    s.box([0, 0.62, 0.52], [0.2, 0.24, 0.3], "timber", #{ bevel: 0.05, rot: [20, 0, 0] });
    for q in [[-0.14, -0.22], [0.14, -0.22], [-0.14, 0.22], [0.14, 0.22]] { s.box([q[0], 0.14, q[1]], [0.09, 0.34, 0.09], "timber"); }
    o.add(s, #{ at: on_ground(x, z), rot: [0, a, 0] });
}
fn dress_spring(o, b, taken) {
    o.add(windmill(b), #{ at: on_ground(-4.7, -5.0), rot: [0, 28, 0] });
    o.add(house("cottage", 2.9, 2.4, 1.95, b, false), #{ at: on_ground(-3.4, 3.4), rot: [0, 14, 0] });
    // Tulip rows and grazing sheep across the river.
    let tones = [0xf0506a, 0xffd23f, 0xb06ee0, 0xff8a3c];
    for i in 0..4 { let x = 4.5 + i * 0.75; o.box([x, height(x, 4.6) - 0.02, 4.6], [0.42, 0.22, 4.4], "strata", #{ bevel: 0.05, color: hx(0x7a4f33) });
        for j in 0..11 { let p = vec3(x + random(-0.06, 0.06), height(x, 4.6) + 0.08, 2.65 + j * 0.39);
            o.tube([p, p + [0, 0.3, 0]], 0.025, "foliage", #{ segs: 3, cap: false, color: hx(0x5a9a35) });
            o.lathe([[0.03, 0.26], [0.12, 0.36], [0.09, 0.52], [0, 0.46]], "paint", #{ segs: 5, at: p, color: hx(tones[i]) }); } }
    sheep(o, 5.2, -0.4, 40); sheep(o, 6.4, 0.5, -60); sheep(o, 6.3, -1.3, 150);
    fence(o, [[4.3, 1.6], [7.5, 1.6], [7.5, -2.0]], "wood");
    taken += [[-4.7, -5.0, 2.0], [-3.4, 3.4, 2.2], [5.6, 4.6, 2.5], [6.0, -0.2, 1.9]];
    let k = b.trees.map(|c| broadleaf("tree", hx(c)));
    taken = scatter(o, taken, [k[0], k[0], k[1], k[2]], 17, 1.0);
    litter(o, taken, 50, |p| if random(0, 1) < 0.5 { tuft(o, p, hx(b.ground)) } else { let c = hx(random_pick([0xffffff, 0xffe066, 0xf6a5ba])); for j in 0..3 { o.crystal(p + [random(-0.25, 0.25), 0.02, random(-0.25, 0.25)], 0.09, 0.22, "paint", #{ sides: 4, color: c }); } });
}
// Old maple with a small house in its crown.
fn tree_house(b) {
    let o = object("tree_house"); let gold = hx(b.trees[0]);
    o.tube([[0, -0.4, 0], [0.05, 0.8, 0], [-0.1, 2.0, 0], [0.1, 3.4, -0.2]], [0.75, 0.5, 0.42, 0.25], "bark", #{ segs: 9 });
    for i in 0..5 { let a = i * 1.257 + 0.4; o.tube([[cos(a) * 0.3, 0.55, sin(a) * 0.3], [cos(a) * 0.85, 0.12, sin(a) * 0.85], [cos(a) * 1.35, -0.3, sin(a) * 1.35]], [0.26, 0.19, 0.06], "bark", #{ segs: 5 }); }
    for q in [[-1.6, 3.6, -0.6], [1.5, 3.7, -0.9], [0.1, 3.9, -1.5]] { o.tube([[0, 2.2, 0], [q[0] * 0.5, 2.9, q[2] * 0.5], q], [0.26, 0.18, 0.08], "bark", #{ segs: 6 }); }
    let balls = [[[-1.7, 3.9, -0.6], [1.0, 0.75, 1.0]], [[1.6, 4.0, -0.9], [1.0, 0.75, 1.0]], [[0, 4.3, -1.7], [1.15, 0.85, 1.0]], [[0, 5.0, -0.6], [1.35, 0.8, 1.2]], [[-0.9, 4.7, -1.2], 0.9], [[1.0, 4.8, -1.2], 0.9], [[-2.2, 3.5, -1.3], 0.6], [[2.2, 3.6, -1.6], 0.6], [[0.4, 5.5, -0.9], 0.7]];
    o.mesh(blob(balls, 0.17, #{ smooth: 0, triangles: 720 }), "foliage", #{ color: |p, n| shade(mix(gold, hx(b.trees[2]), smoothstep(-0.2, 0.5, perlin3(p * 0.9))), 0.66 + 0.12 * (p.y - 3.2) + 0.14 * n.y) });
    for i in 0..8 { o.box([(i - 3.5) * 0.33, 2.02, 0.35], [0.3, 0.09, 2.3], "wood", #{ color: shade([1, 1, 1], random(0.82, 1.0)) }); }
    for x in [-1.2, 1.2] { o.tube([[x * 0.25, 1.1, 0.2], [x, 2.0, 1.1]], 0.08, "timber", #{ segs: 5 }); }
    let hut = house("hut", 2.6, 2.1, 1.9, b, false); o.add(hut, #{ at: [0, 1.95, 0.25], scale: 0.72 });
    for x in [-1.25, 0.45, 1.25] { o.box([x, 2.35, 1.42], [0.08, 0.7, 0.08], "timber"); }
    o.box([0.85, 2.65, 1.42], [0.85, 0.07, 0.07], "timber");
    for s in [-0.22, 0.22] { o.tube([[-0.75 + s, -0.1, 2.0], [-0.75 + s, 2.35, 1.45]], 0.045, "wood", #{ segs: 5 }); }
    for i in 0..7 { let t = (i + 0.6) / 7.6; o.box([-0.75, lerp(-0.1, 2.35, t), lerp(2.0, 1.45, t)], [0.46, 0.06, 0.07], "wood"); }
    o
}
fn water_wheel(o, p, r) {
    for s in [-0.28, 0.28] { let ring = []; for i in 0..=16 { let a = i * PI() / 8; ring.push(p + [s, cos(a) * r, sin(a) * r]); } o.tube(ring, 0.07, "timber", #{ segs: 4, cap: false }); }
    for i in 0..12 { let a = i * 30; o.box(p + rot(a, 0, 0) * [0, r, 0], [0.62, 0.34, 0.06], "wood", #{ rot: [a, 0, 0] }); if i % 2 == 0 { for s in [-0.28, 0.28] { o.box(p + rot(a, 0, 0) * [s, r / 2, 0], [0.07, r, 0.09], "timber", #{ rot: [a, 0, 0] }); } } }
    o.tube([p + [-0.9, 0, 0], p + [0.45, 0, 0]], 0.11, "timber", #{ segs: 7 });
}
fn pumpkin(o, p, r) {
    let profile = [[0, 0], [0.7, 0.08], [1, 0.45], [0.75, 0.82], [0, 0.78]].map(|q| [q[0] * r, q[1] * r]);
    o.lathe(profile, "paint", #{ segs: 8, wobble: r * 0.05, flat: true, at: p, color: hx(random_pick([0xef7f22, 0xe56a1c, 0xf79a34])) });
    o.tube([p + [0, 0.7 * r, 0], p + [0.05, 1.1 * r, 0]], [0.06, 0.04], "foliage", #{ segs: 4, color: hx(0x5f7a35) });
}
fn dress_autumn(o, b, taken) {
    o.add(tree_house(b), #{ at: on_ground(-4.7, -5.0), rot: [0, 30, 0] });
    let hx0 = river_x(3.4) - 3.15; o.add(house("mill", 2.9, 2.5, 2.0, b, false), #{ at: on_ground(hx0, 3.4) });
    water_wheel(o, vec3(river_x(3.4) - 0.72, 0.65, 3.4), 1.15);
    for i in 0..15 { let x = 4.7 + (i % 5) * 0.62 + random(-0.12, 0.12); let z = 3.6 + (i / 5) * 0.95 + random(-0.15, 0.15); pumpkin(o, on_ground(x, z), random(0.22, 0.42)); }
    fence(o, [[4.2, 6.6], [7.5, 6.6], [7.5, 2.8]], "wood");
    // Scarecrow, hay and firewood.
    let s = on_ground(6.0, 3.0); o.box(s + [0, 0.8, 0], [0.09, 1.7, 0.09], "timber"); o.box(s + [0, 1.15, 0], [1.3, 0.08, 0.08], "timber");
    o.box(s + [0, 1.0, 0], [0.5, 0.65, 0.28], "cloth", #{ bevel: 0.06, color: hx(0xb8402c) }); ball(o, s + [0, 1.6, 0], 0.22, "cloth", hx(0xe8cf98));
    o.lathe([[0.42, 0], [0.4, 0.05], [0.18, 0.09], [0.12, 0.4], [0, 0.42]], "cloth", #{ segs: 9, at: s + [0, 1.72, 0], color: hx(0x6d4a2c) });
    for q in [[5.6, -0.6, 20], [6.6, 0.3, 75], [6.5, -1.4, 40]] { o.lathe([[0, -0.4], [0.5, -0.4], [0.54, 0], [0.5, 0.4], [0, 0.4]], "cloth", #{ segs: 12, at: on_ground(q[0], q[1]) + [0, 0.48, 0], rot: rot(0, q[2], 0) * rot(0, 0, 90), color: hx(0xe8c060) }); }
    for i in 0..9 { let r = if i < 4 { [i, 0] } else if i < 7 { [i - 3.5, 1] } else { [i - 6, 2] }; let p = on_ground(-4.9, 1.6) + [0, 0.12 + r[1] * 0.2, r[0] * 0.24 - 0.4]; o.tube([p - [0.4, 0, 0], p + [0.4, 0, 0]], 0.12, "bark", #{ segs: 6, color: shade([1.3, 1.2, 1.1], random(0.8, 1.0)) }); }
    taken += [[-4.7, -5.0, 2.5], [hx0, 3.4, 2.1], [6.0, 4.6, 2.3], [3.7, 5.8, 1.2], [6.2, -0.6, 1.7], [-4.9, 1.6, 0.9]];
    taken = scatter(o, taken, b.trees.map(|c| broadleaf("tree", hx(c))) + [pine_tree("pine", hx(0x4f7a45), false)], 17, 1.02);
    litter(o, taken, 60, |p| if random(0, 1) < 0.25 { tuft(o, p, hx(b.tint)) } else { o.box(p + [0, 0.03, 0], [0.2, 0.025, 0.14], "foliage", #{ rot: [random(-12, 12), random(0, 360), 0], color: hx(random_pick(b.trees)) }) });
}
fn chapel(b) {
    let o = object("chapel");
    o.add(house("nave", 3.0, 2.3, 2.0, b, true), #{ rot: [0, 90, 0], at: [0, 0, -0.7] });
    o.box([0, 1.7, 1.3], [1.4, 3.9, 1.4], "plaster", #{ color: hx(b.wall) }); o.box([0, 0, 1.3], [1.65, 0.8, 1.65], "stone", #{ bevel: 0.05 });
    for x in [-1, 1] { for z in [-1, 1] { o.box([x * 0.7, 1.9, 1.3 + z * 0.7], [0.17, 3.5, 0.17], "timber"); } }
    for y in [2.3, 3.65] { o.box([0, y, 1.3], [1.56, 0.15, 1.56], "timber"); }
    // Belfry opening on every side, then the snowy spire.
    for a in [0, 90, 180, 270] { let q = rot(0, a, 0); o.box(vec3(0, 2.95, 1.3) + q * [0, 0, 0.7], [0.62, 0.85, 0.08], "window", #{ rot: q }); o.box(vec3(0, 2.95, 1.3) + q * [0, 0, 0.74], [0.07, 0.85, 0.07], "timber", #{ rot: q }); }
    o.lathe([[0.9, 3.7], [1.28, 3.62], [1.2, 3.78], [0.5, 4.9], [0, 6.1]], "roof", #{ segs: 4, flat: true, rot: [0, 45, 0], at: [0, 0, 1.3], color: hx(b.roof) });
    o.lathe([[0.78, 4.52], [0.74, 4.68], [0.5, 5.05], [0, 6.2]], "snow", #{ segs: 4, flat: true, rot: [0, 45, 0], at: [0, 0, 1.3] });
    ball(o, [0, 6.25, 1.3], 0.13, "lamp", [1, 1, 1]);
    door(o, [0, 0.35, 2.03], hx(b.trim));
    o
}
fn snowman(o, x, z) {
    let p = on_ground(x, z); ball(o, p + [0, 0.35, 0], 0.45, "snow", [1, 1, 1]); ball(o, p + [0, 0.95, 0], 0.33, "snow", [1, 1, 1]); ball(o, p + [0, 1.4, 0], 0.24, "snow", [1, 1, 1]);
    o.crystal(p + [0.02, 1.4, 0.2], 0.05, 0.3, "paint", #{ sides: 5, rot: [90, 0, 0], color: hx(0xf07f2a) });
    for s in [-0.09, 0.09] { o.box(p + [s, 1.48, 0.21], [0.05, 0.05, 0.05], "timber", #{ color: [0.3, 0.3, 0.3] }); }
    o.lathe([[0.3, 0], [0.3, 0.05], [0.18, 0.05], [0.17, 0.32], [0, 0.32]], "paint", #{ segs: 9, at: p + [0, 1.56, 0], color: hx(0x35405a) });
    o.lathe([[0.2, 0], [0.31, 0.05], [0.2, 0.13]], "cloth", #{ segs: 9, at: p + [0, 1.15, 0], color: hx(0xd8402f) });
    for s in [-1, 1] { o.tube([p + [s * 0.28, 1.0, 0], p + [s * 0.75, 1.3, 0.05]], [0.035, 0.02], "bark", #{ segs: 4 }); }
}
fn igloo(o, x, z, a) {
    let s = object("igloo");
    for i in 0..5 { let u = i * PI() / 10; let v = (i + 0.92) * PI() / 10; let c = shade([0.93, 0.97, 1], 0.94 + 0.06 * (i % 2)); s.lathe([[1.2 * cos(u), 1.15 * sin(u) - 0.05], [1.24 * cos(u) + 0.02, 1.15 * sin(u)], [1.24 * cos(v), 1.2 * sin(v)], [1.12 * cos(v), 1.12 * sin(v)]], "snow", #{ segs: 14, flat: true, color: c }); }
    s.lathe([[0.5, 1.02], [0.3, 1.16], [0, 1.2]], "snow", #{ segs: 14 });
    let arch = []; for i in 0..=8 { let t = i * PI() / 8; arch.push([cos(t) * 0.56, sin(t) * 0.75]); }
    let inner = []; for i in 0..=8 { let t = i * PI() / 8; inner.push([-cos(t) * 0.4, sin(t) * 0.58]); }
    s.plate(arch + inner, 0.75, "snow", #{ at: [0, -0.02, 1.35], color: [0.9, 0.95, 1] }); s.box([0, 0.2, 1.2], [0.7, 0.4, 0.1], "timber", #{ color: [0.35, 0.4, 0.6] });
    o.add(s, #{ at: on_ground(x, z), rot: [0, a, 0] });
}
fn dress_winter(o, b, taken) {
    o.add(chapel(b), #{ at: on_ground(-4.7, -5.2), rot: [0, 28, 0] });
    o.add(house("lodge", 2.9, 2.4, 1.95, b, true), #{ at: on_ground(-3.4, 3.4), rot: [0, 14, 0] });
    igloo(o, 5.8, 4.9, 15); snowman(o, -1.6, 6.0);
    // Festive fir by the river.
    let fir = pine_tree("fir", hx(b.trees[1]), false); let f = on_ground(5.5, 0.6); o.add(fir, #{ at: f, scale: 1.45 });
    for i in 0..20 { let t = i / 20.0; let a = i * 0.95; let r = 1.12 * (1.0 - t) + 0.12; ball(o, f + [cos(a) * r, 0.85 + t * 2.5, sin(a) * r], 0.085, if i % 3 == 0 { "lamp" } else { "paint" }, hx([0xffffff, 0xe2432f, 0x3f9fe0][i % 3])); }
    for a in [0, 45] { o.crystal(f + [0, 3.4, 0], 0.16, 0.55, "lamp", #{ sides: 4, rot: [0, a, 0] }); }
    taken += [[-4.7, -5.2, 2.4], [-3.4, 3.4, 2.2], [5.8, 4.9, 1.9], [-0.9, 5.7, 0.8], [5.5, 0.6, 1.5]];
    taken = scatter(o, taken, [pine_tree("p1", hx(b.trees[0]), true), pine_tree("p2", hx(b.trees[1]), true), pine_tree("p3", hx(b.trees[2]), true), bare_tree()], 14, 1.08);
    litter(o, taken, 34, |p| puff(o, p, random(0.12, 0.38), "snow"));
}
fn dome(o, p, r, color) {
    o.lathe([[r * 1.08, 0], [r * 1.08, 0.1], [r, 0.14], [r * 0.97, r * 0.45], [r * 0.7, r * 0.85], [r * 0.3, r * 1.1], [0.05, r * 1.3], [0.04, r * 1.55], [0, r * 1.6]], "roof", #{ segs: 14, at: p, color: color });
}
fn adobe(o, c, s, b, tone) {
    let p = vec3(c); let q = vec3(s);
    o.box(p + [0, q.y / 2, 0], s, "plaster", #{ bevel: 0.07, taper: 0.94, color: shade(hx(b.wall), tone) });
    for x in [-1, 1] { o.box(p + [x * (q.x * 0.47 - 0.05), q.y + 0.08, 0], [0.14, 0.24, q.z * 0.94], "plaster", #{ color: shade(hx(b.wall), tone * 0.96) }); o.box(p + [0, q.y + 0.08, x * (q.z * 0.47 - 0.05)], [q.x * 0.94, 0.24, 0.14], "plaster", #{ color: shade(hx(b.wall), tone * 0.96) }); }
    let n = (q.x / 0.5).to_int(); for i in 0..n { o.tube([p + [(i + 0.5 - n / 2.0) * 0.46, q.y - 0.2, q.z * 0.4], p + [(i + 0.5 - n / 2.0) * 0.46, q.y - 0.2, q.z * 0.5 + 0.2]], 0.06, "timber", #{ segs: 5 }); }
}
fn palace(b) {
    let o = object("palace"); let teal = hx(b.roof);
    o.box([0, -0.2, 0], [4.4, 0.9, 3.6], "plaster", #{ bevel: 0.06, color: hx(0xd9a868) });
    adobe(o, [0, 0.2, 0], [3.0, 2.0, 2.4], b, 1.0); adobe(o, [-0.35, 2.2, -0.2], [1.8, 1.2, 1.6], b, 1.04); dome(o, [-0.35, 3.45, -0.2], 0.78, teal);
    o.lathe([[0.55, 0], [0.42, 4.2], [0.62, 4.35], [0.62, 4.55], [0.36, 4.6], [0.36, 5.1]], "plaster", #{ segs: 12, at: [1.55, 0.2, -0.7], color: hx(b.wall) });
    for i in 0..4 { let a = i * PI() / 2 + 0.6; o.box([1.55 + cos(a) * 0.34, 5.08, -0.7 + sin(a) * 0.34], [0.1, 0.4, 0.1], "plaster", #{ color: hx(b.wall) }); } dome(o, [1.55, 5.4, -0.7], 0.44, teal);
    for y in [1.6, 3.0] { o.lathe([[0.53, 0], [0.55, 0.12], [0.5, 0.14]], "roof", #{ segs: 12, at: [1.55, y, -0.7], color: teal }); }
    // Pointed doorway, windows, striped awning.
    let arch = |w, h| [[-w, 0], [w, 0], [w, h * 0.62], [w * 0.62, h * 0.86], [0, h], [-w * 0.62, h * 0.86], [-w, h * 0.62]];
    o.plate(arch.call(0.55, 1.6), 0.12, "roof", #{ at: [0, 0.25, 1.2], color: teal }); o.plate(arch.call(0.38, 1.35), 0.14, "timber", #{ at: [0, 0.25, 1.23] });
    for x in [-1.0, 1.0] { o.plate(arch.call(0.2, 0.7), 0.12, "window", #{ at: [x, 0.95, 1.18] }); }
    for x in [-0.85, 0.15] { o.plate(arch.call(0.17, 0.6), 0.12, "window", #{ at: [x, 2.45, 0.59] }); }
    for i in 0..3 { o.box([0, 0.12 - i * 0.17, 1.95 + i * 0.28], [1.5, 0.18, 0.4], "plaster", #{ color: hx(0xe3b87a) }); }
    o
}
fn tent(o, x, z, a) {
    let t = object("tent"); let n = 12; let stripes = [hx(0xd8492f), hx(0xfff0d2)];
    for i in 0..n { let u = i * 2 * PI() / n; let v = (i + 1) * 2 * PI() / n; let ring = |r, y| [[cos(u) * r, y, sin(u) * r], [cos(v) * r, y, sin(v) * r]];
        t.grid([ring.call(1.72, 1.02), ring.call(1.65, 1.3), ring.call(0.75, 1.85), ring.call(0.05, 2.6)], "cloth", #{ away: [0, 0.6, 0], color: stripes[i % 2] });
        if i != 2 && i != 3 { t.grid([ring.call(1.5, -0.1), ring.call(1.55, 1.28)], "cloth", #{ away: [0, 0.6, 0], color: shade(hx(0xf6dcae), if i % 2 == 0 { 1.0 } else { 0.93 }) }); } }
    t.lathe([[1.5, 0.04], [0, 0.05]], "cloth", #{ segs: 12, color: hx(0xa8443a) }); t.tube([[0, 0, 0], [0, 2.95, 0]], 0.05, "timber", #{ segs: 5 });
    t.plate([[0, 0], [0, 0.32], [0.6, 0.16]], 0.03, "cloth", #{ at: [0, 2.6, 0], color: hx(0x2f9aa0) });
    o.add(t, #{ at: on_ground(x, z), rot: [0, a, 0] });
}
fn ruins(o) {
    // Broken colonnade; the last column lies in the sand.
    let c = hx(0xf3dbb0);
    for q in [[4.6, 2.9, 2.3], [5.9, 2.9, 2.3], [7.2, 2.9, 1.2]] {
        let p = on_ground(q[0], q[1]); o.box(p + [0, 0.08, 0], [0.78, 0.3, 0.78], "plaster", #{ bevel: 0.04, color: c });
        o.lathe([[0.3, 0.2], [0.25, q[2]], [0, q[2]]], "plaster", #{ segs: 10, flat: true, at: p, color: c }); if q[2] > 2 { o.box(p + [0, q[2] + 0.1, 0], [0.72, 0.24, 0.72], "plaster", #{ bevel: 0.04, color: c }); }
    }
    o.box(on_ground(5.25, 2.9) + [0, 2.68, 0], [2.2, 0.32, 0.6], "plaster", #{ bevel: 0.05, color: shade(c, 0.96) });
    let p = on_ground(6.3, 4.6); o.lathe([[0, 0], [0.28, 0], [0.24, 1.7], [0, 1.7]], "plaster", #{ segs: 10, flat: true, at: p + [-0.8, 0.18, 0.2], rot: [0, 25, -88], color: c });
}
fn dress_desert(o, b, taken) {
    o.add(palace(b), #{ at: on_ground(-4.7, -5.0), rot: [0, 24, 0] });
    tent(o, -3.5, 3.4, -40); ruins(o);
    let p = on_ground(-1.4, 5.7); for i in 0..3 { o.lathe([[0.1, 0], [0.24, 0.2], [0.2, 0.42], [0.1, 0.5], [0.14, 0.6]], "paint", #{ segs: 9, at: p + [i * 0.42, 0, (i % 2) * 0.35], color: hx([0xc8643a, 0x2f9aa0, 0xe0a04a][i]) }); }
    o.box(on_ground(-4.6, 6.4) + [0, 0.04, 0], [1.7, 0.05, 1.0], "cloth", #{ rot: [0, 12, 0], color: hx(0xb8402c) }); o.box(on_ground(-4.6, 6.4) + [0, 0.06, 0], [1.3, 0.05, 0.65], "cloth", #{ rot: [0, 12, 0], color: hx(0xf2c15a) });
    taken += [[-4.7, -5.0, 2.7], [-3.5, 3.4, 2.1], [5.9, 3.4, 2.0], [-1.0, 5.8, 0.8], [-4.6, 6.4, 1.1]];
    let palm = palm_tree(hx(b.trees[0]));
    for q in [[4.6, -0.2, 0], [5.0, -1.6, 130], [0.6, 0.0, 200], [-1.0, 7.0, 250], [2.8, 6.9, 60], [0.9, -5.6, 100], [4.9, -5.4, 20], [7.0, -3.6, 330]] {
        if abs(q[0] - river_x(q[1])) < 1.25 { continue; }
        o.add(palm, #{ at: on_ground(q[0], q[1]), rot: [0, q[2], 0], scale: random(0.95, 1.3) }); taken.push([q[0], q[1], 0.7]);
    }
    taken = scatter(o, taken, [cactus("saguaro", hx(b.trees[0])), cactus("cardon", hx(0x4f9150))], 11, 0.95);
    litter(o, taken, 55, |p| { let k = random(0, 1); if k < 0.4 { tuft(o, p, hx(0xc9b25a)) } else if k < 0.85 { rock(o, p, random(0.1, 0.32), hx(random_pick([0xd98a55, 0xe8b878, 0xc9743f]))) } else { ball(o, p + [0, 0.12, 0], 0.2, "foliage", hx(0x6fae45)); o.crystal(p + [0, 0.28, 0], 0.07, 0.14, "paint", #{ sides: 5, color: hx(0xf0548c) }); } });
}

fn block(name, seed) {
    random_seed(seed);
    let b = global::BIOMES[name]; let o = object(name);
    turf(o, b); strata(o, b); river(o, b, name == "winter");
    // Later steps avoid every circle [x, z, radius] in taken.
    let taken = [];
    for t in [[[-2.7, 0.3], [-0.6, 0.9], [river_x(1.0) - 1.6, 1.0]], [[river_x(1.0) + 1.6, 1.0], [4.9, 2.0], [7.7, 2.0]], [[-2.7, 0.3], [-5.2, 1.0], [-7.8, 0.6]], [[-3.7, -2.6], [-3.9, -3.2]]] { taken += trail(o, b, t, 1.0); }
    hill_steps(o, b); taken += [[-3.0, -0.8, 1.0], [-3.5, -2.0, 1.0], [-2.2, 6.2, 1.2], [3.0, 4.4, 1.3], [0.9, 1.9, 0.6], [river_x(1.0) - 1.75, 0.0, 0.7], [-4.9, 0.1, 0.7]];
    bridge(o, 1.0, "wood");
    lantern(o, river_x(1.0) - 1.75, 0.0); lantern(o, -4.9, 0.1);
    switch name {
        "spring" => dress_spring(o, b, taken), "autumn" => dress_autumn(o, b, taken),
        "winter" => dress_winter(o, b, taken), "desert" => dress_desert(o, b, taken),
    }
    o.finish(#{ ao: 0.7, ao_distance: 1.6, ao_scale: #{ water: 0.3, foam: 0.2, lamp: 0, window: 0.3, snow: 0.7, cloth: 0.4, plaster: 0.45 } });
    let k = global::PITCH / 2;
    o.place([b.at[0] * k, if b.at[1] < 0 { global::LIFT } else { 0.0 }, b.at[1] * k])
}

fn build() { [block("spring", 3), block("autumn", 5), block("winter", 8), block("desert", 13)] }
