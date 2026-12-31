// Black dragon crouched on a basalt ledge: hide sculpted from distance fields, every scale is geometry.
// Picture: geomeshy photo examples/dragon/dragon.rhai -o dragon.png --light studio --yaw 58 --pitch 1 --zoom 1.35 --exposure 1.4 --size 1200x900 --samples 64
// Model:   geomeshy build examples/dragon/dragon.rhai --out out
// Front is +Z. The head is modeled once in its own space and carried by the end of the neck.
const TITLE = "Black dragon";
const VIEWS = ["front", "side", "40,-6", "150,-15"];
const FINE = vary("fine", 1.0);  // size of the sculpting cells; 2 is a quick draft
const MATERIALS = #{
    hide:     #{ color: 0xffffff, roughness: 0.46 },
    membrane: #{ color: 0xffffff, roughness: 0.50, double_sided: true },
    horn:     #{ color: 0xffffff, roughness: 0.38 },
    tooth:    #{ color: 0xffffff, roughness: 0.28 },
    flesh:    #{ color: 0xffffff, roughness: 0.22 },
    eye:      #{ color: 0xffffff, roughness: 0.08 },
    ember:    #{ color: 0xff6a1c, glow: 1.0 },
    rock:     #{ color: 0x2c2c2e, roughness: 0.9 },
};
const TEXTURES = #{ "ledge/rock": #{ material: "dark-basalt", scale: 0.8, tint: 0xA8A4A6, resolution: 1024 } };

// Colors of the hide: charcoal on top, oxblood in the folds and below.
const COAL = [0.215, 0.198, 0.195];
const SOOT = [0.095, 0.086, 0.088];
const BLOOD = [0.255, 0.062, 0.048];
const ASH = [0.36, 0.31, 0.27];

// ---- Small helpers -------------------------------------------------------------------------

fn mix3(a, b, k) { [lerp(a[0], b[0], k), lerp(a[1], b[1], k), lerp(a[2], b[2], k)] }
fn chain(p, r) { let out = []; for i in 1..p.len() { out.push(sdf::capsule(p[i - 1], p[i], r[i - 1], r[i])); } out }
fn curve(points, n) { catmull_rom(points.map(|p| vec3(p)), n) }

// ---- Pose ----------------------------------------------------------------------------------

// Head space: jaw joint near the origin, muzzle toward +Z, one unit long.
const HEAD = [0.24, 2.66, 1.22]; const HEAD_YAW = 20.0; const HEAD_PITCH = 13.0; const HEAD_SIZE = 1.66;
fn to_world(q) {
    let a = to_radians(global::HEAD_PITCH); let b = to_radians(global::HEAD_YAW); let k = global::HEAD_SIZE;
    let y = (q.y * cos(a) - q.z * sin(a)) * k; let z = (q.y * sin(a) + q.z * cos(a)) * k; let x = q.x * k;
    vec3(x * cos(b) + z * sin(b) + global::HEAD[0], y + global::HEAD[1], z * cos(b) - x * sin(b) + global::HEAD[2])
}
fn to_head(p) {
    let a = to_radians(global::HEAD_PITCH); let b = to_radians(global::HEAD_YAW); let k = global::HEAD_SIZE;
    let x = p.x - global::HEAD[0]; let y = p.y - global::HEAD[1]; let z = p.z - global::HEAD[2];
    let u = x * cos(b) - z * sin(b); let w = x * sin(b) + z * cos(b);
    vec3(u / k, (y * cos(a) + w * sin(a)) / k, (w * cos(a) - y * sin(a)) / k)
}
// The lower jaw turns around its joint.
const GAPE = 27.0;
fn jaw(x, y, z) {
    let a = to_radians(global::GAPE); let h = -0.03; let w = 0.06;
    [x, h + (y - h) * cos(a) - (z - w) * sin(a), w + (y - h) * sin(a) + (z - w) * cos(a)]
}

// Spine from the skull to the root of the tail, with the radius of the body around it.
const SPINE = [[0.20, 2.74, 1.10], [0.10, 2.80, 0.74], [0.02, 2.54, 0.46], [0, 2.10, 0.38], [0, 1.68, 0.26], [0, 1.36, -0.08], [0, 1.20, -0.62], [0, 1.04, -1.18], [0, 0.82, -1.70]];
const SPINE_R = [0.29, 0.31, 0.335, 0.385, 0.46, 0.56, 0.52, 0.44, 0.30];
const NECK_END = 5;
const TAIL = [[0, 0.82, -1.70], [0.25, 0.50, -2.25], [0.95, 0.24, -2.45], [1.70, 0.17, -1.95], [1.98, 0.15, -1.10], [1.86, 0.13, -0.30], [1.72, 0.06, 0.32], [1.70, -0.22, 0.62], [1.78, -0.62, 0.68], [1.95, -0.98, 0.72]];
const TAIL_R = [0.30, 0.25, 0.205, 0.17, 0.14, 0.115, 0.09, 0.07, 0.05, 0.03];


// Samples of a spine: point, tangent toward the tail, dorsal direction, radius, length in radii, side.
fn sample(points, radii, n) {
    let c = curve(points, n); let out = []; let u = 0.0; let last = radii.len() - 1; let side = vec3(1, 0, 0);
    for i in 0..c.len() {
        let t = i * 1.0 / n; let k = min(floor(t).to_int(), last - 1); let r = lerp(radii[k], radii[k + 1], t - k);
        let d = normalize(c[min(i + 1, c.len() - 1)] - c[max(i - 1, 0)]);
        side = normalize(side - d * dot(side, d));
        if i > 0 { u += length(c[i] - c[i - 1]) / r; }
        out.push([c[i], d, cross(side, d), r, u, side]);
    }
    out
}
const BACK = sample(SPINE, SPINE_R, 5);
const WHIP = sample(TAIL, TAIL_R, 5);

