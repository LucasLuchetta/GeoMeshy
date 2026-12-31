// Blonde warrior of the sheet: red shirt under a dark cuirass, plated skirt, red sash.
import "fighter" as f;
const TITLE = "Blonde warrior";
const STYLE = "anime";
const VIEWS = ["front", "45,0", "side", "back"];
export const MATERIALS = f::SKIN + #{
    red:    #{ color: 0xffffff, roughness: 0.85 },
    plate:  #{ color: 0xffffff, metallic: 0.25, roughness: 0.42 },
    trim:   #{ color: 0x8b8b92, metallic: 0.5, roughness: 0.38 },
    lacquer: #{ color: 0xffffff, metallic: 0.2, roughness: 0.30 },
    pants:  #{ color: 0xffffff, roughness: 0.92 },
    strap:  #{ color: 0x5c4436, roughness: 0.7 },
    boot:   #{ color: 0xffffff, roughness: 0.6 },
};
const RED = [0.62, 0.095, 0.095]; const DARK = [0.185, 0.165, 0.205]; const PANTS = [0.165, 0.150, 0.180]; const BOOT = [0.200, 0.150, 0.160];
export const LOOK = #{ iris: [0.85, 0.42, 0.10], brow: [0.42, 0.29, 0.10] };
// Root, body, light, shine, tip: the ends of his hair burn.
const INK = [[0.56, 0.31, 0.10], [0.90, 0.64, 0.22], [0.98, 0.82, 0.40], [1.0, 0.97, 0.80], [1.0, 0.44, 0.12]];
export const POSE = #{ aim: #{ upperarm_l: [0.55, -0.83, -0.02], lowerarm_l: [0.70, -0.71, 0.10], upperarm_r: [-0.55, -0.83, -0.02], lowerarm_r: [-0.70, -0.71, 0.10], thigh_l: [0.17, -1, 0.02], calf_l: [0.11, -1, -0.04], thigh_r: [-0.17, -1, 0.02], calf_r: [-0.11, -1, -0.04] },
    hand_l: #{ fingers: [0.72, -0.69, 0.1], palm: [-0.8, -0.55, 0.1], curl: 0.18 }, hand_r: #{ fingers: [-0.72, -0.69, 0.1], palm: [0.8, -0.55, 0.1], curl: 0.18 } };
