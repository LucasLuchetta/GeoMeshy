// The stage of the original game made again, as one design: the volcano in the middle, basalt columns and fire on the side of the
// fire, spires of ice on the side of the cold, black water glass split by lava between them.
// The camera stands on +X; +Z is the left of the screen.
const TITLE = "Battle remaster: volcano";
const STYLE = "anime";
export const MATERIALS = #{
    far:     #{ color: 0xffffff, painted: true },
    glacier: #{ color: 0xffffff, painted: true },
    cliff:   #{ color: 0xffffff, roughness: 0.9 },
    rime:    #{ color: 0x9be4ff, glow: 0.55 },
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
// Side of a place on the stage: 1 is the realm of ice (right of the screen), 0 the realm of fire.
fn realm(z) { smoothstep(4.0, -4.0, z) }
// Hexagonal column of basalt with a cut edge; hot between the columns near the ground.
fn column(o, x, z, w, tall, turn, tint, hot) {
    let v = []; let f = []; let c = []; let light = normalize(vec3(0.75, 0.25, 0.60)); let ring = |r, y| linspace(0, 300, 6).map(|a| vec3(x + cos(radians(a + turn)) * r, y, z + sin(radians(a + turn)) * r)); let low = ring.call(w, -0.4); let mid = ring.call(w, tall - w * 0.16); let top = ring.call(w * 0.84, tall);
    for k in 0..6 { let j = (k + 1) % 6; let n = normalize(vec3(cos(radians(60.0 * k + 30.0 + turn)), 0, sin(radians(60.0 * k + 30.0 + turn)))); let tone = 0.55 + 0.75 * fmax(0.0, dot(n, light)); let m = v.len();
        v.push(low[k]); v.push(low[j]); v.push(mid[j]); v.push(mid[k]); f.push([m, m + 1, m + 2, m + 3]); let foot = mix(shade(tint, tone * 0.40), [0.95, 0.24, 0.06], hot * 0.62); c.push(foot); c.push(foot); c.push(shade(tint, tone)); c.push(shade(tint, tone));
        v.push(mid[k]); v.push(mid[j]); v.push(top[j]); v.push(top[k]); f.push([m + 4, m + 5, m + 6, m + 7]); for i in 0..4 { c.push(shade(tint, tone * 1.5 + 0.35)); } }
    let m = v.len(); for p in top { v.push(p); c.push(shade(tint, 1.45)); } f.push([m, m + 1, m + 2, m + 3, m + 4, m + 5]); o.raw(v, f, "far", #{ colors: c });
}
fn columns() {
    let o = object("columns"); let r = rng(71);
    // Terraces that rise away from the fight, high at the left edge, low toward the middle. Close columns touch like organ pipes.
    for i in 0..13 { for k in 0..46 { let w = 0.62; let x = -10.5 - i * w * 1.52; let z = 25.0 - k * w * 1.78 + (i % 2) * w * 0.89; let ice = realm(z); if ice > 0.93 { continue; } let far = smoothstep(0, 12, i); let edge = smoothstep(3.0, 13.0, z);
        let wave = fbm(x * 0.16, z * 0.16, 73, 3); let tall = (0.10 + 1.4 * far + 5.4 * edge * (0.25 + 0.75 * far)) * (0.25 + 1.5 * wave) + (0.20 + 1.5 * far) * r.f() ** 2.0; tall *= 1.0 - 0.8 * ice; if tall < 0.12 { continue; }
        column(o, x, z, w, tall, 0.0, mix([0.085, 0.072, 0.120], [0.165, 0.135, 0.195], r.f()), 0.55 * (1.0 - ice) * (1.0 - 0.8 * far)); } }
    // A few alone in front, broken, to give depth.
    for q in [[-5.2, 9.6, 0.50, 2.6], [-5.9, 8.8, 0.46, 1.7], [-4.7, 10.5, 0.52, 3.7], [-6.2, 10.0, 0.50, 4.4], [-5.4, 11.4, 0.55, 5.4], [-7.4, 6.4, 0.42, 1.3], [-8.0, 5.6, 0.40, 0.7], [-8.6, 12.6, 0.60, 6.3]] { column(o, q[0], q[1], q[2], q[3], 12.0 * q[1], [0.120, 0.095, 0.145], 0.50); }
    o
}
// Fires that burn on the terraces.
fn BRAZIERS() { [[-5.2, 2.6, 9.6], [-7.4, 1.3, 6.4], [-4.7, 3.7, 10.5], [-8.6, 6.3, 12.6]] }
fn beacons() { let o = object("beacons"); for p in BRAZIERS() { o.lathe([[0, 0], [0.26, 0.10], [0.34, 0.35], [0.18, 0.85], [0, 1.25]], "flame", #{ segs: 10, at: p }); } o }
// Spire of ice: uneven sides, a shoulder at its own height on each edge, the point off the middle. Lit from the volcano.
fn spire(o, lines, at, dir, w, h, seed, haze) {
    let r = rng(seed); let n = 5 + seed % 2; let v = []; let f = []; let c = []; let z = normalize(dir); let x = normalize(cross(z, vec3(0.31, 0.1, 0.94))); let y = cross(z, x); let P = |a, q, t| at + (x * cos(a) + y * sin(a)) * (w * q) + z * (h * t); let sun = normalize(vec3(0.55, 0.35, 0.75)); let mist = [0.16, 0.13, 0.42];
    let foot = []; let ring = []; for k in 0..n { let a = 6.2832 * (k + r.range(-0.22, 0.22)) / n; let q = r.range(0.80, 1.15); foot.push(P.call(a, q * 0.80, -0.05)); ring.push(P.call(a + 0.08, q, r.range(0.55, 0.82))); } let tip = P.call(r.range(0, 6.28), 0.25, 1.0);
    for k in 0..n { let j = (k + 1) % n; let face = normalize(cross(foot[j] - foot[k], ring[k] - foot[k])); let mid = (foot[k] + foot[j]) * 0.5 - at; if dot(face, mid) < 0.0 { face = face * -1.0; } let lit = clamp(0.5 + 0.62 * dot(face, sun), 0.0, 1.0); let i = v.len();
        let low = mix(mix([0.020, 0.055, 0.260], [0.050, 0.200, 0.560], lit), mist, haze); let high = mix(mix([0.050, 0.200, 0.640], [0.420, 0.820, 1.0], lit), mist, haze); v.push(foot[k]); v.push(foot[j]); v.push(ring[j]); v.push(ring[k]); f.push([i, i + 1, i + 2, i + 3]); c.push(low); c.push(low); c.push(high); c.push(high);
        v.push(ring[k]); v.push(ring[j]); v.push(tip); f.push([i + 4, i + 5, i + 6]); let up = mix(mix([0.140, 0.420, 0.880], [0.780, 0.960, 1.0], lit), mist, haze); c.push(up); c.push(up); c.push(mix([0.90, 0.99, 1.0], mist, haze));
        if haze < 0.35 && lit > 0.42 { lines.tube([foot[k], ring[k], tip], [w * 0.010, w * 0.018, w * 0.006], "rime", #{ segs: 4 }); } }
    o.raw(v, f, "glacier", #{ colors: c });
}
fn glaciers() {
    let o = object("glaciers"); let e = object("rime"); let r = rng(83); let n = 0;
    // Crowns of crystal: each has a tall one in the middle and lower ones that lean away from it.
    for q in [[-15.0, -13.5, 9.5, 0.10], [-12.0, -9.0, 5.2, 0.04], [-19.0, -7.0, 7.4, 0.28], [-10.0, -14.5, 6.4, 0.0], [-24.0, -15.0, 13.0, 0.40], [-26.0, -4.0, 6.0, 0.48], [-30.0, -24.0, 15.0, 0.55], [-17.0, -20.0, 11.5, 0.22], [-6.2, -10.8, 3.6, 0.0], [-32.0, 9.0, 5.0, 0.66], [-34.0, 18.0, 7.0, 0.70], [-14.0, -4.6, 2.6, 0.08]] {
        for k in 0..9 { n += 1; let a = 2.4 * k + q[1]; let d = if k == 0 { 0.0 } else { q[2] * (0.10 + 0.045 * k) }; let h = q[2] * (if k == 0 { 1.0 } else { r.range(0.30, 0.72) * (1.0 - 0.04 * k) }); let lean = if k == 0 { 0.05 } else { r.range(0.18, 0.48) };
            spire(o, e, vec3(q[0] + d * cos(a), -0.1, q[1] + d * sin(a)), vec3(cos(a) * lean, 1.0, sin(a) * lean), h * r.range(0.075, 0.125), h, 900 + n, q[3]); } }
    [o, e]
}
// Angular boulder: a ball cut by planes, each face in one tone.
fn boulder_of(o, c, size, seed, tint) { let rows = []; let colors = []; let g = rng(seed); let cuts = []; for s in 0..11 { cuts.push([normalize(vec3(g.range(-1, 1), g.range(-0.5, 1), g.range(-1, 1))), g.range(0.55, 0.85), g.range(0.6, 1.5)]); }
    for e in linspace(-85, 85, 15) { let row = []; for a in linspace(0, 360, 23) { let d = vec3(cos(radians(e)) * sin(radians(a)), sin(radians(e)), cos(radians(e)) * cos(radians(a))); let k = 1.2; let tone = 1.0; for q in cuts { let t = dot(d, q[0]); if t > 0.05 && q[1] / t < k { k = q[1] / t; tone = q[2]; } } row.push(c + vec3(d.x * 1.1, d.y * 0.95, d.z * 1.1) * (size * k)); colors.push(shade(tint, tone)); } rows.push(row); } o.grid(rows, "cliff", #{ away: c, colors: colors }); }
// Loose stones on the field: black on the side of the fire, ice on the other.
fn cliffs() {
    let o = object("cliffs"); let r = rng(23);
    for k in 0..46 { let x = r.range(-9.5, 2.6); let z = r.range(-10, 10); let s = r.range(0.03, 0.13) * (if x < -4.0 { 2.0 } else { 1.0 }); if x > -1.3 && x < 1.2 { continue; } boulder_of(o, vec3(x, s * 0.3, z), s, 300 + k, mix([0.115, 0.080, 0.105], [0.09, 0.26, 0.56], realm(z) * r.f())); }
    o
}
fn scene() { [volcano(), eruption(), ranges(), columns(), beacons(), cliffs()] + glaciers() }
fn SCENES() { ["volcano", "eruption", "ranges", "columns", "beacons", "cliffs", "glaciers", "rime"] }
fn build() { scene() }
export const STAGE = #{ size: [1280, 720], camera: #{ from: [9.0, 0.6, 0.0], to: [0, 2.2, 0.6], fov: 46 },
    key: #{ dir: [0.80, 0.62, 0.35], color: [1.0, 0.95, 0.92], power: 1.24 }, ambient: [0.60, 0.50, 0.80],
    rims: [#{ dir: [-0.7, 0.40, 0.65], color: [1.0, 0.36, 0.12], power: 1.35 }, #{ dir: [-0.6, 0.45, -0.75], color: [0.25, 0.65, 1.0], power: 1.25 }],
    sky: #{ top: [0.022, 0.026, 0.105], horizon: [0.62, 0.130, 0.200], stars: 0.6, smoke: #{ color: [0.46, 0.09, 0.24], power: 1.1, size: 1.3, seed: 4 } },
    floor: #{ color: [0.045, 0.038, 0.070], mirror: 0.42, ripple: 0.45, cracks: #{ color: [1.0, 0.34, 0.08], cell: 1.9, width: 0.010, at: [-1.0, 0, 0], reach: 9.0 } },
    fog: #{ color: [0.34, 0.075, 0.19], near: 18, far: 260 }, sparks: #{ count: 260, color: [1.0, 0.50, 0.16], size: 0.009, low: [-6, 0.0, -7], high: [3.5, 5, 7], seed: 3 },
    fires: [#{ on: "eruption", light: 0.0, sparks: 0, lick: 1.5, power: 1.1 }, #{ on: "beacons", light: 0.5, sparks: 10, lick: 1.6 }], post: #{ bloom: 0.95, vignette: 0.42, line: 1.2, plain: ["far", "glacier"] } };
