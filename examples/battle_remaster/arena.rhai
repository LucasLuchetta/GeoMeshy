// The meadow of the fight: old forest, mountains, tall grass. The enemy side is +Z and the camera
// stands on +X, so the picture reads like the original screen: hero on the right, forest behind.
const TITLE = "Battle remaster: arena";
const STYLE = "anime";
export const MATERIALS = #{
    ground: #{ color: 0xffffff, roughness: 1.0 },
    grass:  #{ color: 0xffffff, painted: true },
    leaf:   #{ color: 0xffffff, roughness: 0.9 },
    bark:   #{ color: 0xffffff, roughness: 0.95 },
    hill:   #{ color: 0xffffff, roughness: 1.0, painted: true },
    cloud:  #{ color: 0xffffff, painted: true },
    stone:  #{ color: 0xffffff, roughness: 0.9 },
    wood:   #{ color: 0xffffff, roughness: 0.8 },
    label:  #{ color: 0xd23a34, roughness: 0.6 },
    milk:   #{ color: 0xf6f6fa, roughness: 0.3 },
};
fn green(k, dry) { mix([0.20 * k, 0.50 * k, 0.15 * k], [0.50 * k, 0.56 * k, 0.18 * k], dry * 0.75) }
fn dry_at(x, z) { smoothstep(0.52, 0.80, value_noise(x * 0.35 + 30.0, z * 0.35 + 9.0, 5)) }
fn ground() {
    let o = object("ground"); let rows = []; let colors = [];
    // Fine near the fight, coarse far away. It covers the floor of the stage, which would mirror the sky.
    let xs = linspace(-70, -12, 24) + linspace(-11.5, 9, 60) + linspace(10, 70, 12); let zs = linspace(-60, -13, 18) + linspace(-12, 12, 66) + linspace(13, 60, 18);
    for x in xs { let row = []; for z in zs { let far = smoothstep(3.0, 9.0, hypot(x, z * 0.7)); row.push(vec3(x, 0.006 + far * 0.10 * value_noise(x * 0.4, z * 0.4, 2), z));
        colors.push(shade(green(0.62 + 0.45 * fbm(x * 0.8 + 50.0, z * 0.8 + 50.0, 3), dry_at(x, z)), 1.0)); } rows.push(row); }
    o.grid(rows, "ground", #{ along: [0, 1, 0], colors: colors }); o
}
// Blades of three triangles, brighter at the tip, in one mesh.
fn grass() {
    let o = object("grass"); let r = rng(21); let v = []; let f = []; let c = [];
    for n in 0..25000 {
        let u = r.f(); let x = 4.6 - 13.0 * u ** 0.85; let z = r.range(-9.5, 9.5); let near = hypot(x, z);
        let clump = value_noise(x * 1.3 + 40.0, z * 1.3 + 40.0, 8); if clump < 0.30 && near < 8.0 { continue; }
        let h = (0.055 + 0.17 * clump * r.f() + 0.05 * smoothstep(3.5, 8.0, near)) * (0.55 + 0.45 * smoothstep(0.3, 1.6, near));
        let a = r.range(0, 6.28); let w = 0.006 + 0.0011 * near; let side = vec3(cos(a) * w, 0, sin(a) * w); let lean = vec3(r.range(-0.4, 0.4), 0, r.range(-0.55, 0.15)) * h;
        let p = vec3(x, 0.004, z); let mid = p + vec3(0, h * 0.6, 0) + lean * 0.4; let i = v.len(); let g = green(r.range(0.90, 1.20), dry_at(x, z));
        v.push(p - side); v.push(p + side); v.push(mid + side * 0.7); v.push(mid - side * 0.7); v.push(p + vec3(0, h, 0) + lean);
        f.push([i, i + 1, i + 2, i + 3]); f.push([i + 3, i + 2, i + 4]);
        c.push(shade(g, 0.62)); c.push(shade(g, 0.62)); c.push(shade(g, 0.86)); c.push(shade(g, 0.86)); c.push(shade(g, 1.25));
    }
    o.raw(v, f, "grass", #{ colors: c }); o
}
// An old tree: roots that grip the ground, a leaning trunk, and leaves as cards on several crowns.
fn tree(seed, cards, roots) {
    let o = object("tree"); let r = rng(seed); let dark = [0.27, 0.19, 0.17];
    let lean = vec3(r.range(-0.25, 0.25), 0, r.range(-0.25, 0.25)); let top = vec3(lean.x, 2.05, lean.z);
    o.tube(catmull_rom([vec3(0, -0.15, 0), vec3(lean.x * 0.1, 0.35, lean.z * 0.1), vec3(lean.x * 0.7, 1.2, lean.z * 0.5), top], 5), [0.52, 0.47, 0.42, 0.37, 0.34, 0.32, 0.30, 0.29, 0.28, 0.27, 0.26, 0.26, 0.26, 0.27, 0.28, 0.30], "bark", #{ segs: 12, color: dark });
    for k in 0..roots { let a = 6.283 * k / roots + r.range(-0.25, 0.25); let d = vec3(cos(a), 0, sin(a)); let s = vec3(-d.z, 0, d.x); let l = r.range(0.75, 1.35);
        o.tube(catmull_rom([d * 0.16 + vec3(0, 0.95, 0), d * 0.36 + vec3(0, 0.36, 0), d * (l * 0.65) + s * r.range(-0.15, 0.15) + vec3(0, 0.09, 0), d * l + s * r.range(-0.3, 0.3) + vec3(0, -0.06, 0)], 4), linspace(0.17, 0.035, 13), "bark", #{ segs: 7, color: shade(dark, r.range(0.85, 1.2)) }); }
    let balls = [];
    for k in 0..7 { let a = 0.9 * k + r.range(-0.3, 0.3); let d = if k == 6 { 0.0 } else { r.range(1.0, 1.5) }; let c = top + vec3(cos(a) * d, if k == 6 { 1.95 } else { r.range(0.55, 1.35) }, sin(a) * d); balls.push([c, r.range(0.95, 1.3)]);
        o.tube([top - vec3(0, 0.25, 0), lerp(top, c, 0.5) + vec3(0, -0.1, 0), c], [0.17, 0.10, 0.04], "bark", #{ segs: 6, color: dark }); }
    for b in balls { let rows = linspace(-88, 88, 7).map(|e| linspace(0, 360, 11).map(|a| b[0] + vec3(cos(radians(e)) * sin(radians(a)), 0.8 * sin(radians(e)), cos(radians(e)) * cos(radians(a))) * (b[1] * 0.70))); o.grid(rows, "leaf", #{ away: b[0], color: [0.05, 0.16, 0.06] }); }
    let v = []; let f = []; let c = [];
    for n in 0..cards { let b = balls[n % 7]; let e = r.range(-0.75, 1.0); let a = r.range(0, 6.283); let q = (1.0 - e * e) ** 0.5; let d = vec3(q * cos(a), e, q * sin(a)); let p = b[0] + vec3(d.x, d.y * 0.8, d.z) * (b[1] * r.range(0.72, 1.08));
        // Leaves inside another crown are never seen.
        let buried = false; for m in balls { if m != b && length(p - m[0]) < m[1] * 0.72 { buried = true; } } if buried { continue; }
        let s = normalize(cross(d, vec3(r.range(-1, 1), r.range(-0.3, 1), r.range(-1, 1)))); let t = normalize(cross(d, s)); let w = r.range(0.11, 0.21) * (if cards < 2000 { 1.7 } else { 1.08 }); let i = v.len();
        v.push(p - s * w); v.push(p - t * (w * 0.55) + d * 0.03); v.push(p + s * w - d * 0.05); v.push(p + t * (w * 0.55) + d * 0.03); f.push([i, i + 1, i + 2, i + 3]);
        // Light on the crown, dark underneath: this carries the volume, the cards alone are noise.
        let k = (0.55 + 0.75 * smoothstep(-0.7, 0.95, e) * smoothstep(1.9, 4.3, p.y) + 0.20 * e) * r.range(0.8, 1.2); let g = shade(mix([0.13, 0.36, 0.13], [0.30, 0.50, 0.16], r.f() * 0.6 * smoothstep(0.0, 1.0, e)), k); for j in 0..4 { c.push(g); } }
    o.raw(v, f, "leaf", #{ colors: c }); o
}
fn forest() {
    let o = object("forest"); let kinds = [tree(1, 3600, 8), tree(2, 3600, 7), tree(5, 3600, 9)]; let plain = [tree(8, 950, 5), tree(9, 950, 5)]; let r = rng(4);
    // Rows bend around the meadow: behind the fight on -X, closing at both ends.
    for q in [[9.2, 17, 0], [12.4, 27, 1], [15.6, 30, 2]] { for k in 0..q[1] { let a = radians(lerp(if q[2] == 0 { -118 } else { -172 }, if q[2] == 0 { 118 } else { 172 }, k * 1.0 / (q[1] - 1)) + r.range(-2.5, 2.5) + 3.0 * q[2]); let d = q[0] + r.range(-0.7, 0.7);
        let at = [3.0 - cos(a) * (d + 1.5), 0, sin(a) * d * 1.55]; let kind = if q[2] == 0 { kinds[k % 3] } else { plain[k % 2] };
        o.add(kind, #{ at: at, rot: [0, r.range(0, 360), 0], scale: r.range(0.86, 1.12) + 0.08 * q[2] }); } }
    // Night of the wood behind the last trunks.
    let rows = [-0.2, 1.5, 3.4].map(|y| linspace(-180, 180, 60).map(|a| vec3(3.0 - cos(radians(a)) * 20.0, y, sin(radians(a)) * 28.0))); o.grid(rows, "leaf", #{ toward: [0, 1, 0], color: [0.07, 0.17, 0.13] });
    o
}
fn mountains() {
    let o = object("mountains"); let n = 0;
    for q in [[62.0, 17.0, [0.30, 0.52, 0.30], 4.0, 1.9], [96.0, 31.0, [0.30, 0.48, 0.42], 3.0, 2.4], [150.0, 55.0, [0.36, 0.48, 0.60], 2.6, 3.0]] { n += 1; let rows = []; let colors = [];
        for i in 0..=26 { let t = i / 26.0; let row = []; for k in 0..=600 { let deg = lerp(-180, 180, k / 600.0); let a = radians(deg);
            let ridge = 0.22 + 1.9 * fbm(a * q[3] + 11.0 * n, 3.0, 20 + n, 6) ** 2.4 + 0.10 * abs(fbm(a * 22.0, 7.0 * n, 50 + n, 4) - 0.5); let fold = fbm(a * 9.0 * q[4] + 2.2 * t, t * 3.2 - a * 5.0, 40 + n, 4);
            let h = q[1] * ridge * t ** 0.9 * (1.0 + 0.22 * (fold - 0.5) * (1.0 - t)); let d = q[0] + t * 16.0 + 9.0 * (fold - 0.5) * (1.0 - t); row.push(vec3(-cos(a) * d, h - 0.5, sin(a) * d));
            // Folds painted in two soft tones, lighter toward the crest.
            colors.push(mix(shade(q[2], 0.72), shade(q[2], 1.22), smoothstep(0.42, 0.60, fold) * (0.45 + 0.55 * t))); } rows.push(row); }
        o.grid(rows, "hill", #{ toward: [0, 30, 0], colors: colors }); }
    o
}
// Cumulus banks: heaps of balls painted by hand, white on the lit side, lavender underneath.
fn clouds() {
    let o = object("clouds"); let r = rng(33);
    for q in [[-62, 30, 11], [-34, 41, 8], [-13, 33, 13], [12, 45, 8], [30, 32, 12], [58, 36, 11], [84, 30, 12], [-88, 34, 11], [-108, 30, 9], [108, 33, 9]] {
        let a = radians(q[0]); let d = 235.0; let mid = vec3(-cos(a) * d, d * tan(radians(q[1] * 0.40)), sin(a) * d); let along = vec3(sin(a), 0, cos(a)); let size = q[2] * 1.0;
        for k in 0..26 { let u = r.range(-1.0, 1.0); let tall = (1.0 - u * u); let v = r.f() ** 1.3 * tall; let c = mid + along * (u * size * 2.9) + vec3(0, v * size * 1.15, 0) + normalize(mid) * r.range(-3, 3); let rad = size * (0.34 + 0.36 * tall * r.f()) * (1.0 - 0.3 * v); let rows = []; let colors = [];
            for e in linspace(-88, 88, 13) { let row = []; for g in linspace(0, 360, 21) { let n = vec3(cos(radians(e)) * sin(radians(g)), sin(radians(e)), cos(radians(e)) * cos(radians(g))); let p = c + n * (rad * (0.94 + 0.12 * noise3(n * 2.6 + c * 0.1, 3))); p.y = fmax(p.y, mid.y - size * 0.22 + 0.4 * n.y); row.push(p);
                let light = smoothstep(-0.55, 0.75, n.y * 0.8 + n.x * 0.35 + 0.55 * (p.y - mid.y) / size - 0.25); colors.push(mix([0.62, 0.70, 0.86], [1.0, 0.99, 0.96], light)); } rows.push(row); }
            o.grid(rows, "cloud", #{ away: c, colors: colors }); } }
    o
}
fn rocks() {
    let o = object("rocks"); let r = rng(12);
    for q in [[-4.4, -3.6, 0.42], [-5.0, -3.1, 0.25], [-5.6, 4.6, 0.50], [-6.2, 3.8, 0.30], [2.7, -3.3, 0.22], [2.2, 5.2, 0.28], [-3.4, 6.4, 0.20], [-2.8, 0.7, 0.13]] {
        let rows = linspace(-80, 80, 7).map(|e| linspace(0, 330, 12).map(|a| { let d = vec3(cos(radians(e)) * sin(radians(a)), sin(radians(e)) * 0.72, cos(radians(e)) * cos(radians(a))); let k = 0.72 + 0.6 * noise3(d * 1.6 + vec3(q[0], q[1], 3), 5); vec3(q[0], q[2] * 0.25, q[1]) + d * (q[2] * k) })); let c = vec3(q[0], q[2] * 0.25, q[1]);
        for i in 0..rows.len() { rows[i].push(rows[i][0]); }
        o.grid(rows, "stone", #{ away: c, flat: true, color: shade([0.44, 0.46, 0.46], r.range(0.85, 1.15)) }); }
    o
}
// The wooden crate and the milk bottle that lie around in the original.
fn crate(o) {
    let w = 0.36; for q in [[0, 0, 0], [0, 90, 0], [0, 180, 0], [0, 270, 0], [90, 0, 0], [-90, 0, 0]] { let side = object("side");
        for k in -2..=2 { side.box([k * 0.144, 0, w - 0.015], [0.138, 0.70, 0.022], "wood", #{ bevel: 0.005, color: shade([0.55, 0.35, 0.17], 0.88 + 0.07 * ((k * 7 + 21) % 4)) }); }
        for s in [-1, 1] { side.box([0, s * 0.315, w + 0.008], [0.74, 0.095, 0.03], "wood", #{ bevel: 0.007, color: [0.42, 0.25, 0.12] }); side.box([s * 0.325, 0, w + 0.006], [0.09, 0.56, 0.026], "wood", #{ bevel: 0.007, color: [0.45, 0.27, 0.13] }); }
        side.box([0, 0, w + 0.004], [0.09, 0.80, 0.022], "wood", #{ bevel: 0.006, rot: [0, 0, 45], color: [0.42, 0.25, 0.12] }); o.add(side, #{ rot: q }); }
    o
}
fn bottle() { let o = object("bottle"); let p = #{ at: [2.0, 0.06, -1.5], rot: [90, 65, 0] }; o.lathe([[0, 0], [0.055, 0], [0.060, 0.01], [0.060, 0.15], [0.026, 0.21], [0.026, 0.25], [0, 0.25]], "milk", p + #{ segs: 24 }); o.lathe([[0.0615, 0.045], [0.0615, 0.12]], "label", p + #{ segs: 24 }); o.lathe([[0.030, 0.245], [0.030, 0.275], [0, 0.275]], "label", p + #{ segs: 24 }); o }
fn place() { [ground(), grass(), forest(), mountains(), clouds(), rocks(), bottle()] }
fn build() { place() }
export const STAGE = #{ size: [1920, 816], camera: #{ from: [8.2, 1.7, 0.6], to: [0, 1.75, 0.6], fov: 34 },
    key: #{ dir: [0.55, 0.75, 0.35], color: [1.0, 0.95, 0.84], power: 1.32 }, ambient: [0.62, 0.70, 0.84],
    sky: #{ top: [0.16, 0.42, 0.82], horizon: [0.70, 0.86, 0.97], smoke: #{ color: [1.0, 0.98, 1.0], power: 0.22, size: 1.1, seed: 4 } },
    floor: #{ color: [0.08, 0.2, 0.06], mirror: 0, ripple: 0 }, fog: #{ color: [0.66, 0.82, 0.95], near: 14, far: 260 }, post: #{ bloom: 0.8, vignette: 0.30, line: 1.0, plain: ["grass", "leaf", "cloud", "hill"] } };