const MASS = #{ mid: [-0.002, 0.036, -0.018], size: [0.096, 0.098, 0.106], sag: 0.05, low: [14, 4, -20, -36, -44, -66, -78] };
fn gold_hair() {
    let o = object("hair"); let k = global::INK; let m = global::MASS; let part = [0.012, 0.126, 0.060]; f::mass_shell(o, m, k, part);
    // Combed from the parting back to the outline of the sheet, low and behind first: [tip, start, half width, layer, tone].
    for q in [[[0.000, -0.092, -0.104], 0.55, 0.040, 1.00, 0.88], [[0.050, -0.088, -0.090], 0.55, 0.036, 1.00, 0.90], [[-0.052, -0.090, -0.092], 0.55, 0.036, 1.00, 0.90], [[0.096, -0.078, -0.060], 0.50, 0.034, 1.00, 0.92], [[-0.104, -0.076, -0.062], 0.50, 0.034, 1.00, 0.92],
              [[0.026, -0.050, -0.160], 0.50, 0.046, 1.03, 0.95], [[-0.056, -0.046, -0.158], 0.50, 0.046, 1.03, 0.95], [[0.096, -0.048, -0.122], 0.45, 0.042, 1.03, 0.95], [[-0.118, -0.042, -0.118], 0.45, 0.042, 1.03, 0.95], [[0.130, -0.046, -0.040], 0.42, 0.036, 1.03, 0.97], [[-0.142, -0.036, -0.046], 0.42, 0.036, 1.03, 0.97],
              [[0.066, 0.008, -0.182], 0.42, 0.050, 1.06, 0.98], [[-0.040, 0.010, -0.198], 0.42, 0.052, 1.06, 0.98], [[0.142, -0.006, -0.090], 0.38, 0.044, 1.06, 0.98], [[-0.140, 0.012, -0.142], 0.38, 0.046, 1.06, 0.98], [[-0.172, 0.020, -0.046], 0.36, 0.042, 1.06, 1.0], [[0.150, 0.000, -0.008], 0.36, 0.036, 1.06, 1.0],
              [[0.020, 0.066, -0.204], 0.32, 0.054, 1.09, 1.0], [[-0.096, 0.066, -0.180], 0.32, 0.052, 1.09, 1.0], [[0.120, 0.058, -0.138], 0.30, 0.048, 1.09, 1.0], [[-0.186, 0.062, -0.070], 0.28, 0.048, 1.09, 1.02], [[0.156, 0.064, -0.020], 0.28, 0.040, 1.09, 1.02],
              [[-0.024, 0.116, -0.182], 0.22, 0.052, 1.12, 1.02], [[-0.126, 0.118, -0.110], 0.22, 0.050, 1.12, 1.02], [[0.082, 0.120, -0.132], 0.22, 0.046, 1.12, 1.02], [[-0.174, 0.123, -0.006], 0.22, 0.042, 1.12, 1.03],
              [[-0.048, 0.166, -0.128], 0.12, 0.048, 1.14, 1.03], [[-0.112, 0.180, -0.028], 0.14, 0.044, 1.14, 1.04], [[-0.036, 0.202, -0.026], 0.08, 0.042, 1.15, 1.05], [[0.043, 0.198, -0.014], 0.06, 0.038, 1.15, 1.05], [[0.105, 0.156, 0.014], 0.12, 0.030, 1.14, 1.04]] { f::lock(o, m, k, part, q[0], q[1], q[2], q[3], q[4]); }
    for q in [[[-0.070, 0.176, -0.080], 0.046], [[0.010, 0.176, -0.090], 0.046], [[0.060, 0.160, -0.060], 0.042], [[-0.020, 0.150, -0.150], 0.046]] { f::lock(o, m, k, part, q[0], 0.10, q[1], 1.06, 1.02); }
    // Behind, seen from the back.
    for q in [[[-0.070, -0.060, -0.140], 0.034], [[0.066, -0.060, -0.138], 0.034], [[-0.010, -0.064, -0.150], 0.034], [[-0.090, -0.004, -0.172], 0.038], [[0.084, -0.010, -0.160], 0.038], [[0.010, 0.000, -0.190], 0.040], [[-0.060, 0.050, -0.196], 0.040], [[0.062, 0.046, -0.186], 0.040], [[0.000, 0.096, -0.196], 0.040]] { f::lock(o, m, k, part, q[0], 0.62, q[1], 1.04, 0.97); }
    for s in [-1, 1] { for q in [[[0.108, -0.052, 0.000], 0.030, 1.02], [[0.120, -0.006, 0.020], 0.030, 1.06]] { f::lock(o, m, k, part, [s * q[0][0], q[0][1], q[0][2]], 0.10, q[1], q[2], 0.98); } }
    // Fringe: two curtains that rise from the parting and fall past the temples; it lies on a mass of its own.
    let front = #{ mid: [0.004, 0.030, 0.000], size: [0.098, 0.084, 0.104], low: [] }; let seam = [0.014, 0.122, 0.058];
    for q in [[[0.134, 0.004, 0.050], 0.10, 0.028, 1.04, 1.0], [[-0.116, -0.044, 0.030], 0.06, 0.030, 1.00, 0.98], [[0.116, -0.036, 0.036], 0.06, 0.030, 1.00, 0.98], [[-0.098, -0.036, 0.062], 0.03, 0.028, 1.04, 1.02], [[0.098, -0.018, 0.066], 0.03, 0.028, 1.04, 1.02], [[-0.072, -0.012, 0.094], 0.0, 0.026, 1.08, 1.05], [[0.080, 0.002, 0.092], 0.0, 0.026, 1.08, 1.05], [[0.142, 0.064, 0.060], 0.0, 0.026, 1.10, 1.05], [[-0.040, 0.000, 0.112], 0.0, 0.030, 1.12, 1.05], [[0.046, 0.014, 0.110], 0.0, 0.028, 1.12, 1.06], [[0.002, -0.022, 0.112], 0.0, 0.026, 1.15, 1.07]] { f::lock(o, front, k, seam, q[0], q[1], q[2], q[3], q[4]); }
    o
}
// Breastplate over three bands: [half x, y] of the grooves on the left, mirrored.
const LINES = [[[0, 1.176], [0.050, 1.166], [0.105, 1.176], [0.150, 1.205], [0.185, 1.240]], [[0, 1.126], [0.060, 1.118], [0.120, 1.128], [0.190, 1.160]], [[0, 1.076], [0.060, 1.068], [0.120, 1.076], [0.190, 1.100]]];
fn groove(x, y) { let best = 1.0; x = abs(x); for l in global::LINES { for i in 1..l.len() { let ax = l[i - 1][0]; let ay = l[i - 1][1]; let bx = l[i][0] - ax; let by = l[i][1] - ay; let t = clamp(((x - ax) * bx + (y - ay) * by) / (bx * bx + by * by), 0.0, 1.0); best = fmin(best, hypot(x - ax - bx * t, y - ay - by * t)); } } best }
fn cuirass(o, h, dye) {
    // Upper edge by angle: neckline in front, deep armholes, high back.
    let top = |a| interp(abs(a), [0, 22, 44, 62, 90, 116, 134, 158, 180], [1.300, 1.322, 1.355, 1.300, 1.205, 1.290, 1.350, 1.348, 1.340]); let rows = []; let colors = []; let n = 144; let m = 64; let c = h.joint("spine_02");
    for i in 0..=m { let v = i * 1.0 / m; let row = []; for j in 0..=n { let a = -180.0 + 360.0 * j / n; let y = lerp(1.020, top.call(a), v); let q = h.skin_point(h.rest_trunk(a, y + f::UP)); let front = q.point.z > c.z + 0.02; let x = q.point.x;
            let d = groove(if front { x } else { 0.19 }, y); let bump = 1.0 - exp(-((d / 0.0050) ** 2.0)); let chest = smoothstep(1.170, 1.186, y - 0.35 * smoothstep(0.10, 0.19, abs(x)) * 0.18);
            // One keel down the middle of the chest, as on real plate; bands below.
            let keel = if front { 0.016 * exp(-((x / 0.075) ** 2.0)) * chest * smoothstep(1.34, 1.24, y) } else { 0.0 };
            row.push(q.point + normalize(vec3(q.normal.x, q.normal.y * 0.4, q.normal.z)) * (0.012 + 0.006 * bump + 0.008 * chest + keel)); colors.push(shade(dye.dark, (0.40 + 0.60 * bump) * lerp(0.86, 1.10, smoothstep(1.05, 1.30, y)))); }
        rows.push(row); }
    o.grid(rows, "plate", #{ away: [c.x, 1.18 + f::UP, c.z], colors: colors }); o.tube(rows[m], 0.0055, "gold", #{ segs: 8 });
    // Gold along the lower edge of the chest, glowing seams on the bands, a stone in the middle.
    for q in [[0, 0.0040, "gold", 0.026], [1, 0.0022, "ember", 0.019], [2, 0.0022, "ember", 0.019]] { let l = global::LINES[q[0]]; let half = catmull_rom(l.map(|p| vec3(p[0], p[1], 0)), 6); let pts = []; for i in 1 - half.len()..half.len() { let p = half[abs(i)]; if p.x < 0.150 { pts.push([p.x * sign(i), p.y]); } } o.tube(pts.map(|p| f::cast(h, p[0], p[1], 1, q[3])), q[1], q[2], #{ segs: 6 }); }
    for s in [-1, 1] { o.tube(catmull_rom([[0.012, 1.290], [0.050, 1.262], [0.085, 1.225], [0.092, 1.190]].map(|p| f::cast(h, s * p[0], p[1], 1, 0.030)), 6), 0.0024, "gold", #{ segs: 6 }); }
    f::gem(o, f::cast(h, 0, 1.232, 1, 0.044), [0, 0.12, 1], 0.021, 0.034, "gold", "ember");
    // Straps over the shoulder that carry the pauldrons.
    for s in [-1, 1] { o.sheet(linspace(0, 1, 13).map(|t| linspace(0, 1, 5).map(|u| { let e = radians(lerp(12, 168, t)); let x = s * lerp(0.095, 0.165, u); let q = h.skin_point(h.rest_around([x, 1.30 + f::UP, h.rest_joint("neck_01").z], [0, sin(e), cos(e)])); q.point + q.normal * 0.018 })), 0.006, "plate", #{ away: [s * 0.12, 1.28 + f::UP, 0], color: dye.dark }); }
    // Crossed straps and the hexagon on the back.
    let back = |x, y, l| f::cast(h, x, y, -1, l);
    for s in [-1, 1] { let line = linspace(0, 1, 17).map(|t| back.call(s * lerp(-0.150, 0.150, t), lerp(1.105, 1.305, t), 0.030)); o.strap(line, line.map(|p| vec3(p.x * 0.8, 0.1, -1)), 0.030, 0.006, "strap", #{}); }
    let hub = back.call(0, 1.205, 0.036); for q in [[0.050, 0.012, "gold", 0.0], [0.040, 0.012, "boot", 0.004], [0.020, 0.014, "ember", 0.006]] { o.plate(linspace(0, 300, 6).map(|a| [cos(radians(a)) * q[0], sin(radians(a)) * q[0]]), q[1], q[2], #{ bevel: 0.003, at: hub - vec3(0, 0, q[3]), rot: [0, 180, 0], color: if q[2] == "boot" { dye.dark } else { [1, 1, 1] } }); }
}
// Shoulder guard: three lames that lie over each other like roof tiles, each with a gold edge.
fn pauldron(o, h, s, dye) {
    let j = h.joint("upperarm_" + (if s > 0 { "l" } else { "r" })); let z0 = j.z; let c = vec3(s * 0.2, 1.26 + f::UP, z0);
    let at = |u, v, lift| { let x = lerp(0.105, 0.300, u); let e = radians(lerp(-80, 80, v)); let point = 0.030 * u * exp(-(((v - 0.5) / 0.22) ** 2.0)); vec3(s * (x + point), 1.318 + f::UP + 0.024 * (1.0 - u) - 0.085 * smoothstep(0.25, 1.0, u) + (0.104 + lift) * (0.86 - 0.08 * u) * cos(e) ** 0.8, z0 + (0.108 + lift + 0.010 * u) * sin(e)) };
    for i in [2, 1, 0] { let u0 = 0.02 + 0.29 * i; let u1 = u0 + 0.40; let base = 0.006 * (2 - i); let place = |u, v| at.call(lerp(u0, u1, u), v, base + 0.016 * u);
        o.sheet(linspace(0, 1, 29).map(|v| linspace(0, 1, 7).map(|u| place.call(u, v))), 0.006, "lacquer", #{ away: c, color: shade(dye.red, [1.10, 0.95, 0.80][i]) });
        o.tube(linspace(0, 1, 29).map(|v| place.call(1.0, v) + vec3(0, 0.002, 0)), 0.0042, "gold", #{ segs: 7 }); }
    o.tube(linspace(0, 1, 25).map(|v| at.call(0.02, v, 0.014)), 0.0050, "gold", #{ segs: 7 });
}
// Skirt of plates: six panels with a pointed hem, a gold edge and one glowing line.
fn skirt(o, h, dye) {
    for q in [[-17, 17, 0.004, 0.735], [21, 78, 0.014, 0.752], [-78, -21, 0.014, 0.752], [82, 143, 0.014, 0.752], [-143, -82, 0.014, 0.752], [147, 213, 0.006, 0.742]] { let hi = 1.000; let lo = q[3] + 0.020;
        let at = |u, v, l| f::around(h, lerp(q[0], q[1], u), lerp(hi, lo - 0.045 * (1.0 - abs(2.0 * u - 1.0)), v), q[2] + l); let c = vec3(0, 0.88 + f::UP, h.joint("spine_01").z);
        o.sheet(linspace(0, 1, 14).map(|v| linspace(0, 1, 13).map(|u| at.call(u, v, 0.005 * (1.0 - abs(2.0 * u - 1.0))))), 0.006, "plate", #{ away: c, color: shade(dye.dark, 0.95) });
        for g in [0.36, 0.68] { o.tube(linspace(0.05, 0.95, 13).map(|u| at.call(u, g, 0.008 + 0.005 * (1.0 - abs(2.0 * u - 1.0)))), 0.0022, if g < 0.5 { "ember" } else { "gold" }, #{ segs: 5 }); }
        let edge = []; for v in linspace(0, 1, 9) { edge.push(at.call(0, v, 0.004)); } for u in linspace(0.08, 1, 12) { edge.push(at.call(u, 1, 0.005)); } for v in linspace(0.9, 0, 9) { edge.push(at.call(1, v, 0.004)); } o.tube(edge, 0.0050, "gold", #{ segs: 7 }); }
}
// Everything he wears, on a body that is already posed. dye: colors of the parts, so another fighter can wear it.
fn dressed(h, dye) {
    let at = f::head_at(h); let body = object("body"); let cloth = object("shirt"); let armor = object("armor"); let legs = object("legs"); let sash = object("sash"); let ends = object("ends"); let plates = object("skirt"); let wraps = object("wraps"); let guards = object("guards"); let arm = f::on_arm(h);
    f::bare(body, h, |p, region| if region.starts_with("arm") { f::along(arm, p) - 0.12 } else if region.starts_with("hand") { 1.0 } else { -1.0 }); f::neck(body, h, at, 1.38 + f::UP, 0.0);
    // Shirt: tight on the trunk, sleeves that open at the hem, tall collar.
    cloth.mesh(h.garment(|p, region| if region == "torso" { p.y - 1.04 } else if region.starts_with("arm") { 0.30 - f::along(arm, p) } else if region == "head" { 1.50 - p.y } else { -1.0 }, #{ gap: |p, region| if region.starts_with("arm") { 0.008 + 0.022 * smoothstep(0.08, 0.30, f::along(arm, p)) + 0.004 * sin(p.z * 90.0) } else { 0.004 }, thickness: 0.003, smooth: 10, color: dye.red }), "red");
    let nz = h.joint("neck_01").z; let rows = linspace(0, 1, 9).map(|t| linspace(0, 360, 49).map(|d| { let a = radians(d); let flare = 0.100 * (1.0 - t) ** 2.2; vec3(sin(a) * (0.080 + flare + 0.0025 * sin(a * 9.0) * (1.0 - t)), 1.318 + f::UP + 0.116 * t - 0.012 * fmax(0.0, cos(a)) * t, nz + 0.006 * t + cos(a) * (0.079 + flare * 0.62)) })); cloth.sheet(rows, 0.004, "red", #{ away: [0, 1.4 + f::UP, nz], color: shade(dye.red, 0.92) });
    let worn = f::trousers(legs, h, "pants", dye.pants);
    cuirass(armor, h, dye); skirt(plates, h, dye); for k in ["_l", "_r"] { f::pipe(legs, worn, "front" + k + ".right", 0.0032, "ember"); }
    f::sash(sash, h, 0.982, 1.042, "red", dye.red, 0.020);
    let front = f::around(h, 0, 1.03, 0.036); sash.mesh(blob([[[0, 1.010 + f::UP, front.z + 0.012], [0.026, 0.028, 0.018]], [[0.004, 1.022 + f::UP, front.z + 0.016], [0.020, 0.012, 0.018], rot(0, 0, 30)]], 0.006, #{ smooth: 2, triangles: 700 }), "red", #{ color: shade(dye.red, 1.05) });
    f::ribbon(ends, [[-0.008, 1.005 + f::UP, front.z + 0.016], [-0.040, 0.93 + f::UP, front.z + 0.030], [-0.066, 0.80 + f::UP, front.z + 0.045], [-0.062, 0.655 + f::UP, front.z + 0.050]], [0.016, 0.042], "red", dye.red, 0.012); f::ribbon(ends, [[0.010, 1.005 + f::UP, front.z + 0.018], [0.046, 0.93 + f::UP, front.z + 0.036], [0.072, 0.81 + f::UP, front.z + 0.054], [0.088, 0.690 + f::UP, front.z + 0.062]], [0.016, 0.040], "red", shade(dye.red, 1.06), -0.012);
    for s in [-1, 1] { pauldron(guards, h, s, dye); let n = f::side_name(s);
        // Bracer: dark shell, three red cords.
        f::shell(wraps, h, n, "arm", 1.24, 1.92, [0.024, 0.017], "plate", dye.dark); for q in [[1.24, 0.025], [1.36, 0.024], [1.92, 0.018]] { f::cord(wraps, h, n, "arm", q[0], q[1], 0.0046, "gold", [1, 1, 1]); } for a in [-60, 0, 60, 120, 180, 240] { wraps.tube(linspace(1.42, 1.84, 9).map(|t| { let q = h.skin_point(h.rest_arm(n, a + 14.0 * sin((t - 1.42) * 15.0), t)); q.point + q.normal * 0.024 }), linspace(0, 1, 9).map(|t| 0.0006 + 0.0024 * sin(PI() * t)), "ember", #{ segs: 5 }); }
        // Boot: shaft with a plate, a line of trim down the front, red cord at the ankle.
        f::shell(legs, h, n, "leg", 0.360, 0.110, [0.016, 0.020], "boot", dye.boot); let rows = linspace(0, 1, 9).map(|t| linspace(-62, 62, 13).map(|a| { let q = h.skin_point(h.rest_leg(n, a, lerp(0.372 + 0.030 * cos(radians(a * 1.4)), 0.140, t))); q.point + q.normal * (lerp(0.024, 0.030, smoothstep(0.0, 0.4, t)) + 0.006 * cos(radians(a))) })); let c = h.joint("calf_" + n) * 0.2 + h.joint("foot_" + n) * 0.8; legs.sheet(rows, 0.005, "plate", #{ away: c, color: shade(dye.dark, 1.08) });
        legs.tube(rows[0], 0.0046, "gold", #{ segs: 7 }); legs.tube(rows.map(|r| r[6] + normalize(r[6] - c) * 0.002), 0.0026, "ember", #{ segs: 6 }); f::cord(legs, h, n, "leg", 0.360, 0.019, 0.0046, "gold", [1, 1, 1]); f::shoe(legs, h, n, 14, #{ boot: dye.boot, sole: [0.09, 0.075, 0.085], trim: "gold" }); }
    body.finish(#{ sharp_angle: 80 }); for o in [cloth, legs, sash, ends] { o.finish(#{ ao: 0.35, ao_distance: 0.05, sharp_angle: 80 }); } for o in [armor, plates, wraps, guards] { o.finish(#{ ao: 0.35, ao_distance: 0.04, sharp_angle: 50 }); }
    [body, cloth, legs, sash, ends, plates, wraps, guards, armor]
}
fn fire_person(pose) {
    let h = f::body(pose); let at = f::head_at(h);
    #{ human: h, head: at, big: f::BIG, objects: dressed(h, #{ red: global::RED, dark: global::DARK, pants: global::PANTS, boot: global::BOOT }) + [f::sized(f::head(global::LOOK, 1.0, 0.0), "head", at), f::sized(gold_hair(), "hair", at)], faces: #{ blink: [f::sized(f::head(global::LOOK, 0.0, 0.0), "head", at)], shout: [f::sized(f::head(global::LOOK, 1.0, 1.0), "head", at)] } }
}
// Bones for what hangs loose.
fn fire_chains(p) { let h = p.human; let z = f::around(h, 0, 1.03, 0.036).z; let end = |name, x| #{ name: name, from: "pelvis", path: [[x * 0.15, 1.005 + f::UP, z + 0.017], [x * 0.7, 0.92 + f::UP, z + 0.033], [x, 0.80 + f::UP, z + 0.05], [x * 1.1, 0.67 + f::UP, z + 0.056]], stiff: 160, drag: 12, hang: 0.8, wind: 1.0 };
    f::hair_chains(p) + #{ skirt: f::hem_chains(h, "skirt", [0, 50, 112, 180, 248, 310], 0.75), ends: [end.call("end_l", 0.075), end.call("end_r", -0.060)] } }
// The bones each piece may follow.
fn fire_on() { #{ shirt: f::TRUNK, armor: ["pelvis", "spine"], guards: ["clavicle", "upperarm"], sash: ["pelvis", "spine_01"], legs: f::LEGS, wraps: ["lowerarm", "hand"] } }
fn person() { fire_person(global::POSE) }
fn build() { fire_person(global::POSE).objects }
