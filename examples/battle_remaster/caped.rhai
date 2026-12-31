// Caped warrior of the sheet: violet training clothes, white cape and cowl, silver hair.
import "fighter" as f;
const TITLE = "Caped warrior";
const STYLE = "anime";
const VIEWS = ["front", "45,0", "side", "back"];
export const MATERIALS = f::SKIN + #{
    gi:     #{ color: 0xffffff, roughness: 0.9 },
    wrap:   #{ color: 0xffffff, roughness: 0.95 },
    cape:   #{ color: 0xffffff, roughness: 0.92, double_sided: true },
    boot:   #{ color: 0xffffff, roughness: 0.6 },
};
const GI = [0.270, 0.205, 0.520]; const LAPEL = [0.130, 0.120, 0.330]; const DEEP = [0.115, 0.105, 0.270]; const NAVY = [0.125, 0.125, 0.300]; const SHIN = [0.330, 0.300, 0.560]; const BOOT = [0.135, 0.130, 0.235]; const WHITE = [0.88, 0.91, 0.97];
export const LOOK = #{ iris: [0.16, 0.62, 0.95], brow: [0.22, 0.24, 0.31] };
// Root, body, light, shine, tip: the ends of his hair freeze.
const INK = [[0.27, 0.33, 0.52], [0.60, 0.68, 0.84], [0.82, 0.88, 0.97], [1.0, 1.0, 1.0], [0.30, 0.74, 1.0]];
export const POSE = #{ shoulders: -0.9, muscle: 0.6, trunk: [[1.03, 0.290, 0.206], [1.12, 0.258, 0.194], [1.19, 0.290, 0.208], [1.29, 0.345, 0.236]], aim: #{ upperarm_l: [0.30, -0.95, -0.06], lowerarm_l: [0.04, -0.97, 0.22], upperarm_r: [-0.30, -0.95, -0.06], lowerarm_r: [-0.04, -0.97, 0.22], thigh_l: [0.17, -1, 0.02], calf_l: [0.11, -1, -0.04], thigh_r: [-0.17, -1, 0.02], calf_r: [-0.11, -1, -0.04] },
    hand_l: #{ fingers: [0.05, -0.97, 0.2], palm: [-0.95, -0.05, 0.1], curl: 1.0 }, hand_r: #{ fingers: [-0.05, -0.97, 0.2], palm: [0.95, -0.05, 0.1], curl: 1.0 } };
