// Ember Mage: horned fire mage in dark leather, built on the `human` base.
// Clothes are sewn: flat pieces are drafted on the body or drawn, joined along their edges and
// draped. Trims are placed on the pattern. To dress another character keep the method: change
// the body, then the outlines, the seams and the prints. See docs/sewing.md.
const TITLE = "Ember Mage";
const TWIST = 45;
const STYLE = "anime";
const VIEWS = ["front", "side", "back", "25,-6"];
const EXPECT = #{ height: [1.6, 1.85] };
export const MATERIALS = #{
    skin:    #{ color: 0xffdcc8, roughness: 0.6 },
    face:    #{ color: 0xffdcc8, roughness: 0.6, painted: true },
    hair:    #{ color: 0xffffff, roughness: 0.55 },
    white:   #{ color: 0xfffaf4, roughness: 0.4, painted: true },
    iris:    #{ color: 0xffffff, roughness: 0.3, painted: true },
    ink:     #{ color: 0xffffff, roughness: 0.7, painted: true },
    glint:   #{ color: 0xffffff, glow: 1.0 },
    hide:    #{ color: 0xffffff, roughness: 0.5 },
    leather: #{ color: 0x3a363e, roughness: 0.55 },
    seam:    #{ color: 0x1a181d, roughness: 0.8 },
    cloth:   #{ color: 0x35323a, roughness: 0.85 },
    boot:    #{ color: 0x3d3338, roughness: 0.6 },
    strap:   #{ color: 0x523830, roughness: 0.65 },
    wine:    #{ color: 0xffffff, roughness: 0.9 },
    gold:    #{ color: 0xd2a058, metallic: 0.7, roughness: 0.35 },
    horn:    #{ color: 0x33222a, roughness: 0.4 },
    ember:   #{ color: 0xff7a26, glow: 1.0 },
    flame:   #{ color: 0xffffff, glow: 1.0 },
    steel:   #{ color: 0x5b5564, metallic: 0.9, roughness: 0.3 },
    copper:  #{ color: 0xc9783f, metallic: 0.8, roughness: 0.35 },
    ruby:    #{ color: 0xe03a2a, roughness: 0.2 },
};
const HIDE = [0.235, 0.215, 0.245];
const WINE = [0.40, 0.14, 0.21];
const RED = [0.665, 0.190, 0.195];
const FIRE = [1.0, 0.45, 0.12];
const YELLOW = [1.0, 0.80, 0.32];

// Limbs of the sheet. The rest of the pose is the same everywhere: clothes are sewn on it.
fn SHEET() { #{
    aim: #{ thigh_l: [-0.015, -1, 0.02], thigh_r: [0.015, -1, 0.02], calf_l: [0.0, -1, -0.04], calf_r: [0.0, -1, -0.04],
        upperarm_r: [-0.52, -0.85, -0.02], lowerarm_r: [-0.52, -0.84, 0.14], hand_r: [-0.50, -0.85, 0.12],
        upperarm_l: [0.60, -0.80, 0.02], lowerarm_l: [0.72, 0.50, 0.46], hand_l: [0.90, 0.20, 0.34] },
    twist: #{ upperarm_l: 25, lowerarm_l: 110 } } }
// Her right hand closed on the staff, her left palm up under the flame.
fn CASTING() {
    let pose = SHEET(); let a = pose.aim; let grip = GRIP();
    a.upperarm_r = [-0.50, -0.84, -0.12]; a.lowerarm_r = [-0.72, -0.22, 0.60]; a.hand_r = grip.along;
    for q in [["index", 0.10], ["middle", 0.02], ["ring", -0.06], ["pinky", -0.14]] {
        let d = grip.along; let p = grip.palm; let up = vec3(0, q[1], 0);
        a[q[0] + "_01_r"] = d * 0.62 + p * 0.80 + up; a[q[0] + "_02_r"] = d * -0.72 + p * 0.72 + up; a[q[0] + "_03_r"] = d * -0.90 - p * 0.45 + up;
    }
    a.thumb_01_r = grip.along * 0.45 + grip.palm * 0.72 + vec3(0, 0.30, 0); a.thumb_02_r = grip.along * 0.75 + grip.palm * 0.62 + vec3(0, 0.05, 0); a.thumb_03_r = grip.along * 0.95 - grip.palm * 0.10;
    pose.twist.lowerarm_r = global::TWIST; pose.aim = a; pose
}
// Along the fingers of the open hand and out of its palm.
fn GRIP() { let along = normalize(vec3(-0.78, -0.10, 0.62)); #{ along: along, palm: normalize(cross(vec3(0, 1, 0), along)) } }
fn body(pose) {
    human(#{
        height: 1.62, ideal: 1.0, weight: -0.8, bust: 0.55, waist: -1.0, shoulders: -0.9, neck: -0.6, upper_arms: -0.5, hands: -0.2, smooth: 150,
        // Heights and silhouette measured on the concept, in meters: [height, width, depth].
        levels: #{ knee: 0.500, crotch: 0.868, waist: 1.125, bust: 1.235, shoulders: 1.335, neck: 1.385 },
        // Then how far the center moves out and forward: hips back, thighs forward, calves back.
        trunk: [[0.90, 0.306, 0.212, 0, -0.012], [0.96, 0.294, 0.206, 0, -0.012], [1.01, 0.260, 0.174, 0, -0.003], [1.06, 0.210, 0.146, 0, 0.007], [1.125, 0.162, 0.128, 0, 0.008], [1.18, 0.182, 0.142, 0, 0.004], [1.24, 0.206, 0.182], [1.31, 0.222, 0.140], [1.42, 0.068, 0.080]],
        leg: [[0.10, 0.050, 0.064], [0.20, 0.062, 0.074, 0.002, -0.008], [0.34, 0.102, 0.110, 0.008, -0.018], [0.42, 0.092, 0.102, 0.004, -0.010], [0.49, 0.084, 0.094, -0.004, 0.004], [0.58, 0.110, 0.118, 0.002, 0.016], [0.68, 0.138, 0.142, 0.007, 0.020], [0.80, 0.160, 0.174, 0.004, 0.008]],
        aim: pose.aim, twist: pose.twist,
    })
}

// ---------- Rest-space helpers ----------

