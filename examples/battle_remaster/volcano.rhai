// The stage of the original game made again: a volcano in eruption under a red sky, blue glaciers, dark earth split by lava.
// The camera stands on +X; +Z is the left of the screen.
const TITLE = "Battle remaster: volcano";
const STYLE = "anime";
export const MATERIALS = #{
    far:     #{ color: 0xffffff, painted: true },
    glacier: #{ color: 0xffffff, painted: true },
    cliff:   #{ color: 0xffffff, roughness: 0.9 },
    lava:    #{ color: 0xff5a18, glow: 1.0 },
    flame:   #{ color: 0xff8a2a, glow: 1.0 },
};
fn CONE() { vec3(-92, -2, 27) }
fn SLOPE() { [[60, 0], [42, 6.0], [27, 14.5], [15.5, 25], [8.6, 34], [7.0, 36.5], [5.2, 35.0]] }
fn slope_at(t) { let p = SLOPE(); let k = clamp(t, 0.0, 0.9999) * 5.0; let i = k.to_int(); let u = k - i; [lerp(p[5 - i][0], p[4 - i][0], u), lerp(p[5 - i][1], p[4 - i][1], u)] }
fn cone_at(a, t, up) { let q = slope_at(t); let rib = 1.0 + 0.10 * t * (fbm(a * 7.0, t * 2.0, 5, 3) - 0.5) + 0.03 * sin(a * 23.0 + 5.0 * t); CONE() + vec3(cos(a) * q[0] * rib + up, q[1] + up * 0.6, sin(a) * q[0] * rib) }
fn volcano() {
    let o = object("volcano"); let rows = []; let colors = [];
    for i in 0..=26 { let t = i / 26.0; let row = []; for k in 0..=150 { let a = 6.2832 * k / 150.0; row.push(cone_at(a, t, 0.0)); let rib = fbm(a * 16.0 + 1.5 * t, t * 3.0, 9, 4); let hot = smoothstep(0.45, 0.0, t);
        let c = mix([0.085, 0.045, 0.125], [0.30, 0.13, 0.27], smoothstep(0.38, 0.66, rib)); colors.push(mix(c, [0.85, 0.17, 0.08], hot * (0.25 + 0.65 * smoothstep(0.40, 0.7, rib)))); } rows.push(row); }
    o.grid(rows, "far", #{ toward: [1, 1, 0], colors: colors });
    // Lava runs down from the rim, forks, and thins out.
    let r = rng(6);
    for n in 0..17 { let a = lerp(-1.25, 1.25, (n + r.f()) / 17.0); let long = r.range(0.30, 0.95); let wide = r.range(0.30, 0.75); let path = []; let radii = []; for i in 0..=16 { let u = i / 16.0; path.push(cone_at(a + 0.16 * (fbm(u * 4.0, n * 3.0, 12, 3) - 0.5) * (1.0 + u), 0.01 + u * long, 0.12)); radii.push(wide * (1.0 - u) ** 0.7 * (0.75 + 0.5 * r.f()) + 0.04); } o.tube(path, radii, "lava", #{ segs: 5 }); }
    o
}
fn eruption() { let o = object("eruption"); let c = CONE() + vec3(0, 34.0, 0); for q in [[0.0, 6.6, 21.0], [4.5, 4.0, 12.0], [-4.6, 4.2, 13.5]] { o.lathe([[0, 0], [q[1] * 0.7, q[2] * 0.08], [q[1], q[2] * 0.30], [q[1] * 0.55, q[2] * 0.70], [0, q[2]]], "flame", #{ segs: 12, at: c + vec3(0, 0, q[0]) }); } o }
// Long dark range with rivers of fire.
fn range_h(z, n) { 7.0 + 10.0 * fbm(z * 0.035 + 7.0 * n, 2.0 * n, 31 + n, 4) }
fn ranges() {
    let o = object("ranges");
    for n in 0..2 { let x = [-128.0, -78.0][n]; let k0 = [1.35, 0.52][n]; let rows = []; let colors = [];
        for i in 0..=8 { let t = i / 8.0; let row = []; for k in 0..=240 { let z = lerp(-150, 150, k / 240.0); let fold = fbm(z * 0.16 + t, t * 2.0, 41 + n, 3); row.push(vec3(x - 14.0 * t + 6.0 * fold, -2.0 + range_h(z, n) * k0 * t ** 0.9, z)); colors.push(mix([[0.20, 0.06, 0.15], [0.055, 0.040, 0.105]][n], [[0.50, 0.12, 0.17], [0.17, 0.10, 0.22]][n], smoothstep(0.42, 0.62, fold) * t)); } rows.push(row); }
        o.grid(rows, "far", #{ toward: [1, 1, 0], colors: colors }); }
    let r = rng(15);
    for n in 0..13 { let z = lerp(-95, 8, (n + 0.6 * r.f()) / 13.0); let path = []; let radii = []; for i in 0..=10 { let u = i / 10.0; let q = z + 11.0 * u * r.range(0.8, 1.0) + 1.4 * sin(u * 9.0 + n); let t = 1.0 - 0.62 * u; path.push(vec3(-127.0 - 14.0 * t + 4.5, -1.2 + range_h(q, 0) * 1.35 * t ** 0.9, q)); radii.push(0.46 * (1.0 - u) + 0.08); } o.tube(path, radii, "lava", #{ segs: 5 }); }
    o
}
// Ice cut in broad faces; each face has one of five blues, by how it looks at the light.
fn ice_h(x, z) {
    let left = smoothstep(2.5, 9.0, z) * smoothstep(48.0, 36.0, z); let right = smoothstep(-5.0, -11.0, z) * smoothstep(-52.0, -40.0, z); let dome = 0.62 * smoothstep(7.5, 1.0, abs(z + 3.0));
    let ridge = 1.0 - abs(2.0 * fbm(z * 0.13 + 3.0, x * 0.10, 61, 3) - 1.0); let front = smoothstep(-19.0, -31.0, x);
    fmax(fmax(left, right), dome) * front * (1.6 + 5.6 * ridge ** 1.6 + 1.5 * value_noise(z * 0.7, x * 0.5, 62)) - 0.25
}
fn glaciers() {
    let o = object("glaciers"); let nz = 118; let nx = 11; let at = [];
    for i in 0..=nx { let row = []; for k in 0..=nz { let j = rng(i * 1000 + k); let x = -19.0 - 1.55 * i + j.range(-0.55, 0.55); let z = lerp(-54, 50, k * 1.0 / nz) + j.range(-0.34, 0.34); row.push(vec3(x, ice_h(x, z), z)); } at.push(row); }
    let light = normalize(vec3(0.42, 0.72, 0.55)); let v = []; let f = []; let c = []; let blues = [[0.035, 0.085, 0.42], [0.06, 0.20, 0.72], [0.10, 0.36, 0.95], [0.22, 0.58, 1.0], [0.56, 0.86, 1.0]];
    for i in 0..nx { for k in 0..nz { let q = [at[i][k], at[i][k + 1], at[i + 1][k + 1], at[i + 1][k]]; for t in [[0, 1, 2], [0, 2, 3]] { let p = t.map(|m| q[m]); if fmax(p[0].y, fmax(p[1].y, p[2].y)) < 0.02 { continue; } let n = normalize(cross(p[1] - p[0], p[2] - p[0])); if n.y < 0.0 { n = n * -1.0; } let w = clamp(dot(n, light) * 1.30 - 0.30, 0.0, 0.999); let b = blues[(w * 5.0).to_int()]; let dome = abs(p[0].z + 3.0) < 6.0; if dome { b = shade(blues[(w * 3.2).to_int()], 0.8); } let m = v.len(); for g in p { v.push(g); c.push(shade(b, 0.72 + 0.34 * smoothstep(0.0, 4.5, g.y))); } f.push([m, m + 1, m + 2]); } } }
    o.raw(v, f, "glacier", #{ colors: c }); o
}
// Angular boulder: a ball cut by planes.
fn boulder_of(o, c, size, seed, tint) { let rows = []; let colors = []; let g = rng(seed); let cuts = []; for s in 0..13 { cuts.push([normalize(vec3(g.range(-1, 1), g.range(-0.5, 1), g.range(-1, 1))), g.range(0.60, 0.90)]); }
    for e in linspace(-85, 85, 15) { let row = []; for a in linspace(0, 360, 23) { let d = vec3(cos(radians(e)) * sin(radians(a)), sin(radians(e)), cos(radians(e)) * cos(radians(a))); let k = 1.2; for q in cuts { let t = dot(d, q[0]); if t > 0.05 { k = fmin(k, q[1] / t); } } row.push(c + vec3(d.x * 1.1, d.y * 0.95, d.z * 1.1) * (size * k)); colors.push(shade(tint, 0.72 + 0.55 * noise3(d * 3.0 + c, 9))); } rows.push(row); } o.grid(rows, "cliff", #{ away: c, colors: colors }); }
fn cliffs() {
    let o = object("cliffs"); let r = rng(23); let n = 0;
    // Heaps at both ends of the screen, a low line at the foot of the ice, loose stones on the field.
    for side in [1.0, -1.0] { for k in 0..26 { let u = r.f(); let z = side * (11.5 + 8.0 * u); let x = -13.0 + r.range(-3.0, 3.4); let s = r.range(0.7, 1.7) * (0.55 + 0.75 * u); n += 1; boulder_of(o, vec3(x, s * 0.35 + r.f() * 1.7 * u * u, z), s, n, mix([0.20, 0.125, 0.09], [0.36, 0.25, 0.17], r.f())); } }
    for k in 0..46 { let z = lerp(-24, 24, (k + r.f()) / 46.0); let s = r.range(0.25, 0.95); n += 1; boulder_of(o, vec3(-17.0 + r.range(-1.4, 1.0), s * 0.2, z), s, n, mix([0.10, 0.065, 0.075], [0.23, 0.15, 0.12], r.f())); }
    for k in 0..64 { let x = r.range(-13.0, 3.2); let z = r.range(-11, 11); let s = r.range(0.03, 0.16) * (if x < -4.0 { 1.9 } else { 1.0 }); if x > -1.1 && x < 1.0 { continue; } n += 1; boulder_of(o, vec3(x, s * 0.3, z), s, n, mix([0.13, 0.085, 0.07], [0.27, 0.18, 0.13], r.f())); }
    o
}
fn scene() { [volcano(), eruption(), ranges(), glaciers(), cliffs()] }
fn SCENES() { ["volcano", "eruption", "ranges", "glaciers", "cliffs"] }
fn build() { scene() }
export const STAGE = #{ size: [1280, 720], camera: #{ from: [9.0, 0.6, 0.0], to: [0, 2.2, 0.6], fov: 46 },
    key: #{ dir: [0.80, 0.62, 0.35], color: [1.0, 0.95, 0.92], power: 1.24 }, ambient: [0.60, 0.50, 0.80],
    rims: [#{ dir: [-0.7, 0.40, 0.65], color: [1.0, 0.36, 0.12], power: 1.35 }, #{ dir: [-0.6, 0.45, -0.75], color: [0.25, 0.65, 1.0], power: 1.25 }],
    sky: #{ top: [0.060, 0.030, 0.150], horizon: [0.80, 0.11, 0.10], smoke: #{ color: [0.62, 0.09, 0.15], power: 1.3, size: 1.1, seed: 4 } },
    floor: #{ color: [0.125, 0.070, 0.050], mirror: 0.10, ripple: 0.85, cracks: #{ color: [1.0, 0.34, 0.08], cell: 1.7, width: 0.014, at: [-1.0, 0, 0], reach: 9.0 } },
    fog: #{ color: [0.42, 0.07, 0.13], near: 16, far: 260 }, sparks: #{ count: 260, color: [1.0, 0.50, 0.16], size: 0.009, low: [-6, 0.0, -7], high: [3.5, 5, 7], seed: 3 },
    fires: [#{ on: "eruption", light: 0.0, sparks: 0, lick: 1.5, power: 1.1 }], post: #{ bloom: 0.95, vignette: 0.42, line: 1.2, plain: ["far", "glacier"] } };