const MASS = #{ mid: [0.002, 0.036, -0.018], size: [0.092, 0.098, 0.106], sag: 0.10, low: [4, -10, -30, -40, -48, -64, -66] };
fn ice_hair() { hair_of(global::INK) }
fn hair_of(ink) {
    let o = object("hair"); let k = ink; let m = global::MASS; let brow = [-0.010, 0.100, 0.078]; let nape = [0.0, -0.050, -0.090]; f::mass_shell(o, m, k, brow);
    // One flame: it grows from the hairline, forehead and temples, and burns back and up. [from, tip, start, half width, layer, tone]
    let tl = [0.070, 0.030, 0.050]; let tr = [-0.070, 0.030, 0.050];
    for q in [[nape, [0.044, -0.074, -0.096], 0.05, 0.034, 1.00, 0.86], [nape, [-0.046, -0.074, -0.096], 0.05, 0.034, 1.00, 0.86], [tl, [0.100, -0.060, -0.090], 0.45, 0.036, 1.00, 0.88], [tr, [-0.090, -0.060, -0.090], 0.45, 0.036, 1.00, 0.88], [tl, [0.132, -0.046, -0.046], 0.30, 0.034, 1.02, 0.92], [tr, [-0.112, -0.048, -0.046], 0.30, 0.034, 1.02, 0.92],
              [tl, [0.060, -0.022, -0.158], 0.40, 0.046, 1.03, 0.92], [tr, [-0.060, -0.022, -0.156], 0.40, 0.046, 1.03, 0.92], [tl, [0.012, 0.022, -0.182], 0.50, 0.048, 1.05, 0.94], [tl, [0.146, 0.006, -0.060], 0.20, 0.042, 1.05, 0.95], [tr, [-0.136, 0.006, -0.056], 0.20, 0.042, 1.05, 0.95],
              [tl, [0.100, 0.034, -0.160], 0.22, 0.052, 1.07, 0.96], [tr, [-0.090, 0.034, -0.158], 0.22, 0.052, 1.07, 0.96], [tr, [-0.020, 0.080, -0.196], 0.36, 0.054, 1.08, 0.97], [tl, [0.162, 0.066, -0.044], 0.10, 0.046, 1.08, 0.98], [tr, [-0.153, 0.096, -0.010], 0.08, 0.042, 1.08, 1.0],
              [tl, [0.070, 0.110, -0.186], 0.16, 0.058, 1.10, 0.98], [tr, [-0.090, 0.116, -0.150], 0.14, 0.054, 1.10, 0.98], [brow, [0.010, 0.158, -0.176], 0.36, 0.058, 1.11, 0.99], [tl, [0.116, 0.140, -0.118], 0.08, 0.054, 1.10, 1.0], [brow, [0.152, 0.148, -0.040], 0.20, 0.050, 1.12, 1.01], [brow, [-0.110, 0.170, -0.012], 0.14, 0.044, 1.12, 1.02],
              [brow, [0.052, 0.218, -0.128], 0.22, 0.060, 1.13, 1.0], [brow, [-0.040, 0.196, -0.096], 0.16, 0.052, 1.13, 1.01], [brow, [0.100, 0.220, -0.040], 0.10, 0.056, 1.14, 1.03], [brow, [-0.027, 0.211, -0.010], 0.05, 0.048, 1.15, 1.04], [brow, [0.030, 0.206, 0.012], 0.03, 0.046, 1.16, 1.05], [brow, [0.076, 0.140, 0.060], 0.02, 0.032, 1.16, 1.05]] { f::lock(o, m, k, q[0], q[1], q[2], q[3] * 0.92, q[4], q[5]); }
    for q in [[tl, [0.066, 0.196, -0.110], 0.056], [tr, [-0.052, 0.186, -0.104], 0.054], [tl, [0.058, 0.172, -0.158], 0.054], [tr, [-0.050, 0.156, -0.156], 0.052], [tl, [0.092, 0.176, -0.060], 0.050], [tr, [-0.074, 0.180, -0.044], 0.048]] { f::lock(o, m, k, q[0], q[1], 0.12, q[2], 1.06, 0.98); }
    // Behind, seen from the back: spikes that rise from the nape over each other.
    for q in [[[0.090, 0.010, -0.140], 0.030], [[-0.086, 0.010, -0.138], 0.030], [[0.030, 0.020, -0.168], 0.034], [[-0.034, 0.024, -0.168], 0.034], [[0.074, 0.074, -0.176], 0.036], [[-0.080, 0.076, -0.164], 0.036], [[0.012, 0.090, -0.192], 0.038], [[-0.044, 0.126, -0.178], 0.036], [[0.056, 0.140, -0.176], 0.038]] { f::lock(o, m, k, nape, q[0], 0.10, q[1] * 1.15, 1.04, 0.97); }
    for s in [-1, 1] { for q in [[[0.104, -0.030, 0.006], 0.028, 1.02], [[0.118, 0.012, 0.030], 0.028, 1.06]] { f::lock(o, m, k, brow, [s * q[0][0], q[0][1], q[0][2]], 0.12, q[1], q[2], 0.97); } }
    // Fringe: broad strands on a mass of their own; the long one falls between the eyes.
    let front = #{ mid: [0.0, 0.028, 0.000], size: [0.096, 0.082, 0.104], low: [] }; let seam = [-0.010, 0.106, 0.070];
    for q in [[[-0.142, -0.022, 0.030], 0.06, 0.032, 1.04, 0.99], [[0.114, -0.040, 0.036], 0.06, 0.032, 1.00, 0.97], [[-0.102, -0.052, 0.056], 0.04, 0.030, 1.04, 1.01], [[0.092, -0.030, 0.074], 0.03, 0.030, 1.04, 1.01], [[-0.064, -0.020, 0.096], 0.0, 0.028, 1.08, 1.04], [[0.054, -0.018, 0.100], 0.0, 0.026, 1.08, 1.04], [[0.012, -0.044, 0.102], 0.0, 0.028, 1.10, 1.07], [[-0.058, 0.052, 0.166], 0.0, 0.024, 1.12, 1.06]] { f::lock(o, front, k, seam, q[0], q[1], q[2], q[3], q[4]); }
    o
}
// Wrapped jacket without sleeves: a V to the breastbone, two crossed lapels, a skirt under the sash.
fn jacket(o, h, hem) {
    let arm = f::on_arm(h); let nz = h.rest_joint("neck_01").z - 0.01;
    o.mesh(h.garment(|p, region| { if region == "torso" { let v = if p.z > nz { 1.255 + f::UP + 1.05 * abs(p.x) - p.y } else { 1.0 }; return fmin(fmin(p.y - 0.96 - f::UP, v), (if p.z > nz { 1.395 } else { 1.350 }) + f::UP - p.y); } if region.starts_with("arm") { return -0.03 - f::along(arm, p); } -1.0 },
        #{ gap: |p, region| 0.004 + 0.006 * smoothstep(1.15, 1.21, p.y) + 0.010 * exp(-(((p.y - 1.195) / 0.030) ** 2.0)), thickness: 0.004, smooth: 26, color: global::GI }), "gi");
    // Lapels: her left over his right, bands of lighter cloth.
    for q in [[0.022, [[-0.092, 1.362], [-0.090, 1.310], [-0.052, 1.240], [0.010, 1.180], [0.060, 1.130]]], [0.030, [[0.092, 1.362], [0.092, 1.305], [0.050, 1.220], [-0.020, 1.140], [-0.080, 1.055]]]] { let rise = q[0]; let marks = q[1]; let line = catmull_rom(marks.map(|e| f::cast(h, e[0], e[1], 1, rise)), 7); o.strap(line, line.map(|p| vec3(p.x * 1.2, 0.15, 1)), 0.052, 0.006, "gi", #{ color: global::LAPEL }); let n1 = line.len() - 1; for e in [-1, 1] { let edge = []; for i in 0..=n1 { let d = normalize(line[fmin(i + 1, n1).to_int()] - line[fmax(i - 1, 0).to_int()]); edge.push(line[i] + normalize(cross(d, normalize(vec3(line[i].x * 1.2, 0.15, 1)))) * (e * 0.026) + vec3(0, 0, 0.004)); } o.tube(edge, 0.0026, "silver", #{ segs: 6 }); } }
    let nape = linspace(-50, 50, 15).map(|a| { let q = h.skin_point(h.rest_trunk(180 + a, 1.375 + f::UP)); q.point + q.normal * 0.018 }); o.strap(nape, nape.map(|p| vec3(p.x, 0.2, p.z - h.joint("neck_01").z)), 0.045, 0.005, "gi", #{ color: global::LAPEL });
    // Skirt: one turn that starts and ends in front, a little to his right.
    let c = vec3(0, 0.88 + f::UP, h.joint("spine_01").z); hem.sheet(linspace(0, 1, 18).map(|v| linspace(-18, 346, 121).map(|a| { let pleat = 0.007 * v * sin(radians(a * 7.0)) + 0.005 * v * sin(radians(a * 13.0 + 40.0)); let over = 0.012 * smoothstep(330.0, 346.0, a); f::around(h, a, lerp(1.005, 0.752 + 0.008 * cos(radians(a * 2.0)), v), 0.004 + pleat + 0.010 - over) })), 0.004, "gi", #{ away: c, color: global::GI });
    hem.sheet(linspace(0, 1, 12).map(|v| linspace(-19, -8, 4).map(|a| f::around(h, a, lerp(1.0, 0.752, v), 0.022))), 0.003, "gi", #{ away: c, color: global::LAPEL });
    // Border of the skirt: a dark band between two lines.
    let low = |a| 0.752 + 0.008 * cos(radians(a * 2.0)); let rim = |a, y| f::around(h, a, y, 0.024 + 0.007 * sin(radians(a * 7.0)) + 0.005 * sin(radians(a * 13.0 + 40.0)) - 0.012 * smoothstep(330.0, 346.0, a));
    hem.sheet(linspace(0, 1, 4).map(|v| linspace(-18, 346, 121).map(|a| rim.call(a, low.call(a) + 0.036 * v))), 0.003, "gi", #{ away: c, color: global::LAPEL }); for y in [0.0, 0.036] { hem.tube(linspace(-18, 346, 121).map(|a| rim.call(a, low.call(a) + y)), 0.0026, "silver", #{ segs: 6 }); }
}
// Cape as drawn: closed under the cowl, open over the chest, behind the arms from the elbow down, wide at the hem.
// Every height gives the front edge [x, z] and the depth of the back; the cloth is an arc from edge to edge.
const FALL = [[1.415, 0.030, 0.120, 0.150, 0.120], [1.385, 0.050, 0.150, 0.186, 0.178], [1.345, 0.085, 0.165, 0.204, 0.240], [1.290, 0.170, 0.150, 0.212, 0.292], [1.230, 0.270, 0.085, 0.220, 0.330], [1.160, 0.335, -0.010, 0.232, 0.360], [1.030, 0.420, -0.110, 0.285, 0.430], [0.900, 0.495, -0.160, 0.350, 0.500], [0.750, 0.580, -0.200, 0.420, 0.580], [0.600, 0.660, -0.225, 0.490, 0.660], [0.400, 0.730, -0.240, 0.550, 0.730]];
fn cape_at(h, u, v) {
    let n = h.joint("neck_01"); let z = n.z + 0.02; let col = |c| interp(v, linspace(0, 1, 11), global::FALL.map(|r| r[c])); let y = col.call(0) + f::UP; let wide = col.call(4); let back = col.call(3); let ez = col.call(2); let ex = col.call(1);
    // Angle of the edge on the arc, from the back.
    let front = 0.185; let open = if ez > 0.0 { 90.0 + degrees(asin(fmin(ez / front, 0.96))) } else { degrees(acos(clamp(0.0 - ez / back, 0.0, 1.0))) };
    let r = radians(u * open); let k = smoothstep(0.25, 1.0, v); let edge = smoothstep(1.0, 0.86, abs(u)); let wave = sin(u * 13.0 + 0.6) + 0.35 * sin(u * 23.0 + 1.9);
    let fold = k * 0.042 * wave * edge; let swag = 0.009 * sin(v * 36.0 + 26.0 * u * u) * smoothstep(0.04, 0.16, v) * smoothstep(0.66, 0.36, v) * smoothstep(0.80, 0.50, abs(u));
    let c = cos(r); let depth = if c > 0.0 { back } else { front }; let corner = smoothstep(0.80, 1.0, abs(u)); let pull = (ex - sin(radians(open)) * wide) * abs(u) ** 5.0 * sign(u);
    let p = vec3(n.x + sin(r) * (wide + fold * 0.6 + swag) + pull, y + k ** 3.0 * (0.030 * cos(u * 13.0 + 0.6) * edge - 0.200 * corner), z - c * (depth + fold + swag)); if v > 0.8 { p.x -= sign(u) * 0.09 * corner * smoothstep(0.8, 1.0, v); }
    // It rests on shoulders and arms.
    for s in ["l", "r"] { let a = h.joint("upperarm_" + s); let b = h.joint("lowerarm_" + s); let t = clamp(dot(p - a, b - a) / dot(b - a, b - a), 0.0, 1.0); let q = a + (b - a) * t; let far = length(p - q); let need = lerp(0.084, 0.072, t) * smoothstep(0.95, 0.35, t); if far < need { let d = p - q; d = if far > 0.01 { d } else { vec3(0, 1, 0) }; if d.y < 0.0 && t < 0.3 { d.y = 0.0 - d.y; } p = q + normalize(d) * need; } }
    #{ p: p, dark: smoothstep(-0.25, -0.55, wave) * k * edge + 0.7 * smoothstep(-0.004, -0.0075, swag) }
}
// One layer, seen from both sides: two would cut through each other when the cloth folds in a fight.
fn cape(o, h) { let z = h.joint("neck_01").z; let rows = []; let colors = [];
    for v in linspace(0, 1, 64) { let row = []; for u in linspace(-1, 1, 201) { let q = cape_at(h, u, v); row.push(q.p); 
        // Frost climbs from the hem; along the edges a dark border with a silver line and small diamonds.
        let side = abs(u); let far = fmin((1.0 - v) * 1.10, (1.0 - side) * lerp(0.45, 1.25, v)); let base = mix(mix(global::WHITE, [0.36, 0.66, 0.96], 0.85 * smoothstep(0.52, 1.0, v + 0.05 * sin(u * 31.0) + 0.03 * sin(u * 67.0))), [0.42, 0.50, 0.74], 0.75 * q.dark);
        colors.push(if far < 0.085 { [0.105, 0.120, 0.340] } else { base }); } rows.push(row); }
    o.grid(rows, "cape", #{ away: vec3(0, 1.0, z + 0.02), colors: colors });
    // The silver line of the border, sewn on: down one side, along the hem, up the other.
    let side = |v| 1.0 - 0.090 / lerp(0.45, 1.25, v); let path = []; let low = 0.918; for v in linspace(0.06, low, 40) { path.push([side.call(v) * -1.0, v]); } for u in linspace(side.call(low) * -1.0, side.call(low), 90).extract(1) { path.push([u, low]); } for v in linspace(low, 0.06, 40).extract(1) { path.push([side.call(v), v]); }
    o.tube(path.map(|q| cape_at(h, q[0], q[1]).p), 0.0050, "silver", #{ segs: 6 }); }
// Cowl: three loose turns of cloth that sag in front.
fn cowl(o, h) { cowl_of(o, h, global::WHITE); }
fn cowl_of(o, h, light) {
    let z = h.joint("neck_01").z;
    for q in [[0.142, 0.122, 1.396, 0.034, 0.062, 0.0], [0.122, 0.108, 1.428, 0.032, 0.056, 1.9], [0.106, 0.098, 1.458, 0.025, 0.056, 3.7]] { let rows = [];
        for i in 0..=72 { let a = radians(5.0 * i); let s = sin(a); let c = cos(a); let out = normalize(vec3(s / q[0], 0, c / q[1])); let mid = vec3(s * q[0], q[2] + f::UP - q[4] * smoothstep(-0.2, 1.0, c) + 0.007 * sin(a * 2.0 + q[5]), z + 0.022 + c * q[1] * (1.0 + 0.10 * fmax(0.0, c)));
            rows.push(linspace(0, 352, 28).map(|b| { let e = radians(b); let crease = 0.10 * sin(e * 3.0 + a * 2.0 + q[5]) + 0.06 * sin(e * 5.0 - a * 3.0 + q[5]); let r = q[3] * (1.0 + crease) * (1.0 + 0.12 * sin(a * 3.0 + q[5])); mid + out * (r * 0.86 * cos(e)) + vec3(0, r * 1.05 * sin(e), 0) })); }
        o.rings(rows, "cape", #{ cap: false, color: shade(light, if q[2] > 1.45 { 0.96 } else { 1.0 }) }); }
}
fn cape_lines(h) { [-105, -70, -35, 0, 35, 70, 105].map(|a| [0.12, 0.35, 0.56, 0.78, 1.0].map(|v| cape_at(h, a / 112.0, v).p)) }
fn ice_person(pose) {
    let h = f::body(pose); let at = f::head_at(h); let body = object("body"); let cloth = object("tunic"); let legs = object("legs"); let sash = object("sash"); let hem = object("hem"); let wraps = object("wraps"); let cloak = object("cape"); let arm = f::on_arm(h);
    f::bare(body, h, |p, region| if region.starts_with("arm") || region.starts_with("hand") { 1.0 } else if region == "torso" { p.y - 1.21 } else if region == "head" { 1.495 - p.y } else { -1.0 }); f::neck(body, h, at, 1.40 + f::UP, 0.045);
    jacket(cloth, h, hem); let worn = f::trousers(legs, h, "gi", shade(global::GI, 0.80)); for k in ["_l", "_r"] { f::pipe(legs, worn, "front" + k + ".right", 0.0030, "silver"); } f::sash(sash, h, 0.982, 1.062, "gi", global::DEEP, 0.020);
    for s in ["l", "r"] { f::wrap(wraps, h, s, "arm", 1.36, 1.92, 5, 0.014, "wrap", global::NAVY); f::cord(wraps, h, s, "arm", 1.36, 0.020, 0.0040, "silver", [1, 1, 1]); f::wrap(legs, h, s, "leg", 0.365, 0.105, 7, 0.016, "wrap", global::SHIN); f::shoe(legs, h, s, 14, #{ boot: global::BOOT, sole: [0.07, 0.07, 0.13], trim: "silver" }); }
    cape(cloak, h); let roll = object("cowl"); cowl(roll, h); f::gem(roll, vec3(0, 1.318 + f::UP, h.joint("neck_01").z + 0.190), [0, 0.25, 1], 0.024, 0.036, "silver", "chillglow"); roll.finish(#{ ao: 0.25, ao_distance: 0.06, sharp_angle: 85 });
    body.finish(#{ sharp_angle: 80 }); for o in [cloth, legs, sash, hem, wraps] { o.finish(#{ ao: 0.35, ao_distance: 0.05, sharp_angle: 75 }); } cloak.finish(#{ ao: 0.25, ao_distance: 0.08, sharp_angle: 85 });
    let lines = cape_lines(h);
    #{ human: h, head: at, big: f::BIG, lines: lines, objects: [body, cloth, legs, sash, hem, wraps, roll, cloak, f::sized(f::head(global::LOOK, 1.0, 0.0), "head", at), f::sized(ice_hair(), "hair", at)], faces: #{ blink: [f::sized(f::head(global::LOOK, 0.0, 0.0), "head", at)], shout: [f::sized(f::head(global::LOOK, 1.0, 1.0), "head", at)] } }
}
// Bones for what hangs loose: hair and cape.
fn ice_chains(p) { f::hair_chains(p) + #{ cape: cape_chains(p), hem: f::hem_chains(p.human, "hem", [0, 45, 90, 135, 180, 225, 270, 315], 0.752) } }
// The bones each piece may follow: cloth beside a hanging hand never belongs to the hand.
fn ice_on() { #{ tunic: f::TRUNK, cowl: ["spine_03", "neck", "clavicle"], sash: ["pelvis", "spine_01"], legs: f::LEGS, wraps: ["lowerarm", "hand"] } }
fn cape_chains(p) { let n = -1; p.lines.map(|l| { n += 1; #{ name: "cape_" + n, from: "spine_03", path: l, stiff: 150, drag: 17, hang: 0.85, wind: 1.0 } }) }
// The skeleton is bound with open hands: in a closed fist fingers and palm touch, and would share bones.
const BIND = POSE + #{ hand_l: #{ fingers: [0.10, -0.97, 0.12], palm: [-0.95, -0.05, 0.1], curl: 0.15, spread: 0.3 }, hand_r: #{ fingers: [-0.10, -0.97, 0.12], palm: [0.95, -0.05, 0.1], curl: 0.15, spread: 0.3 } };
fn person() { ice_person(global::BIND) }
fn build() { ice_person(global::POSE).objects }