fn flip_x(p) { vec3(abs(p.x), p.y, p.z) }
// Fraction along a left bone segment for a rest point of either side.
fn along(p, a, b) { let d = b - a; dot(flip_x(p) - a, d) / dot(d, d) }
fn limb(h) {
    #{ shoulder: h.rest_joint("upperarm_l"), elbow: h.rest_joint("lowerarm_l"), wrist: h.rest_joint("hand_l"),
       knuckle: h.rest_joint("middle_01_l"), hip: h.rest_joint("thigh_l"), knee: h.rest_joint("calf_l"), ankle: h.rest_joint("foot_l"),
       neck: h.rest_joint("neck_01"), chest: h.rest_joint("spine_03"), waist: h.rest_joint("spine_02"), pelvis: h.rest_joint("spine_01"), head: h.rest_joint("head") }
}
// Center of a leg at height y, rest pose. s is 1 for the left leg.
fn leg_at(j, s, y) {
    let p = if y > j.knee.y { lerp(j.knee, j.hip, (y - j.knee.y) / (j.hip.y - j.knee.y)) } else { lerp(j.ankle, j.knee, (y - j.ankle.y) / (j.knee.y - j.ankle.y)) };
    vec3(s * p.x, y, p.z)
}
// Rest points on the front of the body -> posed points lifted `out` meters.
fn project(h, list, out) { list.map(|p| { let q = (); try { q = h.skin_cast([p[0], p[1], 1], [0, 0, -1]); } catch { q = h.skin_point([p[0], p[1], 0.06]); } q.point + q.normal * out }) }
// Belt or cuff around the body where a rest plane cuts it.
fn band(o, h, center, normal, width, gap, thick, mat, opt) {
    let s = h.section(center, normal, opt.n ?? 48); let path = []; let last = s.points.len();
    for k in 0..=last { path.push(s.points[k % last] + s.normals[k % last] * gap); }
    let outs = s.normals + [s.normals[0]];
    strap(o, path, outs, width, thick, mat, opt);
    #{ points: path, normals: outs }
}
fn buckle(o, at, normal, up, w, hgt) {
    let r = aim(up, normal);
    let b = object("buckle");
    b.box([0, 0, 0], [w, hgt, 0.007], "gold", #{ bevel: 0.002 });
    b.box([0, 0, 0.003], [w * 0.62, hgt * 0.58, 0.007], "strap", #{ bevel: 0.0015 });
    b.box([0, 0, 0.006], [w * 0.14, hgt * 0.8, 0.005], "gold", #{ bevel: 0.001 });
    o.add(b, #{ at: at, rot: r });
}
fn diamond(o, at, normal, up, w, hgt, mat) {
    let g = object("diamond");
    g.plate([[0, hgt], [w, 0], [0, -hgt], [-w, 0]], 0.006, "gold", #{ bevel: 0.0015 });
    g.plate([[0, hgt * 0.62], [w * 0.6, 0], [0, -hgt * 0.62], [-w * 0.6, 0]], 0.010, mat, #{ bevel: 0.001 });
    o.add(g, #{ at: at, rot: aim(up, normal) });
}

// ---------- Body ----------

// Only the skin that shows; what clothes cover is left out, so nothing can poke through.
fn skin(o, h, j) {
    let visible = h.garment(|p, region| {
        if region == "torso" { p.y - (j.pelvis.y - 0.03) }
        else if region == "head" { NECK() + 0.004 - p.y }
        else if region.starts_with("leg") || region.starts_with("foot") { -1.0 } else { 1.0 }
    }, #{ gap: 0.0, thickness: 0, smooth: 4, color: 0xffffff });
    o.mesh(visible, "skin");
}
// Where the skin of the body ends and the drawn neck starts; the collar covers the seam.
fn NECK() { 1.392 }
// Neck: from the section of the body up into the skull, so head and body are one shape.
fn neck(o, h, at) {
    let ring = h.section([0, NECK(), at.z - 0.02], [0, 1, 0], 40).points; let rows = [];
    for i in 0..=14 {
        let t = i / 14.0; let k = smoothstep(0.0, 0.75, t); let y = lerp(NECK(), at.y - 0.028, t); let row = [];
        for q in 0..=40 { let a = 2.0 * PI() * q / 40.0; let p = ring[q % 40];
            row.push(lerp(vec3(p.x, y, p.z), vec3(at.x + sin(a) * 0.0365, y, at.z - 0.026 + cos(a) * 0.043), k)); }
        rows.push(row);
    }
    o.grid(rows, "skin", #{ away: [at.x, 1.42, at.z - 0.02], color: 0xffffff });
}

// ---------- Sewn clothes ----------

// Rest skin around the trunk. a: degrees from the front toward her left. The axis runs
// halfway between belly and back.
fn trunk(h, a, y) {
    let f = h.rest_cast([0, y, 1], [0, 0, -1]).z; let b = h.rest_cast([0, y, -1], [0, 0, 1]).z;
    h.rest_around([0, y, (f + b) * 0.5], [sin(radians(a)), 0, cos(radians(a))])
}
// Rest skin around a leg. a: 0 front, 90 outside, -90 inside.
fn around_leg(h, j, s, a, y) { let c = leg_at(j, s, y); h.rest_around(c, [s * sin(radians(a)), 0, cos(radians(a))]) }

// Corset: per side a front, a side and a back panel, plus shoulder straps. Edges are heights in
// meters at each angle, read from the concept.
fn hem(a) { interp(abs(a), [0, 10, 25, 50, 85, 110, 135, 162, 180], [1.076, 1.052, 1.016, 1.046, 1.084, 1.078, 1.048, 1.018, 1.066]) }
fn neckline(a) { interp(abs(a), [0, 8, 20, 36, 55, 75, 95, 120, 150, 180], [1.256, 1.268, 1.290, 1.303, 1.300, 1.280, 1.264, 1.290, 1.322, 1.326]) }
// Name, first and last angle. A corner of the hem needs a seam, so panels end at its points.
fn PANELS() { [["front", 0, 25, 9], ["cup", 25, 42, 7], ["side", 42, 100, 13], ["back", 100, 162, 11], ["tail", 162, 180, 7]] }
fn corset(h, j) {
    let t = sewing(h);
    for s in [-1, 1] {
        let k = if s > 0 { "_l" } else { "_r" };
        for q in PANELS() {
            t.panel(q[0] + k, |u, v| { let a = lerp(q[1], q[2], u); trunk(h, s * a, lerp(neckline(a), hem(a), v)) }, #{ grid: [q[3], 25], ease: [0.99, 1.0], room: 0.004, lift: 0.015, taut: 6 });
        }
        let list = PANELS(); for i in 0..4 { t.sew(list[i][0] + k + ".right", list[i + 1][0] + k + ".left"); }
    }
    for s in [-1, 1] {
        // Strap over the shoulder, from the cup to the shoulder blade.
        let k = if s > 0 { "_l" } else { "_r" };
        t.panel("strap" + k, |u, v| {
            let f = radians(lerp(5, 138, v)); let x = s * (interp(v, [0, 0.5, 1], [0.076, 0.078, 0.070]) + 0.026 * (u - 0.5));
            h.rest_around([x, 1.275, 0.005], [0, sin(f), cos(f)]) }, #{ grid: [4, 17], ease: [1.0, 0.98], room: 0.005, lift: 0.012 });
        t.sew("strap" + k + ".top", [0, 1], "side" + k + ".top", [0.04, 0.34]);
        t.sew("strap" + k + ".bottom", [0, 1], "back" + k + ".top", [0.72, 0.32]);
    }
    t.sew("front_r.left", "front_l.left");
    t.sew("tail_r.right", "tail_l.right");
    #{ table: t, worn: t.drape(#{ res: 0.010, sew: 50, settle: 60, bend: 0.9, gap: 0.005, friction: 0.6 }) }
}
fn BOOT() { 0.408 }
fn trouser_lines(h, j) {
    let crotch = h.rest_cast([0, 0.4, 0.012], [0, 1, 0]).y;
    #{ waist: 1.012, crotch: crotch, fork: crotch - 0.012, low: BOOT() - 0.06, split: 0.30 }
}
// Trousers: a front and a back per leg. The crotch point comes from a ray sent up between
// the legs; above it the panels follow the trunk, below it the leg.
fn trousers(h, j) {
    let t = sewing(h); let g = trouser_lines(h, j); let waist = g.waist; let low = g.low; let split = g.split; let fork = g.fork;
    for s in [-1, 1] {
        let k = if s > 0 { "_l" } else { "_r" };
        for q in [["front", 1], ["back", -1]] {
            let leg = |u, y| { let b = if q[1] > 0 { lerp(-90, 90, u) } else { lerp(270, 90, u) }; let p = around_leg(h, j, s, b, y); vec3(s * fmax(s * p.x, 0.003), p.y, p.z) };
            let f = |u, v| {
                if v > split { return leg.call(u, lerp(fork, low, (v - split) / (1.0 - split))); }
                let y = lerp(waist, fork, v / split); let a = if q[1] > 0 { u * 90.0 } else { 180.0 - u * 90.0 };
                let p = trunk(h, s * a, fmax(y, g.crotch + 0.016)); let w = smoothstep(g.crotch + 0.045, fork, y);
                lerp(vec3(p.x, y, p.z), leg.call(u, fork), w) };
            t.panel(q[0] + k, f, #{ grid: [13, 41], ease: [1.0, 1.01], room: 0.004, lift: 0.015, taut: 5 });
            t.pin(q[0] + k + ".top", #{});
        }
        t.sew("front" + k + ".right", "back" + k + ".right");
        t.sew("front" + k + ".left", [split, 1], "back" + k + ".left", [split, 1]);
    }
    for q in ["front", "back"] { t.sew(q + "_l.left", [0, split], q + "_r.left", [0, split]); }
    #{ table: t, worn: t.drape(#{ res: 0.013, sew: 50, settle: 80, bend: 0.25, gap: 0.004, friction: 0.5 }) }
}
// Tall collar with a bib, open in a V under the chin.
fn collar(h, j) {
    let t = sewing(h);
    for s in [-1, 1] {
        let k = if s > 0 { "_l" } else { "_r" };
        t.panel("collar" + k, |u, v| {
            let a = u * 180.0; let hi = interp(a, [0, 14, 45, 80, 130, 180], [1.394, 1.410, 1.430, 1.436, 1.426, 1.426]); let lo = interp(a, [0, 20, 42, 62, 90, 130, 180], [1.316, 1.322, 1.352, 1.386, 1.394, 1.388, 1.372]);
            trunk(h, s * a, lerp(hi, lo, v)) },
            #{ grid: [13, 7], ease: [1.0, 1.0], taut: 4, lift: 0.004, room: |u, v| 0.005 + smoothstep(0.55, 0.0, v) * (0.007 + 0.030 * smoothstep(0.08, 0.36, u) * smoothstep(0.75, 0.40, u)) });
    }
    t.sew("collar_l.left", "collar_r.left"); t.sew("collar_l.right", "collar_r.right");
    #{ table: t, worn: t.drape(#{ res: 0.008, sew: 40, settle: 6, bend: 1.0, gap: 0.004, friction: 0.8, gravity: 0 }) }
}
// Rest skin around the left arm. t: 0 shoulder, 1 elbow, 2 wrist; a: 0 front, 90 outside.
fn around_arm(h, j, s, t, a) {
    let c = if t < 1.0 { lerp(j.shoulder, j.elbow, t) } else { lerp(j.elbow, j.wrist, t - 1.0) };
    let d = normalize(lerp(normalize(j.elbow - j.shoulder), normalize(j.wrist - j.elbow), smoothstep(0.85, 1.15, t)));
    let f = normalize(vec3(0, 0, 1) - d * d.z); let up = cross(f, d) * -1.0;
    let r = f * cos(radians(a)) + up * sin(radians(a));
    h.rest_around([c.x * s, c.y, c.z], [r.x * s, r.y, r.z])
}
fn sleeves(h, j) {
    let t = sewing(h);
    for s in [-1, 1] {
        let k = if s > 0 { "_l" } else { "_r" };
        for q in [["out", 0], ["in", 180]] {
            t.panel(q[0] + k, |u, v| around_arm(h, j, s, lerp(0.42, 1.55, v), q[1] + 180.0 * u), #{ grid: [9, 25], ease: [1.10, 1.10], room: 0.005, lift: 0.012, taut: 1 });
            t.pin(q[0] + k + ".top", #{}); t.pin(q[0] + k + ".bottom", #{});
        }
        t.sew("out" + k + ".right", "in" + k + ".left"); t.sew("in" + k + ".right", "out" + k + ".left");
    }
    #{ table: t, worn: t.drape(#{ res: 0.010, sew: 40, settle: 80, bend: 0.12, gap: 0.004, friction: 0.5 }) }
}
// Stiff turned-back cuffs: one piece around the forearm with a notch at the seam.
fn cuffs(h, j) {
    let t = sewing(h);
    for s in [-1, 1] {
        let k = if s > 0 { "_l" } else { "_r" };
        t.panel("cuff" + k, |u, v| { let notch = 0.17 * smoothstep(0.13, 0.0, 0.5 - abs(u - 0.5)); around_arm(h, j, s, lerp(1.30 + notch, 1.60, v), 70 + 360.0 * u) },
            #{ grid: [33, 7], ease: [1.0, 1.0], lift: 0.004, room: |u, v| lerp(0.034, 0.012, v), taut: 1 });
        t.sew("cuff" + k + ".left", "cuff" + k + ".right");
        t.pin("cuff" + k + ".bottom", #{});
    }
    #{ table: t, worn: t.drape(#{ res: 0.008, sew: 40, settle: 10, bend: 1.0, gap: 0.006, gravity: 0 }) }
}
fn boot_shafts(h, j) {
    let t = sewing(h);
    for s in [-1, 1] {
        let k = if s > 0 { "_l" } else { "_r" };
        for q in [["front", 0], ["back", 180]] {
            t.panel(q[0] + k, |u, v| { let a = q[1] - 90 + 180.0 * u; let hi = BOOT() - 0.012 + if q[1] == 0 { 0.022 * smoothstep(0.24, 0.0, abs(u - 0.5)) } else { 0.0 }; around_leg(h, j, s, a, lerp(hi, 0.095, v)) },
                #{ grid: [11, 25], ease: [1.0, 1.04], lift: 0.01, room: |u, v| 0.007 + 0.005 * smoothstep(0.35, 0.0, v), taut: 2 });
            t.pin(q[0] + k + ".top", #{}); t.pin(q[0] + k + ".bottom", #{});
        }
        t.sew("front" + k + ".left", "back" + k + ".right"); t.sew("front" + k + ".right", "back" + k + ".left");
    }
    #{ table: t, worn: t.drape(#{ res: 0.011, sew: 40, settle: 40, bend: 0.6, gap: 0.006 }) }
}
// Scarf: a flat ring cut like a poncho, wide over her left shoulder, and a loose strip that
// hangs from shoulder to shoulder behind the neck.
fn scarf(h, j, under) {
    let t = sewing(h); for w in under { t.wear_over(w); }
    let inner = |a| interp(a, [-90, -45, 0, 40, 90, 180, 270], [0.056, 0.080, 0.110, 0.088, 0.058, 0.056, 0.056]);
    let outer = |a| interp(a, [-90, -60, -30, 0, 30, 60, 90, 130, 160, 180, 220, 270], [0.086, 0.106, 0.146, 0.186, 0.216, 0.236, 0.252, 0.232, 0.192, 0.162, 0.114, 0.082]);
    // Seen from above: her left is +x, her back +y.
    let at = |a, r| [sin(radians(a)) * r, -cos(radians(a)) * r]; let turn = linspace(-89.5, 269.5, 49);
    let ring = |f| turn.map(|a| at.call(a, f.call(a)));
    let low = ring.call(outer); let neck = reversed(ring.call(inner));
    t.piece("mantle", [["hem", low], ["end", [low[48], neck[0]]], ["neck", neck], ["start", [neck[48], low[0]]]],
        #{ place: |x, y| { let r = (x * x + y * y) ** 0.5; vec3(x, 1.402 - 0.45 * fmax(0.0, r - 0.05), 0.006 - y) } });
    t.sew("mantle.start", [0, 1], "mantle.end", [1, 0]);
    // The star pins hold the front, the collar holds the back.
    let on = |x, y, side, gap| { let q = h.skin_cast([x, y, side], [0, 0, -side]); q.point + q.normal * gap };
    let turn_at = |a| (269.5 - a) / 359.0;
    t.pin("mantle.neck", #{ part: [turn_at.call(28), turn_at.call(-28)], path: [on.call(0.056, 1.352, 1, 0.014), on.call(0.026, 1.334, 1, 0.014), on.call(0.0, 1.330, 1, 0.014), on.call(-0.024, 1.336, 1, 0.014), on.call(-0.048, 1.352, 1, 0.014)] });
    t.pin("mantle.neck", #{ part: [turn_at.call(200), turn_at.call(160)], path: [on.call(-0.022, 1.375, -1, 0.012), on.call(0.0, 1.375, -1, 0.012), on.call(0.022, 1.375, -1, 0.012)] });
    #{ table: t, worn: t.drape(#{ res: 0.010, sew: 20, settle: 160, bend: 0.05, gap: 0.009, friction: 0.7, fold: true }) }
}
fn swag(h, j, under) {
    let t = sewing(h); for w in under { t.wear_over(w); }
    let l = 0.44; let w = 0.110;
    let way = resample_curve(catmull_rom([vec3(-0.050, 1.338, 0.100), vec3(-0.072, 1.385, 0.050), vec3(-0.082, 1.415, -0.010), vec3(-0.060, 1.395, -0.085), vec3(0.0, 1.372, -0.112), vec3(0.060, 1.395, -0.085), vec3(0.092, 1.415, -0.010), vec3(0.096, 1.390, 0.045), vec3(0.092, 1.350, 0.085)], 6), 41);
    let on = |u| { let q = clamp(u, 0.0, 1.0) * 40.0; let k = fmin(floor(q), 39.0).to_int(); lerp(way[k], way[k + 1], q - k) };
    t.piece("swag", [["low", [[0, 0], [l * 0.5, -0.020], [l, 0]]], ["right", [[l, 0], [l, w]]], ["high", [[l, w], [0, w]]], ["left", [[0, w], [0, 0]]]],
        #{ place: |x, y| { let p = on.call(x / l); let out = normalize(vec3(p.x, 0, p.z + 0.005)); p + out * (0.010 * sin(y * 190.0)) + vec3(0, (y - 0.5 * w) * 0.55, 0) } });
    // Ends gathered under the star pins.
    for q in [["swag.left", 0.0], ["swag.right", 1.0]] { let c = on.call(q[1]); let s = if q[1] > 0.5 { 1.0 } else { -1.0 }; t.pin(q[0], #{ path: linspace(0, 1, 7).map(|v| c + vec3(0.004 * sin(v * 18.0), (v - 0.5) * 0.062, 0.004 * cos(v * 18.0))) }); }
    #{ table: t, worn: t.drape(#{ res: 0.009, sew: 0, settle: 170, bend: 0.15, gap: 0.012, friction: 0.5, fold: true }) }
}
// Outline of a burnt tail, traced from the concept in pixels (455 per meter). Every edge ends
// in a flame tip or a notch, so the corners stay sharp.
fn flame_outline() {
    [["top", [[285, 215], [268, 215]]],
     ["in", [[268, 215], [276, 285], [288, 330], [298, 363], [311, 394], [321, 419], [325, 436]]],
     ["a", [[325, 436], [327, 428], [330, 420]]], ["b", [[330, 420], [335, 432], [336, 442], [332, 455], [333, 471], [338, 486]]],
     ["c", [[338, 486], [339, 473], [344, 466], [350, 474], [351, 484], [341, 494]]], ["d", [[341, 494], [348, 503], [352, 520], [348, 538], [341, 555]]],
     ["e", [[341, 555], [357, 541], [368, 524], [374, 503]]], ["f", [[374, 503], [367, 504], [364, 496], [366, 482], [371, 475], [377, 481], [382, 498]]],
     ["out", [[382, 498], [382, 467], [376, 442], [364, 413], [348, 386], [333, 358], [308, 310], [292, 262], [285, 215]]]]
}
fn tails(h, j, under) {
    let t = sewing(h); for w in under { t.wear_over(w); }
    // A little wider than traced: folds take some of the width.
    let m = |q| { let c = interp(q[1], [215, 330, 395, 440, 480, 555], [276.5, 307, 332, 353, 357, 342]); [(c + (q[0] - c) * 1.3 - 276.5) / 455.0, (215.0 - q[1]) / 455.0] };
    for s in [-1, 1] {
        let edges = flame_outline().map(|e| { let p = e[1].map(|q| { let r = m.call(q); [s * r[0], r[1]] }); if p.len() > 2 { p = catmull_rom(p.map(|q| vec3(q[0], q[1], 0)), 4).map(|q| [q.x, q.y]); } [e[0], p] });
        let hole = [[319, 390], [327, 399], [330, 413], [324, 408], [320, 399]].map(|q| { let r = m.call(q); [s * r[0], r[1]] });
        let back = h.skin_cast([s * 0.062, 1.384, -1], [0, 0, 1]).point;
        t.piece(if s > 0 { "tail_l" } else { "tail_r" }, edges, #{ holes: [hole], pull: [s * 3.4, 0, -1.0], place: |x, y| vec3(back.x + x, back.y + y, back.z - 0.022 + 0.10 * y) });
        t.pin((if s > 0 { "tail_l" } else { "tail_r" }) + ".top", #{});
    }
    // Middle line of each tail, for its bones.
    let worn = t.drape(#{ res: 0.009, sew: 0, settle: 200, bend: 0.10, gap: 0.012, friction: 0.2 }); let lines = [];
    for s in [1, -1] { lines.push([[277, 219], [288, 280], [305, 330], [324, 376], [343, 412], [357, 450], [356, 515]].map(|q| { let r = m.call(q); worn.at(if s > 0 { "tail_l" } else { "tail_r" }, s * r[0], r[1], 0).point })); }
    #{ table: t, worn: worn, lines: lines }
}
// Hip cloth, gathered under the belt on her right.
fn sash(h, j) {
    let t = sewing(h); let y = j.pelvis.y - 0.035;
    let edges = [["top", [[0.20, 0], [0, 0]]], ["back", [[0, 0], [-0.012, -0.16], [-0.004, -0.30]]], ["a", [[-0.004, -0.30], [0.026, -0.27], [0.050, -0.275]]], ["b", [[0.050, -0.275], [0.062, -0.33], [0.090, -0.40]]],
        ["c", [[0.090, -0.40], [0.108, -0.33], [0.128, -0.305]]], ["d", [[0.128, -0.305], [0.140, -0.35], [0.168, -0.385]]], ["front", [[0.168, -0.385], [0.205, -0.20], [0.20, 0]]]];
    let path = linspace(0, 1, 9).map(|u| { let a = lerp(-66, -150, u); let c = trunk(h, a, y); let p = h.skin_point(c); p.point + p.normal * (0.012 + 0.008 * sin(u * 24.0)) });
    t.piece("sash", edges, #{ pull: [-0.8, 0, 0], place: |x, y| { let u = clamp(1.0 - x / 0.20, 0.0, 1.0) * 8.0; let k = fmin(floor(u), 7.0).to_int(); lerp(path[k], path[k + 1], u - k) + vec3(-0.03 * abs(y) * 3.0, y, 0) } });
    t.pin("sash.top", #{ path: path });
    #{ table: t, worn: t.drape(#{ res: 0.010, sew: 0, settle: 150, bend: 0.05, gap: 0.010, friction: 0.2 }) }
}

// ---------- Finished pieces: cloth, piping and hardware ----------

// Averages neighbors along a path; the ends stay.
fn calm(points, passes) { for n in 0..passes { let q = points; for i in 1..points.len() - 1 { points[i] = q[i] * 0.5 + (q[i - 1] + q[i + 1]) * 0.25; } } points }
fn pipe(o, w, edge, r, mat, opt) { let e = w.edge(edge, 0.002); o.tube(e.points, r, mat, #{ segs: 5, color: opt.color ?? [1, 1, 1] }); }
fn ember_color(band, base) { if band <= 0 { base } else { [[0.72, 0.17, 0.10], [0.96, 0.42, 0.12], [1.0, 0.72, 0.28]][fmin(band - 1, 2).to_int()] } }

// Point on the corset at angle a and height y of the body.
fn on_corset(w, j, a, y, lift) {
    let b = abs(a); let q = PANELS(); let k = 0; while k < 4 && b > q[k][2] { k += 1; } q = q[k];
    let hi = neckline(b); w.at(q[0] + if a < 0 { "_r" } else { "_l" }, (b - q[1]) * 1.0 / (q[2] - q[1]), clamp((y - hi) / (hem(b) - hi), 0.0, 1.0), lift)
}
fn wear_corset(o, w, j) {
    let black = global::HIDE;
    let angle = |p, u| { let r = 0; for q in PANELS() { if p.starts_with(q[0]) { r = lerp(q[1], q[2], u); } } if p.starts_with("strap") { 180.0 } else { r } };
    // Fire over the two points of the hem.
    let flames = |p, u, v| if p.starts_with("front") || p.starts_with("cup") { let a = angle.call(p, u); clamp((v - 0.90) * 22.0 + 2.0 * exp(-(((a - 25.0) / 15.0) ** 2.0)) - 1.7 * abs(sin(a * 0.22 + 0.7 * sin(v * 34.0))), 0.0, 3.4) } else { 0.5 };
    let paint = |p, u, v, band| {
        if band > 0 { return ember_color(band, black); }
        let a = angle.call(p, u); let glow = fmax(smoothstep(0.62, 1.0, v) * smoothstep(75.0, 35.0, a), 0.9 * smoothstep(38.0, 44.0, a) * smoothstep(78.0, 46.0, a) * smoothstep(0.34, 0.08, v));
        mix(black, [0.64, 0.14, 0.12], glow * 0.85) };
    o.cloth(w, [], "hide", #{ thickness: 0.003, color: paint, band: flames, lining: [0.14, 0.13, 0.15] });
    for k in ["_l", "_r"] {
        pipe(o, w, "cup" + k + ".right", 0.0021, "gold", #{});
        for e in PANELS().map(|q| q[0] + k + ".bottom") + ["front" + k + ".top", "cup" + k + ".top"] { pipe(o, w, e, 0.0026, "gold", #{}); }
        pipe(o, w, "side" + k + ".top", 0.0022, "gold", #{});
        for e in ["strap" + k + ".left", "strap" + k + ".right"] { pipe(o, w, e, 0.0016, "strap", #{}); }
        let b = w.at("strap" + k, 0.5, 0.30, 0.005); buckle(o, b.point, b.normal, [0, 1, -0.5], 0.026, 0.026);
    }
    pipe(o, w, "front_l.left", 0.0030, "gold", #{});
    let z = w.at("front_l", 0, 0.05, 0.006); o.box(z.point, [0.012, 0.018, 0.006], "gold", #{ bevel: 0.002, rot: aim([0, 1, 0], z.normal) }); o.box(z.point + vec3(0, -0.018, 0.001), [0.006, 0.018, 0.004], "gold", #{ bevel: 0.0015, rot: aim([0, 1, 0], z.normal) });
    // Strap under the bust, open at the front.
    let y = 1.186; let path = []; let outs = [];
    for k in 0..=30 { let a = 30 + 10 * k; let q = on_corset(w, j, if a > 180 { a - 360 } else { a }, y, 0.007); path.push(q.point); outs.push(normalize(vec3(q.normal.x, 0, q.normal.z))); }
    strap(o, path, outs, 0.026, 0.004, "strap", #{});
    for a in [-42, 42] { let q = on_corset(w, j, a, y, 0.012); let r = aim([0, 1, 0], vec3(q.normal.x, 0, q.normal.z));
        o.box(q.point, [0.008, 0.032, 0.006], "gold", #{ bevel: 0.0015, rot: r }); let d = on_corset(w, j, a * 0.70, y, 0.010); diamond(o, d.point, vec3(d.normal.x, 0, d.normal.z), [0, 1, 0], 0.010, 0.016, "gold"); }
    // Ember wings on the back.
    for s in [-1, 1] { for q in [[[0.002, 1.200], [0.016, 1.232], [0.028, 1.256], [0.044, 1.280]], [[0.028, 1.256], [0.014, 1.262]], [[0.006, 1.222], [0.020, 1.262], [0.034, 1.276]]] {
        o.tube(catmull_rom(q.map(|r| on_corset(w, j, s * (180.0 - degrees(atan(r[0] / 0.062))), r[1], 0.004).point), 4), linspace(0, 1, (q.len() - 1) * 4 + 1).map(|t| 0.0008 + 0.0040 * sin(PI() * t ** 0.8)), "ember", #{ segs: 5 }); } }
}
fn wear_collar(o, w, h, j) {
    o.cloth(w, [], "leather", #{ thickness: 0.004, color: [1.05, 1.0, 1.05], lining: [0.8, 0.7, 0.8] });
    for k in ["_l", "_r"] { o.tube(calm(w.edge("collar" + k + ".top", 0.0045).points, 8), 0.0032, "gold", #{ segs: 5 }); let e = calm(w.edge("collar" + k + ".left", 0.0065).points, 10); o.tube(e.extract(0, (e.len() * 0.42).to_int()), 0.0028, "gold", #{ segs: 5 }); }
    let g = w.at("collar_l", 0.0, 0.34, 0.016); let star = object("star"); let pts = [];
    for k in 0..16 { let r = if k % 2 == 1 { 0.012 } else if k % 4 == 0 { 0.034 } else { 0.022 }; let a = PI() * k / 8.0; pts.push([sin(a) * r, cos(a) * r]); }
    star.plate(pts, 0.006, "gold", #{ bevel: 0.0015 });
    star.crystal([0, 0, 0.002], 0.012, 0.010, "ruby", #{ sides: 4, rot: [90, 0, 0] });
    o.add(star, #{ at: g.point, rot: aim([0, 1, 0], [0, 0.10, 1]) });
}
// Point on the trousers. a: 0 front, 90 outside, 180 back; y: height of the unposed leg.
fn on_leg(w, h, j, s, a, y, lift) {
    let g = trouser_lines(h, j); let v = if y > g.fork { (g.waist - y) / (g.waist - g.fork) * g.split } else { g.split + (g.fork - y) / (g.fork - g.low) * (1.0 - g.split) };
    let k = if s > 0 { "_l" } else { "_r" };
    if a <= 90 { w.at("front" + k, (a + 90) / 180.0, v, lift) } else { w.at("back" + k, (270 - a) / 180.0, v, lift) }
}
fn wear_trousers(o, w, h, j) {
    o.cloth(w, [], "cloth", #{ thickness: 0.003 });
    let g = trouser_lines(h, j); let f = g.fork; let k = f / 0.868;
    for s in [-1, 1] {
        let line = |q, r, mat, lift| o.tube(resample_curve(q.map(|p| vec3(p[0], p[1] * k * 100.0, 0)), 26).map(|p| on_leg(w, h, j, s, p.x, p.y / 100.0, lift).point), r, mat, #{ segs: 5 });
        // Lava seam: from the outer hip to the thigh, a fork, then straight into the boot.
        line.call([[40, 0.720], [22, 0.700], [6, 0.683], [2, 0.660], [0, 0.560], [0, 0.40]], 0.0038, "ember", 0.004);
        line.call([[145, 0.717], [168, 0.686]], 0.0024, "ember", 0.004);
        // Stitched panels around it.
        for q in [[[56, 0.99], [54, 0.90], [50, 0.80], [28, 0.787], [-62, 0.712]], [[44, 0.775], [24, 0.768], [-62, 0.697]], [[124, 0.99], [126, 0.90], [132, 0.80], [160, 0.780], [235, 0.705]], [[90, 0.99], [90, 0.90], [90, 0.808]], [[90, 0.66], [90, 0.55], [90, 0.41]]] { line.call(q, 0.0011, "seam", 0.0034); }
        // Hexagon on the outside.
        line.call([[76, 0.802], [104, 0.802], [140, 0.750], [142, 0.717], [104, 0.664], [76, 0.664], [38, 0.717], [40, 0.750], [76, 0.802]], 0.0030, "ember", 0.004);
        pipe(o, w, "front" + (if s > 0 { "_l" } else { "_r" }) + ".top", 0.003, "cloth", #{});
    }
    pipe(o, w, "back_l.top", 0.003, "cloth", #{}); pipe(o, w, "back_r.top", 0.003, "cloth", #{});
    // Strap with a diamond on her right thigh.
    let path = []; let outs = []; for i in 0..=36 { let p = on_leg(w, h, j, -1, -90 + 10 * i, 0.800 * k, 0.003); path.push(p.point); outs.push(p.normal); }
    strap(o, path, outs, 0.026, 0.004, "strap", #{});
    let d = on_leg(w, h, j, -1, 18, 0.800 * k, 0.009); diamond(o, d.point, d.normal, [0, 1, 0], 0.016, 0.022, "strap");
}
fn wear_sleeves(o, w, j) {
    o.cloth(w, [], "leather", #{ thickness: 0.003 });
}
fn wear_cuffs(o, w) {
    o.cloth(w, [], "wine", #{ thickness: 0.004, color: [0.47, 0.13, 0.16], lining: [0.30, 0.08, 0.11] });
    for k in ["_l", "_r"] { pipe(o, w, "cuff" + k + ".top", 0.0036, "gold", #{}); pipe(o, w, "cuff" + k + ".bottom", 0.0020, "gold", #{});
        for u in [0.08, 0.92] { let p = w.at("cuff" + k, u, 0.45, 0.005); diamond(o, p.point, p.normal, [0, 1, 0], 0.006, 0.010, "ember"); } }
}
fn wear_scarf(o, ring, loop_, h) {
    let shade_of = |p, x, y, b| shade(global::WINE, 1.0 + 0.05 * sin(x * 60.0 + y * 25.0));
    o.cloth(ring, [], "wine", #{ thickness: 0.003, color: shade_of, lining: shade(global::WINE, 0.7) });
    o.cloth(loop_, [], "wine", #{ thickness: 0.003, color: shade(global::WINE, 1.08), lining: shade(global::WINE, 0.75) });
    // Chain across the shoulder between star pins, placed on the flat pattern.
    let at = |a, r, lift| ring.at("mantle", sin(radians(a)) * r, -cos(radians(a)) * r, lift);
    chain(o, resample_curve(catmull_rom(linspace(38, 165, 12).map(|a| at.call(a, interp(a, [38, 90, 165], [0.142, 0.165, 0.130]), 0.006).point), 4), 46));
    star_pin(o, at.call(40, 0.140, 0.004).point + vec3(0.004, 0, 0.012), vec3(0.3, 0.1, 1), 1.15); let q = h.skin_cast([-0.048, 1.340, 1], [0, 0, -1]); star_pin(o, q.point + vec3(0, 0, 0.040), vec3(-0.15, 0.1, 1), 1.0);
}
fn star_pin(o, at, normal, size) {
    let pin = object("pin");
    pin.plate([[0, 0.030], [0.006, 0.007], [0.021, 0], [0.006, -0.007], [0, -0.030], [-0.006, -0.007], [-0.021, 0], [-0.006, 0.007]], 0.006, "gold", #{ bevel: 0.0012 });
    pin.crystal([0, 0, 0.002], 0.006, 0.006, "gold", #{ sides: 4, rot: [90, 0, 0] });
    o.add(pin, #{ at: at, rot: aim([0.12, 1, 0], normalize(normal + vec3(0, 0, 0.5))), scale: size });
}
// Fire printed on a tail. t is the way down; the borders are cut into the cloth.
fn tail_band(x, y) {
    let t = -y / 0.75; let lick = sin(x * 62.0 + 2.4 * sin(y * 17.0)) * 0.55 + 0.45 * sin(x * 33.0 - y * 26.0 + 1.0);
    clamp((t - 0.42) * 5.6 + lick * 1.30 * smoothstep(0.28, 0.55, t), 0.0, 3.6)
}
fn wear_tails(o, w) {
    let paint = |p, x, y, b| { let t = -y / 0.75; if b == 0 { mix(global::WINE, [0.66, 0.18, 0.16], smoothstep(0.15, 0.62, t)) } else if b == 1 { mix([0.80, 0.24, 0.13], [0.90, 0.34, 0.14], smoothstep(0.5, 0.9, t)) } else if b == 2 { [0.97, 0.50, 0.17] } else { [1.0, 0.72, 0.30] } };
    // The printed fire shines; the cloth around it does not.
    o.cloth(w, [], ["wine", "flame"], #{ thickness: 0.003, color: paint, band: |p, x, y| tail_band(if p == "tail_r" { -x } else { x }, y) });
}
fn wear_sash(o, w) {
    let paint = |p, x, y, b| if b == 0 { mix(shade(global::WINE, 0.92), [0.62, 0.17, 0.17], smoothstep(-0.16, -0.32, y)) } else { [[0.80, 0.27, 0.14], [0.96, 0.50, 0.18]][fmin(b - 1, 1).to_int()] };
    o.cloth(w, [], "wine", #{ thickness: 0.003, color: paint, band: |p, x, y| clamp((-y - 0.33) * 24.0 + 0.8 * sin(x * 75.0) + 0.4 * sin(x * 31.0), 0.0, 2.6), lining: shade(global::WINE, 0.6) });
}
fn wear_boots(o, w, h, j) {
    o.cloth(w, [], "boot", #{ thickness: 0.004 });
    let at = |s, a, y, lift| { let k = if s > 0 { "_l" } else { "_r" }; let v = (BOOT() - y) / (BOOT() - 0.095); if abs(a) <= 90 { w.at("front" + k, (a + 90) / 180.0, v, lift) } else { w.at("back" + k, (a - 90) / 180.0, v, lift) } };
    let belt = |s, y, width, thick, mat, color| { let path = []; let outs = []; for i in 0..=36 { let p = at.call(s, -90 + 10 * i, y, 0.003); path.push(p.point); outs.push(p.normal); } strap(o, path, outs, width, thick, mat, #{ color: color }); };
    for s in [-1, 1] {
        let side = if s < 0 { "r" } else { "l" };
        for e in ["front_", "back_"] { pipe(o, w, e + side + ".top", 0.004, "boot", #{ color: [1.3, 1.2, 1.15] }); }
        belt.call(s, BOOT() - 0.082, 0.026, 0.005, "strap", [1, 1, 1]); belt.call(s, 0.128, 0.024, 0.005, "strap", [1, 1, 1]);
        for y in [BOOT() - 0.082, 0.128] { let b = at.call(s, 66, y, 0.010); buckle(o, b.point, b.normal, [0, 1, 0], 0.028, 0.032); }
        // Shin guard with ember diamonds.
        let guard = [[-26, 0.012], [0, 0.030], [26, 0.012], [20, -0.075], [0, -0.120], [-20, -0.075], [-26, 0.012]].map(|q| at.call(s, q[0], BOOT() - 0.012 + q[1], 0.005).point);
        o.tube(guard, 0.0030, "boot", #{ segs: 5, color: [1.5, 1.35, 1.3] });
        for q in [[0.040, 0.016, 0.026], [0.108, 0.010, 0.019]] { let r = at.call(s, 0, BOOT() - q[0], 0.009); diamond(o, r.point, r.normal, [0, 1, 0], q[1], q[2], "ember"); }
        foot(o, h, s, side);
    }
}
// How far the block heel lifts her. Everything is built barefoot, then moved up by this.
fn HEEL() { 0.052 }
fn foot(o, h, s, side) {
    let foot = object("foot"); let up = HEEL();
    // Height of the sole: flat under the toes, then up to the heel.
    let sole = |z| 0.010 + (up + 0.006) * smoothstep(0.062, -0.030, z);
    foot.mesh(blob([[[0, up + 0.058, -0.022], [0.034, 0.050, 0.038]], [[0, up + 0.040, 0.018], [0.031, 0.044, 0.050]], [[0, 0.062, 0.055], [0.034, 0.036, 0.046]], [[0, 0.042, 0.094], [0.037, 0.030, 0.044]], [[0, 0.036, 0.122], [0.029, 0.023, 0.028]], [[0, up + 0.105, -0.006], [0.036, 0.050, 0.040]]], 0.007, #{ smooth: 4, triangles: 1600 }), "boot", #{ color: |p, n| shade([1, 1, 1], if p.z > 0.092 { 0.8 } else { 1.0 }) });
    // Sole: stations from heel to toe, [z, half width].
    let rows = [[-0.064, 0.012], [-0.058, 0.024], [-0.040, 0.030], [-0.015, 0.029], [0.015, 0.028], [0.045, 0.034], [0.075, 0.040], [0.105, 0.039], [0.130, 0.029], [0.146, 0.016], [0.152, 0.004]];
    let v = []; let f = []; for r in rows { let y = sole.call(r[0]); v += [vec3(-r[1], y - 0.010, r[0]), vec3(r[1], y - 0.010, r[0]), vec3(r[1], y + 0.012, r[0]), vec3(-r[1], y + 0.012, r[0])]; }
    for k in 0..rows.len() - 1 { for i in 0..4 { let j = (i + 1) % 4; f.push([k * 4 + i, k * 4 + j, k * 4 + 4 + j, k * 4 + 4 + i]); } } f.push([3, 2, 1, 0]); let e = rows.len() * 4 - 4; f.push([e, e + 1, e + 2, e + 3]);
    foot.raw(v, f, "boot", #{ color: [0.6, 0.6, 0.65] });
    // Block heel, narrower at the ground.
    let block = [[0.021, -0.058, -0.014, 0.0], [0.022, -0.060, -0.012, 0.030], [0.028, -0.064, -0.004, up + 0.004]].map(|q| [vec3(-q[0], q[3], q[1]), vec3(q[0], q[3], q[1]), vec3(q[0], q[3], q[2]), vec3(-q[0], q[3], q[2])]);
    let v = block[0] + block[1] + block[2]; let f = [[0, 1, 2, 3], [11, 10, 9, 8]]; for k in 0..2 { for i in 0..4 { let j = (i + 1) % 4; f.push([k * 4 + j, k * 4 + i, k * 4 + 4 + i, k * 4 + 4 + j]); } }
    foot.raw(v, f, "boot", #{ color: [0.6, 0.6, 0.65] });
    let side_of = |d| rows.map(|r| vec3(d * (r[1] + 0.001), sole.call(r[0]) + 0.013, r[0]));
    foot.tube(side_of.call(1) + reversed(side_of.call(-1)).extract(1), 0.0026, "ember", #{ segs: 5 });
    let arc = linspace(-80, 80, 11); let arch = arc.map(|a| vec3(sin(radians(a)) * 0.038, up + 0.030 + cos(radians(a)) * 0.060, 0.030 - 0.014 * cos(radians(a))));
    strap(foot, arch, arc.map(|a| vec3(sin(radians(a)), cos(radians(a)), 0.5)), 0.022, 0.005, "strap", #{});
    buckle(foot, [s * 0.030, up + 0.074, 0.030], [s * 0.6, 0.6, 0.6], [0, 0.4, -1], 0.024, 0.026);
    let a = h.joint("foot_" + side); o.add(foot, #{ at: [a.x, -up, a.z + 0.006], rot: rot(0, s * 9, 0) });
}
// Skin-tight gloves are the one garment cut straight from the body: fingers need no seams here.
fn gloves(o, h, j) {
    let reach = length(j.knuckle - j.wrist) + 0.026;
    let glove = |p, region| { if region.starts_with("arm") { along(p, j.elbow, j.wrist) - 0.50 } else if region.starts_with("hand") { (reach - length(flip_x(p) - j.wrist)) * 4.0 } else { -1.0 } };
    o.mesh(h.garment(glove, #{ gap: 0.0035, thickness: 0.002, smooth: 1, color: 0xffffff }), "cloth");
    let up = normalize(j.elbow - j.shoulder); let fore = normalize(j.wrist - j.elbow);
    for s in [-1, 1] {
        let m = |p| vec3(s * p.x, p.y, p.z); let side = if s > 0 { "l" } else { "r" };
        let b = band(o, h, m.call(lerp(j.shoulder, j.elbow, 0.46)), m.call(up), 0.026, 0.0085, 0.004, "strap", #{ n: 28 });
        buckle(o, b.points[2] + b.normals[2] * 0.004, b.normals[2], h.turn_with("upperarm_" + side, m.call(up)), 0.026, 0.030);
        band(o, h, m.call(lerp(j.elbow, j.wrist, 0.93)), m.call(fore), 0.014, 0.006, 0.003, "strap", #{ n: 24 });
        // Lava cracks along the forearm.
        for c in [[[0.62, 0.0], [0.67, 0.010], [0.72, -0.004], [0.78, 0.008], [0.83, -0.004], [0.89, 0.002]], [[0.72, -0.004], [0.76, -0.016], [0.80, -0.014]]] {
            let crack = c.map(|q| { let p = m.call(lerp(j.elbow, j.wrist, q[0])) + vec3(0, 0, q[1]); let r = h.skin_cast(p + vec3(s * 0.3, 0.3, 0), [-s, -1, 0]); r.point + r.normal * 0.005 });
            o.tube(crack, linspace(0, 1, crack.len()).map(|t| 0.0008 + 0.0030 * sin(PI() * t)), "ember", #{ segs: 5 });
        }
    }
}
fn belts(o, h, j) {
        let a = band(o, h, [0, 0.987, 0], [-0.33, 1, 0], 0.031, 0.012, 0.006, "strap", #{ n: 64 });
    let b = band(o, h, [0, 1.000, 0], [0.237, 1, 0], 0.032, 0.020, 0.006, "strap", #{ n: 64, color: [1.12, 1.05, 1.0] });
    // Side-release buckle left of the middle.
    let k = 5; let n = b.normals[k]; let r = aim([0.237, 1, 0], n); let clip = object("clip");
    clip.box([0, 0, 0], [0.074, 0.046, 0.009], "gold", #{ bevel: 0.003 });
    for s in [-1, 1] { clip.box([s * 0.031, 0, 0.003], [0.010, 0.054, 0.010], "gold", #{ bevel: 0.002 }); clip.box([s * 0.021, 0, 0.005], [0.004, 0.036, 0.006], "strap", #{}); }
    clip.box([0, 0, 0.004], [0.022, 0.034, 0.008], "gold", #{ bevel: 0.003, color: [1.2, 1.15, 1.0] });
    o.add(clip, #{ at: b.points[k] + n * 0.009, rot: r });
    for i in [58, 61, 11] { let q = b.points[i] + b.normals[i] * 0.006; o.crystal(q, 0.003, 0.003, "gold", #{ sides: 6 }); }
    for i in [10, 54] {
        // Loop over the belts, then hanging diamonds with a pointed drop.
        let up = a.points[i]; let n = normalize(vec3(b.normals[i].x, 0, b.normals[i].z + 0.4)); let r = aim([0, 1, 0], n); let p = b.points[i] + n * 0.010;
        o.box(up + n * 0.010, [0.014, 0.050, 0.004], "cloth", #{ bevel: 0.0015, rot: r });
        let g = object("drop"); g.box([0, -0.018, 0], [0.007, 0.022, 0.006], "gold", #{ bevel: 0.002 });
        for q in [[-0.046, 0.013, 0.018], [-0.083, 0.013, 0.018]] { g.tube([[0, q[0] + q[2], 0], [q[1], q[0], 0], [0, q[0] - q[2], 0], [-q[1], q[0], 0], [0, q[0] + q[2], 0]], 0.0024, "gold", #{ segs: 5 }); }
        g.plate([[0, -0.100], [0.006, -0.108], [0, -0.128], [-0.006, -0.108]], 0.005, "gold", #{ bevel: 0.001 });
        o.add(g, #{ at: p + n * 0.008, rot: r });
    }
    let p0 = b.points[14] + b.normals[14] * 0.012; let end = b.points[17] + b.normals[17] * 0.020 + vec3(0.004, -0.060, 0);
    chain(o, linspace(0, 1, 12).map(|t| lerp(p0, end, t) + vec3(0, -0.02 * sin(t * PI()), 0)));
    diamond(o, end + vec3(0, -0.022, 0), normalize(b.normals[17] + vec3(0, 0, 0.3)), [0, 1, 0], 0.010, 0.020, "gold");
}
fn chain(o, pts) {
    for k in 0..pts.len() - 1 {
        let d = normalize(pts[k + 1] - pts[k]); let side = normalize(cross(d, vec3(0.2, 0.1, 1))); let up = if k % 2 == 0 { side } else { cross(d, side) };
        let c = (pts[k] + pts[k + 1]) * 0.5; let l = length(pts[k + 1] - pts[k]) * 0.62;
        o.tube([c + d * l, c + up * 0.0035, c - d * l, c - up * 0.0035, c + d * l], 0.0013, "gold", #{ segs: 4 });
    }
}

// ---------- Head: local frame, origin at the middle of the skull ----------

// Head as level curves measured on the concept: [height, half width, front, back] from the
// chin up. Changing one row changes that part of the outline and nothing else.
fn head_shape() {
    let rows = [
        [-0.1085, 0.0050, 0.0590, 0.0500], [-0.1060, 0.0125, 0.0628, 0.0400], [-0.1000, 0.0212, 0.0660, 0.0230], [-0.0923, 0.0294, 0.0695, 0.0070], [-0.0850, 0.0370, 0.0736, -0.0060],
        [-0.0770, 0.0456, 0.0775, -0.0190], [-0.0665, 0.0523, 0.0812, -0.0330], [-0.0580, 0.0562, 0.0822, -0.0430], [-0.0465, 0.0600, 0.0812, -0.0560], [-0.0235, 0.0644, 0.0788, -0.0780], [0.0000, 0.0672, 0.0798, -0.0920],
        [0.0250, 0.0725, 0.0835, -0.1010], [0.0550, 0.0760, 0.0810, -0.1000], [0.0800, 0.0700, 0.0680, -0.0920], [0.0980, 0.0560, 0.0450, -0.0740], [0.1100, 0.0360, 0.0180, -0.0500], [0.1150, 0.0060, -0.0120, -0.0240]];
    let a = catmull_rom(rows.map(|r| vec3(r[1], r[0], r[2])), 5); let b = catmull_rom(rows.map(|r| vec3(r[3], r[0], 0)), 5);
    #{ y: a.map(|p| p.y), w: a.map(|p| fmax(p.x, 0.002)), f: a.map(|p| p.z), b: b.map(|p| p.x) }
}
// Small features on the front: nose, sockets and lips.
fn relief(x, y) {
    let r = abs(x); let n = if y > -0.0475 { smoothstep(-0.012, -0.0475, y) ** 1.5 } else { smoothstep(-0.0555, -0.0475, y) };
    0.0138 * n * exp(-((r / lerp(0.0035, 0.0062, n)) ** 2.0)) - 0.0026 * exp(-(((r - 0.036) / 0.018) ** 2.0) - (((y + 0.016) / 0.016) ** 2.0))
        + 0.0014 * exp(-((r / 0.012) ** 2.0) - (((y + 0.0735) / 0.007) ** 2.0))
}
// Depth where a level is widest: the jaw line below, the ears above.
fn middle(f, b) { fmax(fmin(0.012, f - 0.012), b + 0.42 * (f - b)) }
// Depth of the face at x, y.
fn front_z(H, x, y) {
    let w = interp(y, H.y, H.w); let f = interp(y, H.y, H.f); let m = middle(f, interp(y, H.y, H.b));
    m + (f - m) * (fmax(0.0, 1.0 - (fmin(abs(x) / w, 1.0)) ** 2.5)) ** 0.42 + relief(x, y)
}
fn face(o, H) {
    let rows = []; let tones = []; let n = 72;
    for k in 0..H.y.len() {
        let y = H.y[k]; let w = H.w[k]; let m = middle(H.f[k], H.b[k]); let row = [];
        for i in 0..=n {
            // Points crowd toward the nose, where the small features are.
            let t = i * 2.0 / n - 1.0; let a = PI() * (0.45 * t + 0.55 * t * t * t); let x = w * sin(a);
            let z = if cos(a) > 0.0 { front_z(H, x, y) } else { m + (m - fmin(H.b[k], m - 0.004)) * -1.0 * (abs(cos(a)) ** 0.9) };
            row.push(vec3(x, y, z));
            // Painted light: blush, the shade of the jaw and the bridge of the nose.
            let q = abs(x); let blush = 0.40 * exp(-(((q - 0.043) / 0.012) ** 2.0) - (((y + 0.046) / 0.008) ** 2.0));
            let shade_ = fmax(smoothstep(0.02, -0.03, z) * smoothstep(-0.045, -0.060, y), smoothstep(-0.1035, -0.1075, y)); let under = smoothstep(-0.012, 0.012, y) * smoothstep(0.0, 0.03, z);
            tones.push(mix(mix([1, 1, 1], [1.0, 0.80, 0.77], blush), [0.93, 0.84, 0.85], fmax(shade_, under)));
        }
        rows.push(row);
    }
    o.grid(rows, "face", #{ away: [0, 0.01, 0], colors: tones });
    for s in [-1, 1] { eye(o, H, s); }
    let at = |x, y, k| vec3(x, y, front_z(H, x, y) + k);
    // Small confident smile, a touch higher on her left; a dot of shade under the nose.
    let smile = linspace(-1, 1, 15).map(|t| at.call(t * 0.0180 + 0.0008, -0.0738 + 0.0036 * abs(t) ** 2.4 + 0.0008 * t, 0.0005));
    o.tube(smile, linspace(-1, 1, 15).map(|t| 0.00085 * (1.0 - 0.55 * t * t)), "ink", #{ segs: 5, color: [0.62, 0.28, 0.27] });
    o.tube([at.call(-0.0014, -0.0515, 0.0004), at.call(0.0026, -0.0508, 0.0004)], 0.0005, "ink", #{ segs: 4, color: [0.75, 0.45, 0.42] });
    for s in [-1, 1] {
        let ear = blob([[[s * 0.066, -0.040, -0.020], [0.007, 0.022, 0.012], rot(-8, s * -24, s * -10)], [[s * 0.069, -0.032, -0.024], [0.006, 0.013, 0.010], rot(-8, s * -24, s * -10)]], 0.003, #{ smooth: 3, triangles: 260 });
        o.mesh(ear, "face", #{ color: |p, q| if q.z > 0.2 { [0.96, 0.88, 0.87] } else { [1, 1, 1] } });
    }
}
// Sharp almond eye painted as thin layers that follow the face. u: -1 nose, 1 temple.
fn eye(o, H, s) {
    let cx = 0.0402; let cy = -0.0195; let w = 0.0190;
    let upper = |u| cy + 0.0112 * (1.0 - abs(u + 0.05) ** 2.6 * if u < -0.05 { 1.18 } else { 0.90 }) + 0.0042 * u;
    let lower = |u| cy - 0.0125 * (1.0 - abs(u - 0.06) ** 2.5 * if u > 0.06 { 1.12 } else { 0.92 }) + 0.0042 * u;
    let at = |u, y, k| { let x = s * (cx + u * w); vec3(x, y, front_z(H, x, y) + k) };
    let us = linspace(-0.97, 0.97, 21); let ts = linspace(0, 1, 9); let tint = [];
    let rows = ts.map(|t| us.map(|u| { tint.push(mix([1, 1, 1], [0.76, 0.66, 0.70], smoothstep(0.66, 0.90, t))); at.call(u, lerp(fmin(lower.call(u), upper.call(u)), upper.call(u), t), 0.0006) }));
    o.grid(rows, "white", #{ along: [0, 0, 1], colors: tint });
    // Iris: rings clipped by the lids, dark above, burning yellow below.
    let disc = |mat, rx, ry, dx, dy, k, paint| {
        let v = []; let c = []; let f = []; let n = 32; let rings = [0.0, 0.3, 0.55, 0.78, 0.90, 1.0];
        for r in rings { for i in 0..n {
            let a = 2.0 * PI() * i / n; let u = clamp((dx + cos(a) * rx * r) / w, -0.95, 0.95); let y = clamp(cy + dy + sin(a) * ry * r, lower.call(u) + 0.0002, upper.call(u) - 0.0002);
            v.push(at.call(u, y, k)); c.push(paint.call(r, sin(a) * r));
        } }
        for q in 0..rings.len() - 1 { for i in 0..n { let b = (i + 1) % n; f.push([q * n + i, q * n + n + i, q * n + n + b, q * n + b]); } }
        o.raw(v, f, mat, #{ colors: c, flip: s < 0 }); };
    let amber = |r, y| if r > 0.89 { [0.40, 0.12, 0.07] } else { mix(mix([1.0, 0.82, 0.36], [0.97, 0.50, 0.14], smoothstep(-0.8, 0.0, y)), [0.55, 0.17, 0.08], smoothstep(0.05, 0.80, y)) };
    disc.call("iris", 0.0103, 0.0128, -0.0022, -0.0002, 0.0012, amber);
    disc.call("ink", 0.0036, 0.0056, -0.0022, 0.0004, 0.0017, |r, y| [0.30, 0.09, 0.07]);
    // Highlights keep the same side on both eyes.
    disc.call("glint", 0.0028, 0.0033, -0.0022 - s * 0.0040, 0.0052, 0.0023, |r, y| [1, 1, 1]);
    disc.call("glint", 0.0014, 0.0016, -0.0022 + s * 0.0042, -0.0062, 0.0023, |r, y| [1, 0.95, 0.8]);
    // Lashes: a heavy upper line that ends in a wing, a thin lower line, the fold of the lid.
    let line = |curve, from, to, dy, radii, k, color| {
        let list = linspace(from, to, 19); let path = list.map(|u| at.call(u, curve.call(clamp(u, -1.0, 1.0)) + dy.call(u), k));
        wrap(o, path, list.map(|u| [radii.call(u), 0.0008]), [0, 0, 1], "ink", #{ n: 6, color: color }); };
    line.call(upper, -1.03, 1.24, |u| 0.0013 + 0.018 * fmax(0.0, u - 0.96), |u| 0.0009 + 0.0027 * smoothstep(-1.0, 0.75, u) * smoothstep(1.25, 0.95, u), 0.0022, [0.24, 0.07, 0.08]);
    line.call(lower, 0.10, 1.02, |u| -0.0003, |u| 0.0003 + 0.0006 * smoothstep(0.1, 0.85, u), 0.0012, [0.46, 0.18, 0.16]);
    line.call(upper, -0.30, 1.02, |u| 0.0042, |u| 0.0004, 0.0004, [0.80, 0.50, 0.45]);
    // Straight brow, angled down to the nose.
    let brow = linspace(0, 1, 13).map(|t| { let x = s * lerp(0.0190, 0.0570, t); let y = -0.0046 + 0.0175 * t - 0.0045 * t * t * t; vec3(x, y, front_z(H, x, y) + 0.0012) });
    wrap(o, brow, linspace(0, 1, 13).map(|t| [0.0020 * (1.0 - 0.80 * t) * smoothstep(-0.12, 0.10, t) + 0.0002, 0.0008]), [0, 0, 1], "ink", #{ n: 6, color: [0.42, 0.12, 0.11] });
}

// ---------- Hair and horns ----------

// Locks are traced over the concept in pixels, one list per view, and lifted onto a shell
// around the skull: an ellipsoid above its widest level and a tube below it.
fn SHELL() { #{ y: 0.030, z: -0.005, r: vec3(0.102, 0.108, 0.1165) } }
// How far out a point is: 1 on the shell.
fn shell_level(p) { let c = SHELL(); let q = vec3(p.x / c.r.x, fmax(p.y - c.y, 0.0) / c.r.y, (p.z - c.z) / c.r.z); fmax(length(q), 0.0001) }
fn to_shell(p, k) { let c = SHELL(); let f = k / shell_level(p); vec3(p.x * f, if p.y > c.y { c.y + (p.y - c.y) * f } else { p.y }, c.z + (p.z - c.z) * f) }
fn shell_out(p) { let c = SHELL(); normalize(vec3(p.x / c.r.x ** 2.0, fmax(p.y - c.y, 0.0) / c.r.y ** 2.0, (p.z - c.z) / c.r.z ** 2.0)) }
// Pixel of a view -> head space. Outside the outline of the shell the point stays in its plane.
fn trace(view, px, py, k) {
    let c = SHELL(); let y = -0.1085 + (782 - py) / 2602.0; let v = fmax(y - c.y, 0.0) / c.r.y;
    if view == "side" { let z = 0.0775 - (px - 975) / 2602.0; let t = k * k - v * v - ((z - c.z) / c.r.z) ** 2.0; return vec3(fmax(c.r.x * fmax(t, 0.0) ** 0.5, 0.026), y, z); }
    let x = if view == "back" { (2140 - px) / 2602.0 } else { (px - 418) / 2602.0 };
    let part = fmax(k * k - v * v - (x / c.r.x) ** 2.0, 0.0) ** 0.5;
    // The fringe falls back toward the face below the forehead, as in the side view.
    vec3(x, y, c.z + if view == "back" { -c.r.z * part } else { interp(y, [-0.060, -0.030, 0.0, 0.045], [0.084, 0.088, 0.098, 0.1165]) * part })
}
// One lock: a path in pixels (a third number sets the depth), half widths in pixels, the layer it lies on (1 is the shell).
// A pair [layer, kick] lets the tip leave the head.
fn lock(o, view, s, pts, half, layer, tone, ember) {
    let kick = 0.0; if type_of(layer) == "array" { kick = layer[1]; layer = layer[0]; }
    let last = pts.len() - 1; let steps = 11;
    let list = []; for i in 0..=last { let q = trace(view, pts[i][0], pts[i][1], layer + kick * (i * 1.0 / last) ** 2.5); if pts[i].len() == 3 { q.z = pts[i][2]; } list.push(vec3(q.x * s, q.y, q.z)); } let widths = half.map(|w| vec3(w / 2602.0, 0, 0)); if list[0].y > 0.075 { widths[0].x = fmax(widths[0].x, 0.0150); }
    // Locks that start high grow from the crown.
    if list[0].y > 0.075 { let c = SHELL(); list.insert(0, to_shell(vec3(list[0].x * 0.25, c.y + c.r.y, lerp(-0.004, list[0].z, 0.35)), layer - 0.02)); widths.insert(0, widths[0] * 1.2); }
    let path = catmull_rom(list, steps); let wide = catmull_rom(widths, steps); let eye = if view == "side" { vec3(s, 0.2, 0) } else if view == "back" { vec3(0, 0.2, -1) } else { vec3(0, 0.2, 1) }; let n = 20; let rows = []; let colors = []; let end = path.len() - 1;
    for i in 0..=end {
        let c = path[i]; let along = normalize(path[fmin(i + 1, end).to_int()] - path[fmax(i - 1, 0).to_int()]); let level = shell_level(c); let skin = shell_out(c); let free = fmax(smoothstep(1.12, 1.30, level), 0.85 * smoothstep(0.72, 0.30, dot(skin, normalize(eye)))); let out = normalize(lerp(skin, eye, free)); let side = normalize(cross(along, out));
        let w = fmax(wide[i].x, 0.0002); let t = frac(i, end); let row = [];
        for k in 0..n {
            let a = 2.0 * PI() * k / n; let q = c + side * (w * cos(a)); let rise = sin(a) * if sin(a) > 0.0 { 0.0006 + 0.24 * w } else { 0.0004 + 0.08 * w };
            let p = lerp(to_shell(q, level + rise / 0.105), q + out * rise, free); row.push(p);
            let base = shade(global::RED, tone * (0.86 + 0.14 * smoothstep(0.0, 0.35, t)) * (1.0 - 0.34 * abs(cos(a)) ** 6.0));
            // Painted shine: a small arc on each lock, all at the same height.
            if tone > 0.95 && p.y > 0.02 && i > steps { let up = fmax(sin(a), 0.0); base = mix(base, [0.93, 0.50, 0.44], 0.50 * up ** 1.5 * exp(-(((p.y - 0.050 - 0.014 * up) / 0.0075) ** 2.0))); }
            if ember > 0.0 { base = mix(base, mix([0.93, 0.42, 0.15], [1.0, 0.76, 0.34], smoothstep(-0.108, -0.146, p.y)), ember * smoothstep(-0.066, -0.106, p.y)); }
            colors.push(base);
        }
        rows.push(row);
    }
    hoops(o, rows, "hair", colors);
}
// Closed tube through rings of points, with capped ends.
fn hoops(o, rows, mat, colors) {
    let n = rows[0].len(); let v = []; let f = [];
    for r in rows { v += r; }
    for i in 0..rows.len() - 1 { for k in 0..n { let b = (k + 1) % n; f.push([i * n + k, (i + 1) * n + k, (i + 1) * n + b, i * n + b]); } }
    let a = []; let z = []; for k in 0..n { a.push(k); z.push((rows.len() - 1) * n + n - 1 - k); } f.push(a); f.push(z);
    o.raw(v, f, mat, #{ colors: colors });
}
fn hair(o) {
    // Scalp under the locks; it stops at the hairline.
    let rows = []; let shell = SHELL();
    for i in 0..=14 { let row = []; for k in 0..=40 {
        let a = radians(k * 9.0); let low = interp(abs(k * 9.0 - 180.0), [0, 70, 96, 120, 180], [-0.100, -0.088, -0.020, 0.060, 0.070]);
        let t = i / 14.0; let y = if t < 0.5 { 0.0 } else { (t - 0.5) * 2.0 }; let e = radians(90.0 - 180.0 * fmin(t, 0.5));
        let p = vec3(cos(e) * sin(a) * shell.r.x, shell.y + sin(e) * shell.r.y, shell.z + cos(e) * cos(a) * shell.r.z) * 1.0;
        let top = shell.y + (1.0 - fmin(1.0, t * 2.0)) * shell.r.y; let q = if low < shell.y { vec3(p.x, p.y + (low - shell.y) * y, p.z) } else { let f = radians(lerp(90.0, degrees(asin(clamp((low - shell.y) / shell.r.y, 0.0, 1.0))), t)); vec3(cos(f) * sin(a) * shell.r.x, shell.y + sin(f) * shell.r.y, shell.z + cos(f) * cos(a) * shell.r.z) };
        row.push(vec3(q.x * 0.985, shell.y + (q.y - shell.y) * if q.y > shell.y { 0.99 } else { 1.0 }, shell.z + (q.z - shell.z) * 0.985)); } rows.push(row); }
    o.grid(rows, "hair", #{ away: [0, 0.03, -0.005], color: shade(global::RED, 0.86) });
    // Nape, ember tips.
    for q in [[1900, 1880, 792], [1945, 1950, 838], [1995, 1990, 815], [2040, 2042, 852], [2090, 2104, 838], [2140, 2156, 884], [2190, 2186, 838], [2235, 2246, 856], [2285, 2292, 826], [2330, 2338, 842], [2380, 2398, 790]] {
        lock(o, "back", 1, [[q[0], 460], [q[0], 580], [lerp(q[0], q[1], 0.4), 690], [q[1], q[2]]], [46, 46, 34, 0], 0.97 + 0.02 * ((q[0] / 45) % 2), 0.90, 1.0); }
    for s in [-1, 1] {
        for q in [[[[1330, 480], [1385, 640], [1425, 745], [1492, 802]], [44, 48, 32, 0], 1.0, 0.95, 1.0], [[[1270, 480], [1310, 640], [1365, 760], [1437, 842]], [44, 46, 32, 0], 0.97, 0.90, 1.0], [[[1245, 480], [1275, 610], [1300, 700], [1262, 756]], [36, 38, 26, 0], 0.98, 0.86, 0.5],
                  // Side curtain over the ear.
                  [[[1120, 200], [1190, 330], [1290, 430], [1375, 437]], [34, 60, 40, 0], 1.05, 1.0, 0.0],
                  [[[1090, 210], [1120, 340], [1175, 455], [1265, 535], [1374, 566]], [30, 64, 62, 36, 0], 1.08, 1.03, 0.0],
                  [[[1130, 420], [1165, 580], [1150, 710], [1105, 800], [1048, 872]], [40, 44, 46, 34, 0], 1.03, 0.98, 1.0],
                  // Under the horn, then behind the ear.
                  [[[1200, 150], [1225, 260], [1285, 370]], [44, 66, 0], 1.02, 1.0, 0.0],
                  [[[1210, 220], [1320, 400], [1400, 540], [1462, 640], [1476, 726]], [40, 62, 58, 38, 0], 1.01, 0.93, 0.0]] { lock(o, "side", s, q[0], q[1], q[2], q[3], q[4]); }
    }
    // Back: long under layer, then the crown; tips lift away from the head.
    for q in [[[[2060, 200], [1960, 400], [1880, 540], [1815, 735]], [40, 60, 52, 0], [1.00, 0.10], 0.93], [[[2220, 200], [2320, 400], [2400, 540], [2478, 725]], [40, 60, 52, 0], [1.00, 0.10], 0.93],
              [[[2120, 165], [2010, 330], [1950, 500], [1925, 690]], [34, 66, 60, 0], [1.02, 0.18], 0.95], [[[2160, 165], [2270, 330], [2330, 500], [2352, 700]], [34, 66, 60, 0], [1.02, 0.20], 0.95],
              [[[2130, 160], [2080, 320], [2060, 500], [2072, 700]], [34, 66, 62, 0], [1.03, 0.24], 0.97], [[[2150, 160], [2200, 320], [2224, 500], [2214, 690]], [34, 66, 62, 0], [1.03, 0.22], 0.97],
              [[[2125, 158], [1990, 280], [1890, 400], [1785, 437]], [34, 62, 44, 0], [1.06, 0.10], 1.03], [[[2155, 158], [2290, 280], [2390, 370], [2482, 396]], [34, 62, 44, 0], [1.06, 0.10], 1.03],
              [[[2125, 158], [2030, 300], [1965, 440], [1990, 600]], [34, 66, 60, 0], [1.07, 0.26], 1.01], [[[2155, 158], [2250, 300], [2315, 440], [2292, 606]], [34, 66, 60, 0], [1.07, 0.26], 1.01],
              [[[2140, 156], [2140, 300], [2142, 440], [2145, 622]], [40, 80, 74, 0], [1.09, 0.30], 1.04]] { lock(o, "back", 1, q[0], q[1], q[2], q[3], 0.0); }
    // Sides seen from the front: each tip follows the outline of the drawing.
    for q in [[[[300, 420, 0.03], [235, 560, 0.005], [222, 680, 0.0], [246, 780, 0.0]], [34, 44, 34, 0], 1.00, 0.88, 0.8], [[[560, 420, 0.03], [612, 560, 0.005], [620, 680, 0.0], [598, 780, 0.0]], [34, 44, 34, 0], 1.00, 0.88, 0.8],
              [[[270, 330], [200, 520], [160, 650], [157, 752]], [36, 52, 38, 0], 1.0, 0.93, 0.0], [[[590, 330], [650, 520], [692, 650], [713, 738]], [36, 52, 38, 0], 1.02, 0.93, 0.0],
              [[[290, 260], [180, 440], [115, 560], [78, 650], [80, 736]], [34, 56, 52, 34, 0], 1.04, 0.96, 0.0], [[[560, 260], [660, 440], [716, 570], [746, 650], [754, 712]], [34, 56, 50, 32, 0], 1.04, 0.96, 0.0],
              [[[340, 215], [215, 360], [140, 475], [75, 530], [4, 541]], [30, 58, 54, 30, 0], 1.07, 1.0, 0.0], [[[520, 215], [640, 350], [710, 460], [762, 540], [828, 576]], [30, 58, 52, 30, 0], 1.07, 1.0, 0.0],
              [[[370, 195], [255, 275], [175, 365], [118, 408], [62, 420]], [24, 48, 42, 22, 0], 1.10, 1.03, 0.0], [[[500, 195], [605, 270], [680, 350], [730, 405], [783, 438]], [24, 48, 42, 24, 0], 1.10, 1.03, 0.0],
              [[[330, 190], [225, 235], [155, 285], [90, 296]], [20, 32, 22, 0], 1.08, 0.98, 0.0],
              // Long ember locks in front of the shoulders.
              [[[238, 560, 0.016], [222, 690, 0.012], [205, 760, 0.020], [157, 794, 0.034]], [30, 34, 24, 0], 1.04, 0.95, 1.0], [[[606, 560, 0.016], [622, 690, 0.012], [636, 760, 0.020], [683, 792, 0.034]], [30, 34, 24, 0], 1.04, 0.95, 1.0],
              // Fringe, back to front; the first two fill the crown beside it.
              [[[405, 165], [330, 235], [262, 350]], [34, 66, 0], 1.03, 0.98, 0.0], [[[515, 165], [585, 235], [648, 350]], [34, 66, 0], 1.03, 0.98, 0.0],
              [[[432, 205], [335, 260], [270, 350, 0.070], [238, 470, 0.024], [246, 590, 0.034], [280, 654, 0.046]], [14, 44, 52, 44, 28, 0], 1.05, 1.0, 0.0], [[[482, 205], [560, 260], [612, 370, 0.070], [628, 480, 0.024], [608, 580, 0.034], [558, 652, 0.046]], [14, 46, 54, 46, 28, 0], 1.05, 1.0, 0.0],
              [[[438, 203], [362, 270], [310, 380], [290, 470], [250, 580]], [14, 44, 54, 38, 0], 1.08, 1.04, 0.0], [[[478, 203], [540, 285], [574, 385], [594, 460], [590, 536]], [14, 44, 50, 32, 0], 1.08, 1.04, 0.0],
              [[[446, 201], [395, 290], [358, 385], [334, 446], [296, 506]], [12, 36, 42, 26, 0], 1.08, 1.05, 0.0],
              [[[466, 200], [462, 300], [452, 415], [424, 520], [361, 608]], [18, 58, 70, 48, 0], 1.10, 1.07, 0.0]] { lock(o, "front", 1, q[0], q[1], q[2], q[3], q[4]); }
    // Cowlick.
    let cow = catmull_rom([vec3(0.016, 0.121, 0.050), vec3(0.016, 0.143, 0.055), vec3(0.000, 0.159, 0.050), vec3(-0.027, 0.165, 0.034)], 7);
    wrap(o, cow, linspace(0, 1, cow.len()).map(|t| [0.0072 * (1.0 - t ** 1.6) * (0.75 + 0.5 * t) + 0.0003, 0.0030 * (1.0 - t) + 0.0003]), [0, 0.2, 1], "hair", #{ n: 10, color: global::RED });
    // Two crossed pins on her left.
    for q in [[566, 404, 28], [572, 424, -30]] { let p = trace("front", q[0], q[1], 1.17); o.box(p, [0.026, 0.0032, 0.003], "gold", #{ rot: [0, 38, q[2]], bevel: 0.0008 }); }
}
fn horns(o) {
    for s in [-1, 1] {
        let path = catmull_rom([[s * 0.070, 0.078, -0.004], [s * 0.092, 0.098, -0.005], [s * 0.099, 0.122, -0.005], [s * 0.093, 0.145, -0.002], [s * 0.081, 0.168, 0.001]], 6);
        let last = path.len() - 1; let radii = linspace(0, 1, last + 1).map(|t| 0.0195 * (1.0 - t ** 1.6) + 0.0005);
        // Charred at the base, glowing toward the tip.
        let heat = linspace(0, 1, last + 1).map(|t| mix(mix([0.20, 0.13, 0.17], [0.66, 0.17, 0.13], smoothstep(0.36, 0.58, t)), [0.97, 0.50, 0.24], smoothstep(0.58, 0.92, t)));
        wrap(o, path, radii.map(|r| [r, r]), [0, 0, 1], "hide", #{ n: 18, colors: heat });
        // A thin ember vein.
        let vein = []; for k in 4..=19 { vein.push(path[k] + vec3(s * -0.35 * cos(k * 0.5) * radii[k], 0, radii[k] * 0.95)); }
        o.tube(vein, linspace(0, 1, vein.len()).map(|t| 0.0003 + 0.0010 * sin(PI() * t)), "ember", #{ segs: 5 });
    }
}

// ---------- Props ----------

// Staff: steel shaft, ember chamber, wrapped grip and a forged head that holds a molten orb.
// It stands on y = 0 and is 1.56 m tall.
fn staff() {
    let o = object("staff"); let rust = [0.95, 0.80, 0.72];
    // Collar: stepped copper ring with a groove, at height y.
    let ring = |y, r, h| o.lathe([[r * 0.80, y - h], [r * 1.02, y - h], [r * 1.12, y - h * 0.82], [r * 1.12, y - h * 0.42], [r * 0.98, y - h * 0.34], [r * 0.98, y + h * 0.34], [r * 1.12, y + h * 0.42], [r * 1.12, y + h * 0.82], [r * 1.02, y + h], [r * 0.80, y + h]], "copper", #{ segs: 24 });
    o.lathe([[0.0, 0.0], [0.0085, 0.050], [0.0150, 0.092], [0.0110, 0.118]], "steel", #{ segs: 4 });
    ring.call(0.130, 0.0165, 0.016);
    o.lathe([[0.0125, 0.110], [0.0125, 0.470]], "steel", #{ segs: 8 });
    o.lathe([[0.0125, 0.830], [0.0125, 1.250]], "steel", #{ segs: 8 });
    // Molten inlay that winds up the shaft and breaks off.
    for q in [[0.165, 0.445, 0.0], [0.165, 0.330, PI()], [0.850, 1.180, 0.6], [0.850, 1.040, 3.6]] {
        let path = linspace(0, 1, 60).map(|t| { let a = q[2] + t * 5.0 + 0.30 * sin(t * 31.0); vec3(sin(a) * 0.0127, lerp(q[0], q[1], t), cos(a) * 0.0127) });
        o.tube(path, linspace(0, 1, 60).map(|t| 0.0022 * (1.0 - t ** 3.0) * (0.75 + 0.35 * sin(t * 40.0)) + 0.0003), "ember", #{ segs: 5 });
    }
    // Grip: leather band wound over a core, between two collars.
    ring.call(0.478, 0.0175, 0.014); ring.call(0.640, 0.0175, 0.014);
    o.lathe([[0.0145, 0.480], [0.0145, 0.640]], "strap", #{ segs: 20, color: [0.55, 0.5, 0.5] });
    let turns = 7.0; let path = linspace(0, 1, 140).map(|t| { let a = t * turns * 2.0 * PI(); vec3(cos(a) * 0.0155, lerp(0.497, 0.622, t), sin(a) * 0.0155) });
    wrap(o, path, path.map(|p| [0.0020, 0.0078]), [0, 1, 0], "strap", #{ n: 8 });
    // Ember chamber: a burning crystal inside a cage of four bars.
    ring.call(0.668, 0.0215, 0.013); ring.call(0.812, 0.0215, 0.013);
    o.lathe([[0.0, 0.676], [0.0100, 0.682], [0.0145, 0.720], [0.0110, 0.745], [0.0150, 0.772], [0.0090, 0.800], [0.0, 0.806]], "flame", #{ segs: 6, color: [1.0, 0.62, 0.22] });
    for k in 0..4 { let a = PI() * (0.5 * k + 0.25); let q = |r, y| vec3(cos(a) * r, y, sin(a) * r);
        o.tube([q.call(0.0205, 0.676), q.call(0.0245, 0.694), q.call(0.0245, 0.786), q.call(0.0205, 0.804)], 0.0034, "copper", #{ segs: 6 }); }
    ring.call(1.110, 0.0160, 0.010);
    // Head: hub with a star, six forged blades with a hot inner edge, the orb and its flame.
    o.lathe([[0.0120, 1.225], [0.0210, 1.240], [0.0260, 1.268], [0.0200, 1.292], [0.0300, 1.306], [0.0330, 1.322], [0.0180, 1.334], [0.0, 1.336]], "steel", #{ segs: 24 });
    ring.call(1.232, 0.0180, 0.010); ring.call(1.312, 0.0310, 0.008);
    let star = []; for k in 0..8 { let r = if k % 2 == 1 { 0.0085 } else { 0.026 }; let a = PI() * k / 4.0; star.push([sin(a) * r, cos(a) * r]); }
    for s in [0, 180] { o.plate(star, 0.007, "gold", #{ bevel: 0.0018, at: [0, 1.268, if s == 0 { 0.0270 } else { -0.0270 }], rot: [0, s, 0] }); }
    let blade = [[0.022, 1.306], [0.052, 1.312], [0.086, 1.342], [0.128, 1.350], [0.097, 1.368], [0.106, 1.410], [0.098, 1.452], [0.070, 1.522], [0.076, 1.452], [0.078, 1.412], [0.066, 1.376], [0.044, 1.346], [0.020, 1.332]];
    let heat = [[0.070, 1.520], [0.0755, 1.452], [0.0775, 1.412], [0.0655, 1.377], [0.0435, 1.347], [0.0400, 1.351], [0.0605, 1.382], [0.0715, 1.413], [0.0700, 1.452]];
    let small = [[0.024, 1.312], [0.052, 1.318], [0.080, 1.340], [0.074, 1.384], [0.062, 1.356], [0.036, 1.338]];
    for k in 0..6 { let turn = 60.0 * k;
        o.plate(blade, 0.011, "steel", #{ bevel: 0.0035, rot: [0, turn, 0], color: rust }); o.plate(heat, 0.0065, "flame", #{ rot: [0, turn, 0], color: [1.0, 0.45, 0.14] });
        o.plate(small, 0.007, "copper", #{ bevel: 0.0022, rot: [0, turn + 30.0, 0] }); }
    // Molten orb under a broken crust: each plate of the shell floats a little off the core.
    let c = vec3(0, 1.402, 0); o.mesh(icosphere(0.0340, 3, 0xffffff), "flame", #{ at: c, color: [1.0, 0.66, 0.24] });
    let g = 2.39996; for k in 0..26 {
        let y = 1.0 - (k + 0.5) / 13.0; let r = (1.0 - y * y) ** 0.5; let n = vec3(cos(g * k) * r, y, sin(g * k) * r); let e = [];
        for q in 0..6 { let a = PI() * q / 3.0 + 0.5 * sin(k * 7.3 + q * 2.1); let d = 0.0098 + 0.0022 * sin(k * 3.1 + q * 4.7); e.push([cos(a) * d, sin(a) * d]); }
        o.plate(e, 0.006, "horn", #{ bevel: 0.0018, at: c + n * 0.0350, rot: aim([0, 1, 0], n) });
    }
    // Ring that floats around the orb, in three arcs.
    for k in 0..3 { let arc = linspace(8, 104, 22).map(|d| { let a = radians(d + 120 * k); c + vec3(cos(a) * 0.056, sin(a) * 0.012, sin(a) * 0.056) });
        o.tube(arc, linspace(-1, 1, 22).map(|t| 0.0030 * (1.0 - t ** 6.0) + 0.0004), "gold", #{ segs: 6 }); }
    tongues(o, c + vec3(0, 0.026, 0), 0.105, 5);
    o.finish(#{ ao: 0.35, ao_distance: 0.03, sharp_angle: 40 });
    o
}
// One tongue of fire: a drop that starts thin, swells and trails off along a curve.
fn tongue(o, path, width, low, high) {
    let p = catmull_rom(path, 8); let n = p.len() - 1.0; let rows = []; let colors = [];
    let r = []; for i in 0..p.len() { let t = i / n; r.push(width * (sin(PI() * t ** 0.62) ** 0.85) * (1.0 - 0.35 * t) + 0.0004); colors.push(mix(low, high, smoothstep(0.15, 0.95, t))); }
    wrap(o, p, r.map(|w| [w, w * 0.85]), [0.3, 0, 1], "flame", #{ n: 12, colors: colors });
}
// Fire in the round: a pale heart, tongues that wind around it and drops that break away.
fn tongues(o, at, h, count) {
    let pale = [1.0, 0.90, 0.55]; let gold = [1.0, 0.60, 0.16]; let red = [0.95, 0.20, 0.07];
    tongue(o, [at, at + vec3(0.02, 0.24, 0.05) * h, at + vec3(-0.06, 0.58, 0.03) * h, at + vec3(0.08, 1.02, 0) * h], h * 0.21, pale, gold);
    for k in 0..count {
        let a = 2.39996 * k + 0.7; let tall = 0.80 + 0.50 * abs(sin(k * 2.3 + 1.0)); let r = h * (0.15 + 0.05 * sin(k * 3.7));
        let q = |t, d| { let b = a + t * 1.7; at + vec3(cos(b) * d, t * tall * h, sin(b) * d) };
        // Tongues in front stay low, so the heart shows.
        if sin(a) > 0.25 { tall *= 0.62; }
        tongue(o, [at + vec3(0, -0.02, 0) * h, q.call(0.18, r * 1.25), q.call(0.48, r * 1.45), q.call(0.76, r * 0.80), q.call(1.0, r * 1.35)], h * (0.120 - 0.006 * k), gold, red);
    }
    for k in 0..count { let a = 1.9 * k + 0.4; let p = at + vec3(cos(a) * h * 0.24, h * (0.92 + 0.13 * k), sin(a) * h * 0.18); let d = h * (0.050 - 0.006 * k);
        tongue(o, [p, p + vec3(0.3, 1.2, 0) * d, p + vec3(-0.2, 2.6, 0) * d], d * 0.75, [1.0, 0.55, 0.16], red); }
}
fn fire(at, size) { let o = object("fire"); tongues(o, at, size, 9); o }

fn build() { dressed(false).list }
fn dressed(casting) {
    random_seed(11);
    let h = body(if casting { CASTING() } else { SHEET() }); let j = limb(h);
    let b = object("body"); skin(b, h, j);
    // Inner layers first: the ones above rest on them.
    let c = object("outfit"); let t = object("tails");
    let w = corset(h, j).worn; wear_corset(c, w, j);
    let k = collar(h, j).worn; wear_collar(c, k, h, j);
    let m = scarf(h, j, [w, k]).worn; let cape = tails(h, j, []); let f = cape.worn; wear_tails(t, f); wear_scarf(c, m, swag(h, j, [k, m, f]).worn, h);
    wear_trousers(c, trousers(h, j).worn, h, j);
    wear_boots(c, boot_shafts(h, j).worn, h, j);
    wear_sleeves(c, sleeves(h, j).worn, j); wear_cuffs(c, cuffs(h, j).worn);
    let hip = object("sash"); let cloth = sash(h, j).worn; wear_sash(hip, cloth); hip.finish(#{ sharp_angle: 75 });
    gloves(c, h, j); belts(c, h, j);
    let head = object("head"); face(head, head_shape()); horns(head); let locks = object("hair"); hair(locks);
    let at = h.joint("head"); at = vec3(0, 1.420 + 0.1085, at.z - 0.008); neck(b, h, at);
    b.finish(#{ ao: 0.25, ao_distance: 0.03, sharp_angle: 80 }); c.finish(#{ ao: 0.35, ao_distance: 0.06, sharp_angle: 75 }); t.finish(#{ sharp_angle: 75 });
    head.finish(#{ ao: 0.25, ao_distance: 0.03, sharp_angle: 80 }); locks.finish(#{ ao: 0.25, ao_distance: 0.03, sharp_angle: 80 });
    let up = vec3(0, HEEL(), 0); for o in [b, c, t, hip] { o.place(up); } head.place(at + up); locks.place(at + up);
    let s = object("staff"); if casting { let g = grip_point(h); s.add(staff(), #{ at: g.at - g.up * 0.560 + up, rot: aim(g.up, [0, 0, 1]) }); } else { s.add(staff(), #{ at: [0.70, 0, 0.02] }); }
    let palm = h.joint("middle_01_l") + vec3(0.0, 0.055, 0.02) + up;
    #{ body: h, list: [b, c, t, hip, head, locks, s, fire(palm, 0.170)], palm: palm, head: at + up, tails: cape.lines.map(|l| l.map(|p| p + up)), sash: [-0.01, -0.10, -0.19, -0.28, -0.35].map(|y| cloth.at("sash", 0.09, y, 0).point + up) }
}
// Middle of the closed right hand and the direction of what it holds.
fn grip_point(h) {
    let g = GRIP(); let w = h.joint("hand_r"); let k = h.joint("middle_01_r");
    #{ at: lerp(w, k, 0.96) + g.palm * 0.030, up: normalize(vec3(0.03, 1, 0.05)) }
}

// The dressed mage on bones: hair, tails, sash and flame swing. `more` adds things of a scene,
// `hold`, `free` and `loose` say how those move (docs/stage.md).
fn puppet_of(m, more, hold, free, loose, materials) {
    let lock = |name, points, stiff| #{ name: name, from: "head", path: points.map(|p| m.head + vec3(p[0], p[1], p[2])), stiff: stiff, drag: 5, hang: 0.25, wind: 0.8 };
    let hair = [lock.call("lock_l", [[0.080, 0.045, 0.015], [0.108, -0.020, 0.015], [0.120, -0.085, 0.015], [0.118, -0.150, 0.015]], 150), lock.call("lock_r", [[-0.080, 0.045, 0.015], [-0.108, -0.020, 0.015], [-0.120, -0.085, 0.015], [-0.118, -0.150, 0.015]], 150),
        lock.call("lock_b", [[0, 0.050, -0.085], [0, -0.020, -0.120], [0, -0.085, -0.125], [0, -0.150, -0.110]], 130), lock.call("fringe", [[0, 0.085, 0.075], [0, 0.040, 0.100], [0, -0.010, 0.105]], 420)];
    let tails = [["tail_l", 0], ["tail_r", 1]].map(|q| #{ name: q[0], from: "spine_03", path: m.tails[q[1]], stiff: 60, drag: 6.5, hang: 0.85, wind: 1.0 });
    m.body.puppet(m.list + more, #{ materials: materials, lift: [0, HEEL(), 0], hold: #{ staff: "hand_r", head: "head" } + hold, free: free,
        loose: #{ hair: hair, tails: tails, sash: [#{ name: "sash", from: "pelvis", path: m.sash, stiff: 80, drag: 6, hang: 0.9, wind: 0.6 }],
            fire: [#{ name: "fire", from: "hand_l", path: [0.0, 0.05, 0.10, 0.16, 0.22].map(|y| m.palm + vec3(0, y, 0)), stiff: 150, drag: 6, hang: 1.0, wind: 0.8 }] } + loose })
}

// ---------- Shared geometry helpers ----------

fn reversed(list) { let r = list; r.reverse(); r }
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
