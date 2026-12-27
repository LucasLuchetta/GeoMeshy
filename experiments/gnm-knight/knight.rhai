// Knight from one picture: the head is Google GNM fitted to the painted face (gnm_head.rhai),
// everything else is generated here. Proportions are read off the picture at 3.03 mm per pixel.
import "gnm_head" as gnm;
const TITLE = "GNM Knight";
const VIEWS = ["front", "30,-6", "side", "back"];
const EXPECT = #{ height: [1.80, 1.92] };
const MATERIALS = #{
    skin:    #{ color: 0xffffff, roughness: 0.62 },
    eye:     #{ color: 0xffffff, roughness: 0.25 },
    hair:    #{ color: 0xffffff, roughness: 0.92 },
    fur:     #{ color: 0xcdb48c, roughness: 0.95 },
    steel:   #{ color: 0x959798, metallic: 0.55, roughness: 0.42 },
    iron:    #{ color: 0x626567, metallic: 0.55, roughness: 0.45 },
    gold:    #{ color: 0xa88349, metallic: 0.7, roughness: 0.36 },
    mail:    #{ color: 0x8d9090, metallic: 0.5, roughness: 0.5 },
    leather: #{ color: 0x6b3f2c, roughness: 0.68 },
    hide:    #{ color: 0x8a6440, roughness: 0.85 },
    navy:    #{ color: 0x343a4e, roughness: 0.92 },
    cloth:   #{ color: 0xffffff, roughness: 0.92 },
    olive:   #{ color: 0x37342a, roughness: 0.95 },
};
const HEAD_LIFT = [0.0, 0.103, -0.030];
// Left side of the body (+X); the other side is mirrored.
const SHOULDER = [0.212, 1.435, 0.0]; const ELBOW = [0.300, 1.195, -0.012]; const WRIST = [0.385, 0.965, 0.030];
const HIP = [0.105, 0.95, 0.0]; const KNEE = [0.163, 0.520, 0.020]; const ANKLE = [0.192, 0.095, -0.020];
// Torso sections: y, center z, half width, half depth.
const TORSO = [
    [0.80, 0.000, 0.215, 0.165], [0.92, 0.000, 0.195, 0.145], [1.05, 0.000, 0.178, 0.126], [1.12, 0.002, 0.166, 0.120], [1.22, 0.006, 0.180, 0.134],
    [1.32, 0.008, 0.196, 0.150], [1.42, 0.000, 0.185, 0.138], [1.48, -0.006, 0.140, 0.110], [1.56, -0.004, 0.084, 0.086],
];

// Point on the torso, `out` meters above it. Angle 0 is +X, 90 the front.
fn torso(y, deg, out) {
    let ys = global::TORSO.map(|r| r[0]); let col = |k| interp(y, ys, global::TORSO.map(|r| r[k])); let a = radians(deg);
    vec3(cos(a) * (col.call(2) + out), y, col.call(1) + sin(a) * (col.call(3) + out))
}
// Breastplate: central keel and a horizontal crease under the pectorals.
fn chest(y, deg, out) {
    let a = if deg < -90.0 { deg + 360.0 } else { deg };
    let keel = fmax(0.0, 1.0 - abs(a - 90.0) / 62.0);
    let full = interp(y, [1.19, 1.27, 1.33, 1.43, 1.49], [0.004, 0.022, 0.032, 0.020, 0.004]);
    torso(y, deg, out + 0.014 + keel * full)
}
fn deg_at(x, y) { let w = interp(y, global::TORSO.map(|r| r[0]), global::TORSO.map(|r| r[2])) + 0.016; 90.0 - degrees(asin(clamp(x / w, -1.0, 1.0))) }
fn chest_xy(x, y, out) { chest(y, deg_at(x, y), out) }
fn belly_xy(x, y, out) { torso(y, deg_at(x, y), out) }
fn reversed(list) { let r = list; r.reverse(); r }
// Vee: 1 in the middle of the front, 0 at the sides and the back.
fn vee(deg) { let a = if deg < -90.0 { deg + 360.0 } else { deg }; fmax(0.0, 1.0 - abs(a - 90.0) / 75.0) }

