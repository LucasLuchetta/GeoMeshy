// A small character for docs/character-from-reference.md. Every code block of that guide is in here.
// It shows one part made with each technique. It is not a library: measure your own drawing.
const TITLE = "Lesson: traveler";
const STYLE = "anime";
const VIEWS = ["front", "25,-8", "side", "back"];
export const MATERIALS = #{
    skin:   #{ color: 0xf2cdb4, roughness: 0.6 },
    face:   #{ color: 0xf2cdb4, painted: true },
    paint:  #{ color: 0xffffff, painted: true },
    hair:   #{ color: 0xffffff, roughness: 0.5 },
    cloth:  #{ color: 0x3f6f5c, roughness: 0.9 },
    knit:   #{ color: 0x3a3640, roughness: 0.95 },
    hide:   #{ color: 0x6b4630, roughness: 0.6 },
    brass:  #{ color: 0xc79a4b, metallic: 0.7, roughness: 0.35 },
};

// Here the reference is the first figure of our own picture, so the comparison comes out above 0.9 (the ink line is the rest).
const REFERENCE = #{ image: "../../docs/img/lesson.jpg", height: 1.66, levels: #{ knee: 0.48, crotch: 0.82, waist: 1.07, shoulders: 1.34 },
    views: [#{ view: "front", box: [30, 10, 350, 620], center: 190, floor: 605, top: 35 }] };

// ---------- Body ----------
const POSE = #{
    aim: #{ upperarm_l: [0.62, -0.78, 0], lowerarm_l: [0.55, -0.80, 0.22], upperarm_r: [-0.62, -0.78, 0], lowerarm_r: [-0.55, -0.80, 0.22],
        thigh_l: [0.03, -1, 0.02], thigh_r: [-0.03, -1, 0.02], calf_l: [0.02, -1, -0.04], calf_r: [-0.02, -1, -0.04] },
    hand_l: #{ fingers: [0.4, -0.9, 0.2], palm: [-0.9, -0.4, 0.1], curl: 0.25 },
    hand_r: #{ fingers: [-0.4, -0.9, 0.2], palm: [0.9, -0.4, 0.1], curl: 0.25 },
};
fn figure() {
    human(global::POSE + #{
        height: 1.66, ideal: 1.0, weight: -0.5, smooth: 150,
        levels: #{ knee: 0.48, crotch: 0.82, waist: 1.07, bust: 1.21, shoulders: 1.34, neck: 1.40 },
        //      height, width, depth, out, forward
        trunk: [[0.88, 0.320, 0.215, 0, -0.012], [1.07, 0.215, 0.160, 0, 0.008], [1.21, 0.255, 0.195, 0, 0.004], [1.32, 0.265, 0.150, 0, -0.004]],
        leg:   [[0.10, 0.056, 0.070], [0.33, 0.104, 0.112, 0.006, -0.016], [0.48, 0.092, 0.100, 0, 0.004], [0.70, 0.150, 0.158, 0.004, 0.016]],
    })
}
// Only the skin that shows, so nothing pokes through the clothes.
fn skin(o, h) {
    o.mesh(h.garment(|p, region| if region == "head" { 1.425 - p.y } else if region.starts_with("arm") || region.starts_with("hand") { 1.0 } else { p.y - 1.28 },
        #{ gap: 0, thickness: 0, smooth: 4 }), "skin");
}

// ---------- Head: local frame, origin at the middle of the skull ----------
// Rows read from the drawing: [height, half width, front, back].
const HEAD = [[-0.108, 0.006, 0.060, 0.045], [-0.095, 0.026, 0.069, 0.010], [-0.076, 0.045, 0.076, -0.020], [-0.050, 0.059, 0.080, -0.052], [-0.020, 0.066, 0.079, -0.080],
              [0.020, 0.072, 0.083, -0.100], [0.055, 0.075, 0.080, -0.100], [0.085, 0.064, 0.062, -0.088], [0.105, 0.040, 0.025, -0.055], [0.112, 0.006, -0.010, -0.022]];
const OUTLINE = [1, 2, 3].map(|c| catmull_rom(global::HEAD.map(|r| vec3(r[c], r[0], 0)), 6));
fn at_height(y, column) { let line = global::OUTLINE[column - 1]; interp(y, line.map(|p| p.y), line.map(|p| p.x)) }
// Depth of the face at x, y: flat in the middle, round at the sides, plus the nose.
fn face_z(x, y) {
    let front = at_height(y, 2); let side = front - 0.42 * (front - at_height(y, 3));
    let nose = 0.013 * exp(-((x / 0.006) ** 2.0)) * smoothstep(-0.010, -0.046, y) * smoothstep(-0.056, -0.047, y);
    side + (front - side) * fmax(0.0, 1.0 - fmin(abs(x) / at_height(y, 1), 1.0) ** 2.5) ** 0.42 + nose
}
fn head(open) {
    let o = object("head"); let rows = [];
    for y in linspace(-0.108, 0.112, 60) { let row = []; let w = at_height(y, 1); let back = at_height(y, 3); let side = at_height(y, 2) - 0.42 * (at_height(y, 2) - back);
        for i in 0..=72 { let t = i / 36.0 - 1.0; let a = PI() * (0.45 * t + 0.55 * t ** 3.0); let x = w * sin(a);
            row.push(vec3(x, y, if cos(a) > 0.0 { face_z(x, y) } else { side - (side - back) * abs(cos(a)) ** 0.9 })); }
        rows.push(row); }
    // Close the chin and the crown: the open ends of a grid show when the head tilts.
    for end in [0, 59] { let c = (rows[end][0] + rows[end][36]) / 2.0; let tip = rows[end].map(|p| lerp(c, p, 0.02)); if end == 0 { rows.insert(0, tip); } else { rows.push(tip); } }
    o.grid(rows, "face", #{ away: [0, 0.01, 0] });
    for s in [-1, 1] { eye(o, s, open); }
    // A mouth and brows are thin tubes on the face.
    o.tube(linspace(-1, 1, 13).map(|t| on_face(0.017 * t, -0.074 + 0.004 * t * t, 0.0005)), 0.0008, "paint", #{ color: [0.60, 0.28, 0.26] });
    o
}
fn on_face(x, y, out) { vec3(x, y, face_z(x, y) + out) }
// Layers from back to front: white, iris, pupil, glint, lashes. `open` 1 to 0 lowers the upper lid.
fn eye(o, s, open) {
    let low = |u| -0.030 + 0.011 * abs(u) ** 2.5; let high = |u| lerp(low.call(u) + 0.001, -0.008 - 0.012 * abs(u) ** 2.6, open);
    let at = |u, y, out| on_face(s * (0.037 + 0.018 * u), y, out); let us = linspace(-0.96, 0.96, 19);
    o.grid(linspace(0, 1, 7).map(|t| us.map(|u| at.call(u, lerp(low.call(u), high.call(u), t), 0.0006))), "paint", #{ along: [0, 0, 1], color: [1, 1, 1] });
    for q in [[0.54, 0.0105, 0.0012, [0.25, 0.42, 0.40]], [0.24, 0.0052, 0.0017, [0.07, 0.10, 0.12]]] {
        let rows = [0.0, 0.5, 1.0].map(|r| linspace(0, 360, 25).map(|d| { let u = q[0] * r * cos(radians(d)); at.call(u, clamp(-0.019 + q[1] * r * sin(radians(d)), low.call(u), high.call(u)), q[2]) }));
        o.grid(rows, "paint", #{ along: [0, 0, 1], color: q[3] }); }
    let lash = linspace(-1.02, 1.14, 17); o.sweep(lash.map(|u| at.call(u, high.call(clamp(u, -1.0, 1.0)) + 0.001, 0.0022)), lash.map(|u| [0.0008 + 0.0018 * smoothstep(-1.0, 0.7, u) * smoothstep(1.18, 0.9, u), 0.0007]), "paint", #{ color: [0.13, 0.08, 0.09] });
    let brow = linspace(0, 1, 9); o.sweep(brow.map(|t| on_face(s * lerp(0.018, 0.054, t), 0.004 + 0.012 * t - 0.007 * t * t, 0.0012)), brow.map(|t| [0.0017 * (1.0 - 0.7 * t), 0.0007]), "paint", #{ color: [0.25, 0.15, 0.12] });
}

// ---------- Hair ----------
// A point of the shell around the skull. turn: 0 front, 90 her left; k: 1 lies on it, more floats.
fn shell(turn, y, k) {
    let up = clamp((y - 0.02) / 0.106, 0.0, 1.0); let r = fmax(1.0 - up * up, 0.0) ** 0.5;
    vec3(sin(radians(turn)) * 0.086 * r * k, fmin(y, 0.126) + 0.10 * (k - 1.0) * up, -0.008 + cos(radians(turn)) * 0.106 * r * k)
}
// One lock: [turn, height] from root to tip, half width in the middle, layer.
fn lock(o, points, wide, k, tone) {
    let path = catmull_rom(points.map(|p| shell(p[0], p[1], k)), 7); let end = path.len() - 1; let ts = linspace(0, 1, end + 1);
    let sizes = ts.map(|t| [wide * (0.45 + 0.55 * smoothstep(0.0, 0.35, t)) * (1.0 - t ** 3.0) + 0.0004, 0.0065 * (1.0 - t * t) + 0.0004]);
    let mid = path[(end * 0.6).to_int()];
    o.sweep(path, sizes, "hair", #{ front: normalize(vec3(mid.x, 0, mid.z)), segs: 12, colors: ts.map(|t| shade([0.30, 0.17, 0.12], tone * (0.85 + 0.25 * t))) });
}
fn hair() {
    let o = object("hair"); let rows = [];
    // A cap first, so no scalp shows between locks.
    for t in linspace(0, 1, 14) { rows.push(linspace(0, 360, 49).map(|a| shell(a, lerp(0.126, interp(abs(a - 180.0), [0, 80, 110, 180], [-0.085, -0.060, 0.045, 0.060]), t), 0.98))); }
    o.grid(rows, "hair", #{ away: [0, 0.02, 0], color: [0.24, 0.13, 0.10] });
    // Back and sides, long ones first.
    for q in [[180, 0], [150, 6], [210, -6], [122, 8], [238, -8], [98, 4], [262, -4], [165, -5], [195, 5], [136, 0], [224, 0]] {
        lock(o, [[q[0], 0.122], [q[0], 0.06], [q[0], -0.03], [q[0] + q[1], -0.112]], 0.026, 1.03 + 0.02 * (q[0] % 2), 1.0); }
    // Fringe, parted on her left.
    for q in [[20, 62, 72, -0.040], [15, 40, 50, 0.006], [5, 8, 4, 0.004], [0, -16, -24, -0.002], [-5, -38, -48, -0.004], [-10, -62, -72, -0.045]] {
        lock(o, [[q[0], 0.122], [q[1], 0.080], [q[2], q[3]]], 0.021, 1.07, 1.12); }
    o
}

// ---------- Clothes ----------
fn curve(points) { catmull_rom(points.map(|p| vec3(p[0], p[1], 0)), 5).map(|q| [q.x, q.y]) }
// Two flat pieces in meters, cut like a real tunic: half a body wide, plus room to move.
fn tunic(h) {
    let t = sewing(h);
    for q in [["front", 1.300, 0.175, 0.270, 0.735], ["back", 1.355, -0.125, 0.300, 0.700]] {
        let z = q[2]; let w = q[3]; let low = q[4];
        t.piece(q[0], [
            ["hem", curve([[-w, 0.735], [-w * 0.5, lerp(0.735, low, 0.75)], [0, low], [w * 0.5, lerp(0.735, low, 0.75)], [w, 0.735]])],
            ["side_l", curve([[w, 0.735], [0.232, 0.900], [0.172, 1.060], [0.190, 1.205]])],
            ["arm_l", curve([[0.190, 1.205], [0.146, 1.250], [0.138, 1.330]])],
            ["shoulder_l", [[0.138, 1.330], [0.068, 1.368]]],
            ["neck", curve([[0.068, 1.368], [0, q[1]], [-0.068, 1.368]])],
            ["shoulder_r", [[-0.068, 1.368], [-0.138, 1.330]]],
            ["arm_r", curve([[-0.138, 1.330], [-0.146, 1.250], [-0.190, 1.205]])],
            ["side_r", curve([[-0.190, 1.205], [-0.172, 1.060], [-0.232, 0.900], [-w, 0.735]])],
        ], #{ place: |x, y| vec3(x, y + 0.02, z) });
    }
    for e in ["side_l", "side_r", "shoulder_l", "shoulder_r"] { t.sew("front." + e, "back." + e); }
    t.drape(#{ res: 0.013, gap: 0.006, bend: 0.35, friction: 0.2, sew: 60, settle: 120 })
}
// What the tunic hides is left out: layers that are not there cannot poke through.
fn undersuit(h) {
    h.garment(|p, region| if region.starts_with("hand") || region == "head" { -1.0 } else if region.starts_with("foot") { p.y - 0.06 } else if region.starts_with("arm") { 1.0 } else if region == "torso" { fmax(abs(p.x) - 0.115, 0.85 - p.y) } else { 1.0 },
        #{ gap: 0.003, thickness: 0.002, smooth: 6 })
}
// A belt lies on the finished cloth, and it is tight: it crosses the hollow of the back.
// A point that sticks out wins several directions in a row: keep it once.
fn tight(points) { let out = [];
    for a in linspace(0, 354, 60) { let d = vec3(sin(radians(a)), 0, cos(radians(a))); let best = points[0]; for p in points { if dot(p, d) > dot(best, d) { best = p; } }
        if out.is_empty() || length(best - out[-1]) > 0.002 { out.push(best); } }
    out }
fn belt(o, h, worn) {
    let points = []; for piece in ["front", "back"] { points += linspace(-0.17, 0.17, 25).map(|x| worn.at(piece, x, 1.03, 0.002).point); }
    let line = smooth_path(tight(points), 2);
    o.strap(line, line.map(|p| normalize(vec3(p.x, 0, p.z - 0.05))), 0.042, 0.006, "hide", #{ gap: 0.008, closed: true });
    // A buckle is a frame around a hole, turned to face out.
    let spot = worn.at("front", 0, 1.03, 0.014);
    let b = object("buckle"); b.box([0, 0, 0], [0.056, 0.054, 0.007], "brass", #{ bevel: 0.002 }); b.box([0, 0, 0.003], [0.034, 0.032, 0.007], "hide", #{ bevel: 0.001 });
    o.add(b, #{ at: spot.point, rot: facing([0, 1, 0], spot.normal) });
}
// ---------- Shoes ----------
// Sections from the heel to the toe: [z, half width, sole, top], read from the side and top views.
const SHOE = [[-0.066, 0.020, 0.012, 0.075], [-0.045, 0.034, 0.008, 0.115], [0.000, 0.036, 0.008, 0.118], [0.045, 0.040, 0.008, 0.088], [0.090, 0.046, 0.006, 0.062], [0.130, 0.040, 0.008, 0.052], [0.158, 0.018, 0.014, 0.036]];
fn shoe(o, h, side) {
    let part = object("shoe");
    let rows = catmull_rom(global::SHOE.map(|r| vec3(r[1], r[2], r[3])), 4); let zs = catmull_rom(global::SHOE.map(|r| vec3(r[0], 0, 0)), 4); let rings = [];
    for k in 0..rows.len() { let r = rows[k]; let mid = (r.y + r.z) / 2.0; let tall = (r.z - r.y) / 2.0;
        // Boxy below, round above.
        rings.push(linspace(0, 345, 24).map(|d| { let c = cos(radians(d)); let e = sin(radians(d)); let p = if e < 0.0 { 0.45 } else { 0.85 };
            vec3(r.x * sign(c) * abs(c) ** p, mid + tall * sign(e) * abs(e) ** p, zs[k].x) })); }
    part.rings(rings, "hide");
    let a = h.joint("foot_" + side); o.add(part, #{ at: [a.x, 0, a.z], rot: [0, if side == "l" { 8 } else { -8 }, 0] });
}

// ---------- Together ----------
fn person() {
    let h = figure(); let body = object("body"); let clothes = object("clothes");
    skin(body, h);
    clothes.mesh(undersuit(h), "knit");
    let worn = tunic(h); clothes.cloth(worn, [], "cloth", #{ thickness: 0.004, refine: 1 });
    belt(clothes, h, worn);
    for side in ["l", "r"] {
        shoe(clothes, h, side);
        let shaft = h.garment(|p, region| if region == "leg_" + side || region == "foot_" + side { fmin(0.30 - p.y, p.y - 0.075) } else { -1.0 }, #{ gap: |p, region| 0.007 + 0.008 * smoothstep(0.22, 0.30, p.y), thickness: 0.004, smooth: 10 });
        clothes.mesh(shaft, "hide");
    }
    let at = h.joint("head"); at = vec3(at.x, 1.418 + 0.108, at.z + 0.004);
    // The neck runs from a section of the body up into the skull: one shape, no gap.
    let low = h.section([0, 1.40, at.z - 0.02], [0, 1, 0], 40).points;
    low.push(low[0]);
    body.grid(linspace(0, 1, 9).map(|t| linspace(0, 40, 41).map(|i| { let p = low[i.to_int()]; let a = radians(9.0 * i);
        lerp(vec3(p.x, lerp(1.40, at.y - 0.03, t), p.z), vec3(at.x + 0.038 * sin(a), lerp(1.40, at.y - 0.03, t), at.z - 0.026 + 0.044 * cos(a)), smoothstep(0.0, 0.75, t)) })), "skin", #{ away: [at.x, 1.43, at.z - 0.02] });
    body.finish(#{ ao: 0.25, ao_distance: 0.03 }); clothes.finish(#{ ao: 0.35, ao_distance: 0.06 });
    let face = head(1.0); let locks = hair(); face.finish(#{}); locks.finish(#{ ao: 0.25, ao_distance: 0.03 }); face.place(at); locks.place(at);
    #{ human: h, head: at, objects: [body, clothes, face, locks] }
}
fn build() { person().objects }

// ---------- Movement ----------
fn build_skin() {
    let p = person();
    // The same head with the lids down: the points moved, none came or went.
    let shut = head(0.0); shut.finish(#{}); shut.place(p.head);
    let chain = |name, turn, stiff| #{ name: name, from: "head", path: [0.08, 0.02, -0.05, -0.11].map(|y| p.head + shell(turn, y, 1.03)), stiff: stiff, drag: 6, hang: 0.2 };
    p.human.puppet(p.objects, #{ materials: global::MATERIALS, hold: #{ head: "head" }, shapes: #{ blink: [shut] },
        loose: #{ hair: [chain.call("back", 180, 130), chain.call("left", 95, 160), chain.call("right", 265, 160), chain.call("fringe", 0, 420)] } })
}
// Closes in 0.08 s, opens in 0.16 s.
fn blink(t, at) { fmin(smoothstep(at, at + 0.08, t), smoothstep(at + 0.26, at + 0.10, t)) }
fn build_animations(skin) {
    [skin.perform("idle", 4.0, 24, |t| {
        let breath = sin(t * PI() / 2.0); let look = smoothstep(1.2, 1.7, t) * smoothstep(3.6, 3.0, t);
        #{ move: #{ pelvis: [0.022, -0.004 + 0.002 * breath, 0] },
           // Hips and shoulders tilt against each other; the head turns late.
           turn: #{ pelvis: [0, 0, -3], spine_02: [1.2 * breath, 4 * look, 5], neck_01: [0, 8 * look, -1], head: [-2, 16 * look, -2] },
           face: #{ blink: fmax(blink(t, 1.15), blink(t, 3.1)) } }
    })]
}
