// Remaster of a 2D fighting game scene as an anime game cinematic: ice, fire, a beam, meteors.
// Film:  geomeshy film examples/battle_remaster/battle.rhai -o out/battle.mp4
// Still: geomeshy film examples/battle_remaster/battle.rhai -o out/still --at 7.0
// The hero looks at +Z, where the enemies are; the camera stays on +X, as the original screen.
import "hero" as hero;
import "arena" as arena;
const TITLE = "Battle remaster";
const STYLE = "anime";
export const MATERIALS = hero::MATERIALS + arena::MATERIALS + #{
    ghost:  #{ color: 0x20222f, roughness: 0.8 },
    shell:  #{ color: 0x3b4258, metallic: 0.6, roughness: 0.35 },
    slate:  #{ color: 0x6a7390, metallic: 0.6, roughness: 0.35 },
    line:   #{ color: 0x9fe6ff, glow: 1.0 },
    eye:    #{ color: 0xff4a3a, glow: 1.0 },
    rag:    #{ color: 0x6a1f2c, roughness: 0.9, double_sided: true },
    ice:    #{ color: 0xffffff, roughness: 0.15 },
    frost:  #{ color: 0x9af4ff, glow: 1.0 },
    beam:   #{ color: 0xffd23a, glow: 1.0 },
    core:   #{ color: 0xfff6c8, glow: 1.0 },
    magma:  #{ color: 0x3a1c18, roughness: 0.9 },
    flame:  #{ color: 0xff8a2a, glow: 1.0 },
    ring:   #{ color: 0xfff0c0, glow: 1.0 },
};
fn V(p) { vec3(p) }