// Where a point lies along a spine: [length in radii, angle from the dorsal line, distance / radius].
fn along(line, p) {
    let best = 1e9; let at = 0; let n = line.len();
    for i in range(0, n, 4) { let s = line[i]; let d = length(p - s[0]) / s[3]; if d < best { best = d; at = i; } }
    let mid = at;
    for i in max(0, mid - 3)..min(n, mid + 4) { let s = line[i]; let d = length(p - s[0]) / s[3]; if d < best { best = d; at = i; } }
    let s = line[at]; let q = p - s[0];
    [s[4] + dot(q, s[1]) / s[3], atan2(dot(q, s[5]), dot(q, s[2])), best]
}

// ---- Hide relief ---------------------------------------------------------------------------
// Every relief gives [height 0..1, random number of the scale, 1 inside a scale and 0 in the groove].

// Overlapping shields: each row covers the root of the next one toward the tail.
fn shields(u, a) {
    let row = floor(u) - 1.0;
    for k in 0..2 {
        let y = u - row; let shift = 0.5 * (row.to_int() % 2); let col = floor(a - shift + 0.5); let x = abs(a - shift - col);
        let w = if y > 0.75 { 0.54 * sqrt(max(0.0, 1.0 - ((y - 0.75) / 0.85) ** 2)) } else { 0.54 };
        if (k == 1 || y < 1.6) && x < w {
            let e = x / w; let rim = smoothstep(0.0, 0.22, 1.0 - e);
            return [(0.25 + 0.50 * y / 1.6) * (0.72 + 0.28 * rim) + 0.22 * max(0.0, 1.0 - e * 5.0) * smoothstep(0.1, 0.6, y), hash2(row.to_int(), col.to_int()), rim * (if k == 0 { 1.0 } else { smoothstep(0.95, 1.25, y) * 0.5 + 0.5 })];
        }
        row += 1.0;
    }
    [0.0, 0.5, 0.0]
}

// Broad plates across the throat and the belly.
fn plates(u, a) {
    let y = u - floor(u); let n = floor(u).to_int();
    let lip = 1.0 - smoothstep(0.90, 1.0, y);
    [(0.30 + 0.70 * y) * lip * (1.0 - 0.16 * smoothstep(0.75, 1.0, abs(a))), hash2(n, 3), smoothstep(0.0, 0.14, y) * lip]
}

// Domed pebbles of any size.
fn pebbles(p, size, seed) {
    let c = voronoi3(p / size + vec3(seed, 0, 0)); let g = c.d2 - c.d1; let k = c.cell; let h = hash2(floor(k.x * 57.0).to_int(), floor(k.y * 91.0 + k.z * 37.0).to_int());
    [smoothstep(0.0, 0.42, g) * (0.65 + 0.5 * h), h, smoothstep(0.02, 0.20, g)]
}

fn blend(a, b, k) { if k <= 0.0 { a } else if k >= 1.0 { b } else { [lerp(a[0], b[0], k), if k < 0.5 { a[1] } else { b[1] }, lerp(a[2], b[2], k)] } }

// Relief of the head in head space: [height in meters, random, groove].
fn head_relief(q) {
    let x = abs(q.x);
    let top = smoothstep(0.13, 0.24, q.y + 0.10 * q.z);
    let eye = length(vec3(x, q.y, q.z) - vec3(0.17, 0.175, 0.30));
    let m = []; let amount = 0.0060;
    let lip = q.y - interp(q.z, [0.20, 0.60, 0.95], [-0.048, -0.030, -0.018]);
    if q.z > 0.24 && lip > -0.03 && lip < 0.040 && x > 0.02 { // Lip: one row of square scales.
        let a = (if q.z > 0.93 { 0.93 + (0.075 - x) * 1.2 } else { q.z }) / 0.044; let f = abs(a - floor(a) - 0.5) * 2.0; let e = min(1.0 - f, (0.040 - lip) / 0.022);
        m = [smoothstep(0.0, 0.45, e) * 0.95, hash2(floor(a).to_int(), 8), smoothstep(0.05, 0.25, e)]; amount = 0.0085;
    } else if eye < 0.100 || (q.y < -0.03 && x < 0.12 && q.z > 0.1) || q.z > 0.90 { m = pebbles(q, 0.020, 3.0); amount = 0.0040; }
    else if top + 0.35 * perlin3(q * 5.0) > 0.5 { m = pebbles(vec3(q.x, q.y, q.z * 0.72), 0.052, 5.0); amount = 0.0115; }
    else { m = pebbles(q, 0.031, 9.0); }
    amount *= smoothstep(0.045, 0.085, eye);
    [m[0] * amount * global::HEAD_SIZE, m[1], m[2]]
}
fn step(a, x) { if x < a { 0.0 } else { 1.0 } }

fn spine_relief(s, r, dense) {
    let a = abs(s[1]); let under = step(2.45, a);
    if under > 0.5 { let m = plates(s[0] * 3.4, (PI() - a) / 0.70); return [m[0] * 0.10 * r, m[1], m[2]]; }
    let m = shields(s[0] * dense * 1.05 / 6.2832 , s[1] * dense / 6.2832);
    [m[0] * lerp(0.125, 0.085, smoothstep(0.4, 1.8, a)) * r, m[1], m[2]]
}

fn relief(p, part) {
    if part == "tail" { let s = along(global::WHIP, p); return spine_relief(s, interp(s[0], [0.0, 12.0, 40.0], [0.30, 0.18, 0.05]), 11.0); }
    if part == "limb" { let m = pebbles(p, 0.066, 1.0); return [m[0] * 0.017, m[1], m[2]]; }
    let q = to_head(p); let head = if q.y < -0.62 { 0.0 } else { smoothstep(-0.20, -0.12, q.z + 0.03 * perlin3(p * 9.0)) };
    if head >= 1.0 { return head_relief(q); }
    let s = along(global::BACK, p); let r = interp(s[0], [0.0, 3.0, 6.0, 7.5, 10.0], [0.29, 0.33, 0.46, 0.55, 0.40]);
    let body = spine_relief(s, min(r, 0.44), 22.0);
    // Limbs and flanks leave the pattern of the spine for pebbles.
    let off = step(if abs(s[1]) > 2.45 { 1.90 } else { 1.17 + 0.10 * perlin3(p * 7.0) }, s[2]);
    if off > 0.5 && s[0] > 3.6 { let m = pebbles(p, 0.074, 1.0); body = [m[0] * 0.020, m[1], m[2]]; }
    if head > 0.5 { head_relief(q) } else { body }
}

