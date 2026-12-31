// The clearing of the fight as a painted anime background: old trees, teal mist between the trunks, cloudy sky. The enemy side is +Z and the camera
// stands on +X, so the picture reads like the original screen: hero on the right, forest behind.
const TITLE = "Battle remaster: arena";
const STYLE = "anime";
export const MATERIALS = #{
    ground: #{ color: 0xffffff, roughness: 1.0 },
    grass:  #{ color: 0xffffff, painted: true },
    leaf:   #{ color: 0xffffff, painted: true },
    bark:   #{ color: 0xffffff, painted: true },
    hill:   #{ color: 0xffffff, roughness: 1.0, painted: true },
    mist:   #{ color: 0xffffff, painted: true },
    petal:  #{ color: 0xffffff, painted: true },
    stone:  #{ color: 0xffffff, roughness: 0.9 },
    wood:   #{ color: 0xffffff, roughness: 0.8 },
};
fn green(k, warm) { mix([0.28 * k, 0.47 * k, 0.19 * k], [0.62 * k, 0.74 * k, 0.27 * k], warm) }
// Sun falls into the middle of the clearing, the edge lies under the trees. Broad soft patches, as laid with a wide brush.
fn sun_at(x, z) { smoothstep(8.0, 1.5, hypot(x * 1.1 + 0.6, z * 0.62)) * 0.62 + 0.55 * (fbm(x * 0.45 + 20.0, z * 0.30 + 5.0, 3) - 0.35) }
// Bare earth in long flat patches; 1 in the middle.
fn DIRT() { [[1.6, -3.2, 1.0, 1.9], [2.4, 3.4, 0.9, 1.7], [-1.9, 4.2, 0.8, 1.9], [-3.6, -1.4, 0.55, 1.5], [-0.3, 0.6, 0.7, 1.5], [-4.6, 1.8, 0.4, 1.1], [6.2, -6.2, 1.0, 2.6], [7.4, 1.6, 0.9, 3.0], [5.4, 7.6, 0.9, 2.2], [9.6, -2.8, 0.9, 2.4]] }
fn dirt_at(x, z) { let k = 0.0; for q in DIRT() { let d = hypot((x - q[0]) / q[2], (z - q[1]) / q[3]) + 0.75 * (fbm(x * 2.3 + 9.0, z * 2.3 + 4.0, 6, 4) - 0.5); k = fmax(k, smoothstep(1.0, 0.72, d)); } k }
fn ground() {
    let o = object("ground"); let rows = []; let colors = [];
    let xs = linspace(-70, -12, 24) + linspace(-11.6, -5.2, 30) + linspace(-5.0, 5.0, 90) + linspace(5.2, 14, 40) + linspace(15, 70, 12); let zs = linspace(-60, -13, 18) + linspace(-12, -7.2, 18) + linspace(-7.0, 7.0, 116) + linspace(7.2, 12, 18) + linspace(13, 60, 18);
    for x in xs { let row = []; for z in zs { let far = smoothstep(3.0, 9.0, hypot(x, z * 0.7)); let d = dirt_at(x, z); row.push(vec3(x, 0.006 + far * 0.14 * value_noise(x * 0.4, z * 0.4, 2) - 0.004 * d, z));
        // Brush strokes: long along z, as the picture is wide.
        let stroke = fbm(x * 5.0 + 50.0, z * 1.6 + 50.0, 3) - 0.5; let g = shade(green(0.80, clamp(sun_at(x, z) + 0.35 * stroke, 0.0, 1.0)), 1.0 + 0.30 * stroke);
        let crack = smoothstep(0.035, 0.0, abs(fbm(x * 2.6 + 3.0, z * 2.0 + 8.0, 9, 3) - 0.5)); let e = shade([0.66, 0.54, 0.36], 0.95 + 0.5 * stroke - 0.28 * crack); colors.push(mix(g, e, d * 0.92)); } rows.push(row); }
    o.grid(rows, "ground", #{ along: [0, 1, 0], colors: colors }); o
}
// Tufts: a few wide blades that open like a fan. The foot has the color of the ground, so only the tips draw.
// It returns the points of n blades, five for each.
fn tuft(r, p, h, n) { let v = [];
    for k in 0..n { let a = r.range(0, 6.283); let out = vec3(cos(a), 0, sin(a)); let l = h * r.range(0.6, 1.1); let side = vec3(-sin(a), 0, cos(a)) * (0.007 + 0.05 * h); let mid = p + vec3(0, l * 0.62, 0) + out * (l * 0.22);
        v.push(p - side + out * 0.012); v.push(p + side + out * 0.012); v.push(mid + side * 0.75); v.push(mid - side * 0.75); v.push(p + vec3(0, l, 0) + out * (l * 0.62)); }
    v }
fn grass() {
    let o = object("grass"); let r = rng(21); let v = []; let f = []; let c = []; let spots = [];
    for n in 0..9500 { let u = r.f(); let x = 12.0 - 21.0 * u; let z = r.range(-13, 13); let clump = value_noise(x * 1.1 + 40.0, z * 0.8 + 40.0, 8); if clump < 0.42 { continue; } let d = dirt_at(x, z); if d > 0.35 { continue; }
        let edge = smoothstep(4.0, 9.0, hypot(x, z * 0.8)); spots.push([vec3(x, 0.004, z), (0.06 + 0.12 * clump * r.f() + 0.12 * edge) * (if d > 0.02 { 1.25 } else { 1.0 }), 5, shade(green(0.90, clamp(sun_at(x, z), 0.0, 1.0)), 1.12)]); }
    // High grass at the foot of the first trees.
    for n in 0..700 { let a = radians(r.range(-125, 125)); let d = r.range(7.6, 10.2); spots.push([vec3(3.0 - cos(a) * d, 0.0, sin(a) * d * 1.45), r.range(0.18, 0.42), 7, green(r.range(0.65, 0.9), 0.15)]); }
    for q in spots { let blades = tuft(r, q[0], q[1], q[2]); let i = v.len(); let g = [shade(q[3], 0.90), shade(q[3], 1.03), shade(q[3], 1.26)]; v += blades; for k in 0..q[2] { let j = i + 5 * k; f.push([j, j + 1, j + 2, j + 3]); f.push([j + 3, j + 2, j + 4]); c.push(g[0]); c.push(g[0]); c.push(g[1]); c.push(g[1]); c.push(g[2]); } }
    o.raw(v, f, "grass", #{ colors: c }); o
}
// Fallen leaves, small flowers and pebbles.
fn litter() {
    let o = object("litter"); let r = rng(77); let v = []; let f = []; let c = [];
    for n in 0..420 { let p = vec3(r.range(-6, 11), 0.016, r.range(-11, 11)); let a = r.range(0, 6.283); let l = r.range(0.030, 0.052); let d = vec3(cos(a), r.range(-0.1, 0.3), sin(a)) * l; let s = vec3(-sin(a), r.range(0.0, 0.5), cos(a)) * (l * 0.45); let i = v.len(); let t = mix([0.72, 0.36, 0.14], [0.50, 0.24, 0.12], r.f()); v.push(p - d); v.push(p + s); v.push(p + d); v.push(p - s); f.push([i, i + 1, i + 2, i + 3]); for k in 0..4 { c.push(t); } }
    for n in 0..46 { let a = [[9.0, -6.6], [8.8, 7.0], [-4.6, -4.2], [-5.0, 5.4], [-6.0, 1.0]][n % 5]; let p = vec3(a[0] + r.range(-0.8, 0.8), r.range(0.09, 0.17), a[1] + r.range(-0.9, 0.9)); let t = [[0.98, 0.98, 1.0], [1.0, 0.86, 0.35], [0.80, 0.70, 0.95]][n % 3];
        for k in 0..5 { let e = 6.283 * k / 5.0; let q = vec3(cos(e) * 0.022, 0.006, sin(e) * 0.022); let s = vec3(-sin(e), 0, cos(e)) * 0.011; let i = v.len(); v.push(p); v.push(p + q * 0.6 + s); v.push(p + q); v.push(p + q * 0.6 - s); f.push([i, i + 1, i + 2, i + 3]); c.push([0.95, 0.75, 0.25]); for j in 0..3 { c.push(t); } } }
    o.raw(v, f, "petal", #{ colors: c });
    for n in 0..60 { let p = vec3(r.range(-6, 11.0), 0.012, r.range(-11, 11)); let k = r.range(0.022, 0.060); o.lathe([[0, -0.6 * k], [k, -0.2 * k], [k * 1.05, 0.15 * k], [k * 0.6, 0.55 * k], [0, 0.66 * k]], "stone", #{ segs: 9, at: p, color: shade([0.55, 0.56, 0.53], r.range(0.85, 1.15)) }); }
    o
}
// An old tree: fluted trunk with light and dark strands, roots that crawl over the ground, boughs that show below a
// crown of many small leaf masses, each lit from above. haze: 0 near, 1 lost in the mist.
fn bark(k, haze) { mix(mix([0.20, 0.155, 0.125], [0.54, 0.43, 0.31], k), [0.36, 0.52, 0.47], haze) }
fn limb(o, path, radii, seed, haze) { let p = catmull_rom(path, if haze > 0.0 { 2 } else if radii[0] > 0.4 { 8 } else { 4 }); let n = p.len() - 1; let rows = []; let colors = []; let side = vec3(1, 0, 0.3); let m = if haze > 0.0 { 6 } else if radii[0] > 0.4 { 36 } else { 9 };
    for i in 0..=n { let t = i * 1.0 / n; let d = normalize(p[fmin(i + 1, n).to_int()] - p[fmax(i - 1, 0).to_int()]); let s = normalize(side - d * dot(side, d)); side = s; let q = cross(d, s); let w = interp(t, linspace(0, 1, radii.len()), radii); let row = [];
        for j in 0..=m { let a = 6.283 * (j % m) / m; let strand = value_noise(cos(a) * 2.4 + seed * 3.1 + t * 0.7, sin(a) * 2.4 + t * 1.6, seed); let e = s * cos(a) + q * sin(a); row.push(p[i] + e * (w * (0.86 + 0.30 * strand))); colors.push(bark(clamp(1.35 * strand - 0.20 + 0.25 * e.y, 0.0, 1.0), haze)); } rows.push(row); }
    o.grid(rows, "bark", #{ away: p[n / 2] - side * 0.0, colors: colors }); }
fn tree(seed, cards, roots, haze) {
    let o = object("tree"); let r = rng(seed); let lean = vec3(r.range(-0.3, 0.3), 0, r.range(-0.3, 0.3)); let top = vec3(lean.x, 2.25, lean.z);
    limb(o, [vec3(0, -0.15, 0), vec3(lean.x * 0.1, 0.35, lean.z * 0.1), vec3(lean.x * 0.9, 1.2, lean.z * 0.4), top], [0.62, 0.50, 0.38, 0.32, 0.29, 0.28, 0.30, 0.33], seed, haze);
    for k in 0..roots { let a = 6.283 * k / roots + r.range(-0.25, 0.25); let d = vec3(cos(a), 0, sin(a)); let s = vec3(-d.z, 0, d.x); let l = r.range(0.9, 1.7); limb(o, [d * 0.10 + vec3(0, 0.80, 0), d * 0.36 + vec3(0, 0.32, 0), d * (l * 0.62) + s * r.range(-0.25, 0.25) + vec3(0, 0.07, 0), d * l + s * r.range(-0.4, 0.4) + vec3(0, -0.07, 0)], [0.10, 0.17, 0.12, 0.07, 0.03], seed + k + 1, haze); }
    let balls = []; let count = 15;
    for k in 0..count { let ring = if k < 7 { 0 } else if k < 12 { 1 } else { 2 }; let a = k * 2.4 + r.range(-0.3, 0.3); let d = [1.55, 1.05, 0.35][ring] * r.range(0.85, 1.15); balls.push([top + vec3(cos(a) * d, [0.45, 1.25, 2.00][ring] + r.range(-0.2, 0.25), sin(a) * d), r.range(0.68, 0.92)]); }
    for k in 0..6 { let c = balls[k][0]; limb(o, [top - vec3(0, 0.35, 0), lerp(top, c, 0.45) + vec3(0, 0.05, 0), c], [0.17, 0.11, 0.08, 0.04], seed + 20 + k, haze); }
    let lit = |p, d, tone| { let k = clamp(0.52 + 0.55 * d.y + 0.16 * d.x, 0.0, 1.0) * lerp(0.50, 1.0, smoothstep(2.2, 4.6, p.y)); let g = mix([0.10, 0.23, 0.13], [0.24, 0.42, 0.17], smoothstep(0.05, 0.45, k)); g = mix(g, [0.50, 0.63, 0.24], smoothstep(0.42, 0.88, k + tone)); mix(g, [0.38, 0.56, 0.48], haze) };
    for b in balls { let rows = []; let colors = []; for e in linspace(-88, 88, 6) { rows.push(linspace(0, 360, 10).map(|a| { let d = vec3(cos(radians(e)) * sin(radians(a)), sin(radians(e)), cos(radians(e)) * cos(radians(a))); b[0] + vec3(d.x, 0.82 * d.y, d.z) * (b[1] * 0.74) })); for i in 0..10 { colors.push(shade(lit.call(b[0], vec3(0, sin(radians(e)), 0), -0.10), 0.90)); } } o.grid(rows, "leaf", #{ away: b[0], colors: colors }); }
    let v = []; let f = []; let c = []; let big = if cards < 2000 { 1.55 } else { 1.0 };
    for n in 0..cards { let b = balls[n % count]; let e = r.range(-0.80, 1.0); let a = r.range(0, 6.283); let q = (1.0 - e * e) ** 0.5; let d = vec3(q * cos(a), e, q * sin(a)); let p = b[0] + vec3(d.x, d.y * 0.82, d.z) * (b[1] * r.range(0.82, 1.10));
        let buried = false; for m in balls { if m != b && length(p - m[0]) < m[1] * 0.76 { buried = true; } } if buried { continue; }
        // Leaves lie on the mass like scales and hang a little: tip down and out.
        let t = normalize(vec3(r.range(-0.7, 0.7), -0.75, r.range(-0.7, 0.7)) + d * 0.35); let s = normalize(cross(d, t)); let w = r.range(0.085, 0.145) * big; let i = v.len(); let g = lit.call(p, d, r.range(-0.16, 0.16));
        v.push(p - t * w); v.push(p + s * (w * 0.52) + d * 0.02); v.push(p + t * w + d * 0.05); v.push(p - s * (w * 0.52) + d * 0.02); f.push([i, i + 1, i + 2, i + 3]); for j in 0..4 { c.push(shade(g, if j == 2 { 1.08 } else { 0.97 })); } }
    o.raw(v, f, "leaf", #{ colors: c }); o
}
fn forest() {
    let o = object("forest"); let kinds = [tree(1, 3700, 8, 0.0), tree(2, 3700, 7, 0.0), tree(5, 3700, 9, 0.0)]; let r = rng(4);
    // One row closes the clearing; nothing stands between it and the fight.
    for k in 0..15 { let a = radians(lerp(-112, 112, k / 14.0) + r.range(-2.5, 2.5)); let d = 9.8 + r.range(-0.8, 0.8); o.add(kinds[k % 3], #{ at: [3.0 - cos(a) * (d + 2.2), 0, sin(a) * d * 1.6], rot: [0, r.range(0, 360), 0], scale: r.range(0.88, 1.10) }); }
    // Behind them the wood fades: each row paler and more teal, as sheets of a painted background.
    for q in [[13.8, 24, 0.34, 8], [17.0, 28, 0.62, 9]] { let kind = tree(q[3], 520, 4, q[2]); for k in 0..q[1] { let a = radians(lerp(-124, 124, k * 1.0 / (q[1] - 1)) + r.range(-3, 3)); let d = q[0] + r.range(-0.7, 0.7); o.add(kind, #{ at: [3.0 - cos(a) * (d + 1.5), 0, sin(a) * d * 1.5], rot: [0, r.range(0, 360), 0], scale: r.range(1.0, 1.2) }); } }
    o
}
// Light mist behind the last trunks with thin stems painted on it, bushes along the edge.
fn mist() {
    let o = object("mist"); let r = rng(8); let rows = []; let colors = []; for y in [-0.3, 0.6, 1.6, 2.8, 4.6] { rows.push(linspace(-180, 180, 72).map(|a| vec3(3.0 - cos(radians(a)) * 23.0, y, sin(radians(a)) * 31.0))); for i in 0..72 { colors.push(mix([0.42, 0.60, 0.50], [0.30, 0.47, 0.42], smoothstep(0.8, 4.0, y))); } } o.grid(rows, "mist", #{ toward: [0, 1, 0], colors: colors });
    for n in 0..110 { let a = radians(r.range(-175, 175)); let d = r.range(19.6, 22.2); let c = vec3(3.0 - cos(a) * d, 0, sin(a) * d * 1.36); let w = r.range(0.12, 0.26); let e = vec3(sin(a), 0, cos(a)) * w; o.grid([[c - e * 1.8, c + e * 1.8], [c - e + vec3(0, 0.6, 0), c + e + vec3(0, 0.6, 0)], [c - e * 0.8 + vec3(0, 4.4, 0), c + e * 0.8 + vec3(0, 4.4, 0)]], "mist", #{ toward: [0, 1, 0], color: mix([0.27, 0.45, 0.41], [0.36, 0.55, 0.48], r.f()) }); }
    let v = []; let f = []; let c = [];
    for n in 0..34 { let a = radians(r.range(-120, 120)); let d = r.range(9.4, 12.0); let at = vec3(3.0 - cos(a) * (d + 1.0), 0.1, sin(a) * d * 1.5); let k = r.range(0.45, 0.85); for j in 0..150 { let e = r.f(); let b = r.range(0, 6.283); let q = (1.0 - e * e) ** 0.5; let n2 = vec3(q * cos(b), e, q * sin(b)); let p = at + vec3(n2.x * 1.3, n2.y * 0.8, n2.z * 1.3) * (k * r.range(0.8, 1.1)); let t = normalize(n2 + vec3(r.range(-0.5, 0.5), 0.5, r.range(-0.5, 0.5))); let s = normalize(cross(n2, t + vec3(0.1, 0, 0.2))); let w = 0.10; let i = v.len(); v.push(p - t * w); v.push(p + s * (w * 0.45)); v.push(p + t * w); v.push(p - s * (w * 0.45)); f.push([i, i + 1, i + 2, i + 3]); let g = mix([0.12, 0.26, 0.15], [0.38, 0.54, 0.22], clamp(e * 0.9 + r.range(-0.2, 0.2), 0.0, 1.0)); for m in 0..4 { c.push(g); } } }
    o.raw(v, f, "leaf", #{ colors: c }); o
}
// Wooded hills, then two pale ranges.
fn mountains() {
    let o = object("mountains"); let n = 0;
    for q in [[60.0, 13.0, [0.12, 0.30, 0.21], 3.0], [96.0, 19.0, [0.20, 0.42, 0.40], 2.6], [150.0, 31.0, [0.36, 0.55, 0.62], 2.2]] { n += 1; let rows = []; let colors = [];
        for i in 0..=22 { let t = i / 22.0; let row = []; for k in 0..=440 { let a = radians(lerp(-180, 180, k / 440.0)); let ridge = 0.55 + 0.95 * (fbm(a * q[3] + 11.0 * n, 3.0, 20 + n, 5) - 0.32) + (if n == 1 { 0.05 * abs(sin(a * 120.0 + 3.0 * sin(a * 31.0))) } else { 0.05 * fbm(a * 24.0, 7.0 * n, 50 + n, 3) }); let fold = fbm(a * 14.0 + 1.2 * t, t * 2.4 - a * 5.0, 40 + n, 4);
            let h = q[1] * ridge * t ** 0.85; let d = q[0] + t * 16.0 + 6.0 * (fold - 0.5) * (1.0 - t); row.push(vec3(-cos(a) * d, h - 0.5, sin(a) * d)); let blot = if n == 1 { value_noise(a * 160.0, t * 13.0, 70) } else { fold }; colors.push(shade(q[2], 0.88 + 0.16 * t + (if n == 1 { 0.26 } else { 0.07 }) * smoothstep(0.42, 0.62, blot))); } rows.push(row); }
        o.grid(rows, "hill", #{ toward: [0, 30, 0], colors: colors }); }
    o
}
// Boulders with moss on top.
fn rocks() {
    let o = object("rocks"); let r = rng(12);
    for q in [[-4.6, -3.8, 0.50], [-5.1, -3.1, 0.28], [-4.4, -4.6, 0.24], [-5.4, 4.4, 0.62], [-5.9, 3.5, 0.34], [-5.0, 5.3, 0.28], [2.9, -8.9, 0.50], [3.2, -8.2, 0.24], [2.6, 9.0, 0.60], [2.9, 8.2, 0.28], [-3.4, 6.6, 0.24], [9.4, -7.6, 0.55], [9.9, -6.8, 0.26], [9.2, 7.9, 0.62], [9.8, 7.0, 0.30]] {
        let c = vec3(q[0], q[2] * 0.22, q[1]); let rows = []; let colors = []; for e in linspace(-85, 85, 17) { let row = []; for a in linspace(0, 360, 31) { let d = vec3(cos(radians(e)) * sin(radians(a)), sin(radians(e)), cos(radians(e)) * cos(radians(a)));
            // Cut by planes: broad faces with soft edges.
            let k = 1.25; for s in 0..9 { let g = rng(s * 13 + (q[2] * 100.0).to_int()); let n = normalize(vec3(g.range(-1, 1), g.range(-0.3, 1), g.range(-1, 1))); let t = dot(d, n); if t > 0.05 { k = fmin(k, g.range(0.66, 0.92) / t); } } row.push(c + vec3(d.x * 1.25, d.y * 0.78, d.z * 1.25) * (q[2] * k));
            let moss = smoothstep(0.45, 0.85, d.y + 0.7 * (noise3(d * 3.0 + c, 4) - 0.35)); colors.push(mix(shade([0.50, 0.52, 0.49], 0.85 + 0.3 * noise3(d * 5.0 + c, 9)), [0.40, 0.52, 0.20], moss)); } rows.push(row); }
        o.grid(rows, "stone", #{ away: c, colors: colors }); }
    o
}
// The wooden crate of the original.
fn crate(o) {
    let w = 0.36; for q in [[0, 0, 0], [0, 90, 0], [0, 180, 0], [0, 270, 0], [90, 0, 0], [-90, 0, 0]] { let side = object("side");
        for k in -2..=2 { side.box([k * 0.144, 0, w - 0.015], [0.138, 0.70, 0.022], "wood", #{ bevel: 0.005, color: shade([0.55, 0.35, 0.17], 0.88 + 0.07 * ((k * 7 + 21) % 4)) }); }
        for s in [-1, 1] { side.box([0, s * 0.315, w + 0.008], [0.74, 0.095, 0.03], "wood", #{ bevel: 0.007, color: [0.42, 0.25, 0.12] }); side.box([s * 0.325, 0, w + 0.006], [0.09, 0.56, 0.026], "wood", #{ bevel: 0.007, color: [0.45, 0.27, 0.13] }); }
        side.box([0, 0, w + 0.004], [0.09, 0.80, 0.022], "wood", #{ bevel: 0.006, rot: [0, 0, 45], color: [0.42, 0.25, 0.12] }); o.add(side, #{ rot: q }); }
    o
}
fn place() { [ground(), grass(), litter(), forest(), mist(), mountains(), rocks()] }
fn PLACES() { ["ground", "grass", "litter", "forest", "mist", "mountains", "rocks"] }
fn build() { place() }
export const STAGE = #{ size: [1920, 816], camera: #{ from: [8.2, 1.7, 0.6], to: [0, 1.75, 0.6], fov: 34 },
    key: #{ dir: [0.80, 0.78, 0.06], color: [1.0, 0.96, 0.82], power: 1.35 }, ambient: [0.74, 0.79, 0.80],
    sky: #{ top: [0.74, 0.80, 0.88], horizon: [0.95, 0.96, 0.93], smoke: #{ color: [1.0, 1.0, 1.0], power: 1.0, size: 1.0, seed: 4 } }, shafts: #{ dir: [-0.62, 0.95, -0.55], color: [1.0, 0.96, 0.78], power: 0.85, reach: 1.5, seed: 3 },
    floor: #{ color: [0.10, 0.2, 0.08], mirror: 0, ripple: 0 }, fog: #{ color: [0.70, 0.81, 0.78], near: 14, far: 330 }, post: #{ bloom: 0.8, vignette: 0.34, line: 1.0, plain: ["grass", "leaf", "petal", "hill", "mist", "ground", "bark"] } };