// Raised scroll on a surface given as |x, y| point: flat coordinates, spiral at the end.
fn scroll(o, surface, pts, curl, r, mat) {
    let p = catmull_rom(pts.map(|q| vec3(q[0], q[1], 0)), 4); let n = p.len(); let e = p[n - 1]; let d = normalize(e - p[n - 2]);
    let c = e + vec3(-d.y, d.x, 0) * curl; let a0 = atan2(e.y - c.y, e.x - c.x); let turn = if curl < 0.0 { -1.0 } else { 1.0 };
    for t in linspace(0, 1, 12).extract(1) { let a = a0 + turn * t * 7.0; let q = abs(curl) * (1.0 - 0.75 * t); p.push(vec3(c.x + cos(a) * q, c.y + sin(a) * q, 0)); }
    let last = p.len() - 1;
    o.tube(p.map(|q| surface.call(q.x, q.y)), linspace(0, 1, last + 1).map(|t| r * (0.45 + 0.75 * sin(PI() * fmin(1.0, t * 1.1 + 0.1)))), mat, #{ segs: 5 });
}
fn rivet(o, at, out, r, mat) { o.lathe([[r, 0], [r * 0.8, r * 0.6], [0, r * 0.85]], mat, #{ segs: 8, at: at, rot: aim(out, [0.1, 0.9, 0.3]) }); }
// Rectangular buckle around a strap: `along` is the strap direction.
fn buckle(o, at, along, out, w, h) {
    let d = normalize(vec3(along)); let n = normalize(vec3(out)); let s = normalize(cross(n, d)); let c = at + n * 0.009;
    let q = |a, b| c + d * (a * h) + s * (b * w);
    o.tube([q.call(-0.5, 0), q.call(-0.5, 0.45), q.call(-0.4, 0.5), q.call(0.4, 0.5), q.call(0.5, 0.45), q.call(0.5, -0.45), q.call(0.4, -0.5), q.call(-0.4, -0.5), q.call(-0.5, -0.45), q.call(-0.5, 0)], 0.0042, "gold", #{ segs: 6 });
    o.tube([q.call(-0.5, 0) + n * 0.004, q.call(0.5, 0) + n * 0.004], 0.003, "gold", #{ segs: 5 });
}
// Mail sleeve: rows of small bumps, light rings on dark gaps.
fn mail_tube(o, path, radii, step) {
    let len = 0.0; for k in 1..path.len() { len += length(path[k] - path[k - 1]); }
    let rings = (len / step).to_int(); let n = (radii[0][0] * 6.28 / step / 2.0).to_int() * 2; let v = []; let c = []; let f = [];
    let ts = linspace(0, 1, path.len());
    for k in 0..=rings {
        let t = frac(k, rings);
        let p = vec3(interp(t, ts, path.map(|q| q.x)), interp(t, ts, path.map(|q| q.y)), interp(t, ts, path.map(|q| q.z)));
        let d = normalize(path[path.len() - 1] - path[0]); let side = normalize(cross(d, vec3(0, 0, 1))); let up = cross(side, d);
        let rx = interp(t, ts, radii.map(|r| r[0])); let rz = interp(t, ts, radii.map(|r| r[1]));
        for i in 0..n {
            let on = (i + k) % 2 == 0; let g = if on { 0.0018 } else { -0.0012 }; let a = 2.0 * PI() * i / n;
            v.push(p + side * (cos(a) * (rx + g)) + up * (sin(a) * (rz + g))); c.push(if on { [1.15, 1.15, 1.12] } else { [0.16, 0.16, 0.17] });
        }
    }
    for k in 0..rings { for i in 0..n { let j = (i + 1) % n; f.push([k * n + i, (k + 1) * n + i, (k + 1) * n + j, k * n + j]); } }
    o.raw(v, f, "mail", #{ colors: c });
}

// ---------- Head ----------
fn head(o) {
    let lift = vec3(global::HEAD_LIFT);
    o.raw(gnm::skin_vertices(), gnm::skin_faces(), "skin", #{ colors: gnm::skin_colors(), at: lift });
    o.raw(gnm::eyes_vertices(), gnm::eyes_faces(), "eye", #{ colors: gnm::eyes_colors(), at: lift });
    }
// Skull ellipsoid of the fitted head by azimuth (0 front) and elevation.
fn skull(az, el, k) {
    let a = radians(az); let e = radians(el);
    vec3(cos(e) * sin(a) * 0.080 * k, 1.622 + sin(e) * 0.094 * k, 0.040 + cos(e) * cos(a) * 0.108 * k)
}
fn hair(o) {
    let dark = [0.255, 0.19, 0.145]; let lit = [0.41, 0.315, 0.24]; let center = vec3(0, 1.622, 0.030);
    // Clipped sides and back: a faceted shell, thicker towards the crown, down to the sideburns.
    let low = |az| interp(abs(az), [0, 26, 44, 54, 64, 76, 86, 98, 112, 135, 180], [36, 36, 31, 12, -4, -17, 0, -2, -32, -42, -44]);
    let grow = |el| 1.075 + 0.17 * smoothstep(15, 75, el);
    let rows = linspace(-180, 180, 37).map(|az| linspace(0, 1, 7).map(|v| { let e = lerp(89.0, low.call(az), v); skull(az, e, fmax(grow.call(e), 1.075 + 0.115 * smoothstep(62, 100, abs(az)))) }));
    sheet(o, rows, 0.012, "hair", #{ flip: true, color: dark });
    // Big chunks read off the picture, in pixels of the 1000 px face crop: root, middle, tip, width, tone.
    let at = |q, back| { let x = (q[0] - 505.0) * 0.000357; let y = 1.605 + (550.0 - q[1]) * 0.000357;
        let r = 1.0 - (x / 0.104) ** 2 - ((y - 1.600) / 0.158) ** 2; vec3(x, y, 0.030 + 0.132 * sqrt(fmax(0.02, r)) - back) };
    for b in [
        [[560, 175], [450, 185], [330, 205], [282, 222], 0.020, 0.9], [[610, 215], [540, 165], [460, 150], [412, 138], 0.020, 1.0], [[700, 250], [670, 195], [625, 165], [588, 143], 0.017, 0.85],
        [[540, 170], [620, 180], [690, 210], [716, 230], 0.020, 0.95], [[590, 200], [680, 240], [740, 290], [778, 332], 0.024, 0.85], [[500, 200], [390, 240], [290, 290], [234, 340], 0.025, 0.85],
        [[540, 215], [430, 270], [350, 335], [318, 398], 0.024, 0.95], [[640, 215], [560, 270], [470, 330], [404, 428], 0.025, 1.12], [[560, 185], [620, 240], [650, 290], [622, 352], 0.024, 1.05],
        [[650, 215], [690, 270], [690, 325], [588, 376], 0.021, 1.0], [[700, 240], [730, 300], [735, 345], [700, 392], 0.018, 0.8], [[600, 190], [520, 220], [430, 250], [368, 318], 0.022, 1.08],
        [[330, 270], [285, 320], [268, 380], [262, 440], 0.017, 0.7], [[715, 270], [745, 330], [750, 390], [742, 445], 0.017, 0.7],
    ] { let p = [at.call(b[0], 0.040), at.call(b[1], 0.012), at.call(b[2], 0.002), at.call(b[3], 0.002)]; blade(o, p, shade(lit, b[5]), center, b[4]); }
    // Crown and back: long overlapping chunks swept backwards.
    for q in [[118, 5, 0.026, 15, 1.0], [150, 5, 0.026, 26, 0.92], [180, 5, 0.026, 34, 0.86], [205, 5, 0.022, 34, 0.8]] { for i in 0..q[1] {
        let u = i * 2.0 / (q[1] - 1.0) - 1.0; let e = radians(q[0] - 40.0);
        let p = |de, k| { let a = e + radians(de); let c = cos(u * 1.15); vec3(sin(u * 1.15) * 0.092 * k, 1.622 + sin(a) * 0.112 * k * (0.35 + 0.65 * c), 0.038 + cos(a) * 0.122 * k * (0.35 + 0.65 * c)) };
        blade(o, [p.call(-12, 0.98), p.call(6, 1.05), p.call(22, 1.05), p.call(38 + 5 * sin(i * 2.4), 1.03)], shade(lit, q[4] * (0.88 + 0.16 * abs(sin(i * 1.9 + q[0])))), center, q[2]);
    } }
}
// Stylized hair chunk: broad flat blade with one sharp ridge and a pointed tip, shaded in facets.
fn blade(o, pts, color, center, wide) {
    let path = catmull_rom(pts, 2); let last = path.len() - 1; let v = []; let c = []; let f = [];
    for k in 0..last {
        let t = k * 1.0 / last; let d = path[k + 1] - path[fmax(k - 1, 0).to_int()]; let out = path[k] - center; let side = normalize(cross(d, out)); let up = normalize(cross(side, d));
        let w = wide * (0.55 + 0.9 * t) * (1.0 - t ** 2.2); let h = w * 0.42 + 0.001;
        v.push(path[k] + side * w); v.push(path[k] + up * h + side * (w * 0.25)); v.push(path[k] - side * w); v.push(path[k] - up * (h * 0.8));
        let g = 0.80 + 0.32 * t; for q in 0..4 { let m = g * [0.78, 1.10, 1.0, 0.6][q]; c.push([color[0] * m, color[1] * m, color[2] * m]); }
    }
    v.push(path[last]); c.push([color[0] * 1.15, color[1] * 1.15, color[2] * 1.15]);
    for j in 0..last - 1 { for i in 0..4 { let n = (i + 1) % 4; let a = j * 4; f.push([a + i, a + 4 + i, a + 4 + n, a + n]); } }
    let e = (last - 1) * 4; for i in 0..4 { f.push([e + i, last * 4, e + (i + 1) % 4]); } f.push([0, 1, 2, 3]);
    o.raw(v, f, "hair", #{ colors: c });
}
// Many thin tapered hairs in one mesh: triangular section, flat side away from `center`, closed tip.
fn fibers(o, paths, colors, center, width, mat) {
    let v = []; let c = []; let f = [];
    for i in 0..paths.len() {
        let p = paths[i]; let last = p.len() - 1; let base = v.len(); let col = colors[i];
        for k in 0..last {
            let d = p[k + 1] - p[if k > 0 { k - 1 } else { 0 }]; let out = p[k] - center; let side = normalize(cross(d, out)); let up = normalize(cross(side, d)); let t = k * 1.0 / last;
            let w = width * (1.0 - 0.75 * t * t); let g = 0.72 + 0.42 * t; let cc = [col[0] * g, col[1] * g, col[2] * g];
            v.push(p[k] + side * w); v.push(p[k] + up * w); v.push(p[k] - side * w); c.push(cc); c.push(cc); c.push(cc);
        }
        v.push(p[last]); c.push([col[0] * 1.15, col[1] * 1.15, col[2] * 1.15]);
        for k in 0..last - 1 { let a = base + k * 3; f.push([a, a + 3, a + 4, a + 1]); f.push([a + 1, a + 4, a + 5, a + 2]); f.push([a + 2, a + 5, a + 3, a]); }
        let a = base + (last - 1) * 3; let e = base + last * 3; f.push([a, e, a + 1]); f.push([a + 1, e, a + 2]); f.push([a + 2, e, a]); f.push([base, base + 1, base + 2]);
    }
    o.raw(v, f, mat, #{ colors: c });
}

// ---------- Torso ----------
fn cuirass(o) {
    let ys = [0.86, 0.98, 1.06, 1.12, 1.22, 1.32, 1.42, 1.48, 1.54];
    wrap(o, ys.map(|y| vec3(0, y, torso(y, 0, 0).z)), ys.map(|y| [torso(y, 0, 0).x, torso(y, 90, 0).z - torso(y, 0, 0).z]), [0, 0, 1], "navy", #{ n: 24 });
    // Breast and back plate in one shell; armholes cut at the sides, lower edge in a vee.
    let hole = |d| { let a = if d < -90.0 { d + 360.0 } else { d }; let k = fmin(abs(a), abs(a - 180.0)); smoothstep(42, 12, k) };
    let top = |d| 1.480 - 0.135 * hole.call(d); let low = |d| 1.238 - 0.036 * vee(d);
    let degs = linspace(-270, 90, 73);
    let rows = degs.map(|d| linspace(0, 1, 13).map(|v| chest(lerp(top.call(d), low.call(d), v), d, 0.0)));
    sheet(o, rows, 0.007, "steel", #{ lining: [0.4, 0.4, 0.42] });
    o.tube(degs.map(|d| chest(low.call(d) + 0.004, d, 0.003)), 0.0055, "gold", #{ segs: 6 });
    o.tube(degs.map(|d| chest(top.call(d), d, 0.002)), 0.005, "gold", #{ segs: 6 });
    // Dark crease band under the pectorals.
    let band = linspace(18, 162, 31).map(|d| [0.0, 0.5, 1.0].map(|v| chest(1.318 - 0.026 * v - 0.030 * vee(d) + 0.012, d, 0.0035)));
    sheet(o, band, 0.003, "iron", #{});
    let s1 = |x, y| chest_xy(x, y, 0.001);
    for s in [-1, 1] {
        scroll(o, s1, [[s * 0.045, 1.352], [s * 0.070, 1.372], [s * 0.100, 1.362], [s * 0.115, 1.385]], s * 0.013, 0.0038, "steel");
        scroll(o, s1, [[s * 0.060, 1.335], [s * 0.088, 1.345], [s * 0.112, 1.338]], -s * 0.011, 0.0034, "steel");
        scroll(o, s1, [[s * 0.070, 1.374], [s * 0.066, 1.392], [s * 0.050, 1.402]], s * 0.010, 0.0032, "steel");
        scroll(o, s1, [[s * 0.018, 1.232], [s * 0.034, 1.248], [s * 0.052, 1.250]], -s * 0.007, 0.0026, "steel");
    }
    // Leather corset with panels and rivets, open at the sides.
    let corset = linspace(35, 145, 25).map(|d| linspace(0, 1, 5).map(|v| torso(1.240 - 0.135 * v, d, 0.009 + 0.012 * vee(d))));
    sheet(o, corset, 0.006, "leather", #{});
    for s in [-1, 1] { for q in [[52, 0.92], [26, 1.12]] {
        let d = 90.0 - s * q[0];
        strap(o, [1.225, 1.18, 1.14, 1.105].map(|y| torso(y, d, 0.011 + 0.012 * vee(d))), [1, 1, 1, 1].map(|k| vec3(cos(radians(d)), 0, sin(radians(d)))), 0.018, 0.005, "leather", #{ color: shade([1, 1, 1], q[1]) });
        for y in [1.205, 1.175, 1.145, 1.118] { rivet(o, torso(y, d, 0.016 + 0.012 * vee(d)), vec3(cos(radians(d)), 0, sin(radians(d))), 0.0036, "gold"); }
    } }
    // Collar: dark standing cloth, steel neck guard, engraved gold vee.
    let ring = |y, g, dip, w, dz| linspace(-270, 90, 41).map(|d| vec3(cos(radians(d)) * w, y - dip * vee(d), -0.006 + sin(radians(d)) * (w * dz) + g * vee(d)));
    let ra = ring.call(1.590, 0.0, 0.055, 0.076, 1.0); let rb = ring.call(1.490, 0.010, 0.010, 0.092, 1.0);
    sheet(o, linspace(0, 40, 41).map(|k| [ra[k.to_int()], rb[k.to_int()]]), 0.006, "navy", #{ color: [0.62, 0.6, 0.62] });
    let a = ring.call(1.572, 0.006, 0.045, 0.094, 1.0); let b = ring.call(1.540, 0.014, 0.042, 0.100, 1.0); let c = ring.call(1.495, 0.022, 0.030, 0.124, 0.94); let e = ring.call(1.462, 0.030, 0.026, 0.150, 0.90);
    let pick = |r| linspace(0, 40, 41).map(|k| r[k.to_int()]);
    sheet(o, linspace(0, 40, 41).map(|k| { let k = k.to_int(); [a[k], b[k]] }), 0.006, "iron", #{});
    sheet(o, linspace(0, 40, 41).map(|k| { let k = k.to_int(); [b[k], c[k], e[k]] }), 0.006, "steel", #{});
    o.tube(a, 0.005, "steel", #{ segs: 6 }); o.tube(b, 0.003, "steel", #{ segs: 5 });
    let vband = linspace(-0.105, 0.105, 21).map(|x| { let k = 1.0 - abs(x) / 0.105; [chest_xy(x, 1.476 - 0.020 * k, 0.010 + 0.012 * k), chest_xy(x, 1.462 - 0.044 * k, 0.010 + 0.006 * k)] });
    sheet(o, vband, 0.008, "gold", #{ flip: true });
    for k in [0, 1] { o.tube(vband.map(|r| r[k]), 0.0035, "gold", #{ segs: 5, color: [1.2, 1.15, 1.05] }); }
    for s in [-1, 1] { scroll(o, |x, y| { let k = 1.0 - abs(x) / 0.105; chest_xy(x, y, 0.013 + 0.009 * k) }, [[s * 0.018, 1.440], [s * 0.040, 1.452], [s * 0.060, 1.450]], s * 0.007, 0.0024, "gold"); }
    // Crossed straps with buckles.
    for s in [-1, 1] {
        let up = if s > 0 { 0.011 } else { 0.004 };
        let pts = linspace(0, 1, 25).map(|t| { let x = lerp(-0.150, 0.186, t) * s; chest_xy(x, lerp(1.445, 1.248, t), up) });
        let outs = pts.map(|p| normalize(vec3(p.x * 1.0, 0, p.z * 1.4)));
        strap(o, pts, outs, 0.034, 0.006, "leather", #{});
        for w in [-0.013, 0.013] { o.tube(linspace(0, 1, 25).map(|t| chest_xy(lerp(-0.150, 0.186, t) * s, lerp(1.445, 1.248, t) + w, up + 0.005)), 0.0011, "leather", #{ segs: 4, color: [1.5, 1.4, 1.2] }); }
        let k = if s > 0 { 8 } else { 6 }; buckle(o, pts[k], pts[k + 1] - pts[k - 1], outs[k], 0.050, 0.040);
        // Shoulder disc.
        o.lathe([[0.036, 0], [0.038, 0.006], [0.034, 0.011], [0.030, 0.008], [0.012, 0.011], [0.010, 0.018], [0, 0.022]], "gold", #{ segs: 24, at: [s * 0.160, 1.440, 0.130], rot: rot(78, s * 18, 0) });
    }
}
// Fur ruff: from the front of one shoulder behind the neck to the other.
fn fur_collar(o) {
    let core = linspace(-32, 212, 33).map(|d| { let b = sin(radians(d)); vec3(cos(radians(d)) * -1.0 * 0.132, 1.490 + 0.062 * smoothstep(-0.55, 0.6, b), 0.030 - b * 0.120) });
    o.tube(core, linspace(-1, 1, 33).map(|t| 0.040 - 0.036 * abs(t) ** 6), "fur", #{ segs: 10, color: [0.42, 0.40, 0.36] });
    // Tufts of single hairs, combed backwards and down; hairs of a tuft meet at its tip.
    let paths = []; let colors = [];
    for m in 0..900 {
        let q = clamp(random(0.0, 32.0), 0.0, 31.9); let j = floor(q).to_int(); let c = lerp(core[j], core[j + 1], q - j); let t = normalize(core[j + 1] - core[j]); let t = if j > 16 { t * -1.0 } else { t };
        let end = 1.0 - 0.5 * abs(q / 16.0 - 1.0) ** 5; let away = normalize(vec3(c.x, 0, c.z + 0.006)); let a = random(-1.5, 2.6); let tone = random(0.95, 1.45); let len = random(0.034, 0.056) * end;
        let n = away * cos(a) + vec3(0, 1, 0) * sin(a); let fall = normalize(vec3(random(-0.15, 0.15), -0.50, random(-0.15, 0.15)) - t * (0.65 * clamp(abs(q - 16.0) / 9.0, 0.0, 1.0)) + n * 0.75); let tip = c + n * (0.044 * end) + fall * len; let tip = vec3(clamp(tip.x, -0.142, 0.142), tip.y, tip.z);
        for h in 0..12 {
            let b = a + random(-0.24, 0.24); let nb = away * cos(b) + vec3(0, 1, 0) * sin(b); let s = c + t * random(-0.008, 0.008) + nb * (0.032 * end); let e = tip + vec3(random(-0.004, 0.004), random(-0.004, 0.004), random(-0.004, 0.004));
            paths.push([s, lerp(s, e, 0.33) + nb * 0.007, lerp(s, e, 0.7) + nb * 0.006, e]); let g = tone * random(0.85, 1.15); colors.push([g, g * 0.96, g * 0.89]);
        }
    }
    fibers(o, paths, colors, vec3(0, 1.44, 0.01), 0.0013, "fur");
}

// ---------- Belt and hips ----------
fn waist(o) {
    let around = |y, out, tilt| linspace(-270, 90, 49).map(|d| torso(y + tilt * cos(radians(d)), d, out)); let face = linspace(-270, 90, 49).map(|d| vec3(cos(radians(d)), 0, sin(radians(d)) * 1.3));
    // Two steel lames with a vee, then the belt.
    for q in [[1.050, 0.975, 0.020, 0.034, 0.045], [1.010, 0.930, 0.016, 0.026, 0.020]] {
        let r = linspace(-270, 90, 57).map(|d| linspace(0, 1, 4).map(|v| torso(lerp(q[0], q[1] - 0.040 * vee(d) ** 1.6, v) + 0.030 * (1.0 - v) * vee(d) * (if q[4] > 0.03 { 1.0 } else { 0.0 }), d, lerp(q[2], q[3], v) + 0.022 * vee(d))));
        sheet(o, r, 0.006, "steel", #{}); o.tube(r.map(|p| p[3]), 0.004, "steel", #{ segs: 5, color: [1.15, 1.15, 1.15] });
    }
    // Peak above the belt.
    sheet(o, linspace(-0.085, 0.085, 13).map(|x| { let k = 1.0 - abs(x) / 0.085; [belly_xy(x, 1.105 + 0.034 * k, 0.018 + 0.010 * k), belly_xy(x, 1.085, 0.024 + 0.010 * k)] }), 0.006, "steel", #{ flip: true });
    strap(o, around.call(1.082, 0.026, 0.0), face, 0.052, 0.008, "leather", #{});
    for y in [1.062, 1.102] { o.tube(around.call(y, 0.0335, 0.0), 0.0012, "leather", #{ segs: 4, color: [1.5, 1.4, 1.2] }); }
    // Slack second belt, lower on the left hip.
    let slack = linspace(-0.075, 0.205, 21).map(|x| belly_xy(x * 0.93, 1.060 - 0.055 * smoothstep(-0.08, 0.18, x), 0.046));
    strap(o, slack, slack.map(|p| normalize(vec3(p.x, 0, p.z * 1.3))), 0.036, 0.007, "leather", #{ color: [0.92, 0.9, 0.9] });
    buckle(o, belly_xy(-0.018, 1.082, 0.036), [1, 0, 0], [0, 0, 1], 0.070, 0.042);
    for q in [[-0.115, 1.082], [0.098, 1.082], [0.150, 1.082]] { let p = belly_xy(q[0], q[1], 0.035); o.box(p, [0.014, 0.062, 0.008], "leather", #{ bevel: 0.002, rot: rot(0, degrees(atan2(p.x, p.z * 1.4)), 0), color: [1.2, 1.15, 1.1] }); }
    o.plate([[-0.024, 0.014], [0.006, 0.020], [0.026, 0], [0.006, -0.020], [-0.024, -0.014]], 0.006, "gold", #{ bevel: 0.0015, at: belly_xy(0.052, 1.082, 0.040), rot: rot(0, 16, 0) });
    // Hanging belt end with a gold chape.
    let tail = [1.075, 1.03, 0.97, 0.90, 0.83, 0.775].map(|y| vec3(-0.046 - 0.004 * (1.08 - y), y, 0.182 + 0.030 * smoothstep(1.08, 0.9, y)));
    strap(o, tail, tail.map(|p| vec3(0, 0, 1)), 0.034, 0.007, "leather", #{});
    o.plate([[-0.019, 0.030], [0, 0.022], [0.019, 0.030], [0.019, -0.012], [0, -0.040], [-0.019, -0.012]], 0.010, "gold", #{ bevel: 0.002, at: tail[5] + vec3(0, 0.004, 0.005) });
    // Fur tufts above the belt on both hips.
    let paths = []; let colors = [];
    for s in [-1, 1] { for m in 0..130 {
        let d = 90.0 - s * random(34.0, 112.0); let tone = random(0.95, 1.45); let tip = torso(1.100 + random(0.012, 0.050), d + random(-5.0, 5.0), random(0.026, 0.062));
        for h in 0..12 { let r = torso(random(1.092, 1.106), d + random(-3.0, 3.0), random(0.004, 0.034)); let e = tip + vec3(random(-0.004, 0.004), random(-0.004, 0.004), random(-0.004, 0.004));
            paths.push([r, lerp(r, e, 0.4) + vec3(0, 0.009, 0), lerp(r, e, 0.75) + vec3(0, 0.007, 0), e]); let g = tone * random(0.85, 1.15); colors.push([g, g * 0.96, g * 0.89]); }
    } }
    fibers(o, paths, colors, vec3(0, 1.0, 0), 0.0013, "fur");
    // Pouch, purse, bells and medallion.
    o.box([-0.218, 1.010, 0.070], [0.052, 0.088, 0.080], "leather", #{ bevel: 0.012, rot: rot(0, -62, 4) });
    o.box([-0.232, 1.034, 0.078], [0.012, 0.050, 0.088], "leather", #{ bevel: 0.005, rot: rot(0, 28, 4), color: [1.25, 1.2, 1.15] }); rivet(o, vec3(-0.240, 1.016, 0.082), vec3(-0.9, 0, 0.45), 0.006, "gold");
    o.lathe([[0, 0], [0.022, 0.003], [0.032, 0.020], [0.031, 0.040], [0.018, 0.062], [0.010, 0.070], [0.016, 0.084], [0.010, 0.088], [0, 0.084]], "hide", #{ segs: 14, wobble: 0.0012, at: [0.236, 0.945, 0.085] });
    o.tube([[0.226, 1.012, 0.085], [0.236, 1.016, 0.095], [0.246, 1.012, 0.085], [0.236, 1.010, 0.075], [0.226, 1.012, 0.085]], 0.003, "leather", #{ segs: 5 });
    o.tube([[0.236, 1.018, 0.085], [0.222, 1.060, 0.075]], 0.003, "leather", #{ segs: 5 });
    for q in [[-0.142, 0.978, 0.016, "gold"], [-0.116, 0.990, 0.013, "steel"]] {
        let p = belly_xy(q[0], q[1], 0.056); o.lathe([[0, -1.0], [0.6, -0.8], [1.0, 0], [0.7, 0.72], [0.25, 1.0], [0.2, 1.25], [0, 1.3]].map(|w| [w[0] * q[2], w[1] * q[2]]), q[3], #{ segs: 12, at: p }); o.tube([p + vec3(0, q[2], 0), vec3(-0.120, 1.056, p.z - 0.008)], 0.002, "leather", #{ segs: 4 });
    }
    let m = belly_xy(0.086, 0.905, 0.060);
    for k in 0..5 { o.lathe([[0.0065, -0.0015], [0.0065, 0.0015], [0.0035, 0.0015], [0.0035, -0.0015], [0.0065, -0.0015]], "steel", #{ segs: 8, at: m + vec3(0, 0.032 + 0.011 * k, -0.002), rot: rot(90, 90 * (k % 2), 0) }); }
    o.lathe([[0, 0], [0.022, 0], [0.024, 0.004], [0.022, 0.008], [0.018, 0.005], [0, 0.006]], "steel", #{ segs: 20, at: m, rot: rot(90, 0, 0) });
}

// Torn lower edge: deep teeth of uneven width, 0 at the tips.
fn torn(u, n, seed) { let q = u * n + sin(u * 11.0 + seed) * 0.35; let k = floor(q); let f = q - k; let h = 0.55 + 0.45 * sin(k * 12.9898 + seed * 4.1); h * abs(f * 2.0 - 1.0) }
fn mixc(a, b, t) { let t = clamp(t, 0.0, 1.0); [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }
fn cloths(o) {
    let navy = [0.20, 0.225, 0.31]; let red = [0.50, 0.13, 0.12]; let mud = [0.36, 0.25, 0.20];
    // Front panel: navy vee running into red, muddy torn tips.
    let us = linspace(0, 1, 49); let vs = linspace(0, 1, 23);
    let rows = us.map(|u| vs.map(|v| { let x = u * 2.0 - 1.0; let low = 0.445 + 0.165 * torn(u, 5.0, 1.3) + 0.045 * abs(x);
        vec3(x * lerp(0.082, 0.098, v), lerp(1.0, low, v), 0.156 + 0.020 * sin(v * 2.6) - 0.018 * x * x + 0.007 * v * sin(u * 15.0 + v)) }));
    sheet(o, rows, 0.005, "cloth", #{ flip: true, lining: shade(red, 0.4), paint: |u, v| {
        let x = abs(u * 2.0 - 1.0); let edge = 0.56 - 0.62 * x + 0.05 * sin(u * 31.0) + 0.03 * sin(u * 57.0);
        let c = mixc(navy, red, (v - edge) * 9.0); shade(mixc(c, mud, (v - 0.74 + 0.05 * sin(u * 23.0)) * 4.0), 1.0 + 0.10 * sin(u * 15.0)) } });
    // Dark under layer, front and back, one long tooth in the middle.
    for s in [-1, 1] {
        let rows = us.map(|u| linspace(0, 1, 12).map(|v| { let x = u * 2.0 - 1.0; let low = 0.385 + 0.16 * abs(x) + 0.10 * torn(u, 9.0, 2.0);
            vec3(x * lerp(0.13, 0.16, v), lerp(1.0, low, v), s * (0.122 + 0.018 * v - 0.03 * x * x) + 0.006 * v * sin(u * 21.0)) }));
        sheet(o, rows, 0.005, "cloth", #{ flip: s > 0, color: [0.075, 0.07, 0.08] });
    }
    // Coat: open at the front, all the way round the back.
    let rows = linspace(0, 1, 121).map(|u| { let d = lerp(56.0, -236.0, u); let open = fmin(u, 1.0 - u); linspace(0, 1, 15).map(|v| {
        let low = 0.545 + 0.17 * torn(u, 21.0, 0.7) + 0.13 * smoothstep(0.06, 0.0, open) - 0.05 * smoothstep(0.02, 0.10, open) * smoothstep(0.2, 0.1, open);
        let p = torso(lerp(1.05, fmax(low, 0.80), fmin(v * 1.0, 1.0)), d, 0.0); let y = lerp(1.05, low, v); let a = radians(d); let out = 0.200 + 0.085 * v + 0.010 * v * sin(u * 62.0);
        vec3(cos(a) * (out + 0.012), y, sin(a) * (out - 0.012)) }) });
    sheet(o, rows, 0.006, "cloth", #{ flip: true, lining: [0.09, 0.08, 0.09], paint: |u, v| { let e = fmin(u, 1.0 - u);
        let c = mixc(navy, mud, (v - 0.72 + 0.07 * sin(u * 71.0)) * 3.6); shade(if e < 0.018 { [0.30, 0.21, 0.16] } else { c }, 1.0 + 0.12 * sin(u * 62.0)) } });
    // Mail strips between the panel and the coat.
    let n = 26; let m = 46;
    for s in [-1, 1] {
        let v = []; let c = []; let f = [];
        for j in 0..=m { for i in 0..=n { let on = (i + j) % 2 == 0; let x = lerp(0.066, 0.150, frac(i, n)); let t = frac(j, m);
            v.push(vec3(s * x, lerp(1.0, 0.735 + 0.012 * abs(sin(i * 0.8)), t), 0.150 + 0.010 * t - (x - 0.066) * 0.45 + (if on { 0.002 } else { 0.0 }))); c.push(if on { [1.15, 1.15, 1.12] } else { [0.16, 0.16, 0.17] }); } }
        for j in 0..m { for i in 0..n { let a = j * (n + 1) + i; let b = a + n + 1; f.push(if s > 0 { [a, b, b + 1, a + 1] } else { [a, a + 1, b + 1, b] }); } }
        o.raw(v, f, "mail", #{ colors: c });
    }
}

// ---------- Left side, mirrored for the right ----------
fn cap_point(u, v, out) {
    // u: front rim over the top to the back rim, v: neck to outer edge.
    let t = radians(92.0 * v); let ph = radians(180.0 * u); let rz = (0.128 + out) * sqrt(1.0 - (v * 0.78) ** 2);
    let x = 0.172 + (0.186 + out) * sin(t); let top = 1.452 + (0.128 + out) * cos(t);
    let low = 1.412 + 0.026 * abs(v - 0.55) * 2.0;
    vec3(x, low + (top - low) * sin(ph) ** 0.72, cos(ph) * rz)
}
fn pauldron(o) {
    let us = linspace(0, 1, 33); let vs = linspace(0, 1, 15);
    sheet(o, vs.map(|v| us.map(|u| cap_point(u, v, 0.0))), 0.007, "steel", #{ flip: false, lining: [0.4, 0.4, 0.42] });
    // Gold borders: front and back rim, outer edge, neck edge.
    let band = |rows, flip| sheet(o, rows, 0.004, "gold", #{ flip: flip });
    for q in [[0.0, 0.050, false], [1.0, 0.950, true]] { band.call(vs.map(|v| linspace(0, 1, 3).map(|k| cap_point(lerp(q[0], q[1], k), v, 0.004))), q[2]); o.tube(vs.map(|v| cap_point(q[0], v, 0.002)), 0.0055, "steel", #{ segs: 6 }); }
    band.call([0.02, 0.07, 0.12].map(|v| us.map(|u| cap_point(u, v, 0.004))), false); band.call([0.93, 0.965, 1.0].map(|v| us.map(|u| cap_point(u, v, 0.004))), false);
    o.tube(us.map(|u| cap_point(u, 1.0, 0.003)), 0.0055, "steel", #{ segs: 6 });
    // Upright neck guard blade.
    let blade = linspace(0.12, 0.88, 17).map(|u| { let p = cap_point(u, 0.0, 0.0); let h = 0.052 * sin(PI() * u) ** 0.6 + 0.045 * smoothstep(0.46, 0.24, u) * smoothstep(0.12, 0.22, u); let x = 0.018 - 0.060 * u; [p + vec3(x - 0.016, h, 0), p + vec3(x * 0.8, h * 0.4, 0), p + vec3(0.004, -0.014, 0)] });
    sheet(o, blade, 0.008, "steel", #{ color: [0.95, 0.97, 1.02] }); o.tube(blade.map(|r| r[0]), 0.0045, "steel", #{ segs: 6, color: [1.15, 1.15, 1.15] });
    // Embossed scrolls around a lion mask, front side.
    let s1 = |x, y| cap_point(x, y, 0.001);
    let sw = |pts, r| { let p = catmull_rom(pts.map(|q| vec3(q[0], q[1], 0)), 4); let l = p.len() - 1; o.tube(p.map(|q| cap_point(q.x, q.y, 0.001)), linspace(0, 1, l + 1).map(|t| r * (0.4 + 0.8 * sin(PI() * (0.15 + 0.75 * t)))), "steel", #{ segs: 6, color: [1.08, 1.08, 1.08] }); };
    for q in [
        [[0.36, 0.44], [0.42, 0.34], [0.40, 0.22], [0.34, 0.20], [0.33, 0.26], [0.36, 0.28]], [[0.30, 0.40], [0.31, 0.28], [0.26, 0.18], [0.21, 0.20], [0.22, 0.27], [0.25, 0.26]],
        [[0.22, 0.42], [0.21, 0.33], [0.16, 0.27], [0.12, 0.33], [0.14, 0.40], [0.17, 0.38]], [[0.17, 0.50], [0.12, 0.50], [0.10, 0.58], [0.13, 0.64], [0.16, 0.60]],
        [[0.40, 0.52], [0.48, 0.48], [0.52, 0.38], [0.48, 0.30], [0.45, 0.34]], [[0.42, 0.62], [0.50, 0.62], [0.56, 0.54], [0.55, 0.45]], [[0.38, 0.70], [0.46, 0.74], [0.54, 0.70]],
    ] { sw.call(q, 0.0058); }
    let c = cap_point(0.28, 0.60, 0.0); let n = normalize(vec3(0.55, 0.42, 0.72)); let l = object("lion");
    let part = |p, r| l.mesh(blob([[p, r]], 0.004, #{ smooth: 1, triangles: 140 }), "steel", #{ color: [1.05, 1.05, 1.05] });
    part.call([0, 0.006, 0], [0.028, 0.030, 0.012]); part.call([0, -0.010, 0.012], [0.014, 0.012, 0.014]); part.call([0, 0.010, 0.012], [0.006, 0.020, 0.010]); part.call([0, -0.026, 0.006], [0.010, 0.008, 0.010]);
    for s in [-1, 1] { part.call([s * 0.012, 0.017, 0.010], [0.010, 0.004, 0.006]); part.call([s * 0.024, 0.030, 0.0], [0.008, 0.008, 0.006]); }
    for k in 0..13 { let a = radians(-60.0 + 25.0 * k); let d = vec3(cos(a), sin(a), 0); let q = vec3(-d.y, d.x, 0) * (if k < 6 { 0.008 } else { -0.008 }); lock(l, [d * 0.020, d * 0.032 + vec3(0, 0, 0.006), d * 0.044 + q, d * 0.054 + q * 2.0 + vec3(0, 0, -0.012)], 0.009, [0, 0, 1], "steel", [1.05, 1.05, 1.05]); }
    o.add(l, #{ at: c + n * 0.002, rot: aim([-0.35, 0.9, -0.2], n) });
}
fn arm(o) {
    let a = vec3(global::SHOULDER); let b = vec3(global::ELBOW); let c = vec3(global::WRIST); let up = |t| lerp(a, b, t); let low = |t| lerp(b, c, t);
    mail_tube(o, [up.call(-0.05), up.call(0.5), up.call(1.0)], [[0.064, 0.066], [0.062, 0.062], [0.052, 0.054]], 0.0062);
    mail_tube(o, [low.call(-0.08), low.call(0.25)], [[0.054, 0.056], [0.052, 0.054]], 0.0062);
    // Three lames under the cap: wrapped from the front around the outside.
    let axis = normalize(b - a); let side = normalize(vec3(-axis.y, axis.x, 0));
    let shell = |t0, t1, r0, r1, d0, d1| linspace(d0, d1, 17).map(|d| { let e = radians(d); linspace(0, 1, 3).map(|v| up.call(lerp(t0, t1 + 0.05 * abs(sin(e)), v)) + (side * cos(e) + vec3(0, 0, 1) * sin(e)) * lerp(r0, r1, v)) });
    for q in [[0.52, 0.80, 0.080, 0.090], [0.34, 0.62, 0.086, 0.097], [0.12, 0.42, 0.092, 0.104]] {
        let r = shell.call(q[0], q[1], q[2], q[3], -88, 88); sheet(o, r, 0.006, "steel", #{ lining: [0.4, 0.4, 0.42] });
        o.tube(r.map(|p| p[2]), 0.0042, if q[0] > 0.3 { "gold" } else { "steel" }, #{ segs: 6 });
        for e in [2, 14] { rivet(o, r[e][1], r[e][1] - up.call(q[0]), 0.004, "steel"); }
    }
    let cuff = |p0, p1, r, mat, col| wrap(o, [p0, lerp(p0, p1, 0.1), lerp(p0, p1, 0.9), p1], [[r - 0.004, r - 0.004], [r, r], [r, r], [r - 0.004, r - 0.004]], [0, 0, 1], mat, #{ n: 20, color: col });
    cuff.call(up.call(0.66), up.call(0.76), 0.064, "leather", [1, 1, 1]); cuff.call(up.call(1.0), low.call(0.08), 0.060, "leather", [1, 1, 1]);
    buckle(o, up.call(0.71) + vec3(-0.018, 0, 0.060), [1, -0.3, 0], [-0.2, 0, 1], 0.034, 0.020);
    // Elbow wing.
    let f = b + side * 0.058;
    o.plate([[0, 0.045], [0.026, 0.026], [0.030, -0.012], [0.012, -0.044], [-0.020, -0.036], [-0.030, 0.010], [-0.018, 0.038]], 0.012, "steel", #{ bevel: 0.004, at: f, rot: aim([-0.35, 1, 0], normalize(side + vec3(0, 0, 0.55))) }); rivet(o, f + normalize(side + vec3(0, 0, 0.55)) * 0.006, side + vec3(0, 0, 0.55), 0.007, "steel");
    // Forearm: leather sleeve, straps, flared outer plate with gold corner.
    wrap(o, [0.20, 0.24, 0.5, 0.8, 1.02].map(|t| low.call(t)), [[0.052, 0.054], [0.057, 0.059], [0.052, 0.054], [0.043, 0.045], [0.041, 0.043]], [0, 0, 1], "leather", #{ n: 18 });
    for t in [0.36, 0.78] { cuff.call(low.call(t), low.call(t + 0.09), 0.058 - 0.012 * t, "leather", [0.85, 0.82, 0.8]); buckle(o, low.call(t + 0.045) + vec3(-0.026, 0, 0.048 - 0.012 * t), [1, 0, 0.3], [-0.45, 0, 1], 0.030, 0.018); }
    let ax = normalize(c - b); let sd = normalize(vec3(-ax.y, ax.x, 0));
    let plate = |d, v, g| { let e = radians(d); let r = interp(v, [0, 0.12, 0.5, 0.88, 1], [0.080, 0.074, 0.064, 0.058, 0.064]) + g; let rise = 0.10 * cos(e); low.call(lerp(0.16 - rise, 0.98, v)) + (sd * cos(e) + vec3(0, 0, 1) * sin(e)) * (r * (1.0 + 0.05 * cos(e))) };
    let ds = linspace(-82, 82, 19); let r = ds.map(|d| linspace(0, 1, 9).map(|v| plate.call(d, v, 0.0))); sheet(o, r, 0.006, "steel", #{ lining: [0.4, 0.4, 0.42] });
    sheet(o, ds.map(|d| [0.0, 0.07, 0.15].map(|v| plate.call(d, v, 0.003))), 0.003, "gold", #{});
    o.tube(r.map(|p| p[0]) + r[18].extract(1) + reversed(r.map(|p| p[8])).extract(1) + reversed(r[0]).extract(1), 0.0045, "steel", #{ segs: 6, color: [1.12, 1.12, 1.12] });
    let sw = catmull_rom([[10, 0.24, 0], [38, 0.34, 0], [48, 0.55, 0], [34, 0.78, 0], [18, 0.76, 0], [22, 0.64, 0], [32, 0.66, 0]].map(|q| vec3(q[0], q[1], 0)), 4); o.tube(sw.map(|q| plate.call(q.x, q.y, 0.001)), 0.0032, "steel", #{ segs: 5 });
    let sw = catmull_rom([[52, 0.22, 0], [28, 0.42, 0], [20, 0.52, 0], [8, 0.46, 0], [14, 0.38, 0]].map(|q| vec3(q[0], q[1], 0)), 4); o.tube(sw.map(|q| plate.call(q.x, q.y, 0.001)), 0.0028, "steel", #{ segs: 5 });
    // Gauntlet: lames on the back of the hand, gold wrist band, plated fingers.
    let h = object("gauntlet"); h.add(hand([20, 26, 20], [[0.028, -0.020, 0.008], [0.050, -0.050, 0.022], [0.050, -0.088, 0.036]], ["leather", "leather", "steel"]), #{});
    for q in [[0.012, -0.026, 0.040, 0.030], [-0.018, -0.054, 0.044, 0.029], [-0.044, -0.084, 0.047, 0.027]] {
        sheet(h, linspace(-1, 1, 9).map(|x| [0.0, 0.5, 1.0].map(|v| vec3(x * q[2], lerp(q[0], q[1], v), -(q[3] + 0.003 * v) * (1.0 - 0.45 * x * x)))), 0.005, if q[0] > 0.0 { "gold" } else { "steel" }, #{ flip: false });
    }
    o.add(h, #{ at: c + ax * 0.012, rot: aim(ax * -1.0 + vec3(0.05, 0, 0), [-0.9, 0, 0.45]), scale: 1.12 });
}
fn tassets(o) {
    // Overlapping hip plates, lowest first.
    for q in [[0.880, 0.745, 0.092, 0.112, 27], [0.945, 0.825, 0.074, 0.098, 28], [1.030, 0.900, 0.046, 0.082, 29]] {
        let r = linspace(-1, 1, 15).map(|u| linspace(0, 1, 5).map(|v| { let d = 24.0 + q[4] * u; let drop = 0.030 * (1.0 - abs(u)) - 0.030 * smoothstep(0.2, 1.0, u); torso(fmax(0.80, 0.0) , d, 0.0); let y = lerp(q[0], q[1] - drop * v, v);
            let a = radians(d); let w = lerp(q[2], q[3], v); vec3(cos(a) * (0.182 + w), y, sin(a) * (0.140 + w)) }));
        sheet(o, r, 0.007, "steel", #{ flip: false, lining: [0.4, 0.4, 0.42], paint: |u, v| shade([0.86, 0.88, 0.90], 0.92 + 0.12 * v) });
        o.tube(r[0] + r.map(|p| p[4]).extract(1) + reversed(r[14]).extract(1), 0.0045, "steel", #{ segs: 6, color: [1.1, 1.1, 1.1] });
        for k in [3, 11] { let p = lerp(r[k][3], r[k][4], 0.2); rivet(o, p, vec3(p.x, 0, p.z), 0.0055, "gold"); }
    }
}
fn leg(o) {
    let h = vec3(global::HIP); let k = vec3(global::KNEE); let a = vec3(global::ANKLE); let front = normalize(vec3(0.16, 0, 1)); let side = normalize(cross(vec3(0, 1, 0), front)); let shin = |t| lerp(k, a, t);
    wrap(o, [h, lerp(h, k, 0.35), lerp(h, k, 0.75), k, shin.call(0.3), a], [[0.098, 0.110], [0.096, 0.106], [0.078, 0.086], [0.066, 0.072], [0.060, 0.066], [0.045, 0.050]], front, "olive", #{ n: 18 });
    let ridge = |t, an| 1.0 + 0.24 * fmax(0.0, 1.0 - abs(an - PI() / 2.0) / 0.75);
    // Greave with a keel, flared over the foot.
    let ts = [0.10, 0.22, 0.38, 0.58, 0.80, 0.93, 1.0]; let rr = [[0.074, 0.076], [0.079, 0.080], [0.080, 0.084], [0.069, 0.074], [0.056, 0.062], [0.062, 0.072], [0.070, 0.082]];
    wrap(o, ts.map(|t| shin.call(t)), rr, front, "steel", #{ n: 28, fold: |t, an| ridge.call(t, an), colors: ts.map(|t| shade([0.88, 0.90, 0.92], 0.92 + 0.12 * t)) });
    let at = |t, an, g| { let w = interp(t, ts, rr.map(|r| r[0])); let d = interp(t, ts, rr.map(|r| r[1])); let m = ridge.call(t, an); shin.call(t) + side * (cos(an) * (w * m + g)) + front * (sin(an) * (d * m + g)) };
    o.tube(linspace(0, 2.0 * PI(), 29).map(|an| at.call(1.0, an, 0.0)), 0.004, "steel", #{ segs: 6 });
    // Side sweep lines and leather clips.
    for s in [0.55, PI() - 0.55] { let s1 = if s < 1.5 { 1.0 } else { -1.0 }; o.tube(linspace(0, 1, 11).map(|t| at.call(0.20 + 0.74 * t, s + s1 * 0.55 * sin(PI() * t) ** 1.5, 0.0)), 0.0024, "steel", #{ segs: 5, color: [1.12, 1.12, 1.12] }); }
    for q in [[0.30, 0.15], [0.72, 0.15], [0.30, PI() - 0.15], [0.72, PI() - 0.15]] { let p = at.call(q[0], q[1], 0.002); o.box(p, [0.018, 0.024, 0.030], "leather", #{ bevel: 0.004, rot: rot(0, 9, 0) }); rivet(o, p + front * 0.015, front, 0.004, "gold"); }
    // Knee: gold vee band, pointed upper and lower lames, faceted cop.
    let arc = |y0, y1, dip, w, d, n| linspace(-1, 1, n).map(|u| { let e = 1.5 * u; let v = 1.0 - abs(u); let q = side * (sin(e) * w) + front * (cos(e) * d + 0.014 * v); [k + q + vec3(0, y0 + dip[0] * v, 0), k + q * 1.02 + vec3(0, y1 + dip[1] * v, 0)] });
    let g = arc.call(-0.052, -0.076, [-0.030, -0.055], 0.086, 0.090, 17); sheet(o, g, 0.006, "gold", #{ flip: true }); for e in [0, 1] { o.tube(g.map(|r| r[e]), 0.003, "gold", #{ segs: 5, color: [1.2, 1.15, 1.05] }); }
    for q in [[0.050, 0.022, [0.040, 0.010], 0.090, 0.088], [-0.030, -0.056, [-0.010, -0.036], 0.092, 0.096]] {
        let r = arc.call(q[0], q[1], q[2], q[3], q[4], 17); sheet(o, r, 0.007, "steel", #{ flip: true });
        let e = if q[0] > 0.0 { 0 } else { 1 }; o.tube(r.map(|p| p[e]), 0.0045, "steel", #{ segs: 6, color: [1.12, 1.12, 1.12] }); o.tube(r.map(|p| lerp(p[e], p[1 - e], 0.36) + (p[e] - vec3(k.x, p[e].y, k.z)) * 0.03), 0.003, "gold", #{ segs: 5 });
    }
    let cop = linspace(-1, 1, 9).map(|u| linspace(1, -1, 7).map(|v| { let e = 1.45 * u; let b = sqrt(fmax(0.0, 1.0 - 0.72 * v * v)); let p = 1.0 - abs(u); k + side * (sin(e) * 0.086 * (0.55 + 0.45 * b)) + front * (cos(e) * 0.092 * b + 0.022 * p * b + 0.004) + vec3(0, v * (0.050 + 0.018 * p) + 0.008, 0) }));
    let cp = object("cop"); sheet(cp, cop, 0.007, "steel", #{ flip: true, color: [1.06, 1.06, 1.06] }); o.add(cp, #{});
    o.plate([[0, 0.055], [0.030, 0.030], [0.036, -0.010], [0.014, -0.055], [-0.020, -0.040], [-0.026, 0.020]], 0.010, "steel", #{ bevel: 0.003, at: k + side * 0.090 + vec3(0, 0.005, 0), rot: aim([0, 1, 0], side) });
    foot(o, a);
}
fn foot(o, a) {
    let f = object("foot");
    let lame = |z0, z1, w0, w1, y0, y1, h0, h1, tone| wrap(f, [[0, y0, z0], [0, y0, z0 + 0.004], [0, y1, z1]], [[w0 - 0.006, h0 - 0.006], [w0, h0], [w1, h1]], [0, 1, 0], "steel", #{ n: 20, square: 0.75, color: tone, fold: |t, an| 1.0 + 0.22 * fmax(0.0, 1.0 - abs(an - PI() / 2.0) / 0.7) });
    lame.call(-0.075, 0.020, 0.052, 0.062, 0.062, 0.070, 0.050, 0.058, [0.9, 0.9, 0.92]); lame.call(0.008, 0.062, 0.066, 0.066, 0.060, 0.056, 0.064, 0.054, [0.95, 0.95, 0.97]);
    lame.call(0.045, 0.098, 0.070, 0.070, 0.056, 0.050, 0.057, 0.048, [0.95, 0.95, 0.97]);
    wrap(f, [[0, 0.046, 0.082], [0, 0.046, 0.086], [0, 0.040, 0.125], [0, 0.032, 0.165], [0, 0.026, 0.190]], [[0.066, 0.044], [0.074, 0.050], [0.070, 0.038], [0.050, 0.022], [0.026, 0.008]], [0, 1, 0], "steel", #{ n: 20, square: 0.75, fold: |t, an| 1.0 + 0.26 * fmax(0.0, 1.0 - abs(an - PI() / 2.0) / 0.7) });
    wrap(f, [[0, 0.050, -0.105], [0, 0.050, -0.100], [0, 0.056, -0.050]], [[0.036, 0.044], [0.046, 0.050], [0.052, 0.054]], [0, 1, 0], "leather", #{ n: 16, square: 0.8 });
    let half = [[0, -0.110], [0.040, -0.102], [0.056, -0.060], [0.060, 0.000], [0.074, 0.070], [0.076, 0.125], [0.056, 0.172], [0.024, 0.190]];
    f.plate(half + [[-0.024, 0.190], [-0.056, 0.172], [-0.076, 0.125], [-0.074, 0.070], [-0.060, 0.000], [-0.056, -0.060], [-0.040, -0.102]], 0.024, "leather", #{ bevel: 0.004, at: [0, 0.012, 0], rot: [90, 0, 0], color: [0.75, 0.72, 0.7] });
    o.add(f, #{ at: [a.x + 0.004, 0, a.z], rot: rot(0, 14, 0) });
}

fn build() {
    random_seed(7);
    let h = object("head"); head(h);
    let t = object("torso"); cuirass(t); fur_collar(t);
    let w = object("waist"); waist(w);
    let c = object("cloth"); cloths(c);
    let k = object("hair_mesh"); hair(k); let r = object("hair"); r.add(k, #{ at: global::HEAD_LIFT });
    let parts = [r.finish(#{ ao: 0.4, ao_distance: 0.03, sharp_angle: 20 }), h.finish(#{ ao: 0.35, ao_distance: 0.05, sharp_angle: 180 })];
    let opt = #{ ao: 0.55, ao_distance: 0.10, rays: 24, sharp_angle: 38 };
    parts.push(t.finish(opt)); parts.push(w.finish(opt)); parts.push(c.finish(opt));
    let list = [["pauldron", |o| pauldron(o)], ["arm", |o| arm(o)], ["tassets", |o| tassets(o)], ["leg", |o| leg(o)]];
    for e in list { let l = object(e[0]); e[1].call(l); for s in [[1, "_l"], [-1, "_r"]] { let q = object(e[0] + s[1]); q.add(l, #{ scale: [s[0], 1, 1] }); parts.push(q.finish(opt)); } }
    parts
}

// ---------- Shared geometry helpers, from examples/paladin/iter_02_paladin.rhai ----------
// Right-handed rotation whose local Y looks along `up` and local Z as close as possible to `front`.
fn aim(up, front) {
    let y = normalize(vec3(up)); let x = normalize(cross(y, vec3(front))); let z = cross(x, y);
    let pitch = asin(clamp(-z.y, -1.0, 1.0));
    rot(degrees(pitch), degrees(atan2(z.x, z.z)), degrees(atan2(x.y, y.y)))
}
// Skin over a path. `radii[k] = [side, front]`, `front` is a fixed reference direction.
// Options: n sides, square (1 round, below 1 boxier), fold |t, angle| radius factor, cap, colors.
fn wrap(o, path, radii, front, mat, opt) {
    let n = opt.n ?? 14; let square = opt.square ?? 1.0; let last = path.len() - 1;
    let v = []; let c = []; let f = [];
    for k in 0..=last {
        let p = vec3(path[k]);
        let d = normalize(vec3(path[fmin(k + 1, last).to_int()]) - vec3(path[fmax(k - 1, 0).to_int()]));
        let side = normalize(cross(d, vec3(front))); let up = cross(side, d);
        for i in 0..n {
            let a = 2.0 * PI() * i / n;
            let m = if "fold" in opt { opt.fold.call(frac(k, last), a) } else { 1.0 };
            v.push(p + side * (power(cos(a), square) * radii[k][0] * m) + up * (power(sin(a), square) * radii[k][1] * m));
            c.push(if "colors" in opt { opt.colors[k] } else { opt.color ?? [1, 1, 1] });
        }
    }
    for k in 0..last { for i in 0..n {
        let j = (i + 1) % n;
        f.push([k * n + i, (k + 1) * n + i, (k + 1) * n + j, k * n + j]);
    } }
    if opt.cap ?? true {
        let a = []; let b = [];
        for i in 0..n { a.push(i); b.push(last * n + n - 1 - i); }
        f.push(a); f.push(b);
    }
    o.raw(v, f, mat, #{ colors: c });
}
// Signed power. Rhai compares floats with a tolerance, so tiny negatives need abs().
fn power(x, e) { let r = abs(x) ** e; if x < 0.0 { -r } else { r } }

// Cloth or leather sheet with thickness. rows[u][v] is the outer surface; `paint` is |u, v| color.
fn sheet(o, rows, thick, mat, opt) {
    let nu = rows.len(); let nv = rows[0].len(); let v = []; let c = []; let back = []; let bc = [];
    let flip = opt.flip ?? false;
    for i in 0..nu { for j in 0..nv {
        let du = rows[fmin(i + 1, nu - 1).to_int()][j] - rows[fmax(i - 1, 0).to_int()][j];
        let dv = rows[i][fmin(j + 1, nv - 1).to_int()] - rows[i][fmax(j - 1, 0).to_int()];
        let nrm = cross(du, dv); let l = length(nrm);
        nrm = if l > 1e-9 { nrm * (1.0 / l) } else { vec3(0, 1, 0) };
        if flip { nrm = nrm * -1.0; }
        let col = if "paint" in opt { opt.paint.call(frac(i, nu - 1), frac(j, nv - 1)) } else { opt.color ?? [1, 1, 1] };
        v.push(rows[i][j]); c.push(col);
        back.push(rows[i][j] - nrm * thick); bc.push(opt.lining ?? col);
    } }
    let m = v.len(); let f = [];
    let quad = |a, b, c, d| if flip { [d, c, b, a] } else { [a, b, c, d] };
    for i in 0..nu - 1 { for j in 0..nv - 1 {
        let a = i * nv + j;
        f.push(quad.call(a, a + nv, a + nv + 1, a + 1));
        f.push(quad.call(m + a, m + a + 1, m + a + nv + 1, m + a + nv));
    } }
    let rim = [];
    for i in 0..nu { rim.push(i * nv); }
    for j in 1..nv { rim.push((nu - 1) * nv + j); }
    for i in 1..nu { rim.push((nu - 1 - i) * nv + nv - 1); }
    for j in 1..nv - 1 { rim.push(nv - 1 - j); }
    for k in 0..rim.len() { let a = rim[k]; let b = rim[(k + 1) % rim.len()]; f.push(quad.call(b, a, m + a, m + b)); }
    o.raw(v + back, f, mat, #{ colors: c + bc });
}
// Flat strap along a path, lying on the direction `out` gives at each point.
fn strap(o, path, outs, width, thick, mat, opt) {
    let last = path.len() - 1; let v = []; let f = [];
    for k in 0..=last {
        let d = normalize(path[fmin(k + 1, last).to_int()] - path[fmax(k - 1, 0).to_int()]);
        let side = normalize(cross(d, outs[k])); let up = cross(side, d);
        for q in [[-0.5, 0], [-0.42, 1], [0.42, 1], [0.5, 0]] { v.push(path[k] + side * (q[0] * width) + up * (q[1] * thick)); }
    }
    for k in 0..last { for i in 0..4 { let j = (i + 1) % 4; f.push([k * 4 + i, k * 4 + j, k * 4 + 4 + j, k * 4 + 4 + i]); } }
    f.push([3, 2, 1, 0]); let e = last * 4; f.push([e, e + 1, e + 2, e + 3]);
    o.raw(v, f, mat, #{ color: opt.color ?? [1, 1, 1] });
}
// Chunky lock of hair: thick at the root, flat ridge, pointed tip.
fn lock(o, pts, width, out, mat, color) {
    let path = catmull_rom(pts, 3); let last = path.len() - 1;
    let radii = []; let colors = [];
    for k in 0..=last {
        let t = frac(k, last); let w = width * (0.62 + 0.75 * t) * (1.0 - t ** 2.6) + 0.0008;
        radii.push([w, w * 0.45]); colors.push(shade(color, 0.82 + 0.3 * t));
    }
    wrap(o, path, radii, out, mat, #{ n: 6, colors: colors });
}
// ---------- Hand: wrist at the origin, fingers along -Y, palm to +Z, thumb to +X (left hand) ----------

// `curl` bends the three phalanges, `mats` is [palm, first phalanx, fingertips].
fn hand(curl, thumb, mats) {
    let o = object("hand");
    let palm = blob([[[0, -0.052, 0], [0.045, 0.050, 0.020]], [[0.020, -0.072, 0], [0.026, 0.030, 0.019]], [[-0.020, -0.070, 0], [0.025, 0.028, 0.018]],
        [[0.026, -0.036, 0.008], [0.022, 0.032, 0.020]], [[0, -0.002, 0], [0.029, 0.040, 0.026]]], 0.006, #{ smooth: 3, triangles: 320 });
    o.mesh(palm, mats[0], #{ color: [1, 1, 1] });
    let digit = |joints, r| {
        let path = []; let radii = []; let last = joints.len() - 1;
        for k in 0..last {
            path.push(joints[k]); radii.push(r * (1.06 - 0.07 * k));
            path.push(lerp(joints[k], joints[k + 1], 0.5)); radii.push(r * (0.96 - 0.06 * k));
        }
        let d = normalize(joints[last] - joints[last - 1]);
        for q in [[-0.4, 0.86], [0.1, 0.74], [0.42, 0.42]] { path.push(joints[last] + d * (r * q[0])); radii.push(r * q[1]); }
        // Glove up to the first joint, bare skin or plate beyond it.
        let split = fmin(3, path.len() - 2).to_int();
        let tube = |a, b, mat, grow| wrap(o, path.extract(a, b - a), radii.extract(a, b - a).map(|x| [x * grow, x * grow]), [0.2, 0.3, 1], mat, #{ n: 8 });
        tube.call(split - 1, path.len(), mats[2], 1.0);
        tube.call(0, split, mats[1], 1.12);
    };
    for i in 0..4 {
        let size = [0.97, 1.05, 1.0, 0.86][i]; let bend = 0.0; let joints = [vec3(0.0325 - i * 0.0218, -0.080 + 0.004 * abs(i - 1.3), 0)];
        for k in 0..3 {
            bend += curl[k] * (1.0 + 0.05 * i);
            joints.push(joints[k] + vec3(0, -cos(radians(bend)), sin(radians(bend))) * ([0.043, 0.030, 0.024][k] * size));
        }
        digit.call(joints, 0.0118 * size);
    }
    digit.call(thumb.map(|p| vec3(p)), 0.0142);
    o
}