fn coat(p, n, part) {
    let m = relief(p, part); let c = mix3(global::SOOT, global::COAL, 0.25 + 0.75 * m[1]);
    let under = smoothstep(0.15, 0.85, 0.0 - n.y + 0.5 * perlin3(p * 2.3)) * 0.85;
    if part == "body" {
        let q = to_head(p);
        if q.z > -0.15 && q.y > -0.62 { // The face: blood around the mouth, the eyes and the nostrils.
            let x = abs(q.x); let eye = length(vec3(x, q.y, q.z) - vec3(0.17, 0.175, 0.30));
            under = max(under * 0.7, max(1.0 - smoothstep(0.05, 0.14, eye), 0.75 * smoothstep(0.02, -0.06, q.y) * smoothstep(0.0, 0.3, q.z)));
        } else { let s = along(global::BACK, p); let torso = smoothstep(1.45, 1.10, s[2]); under *= lerp(0.35, 1.0, torso); if abs(s[1]) > 2.4 && torso > 0.5 { under = 0.9; } }
    }
    c = mix3(c, shade(global::BLOOD, 0.55 + 0.6 * m[1]), under);
    if m[1] > 0.93 { c = mix3(c, global::ASH, 0.35); }
    // Grooves stay dark, worn edges catch dust.
    let flesh = mix3([0.085, 0.022, 0.020], [0.03, 0.022, 0.022], 1.0 - under);
    shade(mix3(flesh, c, m[2]), 1.0 + 0.30 * perlin3(p * 45.0) + 0.18 * perlin3(p * 3.0))
}