// ---------- Things of magic. Each is built small for the rest state and full as a shape ----------
// k scales a whole part about its own origin, so it can grow.
fn grown(name, k, make) { let o = object(name); let q = object("part"); make.call(q); o.add(q, #{ scale: k }); o }
fn ice_wall(name, seed, side, k) {
    grown(name, k, |o| { let r = rng(seed);
        for n in 0..46 { let u = r.range(-1.0, 1.0); let row = n % 3; let x = u * 1.25; let z = side * (0.34 * row + r.range(-0.12, 0.12));
            let h = (0.75 + 0.75 * row) * r.range(0.65, 1.15) * (1.0 - 0.38 * u * u); let d = normalize(vec3(u * 0.55 + r.range(-0.18, 0.18), 1.0, side * (0.25 + 0.30 * row + r.range(-0.15, 0.2))));
            let w = h * r.range(0.105, 0.15); let turn = facing(d, [r.range(-1, 1), 0.1, 1]); let tone = r.range(0.0, 1.0);
            let body = mix([0.16, 0.72, 0.86], [0.55, 0.95, 1.0], tone);
            o.lathe([[w * 0.55, -0.15], [w, h * 0.30], [w * 0.86, h * 0.66], [0, h]], "ice", #{ segs: 6, at: [x, 0, z], rot: turn, flat: true, colors: [shade(body, 0.75), body, mix(body, [0.85, 1.0, 1.0], 0.45), [0.95, 1.0, 1.0]] });
            // White heart that shows on one side, as the bright pixels did.
            if n % 2 == 0 { o.lathe([[0, h * 0.05], [w * 0.42, h * 0.32], [w * 0.30, h * 0.70], [0, h * 0.93]], "frost", #{ segs: 4, at: V([x, 0, z]) + vec3(w * 0.62, 0, -side * w * 0.3), rot: turn }); } }
        for n in 0..34 { let a = r.range(0, 6.28); let d = r.range(0.7, 1.7); let h = r.range(0.10, 0.34); let out = vec3(cos(a) * d, 0, side * abs(sin(a)) * d * 0.8 - side * 0.2);
            o.lathe([[h * 0.16, -0.05], [h * 0.2, h * 0.3], [0, h]], "ice", #{ segs: 5, at: out, rot: facing(normalize(vec3(cos(a) * 0.5, 1, side * 0.5)), [0, 0, 1]), flat: true, color: [0.62, 0.95, 1.0] }); } })
}
fn shard(name, seed) { let o = object(name); let r = rng(seed); let s = r.range(0.07, 0.22); o.lathe([[0, -s], [s * r.range(0.5, 0.8), -s * 0.2], [s * r.range(0.35, 0.6), s * 0.5], [0, s * 1.25]], "ice", #{ segs: 5, flat: true, color: mix([0.25, 0.78, 0.90], [0.75, 0.98, 1.0], r.f()), rot: [r.range(0, 90), r.range(0, 90), 0] }); o }
fn SHARDS() { 40 }
fn plank(name, seed) { let o = object(name); let r = rng(seed); o.box([0, 0, 0], [r.range(0.09, 0.15), r.range(0.25, 0.6), 0.026], "wood", #{ bevel: 0.006, color: shade([0.55, 0.35, 0.17], r.range(0.8, 1.2)) }); o }
fn egg(o, at, w, h) { o.lathe([[0, 0], [w * 0.7, h * 0.08], [w, h * 0.30], [w * 0.55, h * 0.70], [0, h]], "flame", #{ segs: 12, at: at }); }
// Fire around his feet: a ring with a gap toward the camera, so the figure stays clear.
fn blaze() { let o = object("blaze"); for k in 0..13 { let a = radians(118.0 + 304.0 * k / 12.0); let h = 0.55 + 0.32 * abs(sin(k * 2.3)); egg(o, [sin(a) * 1.02, 0, cos(a) * 1.25], 0.17, h); } o }
fn path_fire() { let o = object("trail"); for k in 0..11 { egg(o, [0.10 * sin(k * 2.1), 0, 1.6 + 0.52 * k], 0.17, 0.42 + 0.20 * abs(sin(k * 1.7))); } o }
fn landed(k) { let o = object("landed_" + k); for i in 0..3 { egg(o, [0.42 * (i - 1), 0, 0.16 * sin(i * 3.0 + k)], 0.18, if i == 1 { 0.80 } else { 0.5 }); } o }
fn LEN() { 17.0 }
// Beam along +Z. wide and long are separate shapes: it shoots out thin and then swells.
fn beam(wide, long) {
    let o = object("beam"); let tube = |r0, mat, wave| { let rows = [];
        for i in 0..=60 { let t = i / 60.0; let z = long * t; let swell = r0 * wide * smoothstep(0.0, 0.035, t) ** 0.5 * (1.0 + wave * sin(t * 62.0)); rows.push(linspace(0, 345, 24).map(|a| vec3(sin(radians(a)) * swell, cos(radians(a)) * swell, z))); }
        o.rings(rows, mat); };
    tube.call(0.20, "core", 0.08);
    // Ribbons that wind around it.
    for s in 0..3 { let path = linspace(0, 1, 121).map(|t| { let a = 6.283 * (s / 3.0 + t * 7.0); vec3(sin(a) * 0.27 * wide, cos(a) * 0.27 * wide, long * (0.01 + 0.98 * t)) }); o.tube(path, 0.045 * wide, "beam", #{ segs: 8 }); }
    o
}
fn torus(name, r, w, mat) { let o = object(name); o.tube(linspace(0, 360, 49).map(|a| vec3(sin(radians(a)) * r, cos(radians(a)) * r, 0)), w, mat, #{ segs: 6 }); o }
fn wave_ring(k) { let o = object("shock"); let rows = [[1.0, 0.0], [0.992, 0.12], [0.980, 0.03], [0.972, 0.0]].map(|q| linspace(0, 360, 61).map(|a| vec3(sin(radians(a)) * q[0] * k, q[1] * (0.25 + 0.75 * k / 6.0) * (1.0 + 0.35 * sin(radians(a * 13.0))), cos(radians(a)) * q[0] * k))); o.grid(rows, "ring", #{ along: [0, 1, 0] }); o }
fn ball(name, k, mat, spikes) { grown(name, k, |o| { o.lathe(linspace(-90, 90, 17).map(|e| [cos(radians(e)), sin(radians(e))]), mat, #{ segs: 28 });
    for n in 0..spikes { let y = 1.0 - 2.0 * (n + 0.5) / spikes; let q = (1.0 - y * y) ** 0.5; let a = 2.39996 * n; let d = vec3(q * cos(a), y, q * sin(a)); o.lathe([[0.16, 0], [0, 0.45 + 0.5 * abs(sin(n * 2.7))]], mat, #{ segs: 5, at: d * 0.93, rot: facing(d, [0.1, 0.2, 1]) }); } }) }
// Burning rock; its flame points back along the way it came.
fn FALL() { normalize(vec3(-0.10, -0.62, 0.86)) }
fn meteor(k) { let o = object("meteor_" + k); let r = 0.24 + 0.06 * (k % 3); let c = vec3(0, 0, 0);
    let rows = linspace(-85, 85, 9).map(|e| linspace(0, 360, 15).map(|a| { let d = vec3(cos(radians(e)) * sin(radians(a)), sin(radians(e)), cos(radians(e)) * cos(radians(a))); d * (r * (0.75 + 0.5 * noise3(d * 1.7 + vec3(k, 0, 0), 9))) })); o.grid(rows, "magma", #{ away: c, flat: true });
    let back = FALL() * -1.0; o.lathe([[0, -r * 1.5], [r * 1.4, -r * 0.7], [r * 1.7, r * 0.8], [r * 1.35, r * 4.5], [r * 0.7, r * 9.0], [0, r * 12.0]], "flame", #{ segs: 14, at: c, rot: facing(back, [1, 0, 0]) }); o }
fn boom() { let o = object("boom"); let r = rng(8); for k in 0..7 { let a = 0.9 * k; let d = if k == 0 { 0.0 } else { r.range(1.2, 1.9) }; egg(o, [cos(a) * d, 0, sin(a) * d], if k == 0 { 1.35 } else { 0.80 }, if k == 0 { 4.4 } else { r.range(1.8, 3.0) }); } o }

// ---------- Enemies: line drawings in the original, so dark bodies drawn with light ----------
fn ACT(which) { switch which {
    "guard" => #{ thigh_l: [0.10, -0.90, 0.45], calf_l: [0.05, -1, -0.10], thigh_r: [-0.10, -0.95, -0.25], calf_r: [-0.05, -0.85, -0.50], upperarm_l: [0.35, -0.75, 0.55], lowerarm_l: [-0.25, 0.60, 0.80], upperarm_r: [-0.35, -0.85, 0.35], lowerarm_r: [0.20, 0.45, 0.90] },
    "run_a" => #{ thigh_l: [0.03, -0.70, 0.75], calf_l: [0, -0.95, -0.30], thigh_r: [-0.03, -0.85, -0.50], calf_r: [0, -0.25, -0.95], upperarm_l: [0.25, -0.70, -0.65], lowerarm_l: [0.05, -0.75, 0.65], upperarm_r: [-0.25, -0.70, 0.65], lowerarm_r: [0.10, 0.35, 0.95] },
    "run_b" => #{ thigh_r: [-0.03, -0.70, 0.75], calf_r: [0, -0.95, -0.30], thigh_l: [0.03, -0.85, -0.50], calf_l: [0, -0.25, -0.95], upperarm_r: [-0.25, -0.70, -0.65], lowerarm_r: [-0.05, -0.75, 0.65], upperarm_l: [0.25, -0.70, 0.65], lowerarm_l: [-0.10, 0.35, 0.95] },
    _ => #{ thigh_l: [0.25, -0.35, 0.90], calf_l: [0.10, -0.80, 0.55], thigh_r: [-0.25, -0.60, 0.75], calf_r: [-0.10, -0.95, 0.20], upperarm_l: [0.70, 0.35, 0.60], lowerarm_l: [0.50, 0.40, 0.75], upperarm_r: [-0.70, 0.45, 0.55], lowerarm_r: [-0.55, 0.20, 0.80] } } }
// Raiders: the outline drawings of the original, grown into masked soldiers with light in the seams.
fn raider(name, act) {
    let h = human(#{ height: 1.74, male: 1.0, muscle: 0.55, smooth: 90, aim: ACT(act), hand_l: #{ fingers: [0, 0.3, 1], palm: [-1, 0, 0], curl: 1.0 }, hand_r: #{ fingers: [0, 0.3, 1], palm: [1, 0, 0], curl: 1.0 } });
    let o = object(name); let J = |n| h.rest_joint(n); let hip = J.call("pelvis").y; let neck = J.call("neck_01").y; let knee = J.call("calf_l").y; let elbow = J.call("lowerarm_l"); let hand = J.call("hand_l"); let sh = J.call("upperarm_l"); let foot = J.call("foot_l");
    let along = |p| { let q = vec3(abs(p.x), p.y, p.z); let d = normalize(hand - sh); dot(q - sh, d) / length(hand - sh) };
    o.mesh(h.garment(|p, region| if region.starts_with("foot") { -1.0 } else if region == "head" { neck + 0.10 - p.y } else { 1.0 }, #{ gap: 0.004, thickness: 0, smooth: 6 }), "ghost");
    let plate = |f, gap, mat| o.mesh(h.garment(f, #{ gap: gap, thickness: 0.007, smooth: 16 }), mat);
    // Cuirass in three layers, a gorget, belt with skirt, all cut on slanted lines.
    plate.call(|p, region| if region == "torso" || region.starts_with("arm") { fmin(fmin(p.y - (neck - 0.24 + 0.55 * abs(p.x)), neck - 0.015 - p.y), 0.19 - abs(p.x)) } else { -1.0 }, 0.026, "shell");
    plate.call(|p, region| if region == "torso" { fmin(p.y - (hip + 0.15 + 0.35 * abs(p.x)), neck - 0.19 + 0.4 * abs(p.x) - p.y) } else { -1.0 }, 0.017, "slate");
    plate.call(|p, region| if region == "torso" { fmin(p.y - (hip + 0.05 - 0.30 * abs(p.x)), hip + 0.165 + 0.35 * abs(p.x) - p.y) } else { -1.0 }, 0.012, "shell");
    plate.call(|p, region| if region == "torso" || region == "head" { fmin(p.y - neck + 0.030, neck + 0.035 - p.y) } else { -1.0 }, 0.022, "slate");
    // Lines of light: a V on the breast, the belt, a ring on each limb.
    let cast = |x, y, side, lift| { let c = h.skin_cast([x, y, side], [0, 0, -side]); c.point + c.normal * lift };
    for side in [-1, 1] { o.tube(linspace(-0.150, 0.150, 25).map(|x| cast.call(x, neck - 0.232 + 0.55 * abs(x), side, 0.034)), 0.0046, "line", #{ segs: 6 }); o.tube(linspace(-0.120, 0.120, 21).map(|x| cast.call(x, hip + 0.158 + 0.35 * abs(x), side, 0.022)), 0.0026, "line", #{ segs: 6 }); }
    let core = cast.call(0, neck - 0.150, 1, 0.032); o.plate([[0, 0.044], [0.024, 0.008], [0, -0.052], [-0.024, 0.008]], 0.010, "slate", #{ bevel: 0.003, at: core }); o.plate([[0, 0.028], [0.014, 0.005], [0, -0.034], [-0.014, 0.005]], 0.016, "line", #{ bevel: 0.003, at: core });
    let belt = hero::band(o, h, [0, hip + 0.035, 0], [0, 1, 0], 0.044, 0.018, 0.008, "slate"); hero::rim(o, h, [0, hip + 0.035, 0], [0, 1, 0], 0.028, 0.0036, "line");
    // Skirt of long plates and a torn cloth between the legs.
    for a in [-100, -58, 58, 100, 140, -140] { let q = h.skin_point(h.rest_trunk(a, hip + 0.01)); let m = normalize(vec3(q.normal.x, 0, q.normal.z)); let up = vec3(m.x * -0.30, 1, m.z * -0.30); o.plate([[-0.050, 0.02], [0.050, 0.02], [0.062, -0.110], [0.020, -0.190], [-0.052, -0.140]], 0.010, "shell", #{ bevel: 0.003, at: q.point + m * 0.034, rot: facing(up, m) }); }
    for side in [-1, 1] { let z = cast.call(0, hip + 0.02, side, 0.026).z; o.sheet(linspace(0, 1, 9).map(|t| linspace(-1, 1, 13).map(|e| vec3(e * (0.066 + 0.022 * t), hip + 0.02 - t * (0.40 + 0.05 * sin(e * 9.0) * t), z + side * (0.07 * t + 0.010 * sin(e * 7.0) * t)))), 0.004, "rag", #{ along: [0, 0, side] }); }
    for s in ["l", "r"] { let k = if s == "l" { 1.0 } else { -1.0 };
        plate.call(|p, region| if region == "arm_" + s || region == "hand_" + s { fmin(along.call(p) - 0.60, 0.95 - along.call(p)) * 0.5 } else { -1.0 }, 0.017, "shell"); let fore = lerp(elbow, hand, 0.30); hero::rim(o, h, vec3(k * fore.x, fore.y, fore.z), vec3(k * (hand.x - elbow.x), hand.y - elbow.y, hand.z - elbow.z), 0.026, 0.0036, "line");
        plate.call(|p, region| if region == "leg_" + s { fmin(knee - 0.03 - p.y, p.y - foot.y - 0.04) } else { -1.0 }, |p, region| 0.014 + 0.010 * smoothstep(knee - 0.16, knee - 0.03, p.y), "shell"); let calf = h.rest_joint("calf_" + s); hero::rim(o, h, [k * foot.x, knee - 0.050, calf.z - 0.01], [0, 1, 0], 0.032, 0.0040, "line");
        plate.call(|p, region| if region == "leg_" + s { fmin(p.y - knee - 0.07, hip - 0.10 + 0.5 * (abs(p.x) - 0.05) - p.y) } else { -1.0 }, 0.012, "slate");
        // Boot: one closed shape with a ridge, so no toes show.
        let a = h.joint("foot_" + s); let boot = object("boot"); let st = [[-0.075, 0.030, 0.060], [-0.055, 0.042, 0.105], [-0.010, 0.050, 0.150], [0.040, 0.052, 0.118], [0.090, 0.054, 0.082], [0.135, 0.046, 0.060], [0.175, 0.026, 0.042], [0.200, 0.006, 0.026]];
        boot.rings(st.map(|q| [[-1, 0], [-1, 0.25], [-0.72, 0.72], [0, 1], [0.72, 0.72], [1, 0.25], [1, 0]].map(|e| vec3(q[1] * e[0], 0.004 + q[2] * e[1], q[0]))), "slate", #{ flat: true });
        let toe = h.turn_with("foot_" + s, [0, 0, 1]); let lift = h.turn_with("foot_" + s, [0, 1, 0]); let base = a - lift * foot.y; o.add(boot, #{ at: base, rot: facing(lift, toe) });
        // Knee and shoulder: bladed shells with an edge of light.
        let kn = h.skin_point(h.rest_leg(s, 0, knee + 0.01)); o.lathe([[0.062, -0.020], [0.050, 0.008], [0.020, 0.030], [0, 0.050]], "slate", #{ segs: 6, flat: true, at: kn.point + kn.normal * 0.014, rot: facing(kn.normal, [0, 1, 0]) });
        let j = h.joint("upperarm_" + s); let d = normalize(h.joint("lowerarm_" + s) - j); let up = normalize(vec3(k * 0.7, 0.9, 0)); let z = vec3(0, 0, 1); let across = normalize(cross(up, z)) * k;
        for i in 0..3 { let c = j + d * (0.046 * i) + up * (0.012 - 0.004 * i); let r = 0.098 - 0.010 * i; let rows = linspace(0, 1, 8).map(|v| linspace(-1, 1, 19).map(|q| { let e = radians(92.0 * q); let b = radians(lerp(if i == 0 { -60 } else { -14 }, 30 + 22.0 * (1.0 - abs(q)), v)); c + (up * cos(e) + z * sin(e)) * (r * cos(b)) + across * (r * sin(b)) }));
            o.sheet(rows, 0.007, if i == 1 { "slate" } else { "shell" }, #{ away: c }); o.tube(rows[7].map(|p| p + normalize(p - c) * 0.002), 0.0032, "line", #{ segs: 5 }); } }
    // Mask: a faceted helm with one burning slit and two swept horns.
    let c = h.joint("head") + vec3(0, 0.085, 0.020); let helm = object("helm");
    let shape = [[-0.135, 0.030, 0.085, -0.020], [-0.095, 0.062, 0.110, -0.070], [-0.040, 0.086, 0.116, -0.104], [0.020, 0.094, 0.112, -0.118], [0.070, 0.086, 0.092, -0.112], [0.110, 0.058, 0.052, -0.082], [0.134, 0.012, 0.004, -0.030]];
    helm.rings(shape.map(|q| linspace(0, 330, 12).map(|a| { let u = radians(a); let co = cos(u); vec3(q[1] * sin(u), q[0], if co > 0.0 { q[2] * co } else { q[3] * -co }) })), "shell", #{ flat: true });
    for e in [-1, 1] { helm.tube([[e * 0.010, -0.002, 0.121], [e * 0.052, 0.012, 0.102], [e * 0.078, 0.028, 0.066]], [0.0085, 0.0070, 0.0015], "eye", #{ segs: 6 });
        helm.sweep(catmull_rom([[e * 0.070, 0.062, 0.030], [e * 0.110, 0.110, 0.010], [e * 0.128, 0.180, -0.040], [e * 0.112, 0.250, -0.110]], 6), linspace(0, 1, 19).map(|t| [0.022 * (1.0 - t ** 1.5) + 0.0006, 0.015 * (1.0 - t ** 1.5) + 0.0006]), "slate", #{ segs: 10 });
        helm.plate([[0, 0.05], [0.030, 0.0], [0.012, -0.095], [-0.018, -0.060], [-0.026, 0.0]], 0.010, "slate", #{ bevel: 0.003, at: [e * 0.090, -0.030, 0.030], rot: [0, e * 74, 0] }); }
    helm.plate([[0, 0.030], [0.022, 0.0], [0.010, -0.080], [0, -0.100], [-0.010, -0.080], [-0.022, 0.0]], 0.012, "slate", #{ bevel: 0.003, at: [0, -0.032, 0.116], rot: [6, 0, 0] });
    let nod = h.turn_with("head", [0, 0, 1]); o.add(helm, #{ at: c, rot: facing(vec3(0, 1, 0), nod) });
    let turned = object(name); turned.add(o, #{ at: [0, -0.9, 0] }); turned.finish(#{ sharp_angle: 50 }); turned
}

// ---------- Everything on one rig ----------
fn FOES() { ["foe_a", "foe_b"] }
fn cast_list() {
    let list = [ice_wall("ice_front", 3, 1, 0.02), ice_wall("ice_back", 9, -1, 0.02), blaze(), path_fire(), beam(0.03, 0.3), torus("ring_0", 0.42, 0.022, "ring"), torus("ring_1", 0.50, 0.018, "ring"), torus("ring_2", 0.38, 0.02, "ring"), wave_ring(0.1), ball("orb", 0.05, "beam", 0), ball("star", 0.05, "core", 40), ball("flash", 0.05, "core", 0), boom()];
    let crate = object("crate"); arena::crate(crate); list.push(crate);
    for k in 0..SHARDS() { list.push(shard("shard_" + k, 100 + k)); } for k in 0..10 { list.push(plank("plank_" + k, 200 + k)); }
    for k in 0..7 { list.push(meteor(k)); } for k in 0..4 { list.push(landed(k)); } for k in 0..4 { list.push(ball("comet_" + k, 0.24, "frost", 14)); }
    for n in FOES() { list.push(raider(n, "guard")); }
    list
}
fn NAMES() {
    let list = ["ice_front", "ice_back", "blaze", "trail", "beam", "ring_0", "ring_1", "ring_2", "shock", "orb", "star", "flash", "boom", "crate"] + FOES();
    for k in 0..SHARDS() { list.push("shard_" + k); } for k in 0..10 { list.push("plank_" + k); } for k in 0..7 { list.push("meteor_" + k); } for k in 0..4 { list.push("landed_" + k); list.push("comet_" + k); }
    list
}
fn build() { hero::person().objects + arena::place() }
fn build_skin() {
    let p = hero::person(); let magic = cast_list(); let place = arena::place(); let free = #{}; for n in NAMES() { free[n] = [0, 0, 0]; }
    let still = #{ head: "head" }; for n in ["ground", "grass", "forest", "mountains", "clouds", "rocks", "bottle"] { still[n] = "root"; }
    let shapes = p.faces + #{ ice_f: [ice_wall("ice_front", 3, 1, 1.0)], ice_b: [ice_wall("ice_back", 9, -1, 1.0)], beam_wide: [beam(1.0, 0.3)], beam_long: [beam(0.03, LEN())], orb: [ball("orb", 1.0, "beam", 0)], star: [ball("star", 1.0, "core", 40)], flash: [ball("flash", 1.0, "core", 0)], shock: [wave_ring(6.0)] };
    for n in FOES() { for a in ["run_a", "run_b", "hit"] { shapes[n + "_" + a] = [raider(n, a)]; } }
    p.human.puppet(p.objects + place + magic, #{ materials: global::MATERIALS, hold: still, free: free, loose: hero::chains(p), shapes: shapes })
}

// ---------- Performance ----------
fn HIDE() { vec3(0, -9, 0) }
fn moment(t) {
    let m = #{ turn: #{}, aim: #{}, move: #{}, foot_l: #{}, foot_r: #{}, face: #{ blink: 0.0, shout: 0.0 }, wind: vec3(0.6, 0.6, -3.4 + 1.2 * sin(t * 1.9)) };
    for n in NAMES() { m.move[n] = HIDE(); }
    m.move.crate = CRATE(); m.turn.crate = [0, 24, 0]; m
}
fn CRATE() { vec3(-1.7, 0.375, 3.6) }
fn sm(a, b, t) { smoothstep(a, b, t) }
fn pop(t) { if t <= 0.0 { 0.0 } else { 1.0 - exp(-10.0 * t) * cos(13.0 * t) } }
fn blink(t, at) { smoothstep(at, at + 0.08, t) * smoothstep(at + 0.26, at + 0.10, t) }
// Arms: upper, fore, fingers, palm, curl for his left; the right mirrors x unless given.
fn ARM(which) { switch which {
    "rest"  => [[0.42, -0.86, 0.10], [0.30, -0.72, 0.55], [0.15, -0.55, 0.80], [-0.9, -0.2, -0.2], 0.95, [-0.50, -0.80, -0.20], [-0.30, -0.70, 0.55], [-0.15, -0.55, 0.80], [0.9, -0.2, -0.2], 0.95],
    "cross" => [[0.30, -0.62, 0.70], [-0.62, 0.55, 0.50], [-0.60, 0.75, 0.20], [-0.2, 0.0, -1.0], 1.0, [-0.30, -0.62, 0.70], [0.62, 0.45, 0.60], [0.60, 0.75, 0.20], [0.2, 0.0, -1.0], 1.0],
    "burst" => [[0.62, -0.72, -0.30], [0.42, -0.62, 0.60], [0.30, -0.45, 0.80], [-0.7, -0.5, 0.2], 1.0, [-0.62, -0.72, -0.30], [-0.42, -0.62, 0.60], [-0.30, -0.45, 0.80], [0.7, -0.5, 0.2], 1.0],
    "charge" => [[0.10, -0.75, -0.20], [-0.42, -0.35, -0.35], [-0.55, -0.1, 0.1], [-0.2, -1, -0.2], 0.35, [-0.50, -0.55, -0.70], [0.10, -0.55, 0.45], [0.30, 0.1, 0.6], [0.1, 1, 0.1], 0.35],
    "push"  => [[0.10, -0.12, 1.0], [-0.14, 0.02, 1.0], [0.05, 0.92, 0.40], [0, -0.3, 1.0], 0.12, [-0.10, -0.12, 1.0], [0.14, 0.02, 1.0], [-0.05, 0.92, 0.40], [0, -0.3, 1.0], 0.12],
    "high"  => [[0.42, 0.90, 0.10], [0.05, 1.0, 0.05], [0.15, 0.85, -0.3], [-0.2, 1, 0.2], 0.12, [-0.42, 0.90, 0.10], [-0.05, 1.0, 0.05], [-0.15, 0.85, -0.3], [0.2, 1, 0.2], 0.12],
    _       => [[0.55, -0.60, 0.30], [0.35, -0.20, 0.90], [0.2, 0.0, 1.0], [-0.3, -1.0, 0.0], 0.2, [-0.45, 0.10, 0.90], [-0.05, -0.05, 1.0], [0.0, 0.05, 1.0], [0.2, -1.0, 0.0], 0.1] } }
fn arms(m, a, b, t) { let p = ARM(a); let q = ARM(b); let at = |k| lerp(V(p[k]), V(q[k]), t);
    m.aim.upperarm_l = at.call(0); m.aim.lowerarm_l = at.call(1); m.hand_l = #{ fingers: at.call(2), palm: at.call(3), curl: lerp(p[4], q[4], t) };
    m.aim.upperarm_r = at.call(5); m.aim.lowerarm_r = at.call(6); m.hand_r = #{ fingers: at.call(7), palm: at.call(8), curl: lerp(p[9], q[9], t) }; m }
// Fighting stance: feet apart along the fight, chest a little toward the camera. low bends the knees.
fn stance(m, t, low, open) {
    let b = sin(t * 2.6); m.move.pelvis = vec3(0, -0.075 - 0.17 * low - 0.006 * b, 0.02);
    m.foot_l = #{ at: [-0.04, 0, 0.27 + 0.10 * low], yaw: 10 }; m.foot_r = #{ at: [0.02, 0, -0.25 - 0.10 * low], yaw: -42 };
    m.turn += #{ pelvis: [6 * low, open * 0.6, 0], spine_01: [4 * low, open * 0.2, 0], spine_02: [3 + 4 * low + b, open * 0.2, 0], spine_03: [1.2 * b, 0, 0], neck_01: [-3 * low, -open * 0.45, 0], head: [-4 * low - 0.5 * b, -open * 0.45, 0] }; m
}
fn plus(m, bone, d) { m.turn[bone] = V(m.turn[bone]) + V(d); m }
fn running(m, n, t, phase) { let w = sin((t + phase) * 11.0); m.face[n + "_run_a"] = 0.5 + 0.5 * w; m.face[n + "_run_b"] = 0.5 - 0.5 * w; m }
// Thrown back, tumbling, then flat on the ground.
fn thrown(m, n, from, push, t) {
    let air = 0.95; let u = clamp(t / air, 0.0, 1.0); m.face[n + "_run_a"] = 0.0; m.face[n + "_run_b"] = 0.0; m.face[n + "_hit"] = sm(0.0, 0.10, t);
    m.move[n] = V(from) + V(push) * (1.0 - (1.0 - u) ** 1.6) + vec3(0, 4.4 * u * (1.0 - u) * 1.35 - 0.72 * u * u, 0); m.turn[n] = vec3(-88.0 * sm(0.0, 0.8, u), 180, 0); m }
fn fly(m, name, seed, from, speed, t) {
    if t <= 0.0 { return m; } let r = rng(seed); let v = V(speed) * r.range(0.4, 1.3) + vec3(r.range(-2.6, 2.6), r.range(1.8, 6.5), r.range(-2.6, 2.6)); let p = V(from) + vec3(r.range(-0.9, 0.9), r.range(-0.7, 1.2), r.range(-0.5, 0.5)) + v * t - vec3(0, 6.5 * t * t, 0);
    let rest = 0.07; if p.y < rest { p.y = rest; }
    let spin = fmin(t, 1.1); m.move[name] = p; m.turn[name] = vec3(r.range(-500, 500), r.range(-300, 300), r.range(-400, 400)) * spin; m }
fn FRONT() { vec3(0, 0, 2.15) }
fn BACK() { vec3(-0.1, 0, -2.0) }

fn build_animations(skin) { [
    // The two run in; he waits.
    skin.perform("ready", 5.5, 24, |t| { let m = stance(moment(t), t, 0.25, 34); m = arms(m, "rest", "rest", 0.0);
        m.move.foe_a = vec3(-1.1, 0.88, 9.6 - 2.4 * t); m.move.foe_b = vec3(0.5, 0.88, 11.2 - 2.4 * t); m.turn.foe_a = [8, 180, 0]; m.turn.foe_b = [8, 180, 0]; m = running(m, "foe_a", t, 0.0); m = running(m, "foe_b", t, 0.17);
        m.face.blink = fmax(blink(t, 1.0), blink(t, 3.2)); m }),
    // Fire under his feet, ice on both sides.
    skin.perform("nova", 4.0, 24, |t| { let hit = 0.62; let up = sm(hit - 0.08, hit + 0.10, t); let m = stance(moment(t), t, 0.25 + 0.9 * sm(0.0, 0.4, t) * (1.0 - up), lerp(34, 48, up));
        m = if t < 0.45 { arms(m, "rest", "cross", sm(0.0, 0.32, t)) } else { arms(m, "cross", "burst", up) }; m = plus(m, "spine_03", vec3(-12, 0, 0) * up); m = plus(m, "head", vec3(-6, 0, 0) * up);
        m.move.pelvis += vec3(0, 0.05 * up, 0); m.face.shout = up * sm(3.4, 2.6, t);
        m.move.blaze = vec3(0, -1.1 * (1.0 - pop((t - hit) * 0.7)), 0);
        let g = pop((t - hit - 0.04) * 0.9); let b = pop((t - hit - 0.10) * 0.9); m.move.ice_front = FRONT() - vec3(0, 0.4 * (1.0 - clamp(g, 0.0, 1.0)), 0); m.move.ice_back = BACK() - vec3(0, 0.4 * (1.0 - clamp(b, 0.0, 1.0)), 0); m.face.ice_f = g; m.face.ice_b = b;
        let s = clamp((t - hit) / 0.45, 0.0, 1.0); if s > 0.0 && s < 1.0 { m.move.shock = vec3(0, 0.05 - 0.10 * s, 0); m.face.shock = s ** 0.6; }
        m.turn.foe_a = [8, 180, 0]; m.turn.foe_b = [8, 180, 0]; let a0 = vec3(-1.0, 0.88, 3.0); let b0 = vec3(0.7, 0.88, 3.6);
        if t < hit { m.move.foe_a = a0 + vec3(0, 0, (hit - t) * 2.4); m.move.foe_b = b0 + vec3(0, 0, (hit - t) * 2.4); m = running(m, "foe_a", t, 0.0); m = running(m, "foe_b", t, 0.17); } else { m = thrown(m, "foe_a", a0, vec3(-0.5, 0, 3.0), t - hit); m = thrown(m, "foe_b", b0, vec3(0.2, 0, 2.6), t - hit - 0.05); }
        if t > hit { for k in 0..SHARDS() { let f = k % 2 == 0; m = fly(m, "shard_" + k, k, if f { FRONT() + vec3(0, 0.6, 0) } else { BACK() + vec3(0, 0.6, 0) }, if f { vec3(0, 0, 2) } else { vec3(0, 0, -2) }, t - hit - 0.05); } }
        m.wind = m.wind + vec3(0, 16, -4) * (up * sm(hit + 1.0, hit, t)); m }),
    // Hands back, then the beam goes through the wall.
    skin.perform("beam", 5.0, 24, |t| { let shot = 1.45; let thrust = sm(shot - 0.10, shot + 0.05, t); let off = sm(4.4, 4.7, t); let shake = thrust * (1.0 - off); let m = stance(moment(t), t, 0.55 + 0.35 * sm(0, 1.0, t), lerp(34 + 22 * sm(0.0, 0.5, t), 8, thrust));
        m = if t < 0.9 { arms(m, "rest", "charge", sm(0.0, 0.5, t)) } else { arms(m, "charge", "push", thrust) }; m = plus(m, "spine_02", vec3(9, 0, 0) * thrust); m = plus(m, "head", vec3(-8, 0, 0) * thrust);
        m.move.pelvis += vec3(0.006 * sin(t * 97.0), 0.004 * sin(t * 83.0), -0.05 + 0.17 * thrust); m.face.shout = thrust * (1.0 - off);
        let palm = vec3(0.02, 1.19, 0.98); let hip = vec3(-0.30, 0.86, -0.02); let grow = sm(0.35, 1.3, t); m.move.orb = if t < shot { hip } else { palm }; m.face.orb = (0.16 * grow * (1.0 + 0.10 * sin(t * 60.0)) + 0.18 * thrust) * (1.0 - off); if t < 0.3 || off >= 1.0 { m.move.orb = HIDE(); }
        let u = t - shot; m.move.ice_front = FRONT(); m.move.ice_back = BACK(); m.face.ice_f = 1.0; m.face.ice_b = 1.0;
        if u > 0.0 && off < 1.0 { m.move.beam = palm; m.turn.beam = [0, 0, u * 640]; m.face.beam_long = clamp(u / 0.30, 0.0, 1.0); m.face.beam_wide = (0.45 + 0.75 * sm(0.05, 0.35, u) + 0.09 * sin(t * 71.0)) * (1.0 - off);
            for k in 0..3 { let q = (u * 1.7 + k / 3.0) % 1.0; m.move["ring_" + k] = palm + vec3(0, 0, 0.4 + q * 11.0); } }
        if u > 0.13 { m.move.ice_front = HIDE(); for k in 0..SHARDS() { m = fly(m, "shard_" + k, 300 + k, FRONT() + vec3(0, 0.95, 0.2), vec3(0, 0, 5.5), u - 0.13); } }
        let a0 = vec3(-0.1, 0.88, 5.6); m.turn.foe_a = [0, 180, 0]; if u < 0.24 { m.move.foe_a = a0; } else { m = thrown(m, "foe_a", a0, vec3(-0.3, 0.9, 7.0), u - 0.24); }
        m.move.foe_b = vec3(-2.2, 0.88, 5.0); m.turn.foe_b = [0, 160, 0];
        m.wind = m.wind + vec3(0, 3, -13) * shake; m }),
    // A star over his hands calls the meteors down on the enemy side.
    skin.perform("rain", 6.0, 24, |t| { let up = sm(0.0, 0.45, t); let cast = sm(1.75, 1.95, t); let m = stance(moment(t), t, 0.15, lerp(34, 52, up)); m = if t < 1.75 { arms(m, "rest", "high", up) } else { arms(m, "high", "point", cast) }; m = plus(m, "head", vec3(-20, 10, 0) * (up * (1.0 - cast))); m = plus(m, "spine_03", vec3(-8, 0, 0) * (up * (1.0 - cast)));
        m.face.shout = cast * sm(3.2, 2.6, t); let star = sm(0.35, 1.6, t); m.move.star = vec3(0, 2.52 + 0.24 * star + 5.0 * sm(1.8, 2.2, t) ** 2.0, 0); m.turn.star = [t * 130, t * 210, 0]; m.face.star = 0.28 * star * (1.0 + 0.10 * sin(t * 40.0)); if t < 0.3 || t > 2.2 { m.move.star = HIDE(); }
        let spots = [[-0.6, 4.6, 2.55], [0.7, 6.0, 2.85], [-2.4, 5.4, 3.05], [-0.8, 7.4, 3.30], [0.2, 4.0, 3.65], [-2.8, 7.0, 3.85], [-1.2, 5.6, 4.15]]; let fall = FALL(); let last = 0.0;
        for k in 0..7 { let q = spots[k]; let u = q[2] - t; let ground = vec3(q[0], 0.25, q[1]); if u > 0.0 && u < 1.5 { m.move["meteor_" + k] = ground - fall * (u * 11.0); m.turn["meteor_" + k] = [0, 0, 0]; } if u <= 0.0 && k < 4 { m.move["landed_" + k] = vec3(q[0], -0.95 * (1.0 - pop(-u * 0.8)), q[1]); } if u <= 0.0 { last = fmax(last, q[2]); m.move.shock = vec3(q[0], 0.03 + 0.05 * u, q[1]); m.face.shock = clamp(-u / 0.5, 0.0, 1.0) ** 0.6 * 0.42; if u < -0.5 { m.move.shock = HIDE(); }
            for i in 0..6 { m = fly(m, "shard_" + (k * 6 + i) % SHARDS(), 500 + k * 6 + i, ground, vec3(0, 1.0, 1.0), -u); } } }
        for k in 0..4 { let hit = 2.75 + 0.42 * k; let u = hit - t; if u > 0.0 && u < 1.4 { m.move["comet_" + k] = vec3(-1.9 + 0.9 * k, 0.2, 5.0 + 0.8 * k) - normalize(vec3(-0.3, -0.75, 0.6)) * (u * 9.0); m.turn["comet_" + k] = [t * 400, t * 300, 0]; } }
        let a0 = vec3(-0.6, 0.88, 4.7); let b0 = vec3(0.6, 0.88, 6.0); m.turn.foe_a = [0, 180, 0]; m.turn.foe_b = [0, 180, 0]; if t < 2.55 { m.move.foe_a = a0 + vec3(0, 0, 0.9 * (2.55 - t)); m = running(m, "foe_a", t, 0); } else { m = thrown(m, "foe_a", a0, vec3(-1.4, 0, 1.6), t - 2.55); } if t < 2.85 { m.move.foe_b = b0 + vec3(0, 0, 0.9 * (2.85 - t)); m = running(m, "foe_b", t, 0.2); } else { m = thrown(m, "foe_b", b0, vec3(0.7, 0, 2.0), t - 2.85); }
        m.wind = m.wind + vec3(0, 7, -2) * up; m }),
    // Everything goes up, and he stands in it.
    skin.perform("finale", 7.0, 24, |t| { let hit = 0.35; let k = sm(1.5, 2.3, t); let u = t - hit; let m = stance(moment(t), t, lerp(0.9, 0.05, k), lerp(30, 58, k)); m = arms(m, "point", "rest", k); m = plus(m, "head", vec3(2, 10, 0) * k);
        let c = CRATE(); if u > 0.0 { m.move.crate = HIDE(); m.move.boom = vec3(-1.5, -4.6 * (1.0 - pop(u * 0.55)) - 1.5 * sm(1.6, 3.2, u), 4.2); m.move.flash = vec3(-1.5, 0.9, 4.2); m.face.flash = 1.9 * sm(0.0, 0.10, u) * sm(0.34, 0.12, u); if u > 0.34 { m.move.flash = HIDE(); }
            let s = clamp(u / 0.8, 0.0, 1.0); if s < 1.0 { m.move.shock = vec3(-1.5, 0.06 - 0.12 * s, 4.2); m.face.shock = s ** 0.6 * 1.5; }
            for i in 0..10 { m = fly(m, "plank_" + i, 700 + i, c + vec3(0, 0.3, 0), vec3(0.8, 1.2, 0.2), u); } for i in 0..SHARDS() { m = fly(m, "shard_" + i, 800 + i, c + vec3(0, 0.5, 0.4), vec3(0.4, 1.4, 0), u); }
            m = thrown(m, "foe_a", vec3(-1.6, 0.88, 4.9), vec3(-1.5, 0.8, 4.0), u); m = thrown(m, "foe_b", vec3(-0.4, 0.88, 5.4), vec3(1.2, 0.6, 3.6), u); }
        let g = pop((t - 1.9) * 0.8); let b = pop((t - 2.0) * 0.8); m.move.ice_front = FRONT(); m.move.ice_back = BACK(); m.face.ice_f = g; m.face.ice_b = b; if t < 1.9 { m.move.ice_front = HIDE(); m.move.ice_back = HIDE(); }
        m.move.blaze = vec3(0, -1.1 * (1.0 - pop((t - 2.0) * 0.6)), 0); m.face.blink = blink(t, 3.9); m.wind = m.wind + vec3(0, 2, -16) * (sm(0.0, 0.12, u) * sm(1.4, 0.3, u)); m }),
] }

const FIRES = [#{ on: "blaze", light: 0.55, sparks: 14, lick: 1.3 }, #{ on: "landed", light: 0.6, sparks: 8 }, #{ on: "boom", light: 1.0, sparks: 60, lick: 1.8, power: 1.15 }, #{ on: "/flame", light: 0.5, sparks: 14, speed: 2.0, power: 1.2 }];
const STAGE = arena::STAGE + #{ fires: FIRES, rims: [#{ dir: [-0.7, 0.5, -0.5], color: [1.0, 0.92, 0.75], power: 0.55 }], ambient: [0.62, 0.68, 0.84],
    camera: #{ from: [7.6, 1.55, 1.6], to: [0, 1.45, 1.6], fov: 32 }, sparks: #{ count: 60, color: [0.95, 1.0, 0.75], size: 0.006, low: [-4, 0.1, -4], high: [3, 3, 7], seed: 3 }, post: #{ bloom: 0.95, vignette: 0.28, line: 1.1, plain: ["grass", "leaf", "cloud", "hill"] } };
const GOLD = [1.0, 0.78, 0.30];
const FILM = #{ fps: 24, shots: [
    // The original framing, now with depth.
    #{ clip: "ready", at: 0.3, seconds: 2.6, fade: [0.4, 0], stage: #{ camera: #{ from: [9.0, 2.3, 2.8], to: [0, 1.75, 2.8], fov: 36 } }, end: #{ camera: #{ from: [7.6, 1.5, 2.2], to: [0, 1.55, 2.2] } } },
    #{ clip: "ready", at: 2.9, seconds: 1.5, stage: #{ camera: #{ from: [1.05, 1.62, 1.55], to: [0, 1.66, 0.05], fov: 26 }, post: #{ blur: 5.0, focus: 4.0 } }, end: #{ camera: #{ from: [0.80, 1.62, 1.30] } } },
    #{ clip: "nova", at: 0.0, seconds: 3.1, stage: #{ camera: #{ from: [5.4, 0.75, 1.0], to: [0, 1.15, 0.3], fov: 38 }, lamps: [#{ at: [0.6, 0.3, 2.0], color: [0.35, 0.9, 1.0], power: 0.25, reach: 1.2 }] }, end: #{ camera: #{ from: [6.6, 1.35, 0.4], to: [0, 1.30, 0.2] } } },
    #{ clip: "beam", at: 0.15, seconds: 1.25, stage: #{ camera: #{ from: [2.5, 1.05, 1.7], to: [-0.05, 1.18, 0.0], fov: 34 }, lamps: [#{ at: [-0.1, 0.9, 0.25], color: GOLD, power: 0.0, reach: 0.5 }], post: #{ blur: 3.0, focus: 6.0 } }, end: #{ camera: #{ from: [2.0, 1.0, 1.5] }, lamps: [#{ power: 1.5 }] } },
    #{ clip: "beam", at: 1.40, seconds: 1.7, stage: #{ camera: #{ from: [7.4, 1.35, 3.6], to: [0, 1.35, 3.0], fov: 38 }, lamps: [#{ at: [0.25, 1.2, 1.3], color: GOLD, power: 1.3, reach: 1.2 }, #{ at: [0.1, 1.2, 4.0], color: GOLD, power: 1.0, reach: 1.5 }] }, end: #{ camera: #{ from: [8.0, 1.5, 3.4] } } },
    #{ clip: "beam", at: 3.0, seconds: 1.3, stage: #{ camera: #{ from: [-1.7, 1.75, -2.6], to: [0.1, 1.35, 2.2], fov: 46 }, lamps: [#{ at: [0.0, 1.2, 1.2], color: GOLD, power: 1.5, reach: 1.1 }] }, end: #{ camera: #{ from: [-1.5, 1.65, -2.3] } } },
    #{ clip: "rain", at: 0.1, seconds: 1.8, stage: #{ camera: #{ from: [2.6, 0.45, 2.5], to: [0, 1.75, 0], fov: 44 }, lamps: [#{ at: [0.1, 2.5, 0.2], color: GOLD, power: 0.2, reach: 0.9 }], sparks: #{ count: 260, color: [1.0, 0.85, 0.35], size: 0.008, low: [-1.2, 0.2, -1.2], high: [1.2, 3.0, 1.2] } }, end: #{ camera: #{ from: [2.3, 0.40, 2.2], to: [0, 1.95, 0] }, lamps: [#{ power: 1.6 }] } },
    #{ clip: "rain", at: 1.9, seconds: 2.9, stage: #{ camera: #{ from: [9.6, 2.1, 3.4], to: [0, 2.35, 3.2], fov: 42 } }, end: #{ camera: #{ from: [8.8, 1.7, 3.6], to: [0, 2.0, 3.4] } } },
    #{ clip: "finale", at: 0.2, seconds: 1.7, stage: #{ camera: #{ from: [8.4, 1.3, 2.6], to: [0, 1.7, 2.6], fov: 42 } }, end: #{ camera: #{ from: [9.0, 1.4, 2.6] } } },
    #{ clip: "finale", at: 1.9, seconds: 3.6, fade: [0, 0.8], ease: true, stage: #{ camera: #{ from: [5.6, 0.9, 2.6], to: [0, 1.25, 0.1], fov: 36 }, lamps: [#{ at: [0.6, 0.3, 2.0], color: [0.35, 0.9, 1.0], power: 0.25, reach: 1.2 }] }, end: #{ camera: #{ from: [3.3, 0.85, 1.9], to: [0, 1.35, 0.05] } } },
] };