// Sculpt a field in a box, carve the scales into it and keep the triangles where the relief needs them.
fn skin(o, field, lo, hi, res, part, triangles) {
    let m = sdf::mesh(field, #{ lo: lo, hi: hi, res: res * global::FINE, color: 0xffffff, closed: true });
    carve(o, m, part, triangles);
}
fn carve(o, mesh, part, triangles) {
    let m = mesh.displace(|p, n| relief(p, part)[0] + 0.0011 * perlin3(p * 70.0) + 0.0012 * perlin3(p * 38.0)).decimate_qem((triangles / global::FINE ** 2).to_int());
    o.mesh(m, "hide", #{ color: |p, n| coat(p, n, part) });
}

// ---- Head ----------------------------------------------------------------------------------

fn cap(a, b, ra, rb) { sdf::capsule(a, b, ra, rb) }

fn head_field() {
    let s = global::HEAD_SIZE;
    // One side of the skull; mirrored below.
    let side = sdf::smooth([
        cap([0.140, 0.020, 0.20], [0.058, 0.032, 0.90], 0.074, 0.050),       // upper lip
        cap([0.082, 0.145, 0.36], [0.046, 0.085, 0.88], 0.074, 0.044),       // muzzle
        cap([0.215, 0.040, 0.04], [0.160, 0.075, 0.40], 0.060, 0.032),       // cheek bone
        cap([0.098, 0.190, 0.52], [0.176, 0.258, 0.31], 0.026, 0.042),       // brow
        cap([0.176, 0.258, 0.31], [0.222, 0.300, 0.07], 0.042, 0.056),
        cap([0.125, 0.235, 0.06], [0.190, 0.330, -0.12], 0.092, 0.080),      // horn root
        cap([0.215, 0.110, 0.02], [0.275, 0.120, -0.10], 0.056, 0.048),      // lower horn root
        sdf::ellipsoid([0.050, 0.118, 0.895], [0.036, 0.032, 0.055]),        // nostril
        sdf::ellipsoid([0.178, -0.030, 0.020], [0.072, 0.145, 0.130]),       // jaw muscle
        cap([0.120, -0.055, -0.02], [0.120, -0.24, -0.12], 0.11, 0.10),
    ], 0.035);
    let lids = [];
    let lid = |list, w| { for i in 1..list.len() { lids.push(cap(list[i - 1], list[i], w, w)); } };
    lid.call([[0.158, 0.186, 0.375], [0.187, 0.220, 0.325], [0.194, 0.212, 0.265], [0.186, 0.176, 0.225]], 0.015);
    lid.call([[0.158, 0.180, 0.375], [0.187, 0.143, 0.335], [0.195, 0.132, 0.290], [0.186, 0.160, 0.230]], 0.014);
    lid.call([[0.180, 0.118, 0.37], [0.202, 0.106, 0.30], [0.206, 0.118, 0.22]], 0.013); // bag under the eye
    // Folds that run back from the nostril and over the lip.
    let folds = [
        cap([0.098, 0.090, 0.80], [0.128, 0.110, 0.62], 0.012, 0.016), cap([0.128, 0.110, 0.62], [0.150, 0.135, 0.46], 0.016, 0.012),
        cap([0.110, 0.045, 0.78], [0.150, 0.062, 0.52], 0.010, 0.014), cap([0.150, 0.062, 0.52], [0.180, 0.030, 0.30], 0.014, 0.016),
        cap([0.070, 0.165, 0.76], [0.098, 0.190, 0.56], 0.012, 0.018),
    ];
    let half = sdf::cut(side, sdf::sphere([0.170, 0.177, 0.302], 0.056));
    half = sdf::smooth([half] + lids + folds, 0.014);
    let mid = sdf::smooth([
        sdf::ellipsoid([0, 0.15, 0.08], [0.17, 0.165, 0.25]),
        sdf::ellipsoid([0, 0.042, 0.935], [0.082, 0.066, 0.072]),
        cap([0, 0.215, 0.36], [0, 0.128, 0.88], 0.044, 0.026),
        cap([0, 0.02, 0.00], [0, 0.10, 0.70], 0.10, 0.06),
    ], 0.04);
    let upper = sdf::smooth([sdf::mirror_x(half), mid], 0.030);
    upper = sdf::cut(upper, sdf::mirror_x(sdf::capsule([0.082, 0.122, 0.955], [0.040, 0.108, 0.870], 0.016, 0.020)));
    upper = sdf::cut(upper, sdf::ellipsoid([0, -0.075, 0.50], [0.080, 0.075, 0.42])); // palate

    let j = |x, y, z| jaw(x, y, z);
    let low = sdf::smooth([
        cap(j.call(0.170, -0.075, 0.04), j.call(0.132, -0.090, 0.36), 0.062, 0.046),
        cap(j.call(0.132, -0.090, 0.36), j.call(0.052, -0.080, 0.83), 0.046, 0.038),
        cap(j.call(0.160, -0.145, 0.10), j.call(0.070, -0.132, 0.56), 0.058, 0.030), cap(j.call(0.10, -0.175, 0.02), j.call(0.040, -0.150, 0.36), 0.075, 0.034),
    ], 0.034);
    let floor_of = [];
    for i in 0..9 { let z = 0.12 + i * 0.090; let w = lerp(0.13, 0.03, i / 8.0); floor_of.push(cap(j.call(0.0, -0.118, z), j.call(w, -0.112, z), 0.028, 0.028)); }
    let lower = sdf::smooth([sdf::mirror_x(sdf::smooth([low] + floor_of, 0.04)), sdf::sphere(j.call(0, -0.082, 0.845), 0.046), cap(j.call(0, -0.10, 0.86), j.call(0, -0.165, 0.80), 0.030, 0.018)], 0.025);
    // Skin stretched at the corner of the mouth.
    let web = [];
    for i in 0..4 { let z = 0.13 + i * 0.030; web.push(cap([0.165 - i * 0.004, 0.0, z + 0.04], j.call(0.160 - i * 0.004, -0.06, z), 0.020 - i * 0.003, 0.020 - i * 0.003)); }
    let mouth = sdf::smooth([upper, lower, sdf::mirror_x(sdf::smooth(web, 0.02))], 0.022);
    mouth = sdf::cut(mouth, sdf::ellipsoid([0, -0.105, 0.16], [0.105, 0.080, 0.20]));

    // The first part of the neck, brought into head space, so both meshes meet on one surface.
    let line = curve(global::SPINE, 3).map(|p| to_head(p)); let r = [];
    for i in 0..10 { let t = i / 3.0; let k = min(floor(t).to_int(), 7); r.push(lerp(global::SPINE_R[k], global::SPINE_R[k + 1], t - k) / s); }
    let neck = chain(line.extract(0..10), r);
    sdf::smooth([mouth, sdf::smooth(neck, 0.05 / s)], 0.05)
}

// Two halves that overlap a little: each stays within what decimate_qem takes.
fn head_skin(o) {
    let field = head_field();
    for q in [[-0.30, 0.31, 110000], [0.29, 1.06, 106000]] {
        let m = sdf::mesh(field, #{ lo: [-0.36, -0.62, q[0]], hi: [0.36, 0.44, q[1]], res: 0.0055 * global::FINE, color: 0xffffff, closed: true });
        carve(o, m.map_vertices(|q| to_world(q)), "body", q[2]);
    }
}

fn head_parts(o) {
    let k = global::HEAD_SIZE; let w = |x, y, z| to_world(vec3(x, y, z)); let j = |x, y, z| { let q = jaw(x, y, z); to_world(vec3(q[0], q[1], q[2])) };
    let turned = [global::HEAD_PITCH, global::HEAD_YAW, 0];
    for s in [-1.0, 1.0] {
        // Horns: ringed at the root, darker toward the tip.
        horn(o, [w.call(s * 0.165, 0.30, -0.06), w.call(s * 0.245, 0.43, -0.20), w.call(s * 0.315, 0.52, -0.44), w.call(s * 0.330, 0.55, -0.72), w.call(s * 0.285, 0.64, -0.98)], 0.105 * k, 17.0);
        horn(o, [w.call(s * 0.255, 0.115, -0.04), w.call(s * 0.350, 0.130, -0.17), w.call(s * 0.410, 0.165, -0.34), w.call(s * 0.415, 0.225, -0.50)], 0.062 * k, 12.0);
        horn(o, [w.call(s * 0.215, -0.09, -0.02), w.call(s * 0.290, -0.13, -0.12), w.call(s * 0.330, -0.14, -0.25)], 0.043 * k, 8.0);
        horn(o, [w.call(s * 0.205, 0.26, 0.12), w.call(s * 0.265, 0.325, 0.03), w.call(s * 0.290, 0.350, -0.08)], 0.034 * k, 6.0);
        // Eye: a wet ball with a slit.
        let c = vec3(0.146 * s, 0.176, 0.300); let gaze = normalize(vec3(s * 0.86, -0.04, 0.52));
        let at = to_world(c); let ball = sphere(0.055 * k, 60, 42).move(at); let dir = normalize(to_world(c + gaze) - at); let up = normalize(w.call(0, 1, 0) - w.call(0, 0, 0)); let side = normalize(cross(up, dir)); up = cross(dir, side);
        o.mesh(ball, "eye", #{ color: |p, n| {
            let q = normalize(p - at); let x = dot(q, side); let y = dot(q, up); let r = sqrt(x * x + y * y);
            if r > 0.60 || dot(q, dir) < 0.0 { [0.05, 0.02, 0.015] }
            else if abs(x) < 0.085 * (1.0 - (y / 0.56) ** 2) { [0.004, 0.003, 0.003] }
            else { shade(mix3([1.0, 0.62, 0.10], [0.75, 0.16, 0.03], smoothstep(0.12, 0.60, r)), 0.75 + 0.5 * perlin3(vec3(atan2(y, x) * 9.0, r * 3.0, 1.0))) }
        } });
        // Gums and teeth.
        let up_line = |t| vec3(s * interp(t, [0.0, 0.5, 0.85, 1.0], [0.140, 0.103, 0.064, 0.030]), interp(t, [0.0, 0.6, 1.0], [-0.038, -0.016, -0.006]), interp(t, [0.0, 1.0], [0.27, 0.965]));
        let low_line = |t| vec3(s * interp(t, [0.0, 0.5, 0.88, 1.0], [0.136, 0.106, 0.052, 0.020]), -0.052, interp(t, [0.0, 1.0], [0.27, 0.865]));
        o.tube(linspace(0, 1, 24).map(|t| { let q = up_line.call(t); w.call(q.x * 0.97, q.y + 0.006, q.z) }), linspace(0.016 * k, 0.012 * k, 24), "flesh", #{ segs: 10, color: [0.30, 0.055, 0.050] });
        o.tube(linspace(0, 1, 24).map(|t| { let q = low_line.call(t); j.call(q.x * 0.97, q.y - 0.004, q.z) }), linspace(0.016 * k, 0.012 * k, 24), "flesh", #{ segs: 10, color: [0.30, 0.055, 0.050] });
        for i in 0..15 {
            let t = (i + 0.35 + 0.3 * hash2(i, 5)) / 15.0; let big = [0.5, 0.62, 0.45, 0.85, 0.6, 1.0, 0.55, 0.9, 0.5, 1.15, 0.7, 1.75, 0.65, 1.35, 0.8][i];
            fang(o, |x, y, z| to_world(vec3(x, y, z)), up_line.call(t), 0.062 * big * (0.9 + 0.2 * hash2(i, 9)), -1.0, s);
        }
        for i in 0..13 {
            let t = (i + 0.3 + 0.4 * hash2(i, 6)) / 13.0; let big = [0.4, 0.5, 0.62, 0.45, 0.8, 0.5, 0.75, 0.95, 0.5, 0.8, 1.7, 0.6, 1.0][i];
            fang(o, j, low_line.call(t), 0.058 * big * (0.9 + 0.2 * hash2(i, 19)), 1.0, s);
        }
        // Spikes under the jaw.
        for i in 0..4 { let z = 0.10 + i * 0.13; horn(o, [j.call(s * (0.165 - i * 0.024), -0.125, z), j.call(s * (0.195 - i * 0.026), -0.165, z - 0.03), j.call(s * (0.205 - i * 0.026), -0.200 + i * 0.008, z - 0.09)], (0.026 - 0.003 * i) * k, 3.0); }
    }
    // Keeled plates on the bridge of the muzzle.
    for q in [[0.46, 0.258, 0.050], [0.57, 0.228, 0.062], [0.68, 0.198, 0.072], [0.79, 0.168, 0.060]] {
        horn(o, [w.call(0, q[1] - 0.030, q[0]), w.call(0, q[1] + q[2] * 0.35, q[0] - q[2] * 0.15), w.call(0, q[1] + q[2], q[0] - q[2] * 0.9)], q[2] * 0.42 * k, 0.0);
    }
    // Tongue, lying in the lower jaw and curling at the tip.
    let path = [j.call(0, -0.085, 0.12), j.call(0, -0.060, 0.30), j.call(0.004, -0.045, 0.48), j.call(0.010, -0.040, 0.62), j.call(0.014, -0.012, 0.73)];
    o.sweep(catmull_rom(path, 8), linspace(0, 1, 33).map(|t| [lerp(0.080, 0.012, t ** 2.0) * k, lerp(0.030, 0.007, t) * k]), "flesh", #{ front: w.call(0, 1, 0) - w.call(0, 0, 0), segs: 20, color: [0.32, 0.075, 0.070] });
    // The throat: living heat behind the tongue.
    o.mesh(sphere(1.0, 32, 20).scale(0.095 * k, 0.080 * k, 0.05 * k), "ember", #{ at: w.call(0, -0.100, 0.085), rot: turned });
}

// Tooth: a curved cone that leans back, with a stained root.
fn fang(o, place, base, h, way, s) {
    let r = 0.0060 + 0.13 * h; let p = |a, b, c| place.call(base.x + s * a, base.y + way * b, base.z + c);
    let path = catmull_rom([p.call(0.0, -0.012, 0.0), p.call(0.008, h * 0.35, 0.004), p.call(0.008, h * 0.72, -h * 0.08), p.call(0.002, h, -h * 0.26)], 4); let k = global::HEAD_SIZE;
    o.sweep(path, linspace(0, 1, path.len()).map(|t| [r * k * (1.0 - t ** 1.7) + 0.0006, r * k * 1.25 * (1.0 - t ** 1.7) + 0.0006]), "tooth", #{ segs: 9, colors: linspace(0, 1, path.len()).map(|t| mix3([0.24, 0.15, 0.085], [0.66, 0.59, 0.46], smoothstep(0.05, 0.75, t))) });
}

// Horn: a curved cone with growth rings.
fn horn(o, points, r, rings) {
    let n = max(8, (rings * 6.0 / (points.len() - 1)).to_int()); let path = catmull_rom(points, n); let m = path.len(); let last = m - 1.0;
    let sizes = []; let colors = [];
    for i in 0..m {
        let t = i / last; let ring = t ** 0.8 * rings; let saw = ring - floor(ring); let wave = if rings < 1.0 { 0.6 } else { saw * (1.0 - smoothstep(0.80, 1.0, saw)) }; let k = (1.0 - t ** 1.35) ** 0.85;
        sizes.push([r * k * (0.90 + 0.13 * wave * (1.0 - t)) + 0.0008, r * 1.12 * k * (0.90 + 0.13 * wave * (1.0 - t)) + 0.0008]);
        colors.push(shade(mix3([0.17, 0.135, 0.105], [0.055, 0.048, 0.046], smoothstep(0.05, 0.85, t)), 0.55 + 0.75 * wave));
    }
    o.sweep(path, sizes, "horn", #{ segs: 16, colors: colors });
}

// ---- Body ----------------------------------------------------------------------------------

fn body_field() {
    let line = curve(global::SPINE, 3); let r = linspace(0, 8, 25).map(|t| { let k = min(floor(t).to_int(), 7); lerp(global::SPINE_R[k], global::SPINE_R[k + 1], t - k) });
    let trunk = sdf::smooth(chain(line, r), 0.05);
    let near = |x, y, z, a, b, c| sdf::ellipsoid([x, y, z], [a, b, c]);
    let flesh = [near.call(0, 1.18, 0.12, 0.40, 0.44, 0.50), near.call(0, 0.86, -0.62, 0.36, 0.36, 0.62)]; // keel of the chest, belly
    let bones = [];
    for s in [-1.0, 1.0] {
        let p = |x, y, z| [s * x, y, z];
        // Neck cords and collar.
        flesh += [cap(p.call(0.22, 2.40, 0.62), p.call(0.21, 1.74, 0.64), 0.085, 0.14), cap(p.call(0.21, 1.74, 0.64), p.call(0.36, 1.38, 0.36), 0.13, 0.17)];
        // Fore limb: shoulder blade, chest muscle, deltoid, triceps, forearm.
        flesh += [near.call(s * 0.42, 1.52, -0.02, 0.24, 0.34, 0.34), cap(p.call(0.10, 1.10, 0.50), p.call(0.48, 1.40, 0.24), 0.15, 0.17)];
        flesh += [cap(p.call(0.48, 1.44, 0.14), p.call(0.74, 1.02, 0.00), 0.24, 0.185), cap(p.call(0.58, 1.38, -0.16), p.call(0.84, 0.88, -0.26), 0.16, 0.12)];
        bones += [cap(p.call(0.84, 0.84, -0.24), p.call(0.78, 0.60, 0.12), 0.140, 0.165), cap(p.call(0.78, 0.60, 0.12), p.call(0.71, 0.24, 0.46), 0.165, 0.095), cap(p.call(0.87, 0.80, -0.12), p.call(0.80, 0.46, 0.26), 0.09, 0.06)];
        bones += [near.call(s * 0.71, 0.155, 0.54, 0.135, 0.085, 0.16)];
        for k in 0..4 { let q = toe(0, k); for i in 1..4 { bones.push(cap([s * q[i - 1][0], q[i - 1][1], q[i - 1][2]], [s * q[i][0], q[i][1], q[i][2]], [0.066, 0.060, 0.056][i - 1], [0.052, 0.050, 0.040][i - 1])); } }
        // Hind limb, folded under the hip.
        flesh += [near.call(s * 0.42, 0.98, -1.28, 0.28, 0.40, 0.42), cap(p.call(0.48, 0.92, -1.22), p.call(0.86, 0.72, -0.78), 0.29, 0.185)];
        bones += [cap(p.call(0.88, 0.70, -0.76), p.call(0.80, 0.32, -1.34), 0.165, 0.085), cap(p.call(0.90, 0.60, -0.92), p.call(0.84, 0.44, -1.18), 0.12, 0.08), cap(p.call(0.80, 0.30, -1.36), p.call(0.82, 0.12, -1.00), 0.085, 0.10)];
        for k in 0..4 { let q = toe(1, k); for i in 1..4 { bones.push(cap([s * q[i - 1][0], q[i - 1][1], q[i - 1][2]], [s * q[i][0], q[i][1], q[i][2]], [0.066, 0.060, 0.056][i - 1], [0.052, 0.050, 0.040][i - 1])); } }
        // Wing root over the shoulder blade.
        let w = if s > 0 { global::NEAR } else { global::FAR };
        flesh += [cap(p.call(0.26, 1.62, -0.26), w[0], 0.23, 0.17), cap(p.call(0.30, 1.30, -0.62), lerp(vec3(w[0]), vec3(w[1]), 0.35), 0.17, 0.07)];
    }
    sdf::smooth([trunk, sdf::smooth(flesh, 0.05), sdf::smooth(bones, 0.030)], 0.055)
}

// Joints of a toe on the right side. leg: 0 fore, 1 hind; k = 3 is the thumb.
fn toe(leg, k) {
    let a = [-0.42, 0.02, 0.45, 1.75][k]; let long = if k == 3 { 0.6 } else { [0.92, 1.05, 0.95][k] };
    let c = if leg == 0 { [0.71, 0.14, 0.58] } else { [0.82, 0.11, -0.98] };
    let at = |d, y| [c[0] + sin(a) * d * long, y, c[2] + cos(a) * d * long];
    [at.call(0.05, c[1]), at.call(0.19, 0.135), at.call(0.31, 0.085), at.call(0.385, 0.062)]
}

fn body(o) {
    let field = body_field(); let res = 0.0105;
    skin(o, field, [-1.25, -0.05, -0.55], [1.25, 1.30, 1.10], res * 1.15, "body", 76000);
    skin(o, field, [-1.05, 1.29, -0.56], [1.05, 3.25, 1.40], res, "body", 102000);
    skin(o, field, [-1.30, -0.05, -2.10], [1.30, 2.20, -0.55], res * 1.6, "body", 42000);
    skin(o, sdf::smooth(chain(curve(global::TAIL, 3), linspace(0, 9, 28).map(|t| interp(t, linspace(0, 9, 10), global::TAIL_R))), 0.03), [-0.5, -1.10, -2.9], [2.4, 1.25, 1.0], res * 1.4, "tail", 42000);
    for s in [-1.0, 1.0] { for leg in 0..2 { for k in 0..4 {
        let q = toe(leg, k); let a = vec3(q[2]); let b = vec3(q[3]); let d = normalize(b - a); let e = b - d * 0.03; let m = if k == 3 { 0.75 } else { 1.0 };
        let f = |v| vec3(v.x * s, v.y, v.z);
        horn(o, [f.call(e), f.call(e + d * 0.09 * m + vec3(0, 0.040, 0)), f.call(e + d * 0.18 * m + vec3(0, 0.020, 0)), f.call(e + d * 0.235 * m + vec3(0, -0.060, 0))], 0.046 * m, 0.0);
    } } }
    // Crest: one row on the spine and a lower one at each side, larger over the bend of the neck.
    for i in 1..38 {
        let s = global::BACK[i]; let h = interp(i, [1, 8, 14, 22, 30, 38], [0.20, 0.36, 0.42, 0.32, 0.22, 0.12]) * (0.88 + 0.24 * hash2(i, 2));
        if i % 2 == 0 { spike(o, s, 0.0, h); }
        for a in [-0.42, 0.42] { if i % 2 == 1 { spike(o, s, a, h * 0.55); } }
    }
    for i in 1..44 { let s = global::WHIP[i]; spike(o, s, 0.0, s[3] * (0.75 + 0.2 * hash2(i, 4)) + 0.02); }
}

// Flat, back-swept spike standing on a spine sample at an angle from the dorsal line.
fn spike(o, s, a, h) {
    let up = s[2] * cos(a) + s[5] * sin(a); let d = s[1]; let b = s[0] + up * s[3] * 0.90;
    let path = catmull_rom([b, b + up * h * 0.45 + d * h * 0.18, b + up * h * 0.82 + d * h * 0.55, b + up * h + d * h * 1.05], 3); let n = path.len();
    let w = linspace(0, 1, n).map(|t| (1.0 - t) ** 0.8);
    o.sweep(path, w.map(|k| [h * 0.13 * k + 0.0008, h * 0.27 * k + 0.0008]), "horn", #{ front: d, segs: 8, square: 0.9, colors: linspace(0, 1, n).map(|t| mix3([0.13, 0.10, 0.085], [0.05, 0.045, 0.045], t)) });
}

// ---- Wings ---------------------------------------------------------------------------------
// Shoulder, elbow, wrist, then the middle and the tip of the four fingers, and where the skin meets the flank.
const FAR = [[-0.46, 1.86, -0.38], [-1.02, 2.62, -0.95], [-1.26, 3.72, -0.40],
    [[-2.45, 4.78, -0.35], [-3.95, 4.30, -0.60]], [[-2.50, 3.90, -0.70], [-4.00, 2.70, -0.95]], [[-2.05, 3.05, -1.00], [-3.10, 1.45, -1.25]], [[-1.50, 2.50, -1.20], [-1.85, 0.95, -1.55]], [-0.42, 1.05, -1.40]];
const NEAR = [[0.46, 1.86, -0.38], [0.92, 2.60, -1.10], [1.02, 3.70, -0.95],
    [[1.62, 4.75, -1.45], [2.35, 4.95, -2.35]], [[1.80, 3.95, -1.80], [2.65, 3.35, -2.85]], [[1.60, 3.05, -1.85], [2.35, 2.05, -2.85]], [[1.25, 2.45, -1.70], [1.60, 1.15, -2.45]], [0.42, 1.05, -1.40]];

fn wing(o, w) {
    let S = vec3(w[0]); let E = vec3(w[1]); let W = vec3(w[2]); let line = |f, t| { let m = vec3(f[0]); let e = vec3(f[1]); let c = m * 2.0 - (W + e) * 0.5; W * ((1.0 - t) ** 2) + c * (2.0 * t * (1.0 - t)) + e * (t * t) };
    let back = vec3(0, 0, -1);
    // Arm: two bones wrapped in muscle.
    let arm = sdf::smooth([cap(S, E, 0.165, 0.085), cap(lerp(S, E, 0.1) + vec3(0, 0.06, 0.08), lerp(S, E, 0.62) + vec3(0, 0.03, 0.05), 0.12, 0.065), cap(E, W, 0.092, 0.072), cap(lerp(E, W, 0.08) + vec3(0, 0.02, 0.05), lerp(E, W, 0.55) + vec3(0, 0, 0.05), 0.085, 0.045), sdf::sphere(E, 0.105), sdf::sphere(W, 0.100)], 0.05);
    let lo = vec3(min(S.x, W.x) - 0.35, S.y - 0.3, min(E.z, W.z) - 0.3); let hi = vec3(max(S.x, W.x) + 0.35, W.y + 0.25, S.z + 0.35);
    skin(o, arm, lo, hi, 0.0125, "limb", 11000);
    // Fingers with a knuckle in the middle.
    for f in 0..4 {
        let n = 32; let q = w[3 + f]; let r = [0.062, 0.054, 0.050, 0.046][f];
        o.tube(linspace(0, 1, n).map(|t| line.call(q, t)), linspace(0, 1, n).map(|t| r * (1.0 - 0.80 * t) * (1.0 + 0.45 * exp(0.0 - ((t - 0.46) / 0.035) ** 2) + 0.04 * sin(t * 90.0))), "hide", #{ segs: 10, colors: linspace(0, 1, n).map(|t| mix3([0.10, 0.075, 0.072], [0.05, 0.042, 0.042], t)) });
        let tip = line.call(q, 1.0); let d = normalize(tip - line.call(q, 0.93));
        horn(o, [tip - d * 0.03, tip + d * 0.07, tip + d * 0.15 + vec3(0, -0.03, 0)], 0.020, 0.0);
    }
    horn(o, [W, W + vec3(w[2][0] * -0.05, 0.16, 0.10), W + vec3(0, 0.32, 0.20), W + vec3(w[2][0] * 0.06, 0.42, 0.36)], 0.062, 9.0);
    horn(o, [W, W + vec3(w[2][0] * 0.10, 0.10, 0.10), W + vec3(w[2][0] * 0.17, 0.13, 0.24)], 0.040, 6.0);
    // Skin between the bones.
    for f in 0..3 { let a = w[3 + f]; let b = w[4 + f]; web(o, |t| line.call(a, t), |t| line.call(b, t), W, f + 1, 0.24); }
    let last = w[6]; let flank = vec3(w[7]);
    web(o, |t| line.call(last, t), |t| if t < 0.36 { lerp(W, E, t / 0.36) } else { lerp(E, flank, (t - 0.36) / 0.64) }, W, 5, 0.10);
}

// Wing skin from one bone to the next: it sags, folds toward the wrist, carries veins and ends in a torn scallop.
fn web(o, a, b, root, seed, scallop) {
    let n = 42 / global::FINE; let m = 54 / global::FINE; n = n.to_int(); m = m.to_int(); let rows = []; let colors = [];
    let normal = normalize(cross(a.call(0.8) - root, b.call(0.8) - root)); if normal.z < 0 { normal = normal * -1.0; }
    for i in 0..=n {
        let u = i * 1.0 / n; let sag = 4.0 * u * (1.0 - u); let row = []; let paint = [];
        // The free edge: a scallop, worn by noise, with a few deep tears.
        let tear = smoothstep(0.52, 0.80, abs(perlin3(vec3(u * 9.0, seed * 7.3, 0.4)))) * sag * (if seed == 5 { 0.0 } else { 1.0 }); let edge = 1.0 - scallop * sag ** 0.75 - 0.035 * abs(perlin3(vec3(u * 26.0, seed * 3.1, 2.0))) * min(1.0, sag * 3.0) - 0.20 * tear;
        for j in 0..=m {
            let v = (j * 1.0 / m) * edge; let p = lerp(a.call(v), b.call(v), u); let d = length(p - root);
            let fold = perlin3(vec3(u * 15.0, v * 1.3, seed * 5.0)) * 0.6 + perlin3(vec3(u * 34.0, v * 2.5, seed * 5.0)) * 0.3;
            let warp = perlin3(p * 3.0) * 0.35; let k = abs(perlin3(vec3(u * 5.0 + warp + v * 1.8, v * 5.0 + warp, seed * 1.7))); let vein = 1.0 - smoothstep(0.0, 0.10, k); let fine = 1.0 - smoothstep(0.0, 0.10, abs(perlin3(vec3(u * 13.0 + v * 5.0 + warp * 2.0, v * 14.0, seed * 2.9))));
            row.push(p + normal * (0.0 - 0.16 * sag * v * d * 0.45 + (0.030 * fold + 0.007 * vein) * min(1.0, sag * 2.5) * min(1.0, d)));
            let c = mix3([0.200, 0.042, 0.034], [0.085, 0.035, 0.032], smoothstep(0.1, 1.0, v) * 0.7 + 0.5 * perlin3(p * 2.2));
            c = mix3(c, [0.055, 0.016, 0.017], min(1.0, vein * 0.75 + fine * 0.35)); c = mix3(c, [0.06, 0.04, 0.038], (1.0 - min(1.0, sag * 2.2)) * 0.7);
            paint.push(shade(c, 0.92 + 0.35 * fold));
        }
        rows.push(row); colors += paint;
    }
    o.grid(rows, "membrane", #{ along: normal, colors: colors });
}

// ---- Ledge ---------------------------------------------------------------------------------

fn ledge() {
    let o = object("ledge"); let b = |x, y, z, a, h, c| sdf::box([x, y, z], [a, h, c], 0.05); let e = |x, y, z, a, h, c| sdf::ellipsoid([x, y, z], [a, h, c]);
    // A crag: a level shelf under the claws, broken shoulders around it, a wider foot.
    let crag = sdf::smooth([
        b.call(0.00, -0.24, -0.62, 1.00, 0.20, 1.44), b.call(0.55, -0.32, 0.12, 0.48, 0.26, 0.72), b.call(-0.62, -0.36, 0.10, 0.46, 0.30, 0.66), b.call(1.45, -0.20, -1.35, 0.72, 0.18, 0.86),
        e.call(0.10, -0.80, -0.55, 1.75, 0.55, 1.80), e.call(1.45, -0.95, -0.85, 0.95, 0.65, 1.30), e.call(-1.15, -0.95, -0.95, 0.90, 0.72, 1.25), e.call(0.50, -1.10, 0.85, 1.00, 0.50, 0.75), e.call(-0.70, -1.12, 0.70, 0.75, 0.42, 0.65),
        e.call(-1.35, -0.62, -1.75, 0.50, 0.75, 0.50), e.call(1.75, -1.15, 0.45, 0.45, 0.32, 0.42),
    ], 0.10);
    let m = sdf::mesh(sdf::intersect(crag, sdf::box([0, -0.15, -0.6], [3.2, 1.05, 3.2])), #{ lo: [-2.5, -1.30, -3.0], hi: [2.9, 0.35, 2.1], res: 0.034 * global::FINE, color: 0xffffff, closed: true });
    // Broken faces: flat facets, cracks between them, and grain. The shelf stays nearly level.
    let m = m.displace(|p, n| {
        let shelf = smoothstep(-0.16, -0.05, p.y) * smoothstep(0.5, 0.9, n.y); let foot = smoothstep(-1.19, -1.05, p.y);
        let q = vec3(p.x + 0.12 * perlin3(p * 1.6), p.y * 1.5, p.z + 0.12 * perlin3(p * 1.6 + vec3(5, 5, 5))) * 1.9; let c = voronoi3(q); let f = voronoi3(q * 2.7);
        let tilt = dot(q - c.cell, normalize(vec3(perlin3(c.cell * 7.0), perlin3(c.cell * 5.0 + vec3(3, 1, 2)), perlin3(c.cell * 6.0 + vec3(1, 7, 4))) + vec3(0.01, 0, 0)));
        let crack = 1.0 - smoothstep(0.0, 0.09, c.d2 - c.d1); let small = 1.0 - smoothstep(0.0, 0.12, f.d2 - f.d1);
        foot * (lerp(0.20 * tilt + 0.10 * fbm3(p * 1.4, 3, 3), 0.015 * tilt, shelf) + 0.045 * fbm3(p * 4.0, 5, 4) * (1.0 - 0.6 * shelf) - 0.060 * crack * (1.0 - 0.5 * shelf) - 0.022 * small)
    }).decimate_qem((54000 / global::FINE ** 2).to_int());
    o.mesh(m, "rock");
    o
}

fn build() {
    random_seed(7);
    let o = object("head");
    head_skin(o);
    head_parts(o); o.finish(#{ ao: 0.0, sharp_angle: 55 });
    let trunk = object("body");
    body(trunk);
    let l = object("wings"); wing(l, global::FAR); wing(l, global::NEAR);
    [o, trunk.finish(#{ ao: 0.0, sharp_angle: 55 }), l.finish(#{ ao: 0.0, sharp_angle: 80 }), ledge().finish(#{ ao: 0.0, sharp_angle: 40 })]
}
