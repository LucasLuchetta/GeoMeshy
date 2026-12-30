// Young adult in a loose knit sweater and rolled jeans, from a three-view drawing (front, about 25 degrees, back).
//
// Seen: calm, relaxed, standing square with the feet turned out. Three shapes to remember: the round mop of hair with
// a low ponytail, the big soft sweater that puffs over its ribs, the slim jeans with pale rolled hems.
// Layers: skin, jeans and belt, sweater, pendant. Not symmetric: fringe parted over the left eye, bracelet on the left wrist.
const TITLE = "Sweater and jeans";
const STYLE = "anime";
const VIEWS = ["front", "25,-4", "side", "back"];
const EXPECT = #{ height: [1.6, 1.72] };
export const MATERIALS = #{
    skin:    #{ color: 0xfcdfc6, roughness: 0.6 },
    face:    #{ color: 0xfcdfc6, roughness: 0.6, painted: true },
    hair:    #{ color: 0xffffff, roughness: 0.6 },
    white:   #{ color: 0xfdfaf6, roughness: 0.4, painted: true },
    ink:     #{ color: 0xffffff, roughness: 0.7, painted: true },
    glint:   #{ color: 0xffffff, painted: true },
    knit:    #{ color: 0xe6d9c4, roughness: 0.95 },
    rib:     #{ color: 0xffffff, roughness: 0.95 },
    denim:   #{ color: 0x485a6b, roughness: 0.9 },
    stitch:  #{ color: 0xffffff, roughness: 0.9 },
    turnup:  #{ color: 0x808c99, roughness: 0.9 },
    hide:    #{ color: 0x6e4433, roughness: 0.6 },
    band:    #{ color: 0x63382c, roughness: 0.6 },
    brass:   #{ color: 0xb9a682, metallic: 0.5, roughness: 0.4 },
    silver:  #{ color: 0xa9a79f, metallic: 0.4, roughness: 0.4 },
    canvas:  #{ color: 0xdcdad7, roughness: 0.8 },
    rubber:  #{ color: 0xd2d2d5, roughness: 0.7 },
};
// 646 pixels from the middle of the soles to the crown: 1 pixel is 2.55 mm.
const REFERENCE = #{ image: "reference.jpg", height: 1.65,
    views: [#{ view: "front", box: [140, 58, 385, 728], center: 258, floor: 716, top: 70 },
            #{ view: "25,0", box: [558, 58, 782, 728], center: 678, floor: 716, top: 70 },
            #{ view: "back", box: [980, 58, 1215, 728], center: 1096, floor: 716, top: 70 }],
    levels: #{ knee: 0.465, crotch: 0.765, hem: 0.89, shoulders: 1.28, chin: 1.376 },
    details: #{ face: #{ at: [258, 130], size: 130 }, fringe: #{ at: [668, 130], size: 140, view: "25,0" }, nape: #{ at: [1096, 150], size: 190, view: "back" },
        torso: #{ at: [258, 280], size: 240 }, hips: #{ at: [258, 380], size: 170 }, hand: #{ at: [358, 405], size: 90 }, feet: #{ at: [258, 680], size: 190 } } };


// ---------- Body ----------
fn figure() {
    human(#{
        height: 1.65, ideal: 0.8, smooth: 150, shoulders: -1.2, hands: -0.1, bust: -1.0,
        aim: #{ upperarm_l: [0.34, -0.94, -0.02], lowerarm_l: [0.28, -0.965, 0.10], upperarm_r: [-0.34, -0.94, -0.02], lowerarm_r: [-0.28, -0.965, 0.10],
            thigh_l: [0.078, -1, 0.02], thigh_r: [-0.078, -1, 0.02], calf_l: [0.056, -1, -0.04], calf_r: [-0.056, -1, -0.04] },
        hand_l: #{ fingers: [0.22, -0.97, 0.08], palm: [-0.90, 0, -0.44], curl: 0.34, spread: 0.3 },
        hand_r: #{ fingers: [-0.22, -0.97, 0.08], palm: [0.90, 0, -0.44], curl: 0.34, spread: 0.3 },
        levels: #{ knee: 0.465, crotch: 0.785, waist: 1.01, bust: 1.165, shoulders: 1.270, neck: 1.345 },
        //      height, width, depth, out, forward. The jeans add about 8 mm on each side.
        trunk: [[0.79, 0.322, 0.215, 0, -0.012], [0.86, 0.308, 0.212, 0, -0.012], [0.91, 0.288, 0.195, 0, -0.006], [1.01, 0.225, 0.160, 0, 0.008], [1.165, 0.255, 0.172, 0, 0.0], [1.25, 0.250, 0.146, 0, -0.004]],
        leg:   [[0.10, 0.062, 0.074], [0.17, 0.070, 0.080, -0.003, -0.008], [0.27, 0.086, 0.096, -0.003, -0.014], [0.36, 0.099, 0.108, 0, -0.016], [0.465, 0.094, 0.104, 0, 0.002], [0.56, 0.110, 0.122, 0.002, 0.012], [0.66, 0.136, 0.148, 0.003, 0.014], [0.74, 0.144, 0.166, 0.008, 0.008]],
    })
}
fn side(s) { if s > 0 { "l" } else { "r" } }
fn reversed(list) { let r = list; r.reverse(); r }
fn curve(points, k) { catmull_rom(points.map(|p| vec3(p[0], p[1], 0)), k).map(|q| [q.x, q.y]) }
// Only the skin that shows: throat, forearms, hands, ankles. What is covered cannot poke through.
fn skin(o, h) {
    let elbow = h.rest_joint("lowerarm_l"); let wrist = h.rest_joint("hand_l"); let d = normalize(wrist - elbow);
    let low = 0.60;
    o.mesh(h.garment(|p, region| {
        if region.starts_with("hand") { 1.0 }
        else if region.starts_with("arm") { dot(vec3(abs(p.x), p.y, p.z) - elbow, d) - 0.085 }
        else { -1.0 } }, #{ gap: 0, thickness: 0, smooth: 4 }), "skin");
    // The chest in the opening of the sweater: the flat paint of the face, like the neck.
    o.mesh(h.garment(|p, region| if region.starts_with("arm") || region.starts_with("hand") || region.starts_with("leg") || region.starts_with("foot") { -1.0 }
        else { fmin(p.y - 1.22, 1.3425 - p.y) }, #{ gap: 0, thickness: 0, smooth: 0 }), "face");
}
// Ankle: from the calf under the turn-up straight down into the shoe, so it never crosses the tongue.
fn ankle(o, h, s) {
    let a = h.joint("foot_" + side(s)); let ring = h.section(h.rest_joint("foot_" + side(s)) + vec3(0, 0.180 - a.y, 0), [0, 1, 0], 32).points; let rows = [];
    for t in linspace(0, 1, 10) { let k = smoothstep(0.0, 0.8, t); let row = [];
        for i in 0..32 { let p = ring[i]; let b = radians(360.0 * i / 32.0); row.push(lerp(vec3(p.x, lerp(p.y, 0.070, t), p.z), vec3(a.x + sin(b) * 0.0260, lerp(p.y, 0.070, t), a.z - 0.008 + cos(b) * 0.031), k)); }
        rows.push(row); }
    o.rings(rows, "skin");
}
// Neck: a column. Its half width was read on the skin alone; the brown on both sides of it in the front view is the ponytail behind.
// It opens toward the shoulders only in the last two centimeters. [height, half width]
const NECK = [[1.341, 0.0560], [1.345, 0.0490], [1.350, 0.0425], [1.356, 0.0375], [1.363, 0.0350], [1.375, 0.0340], [1.400, 0.0335], [1.480, 0.0335]];
fn neck(o, h, at) {
    let ring = h.section([0, 1.341, at.z - 0.02], [0, 1, 0], 64).points; let rows = []; let tones = []; let ys = global::NECK.map(|q| q[0]); let ws = global::NECK.map(|q| q[1]);
    // One row tucked inside the body, so the joint cannot open.
    rows.push(linspace(0, 64, 65).map(|v| { let q = v.to_int(); let p = ring[q % 64]; vec3(p.x * 0.97, 1.322, lerp(at.z - 0.028, p.z, 0.97)) })); for q in 0..=64 { tones.push([1, 1, 1]); }
    for i in 0..=60 { let y = lerp(1.341, 1.474, (i / 60.0) ** 1.5); let w = interp(y, ys, ws); let k = smoothstep(1.341, 1.362, y) ** 0.6; let row = [];
        for q in 0..=64 { let a = 2.0 * PI() * q / 64.0; let p = ring[q % 64];
            row.push(lerp(vec3(p.x, y, p.z), vec3(at.x + sin(a) * w, y, at.z - 0.028 + cos(a) * 0.044), k));
            // The drawn shadow of the head: lowest in the middle of the throat.
            let edge = 1.346 + 0.016 * sin(a) ** 2.0; tones.push(mix([1, 1, 1], [0.87, 0.74, 0.71], smoothstep(edge - 0.0015, edge + 0.0015, y) * lerp(0.55, 1.0, smoothstep(-0.2, 0.3, cos(a))))); }
        rows.push(row); }
    o.grid(rows, "face", #{ away: [at.x, 1.30, at.z - 0.025], colors: tones });
}

// ---------- Jeans: a front and a back per leg, sewn ----------
fn jean_lines(h) { let crotch = h.rest_cast([0, 0.4, 0.012], [0, 1, 0]).y; #{ waist: 0.935, crotch: crotch, fork: crotch - 0.012, low: 0.165, split: 0.24 } }
fn jeans(h) {
    let t = sewing(h); let g = jean_lines(h);
    for s in [-1, 1] {
        let k = if s > 0 { "_l" } else { "_r" };
        for q in [["front", 1], ["back", -1]] {
            let leg = |u, y| { let b = if q[1] > 0 { lerp(-90, 90, u) } else { lerp(270, 90, u) }; let p = h.rest_leg(side(s), b, y); vec3(s * fmax(s * p.x, 0.003), p.y, p.z) };
            let f = |u, v| {
                if v > g.split { return leg.call(u, lerp(g.fork, g.low, (v - g.split) / (1.0 - g.split))); }
                let y = lerp(g.waist, g.fork, v / g.split); let a = if q[1] > 0 { u * 90.0 } else { 180.0 - u * 90.0 };
                let p = h.rest_trunk(s * a, fmax(y, g.crotch + 0.016)); let w = smoothstep(g.crotch + 0.045, g.fork, y);
                lerp(vec3(p.x, y, p.z), leg.call(u, g.fork), w) };
            t.panel(q[0] + k, f, #{ grid: [13, 41], ease: [1.01, 1.0], room: 0.005, lift: 0.015, taut: 6 });
            t.pin(q[0] + k + ".top", #{}); t.pin(q[0] + k + ".bottom", #{});
        }
        t.sew("front" + k + ".right", "back" + k + ".right");
        t.sew("front" + k + ".left", [g.split, 1], "back" + k + ".left", [g.split, 1]);
    }
    for q in ["front", "back"] { t.sew(q + "_l.left", [0, g.split], q + "_r.left", [0, g.split]); }
    t.drape(#{ res: 0.013, sew: 50, settle: 90, bend: 0.9, gap: 0.005, friction: 0.4 })
}
// Point of the finished jeans: angle around the leg or trunk (0 front, 90 outside, 180 back) and height.
fn on_jeans(w, g, s, a, y, lift) {
    let v = if y > g.fork { (g.waist - y) / (g.waist - g.fork) * g.split } else { g.split + (g.fork - y) / (g.fork - g.low) * (1.0 - g.split) };
    let k = if s > 0 { "_l" } else { "_r" };
    // Above the fork a panel spans 0..90, below it -90..90.
    if y > g.fork { return if a <= 90 { w.at("front" + k, clamp(a / 90.0, 0.0, 1.0), v, lift) } else { w.at("back" + k, clamp((180 - a) / 90.0, 0.0, 1.0), v, lift) }; }
    if a <= 90 { w.at("front" + k, (a + 90) / 180.0, v, lift) } else { w.at("back" + k, (270 - a) / 180.0, v, lift) }
}
fn wear_jeans(o, w, g) {
    // Folds and fade are drawn on the pattern: whiskers at the crotch, creases at the knee, darker toward the side seam.
    let paint = |piece, u, v, band| {
        let y = if v < g.split { lerp(g.waist, g.fork, v / g.split) } else { lerp(g.fork, g.low, (v - g.split) / (1.0 - g.split)) };
        let out = if v < g.split { u } else { fmax(2.0 * u - 1.0, 0.0) }; let into = if v < g.split { 0.0 } else { fmax(1.0 - 2.0 * u, 0.0) }; let front = piece.starts_with("front");
        let k = 1.0 - 0.16 * smoothstep(0.70, 0.98, out) - 0.10 * smoothstep(0.6, 1.0, into);
        let stroke = |at, thick| exp(-(((y - at) / thick) ** 2.0));
        if front { k += 0.10 * exp(-((out / 0.45) ** 2.0)) * smoothstep(0.50, 0.62, y) * smoothstep(0.84, 0.74, y);
            k -= 0.13 * stroke.call(0.800 + 0.050 * out, 0.010) * smoothstep(0.75, 0.2, out) + 0.12 * stroke.call(0.762 - 0.045 * out, 0.011) * smoothstep(0.6, 0.2, out);
            k -= 0.13 * stroke.call(0.440 + 0.030 * (2.0 * u - 1.0) ** 2.0, 0.012); }
        else { k -= 0.13 * stroke.call(0.455 + 0.014 * sin(u * 9.0), 0.012) + 0.12 * stroke.call(0.765 - 0.04 * out, 0.012) * smoothstep(0.8, 0.2, out); }
        shade([1, 1, 1], k) };
    o.cloth(w, [], "denim", #{ thickness: 0.003, refine: 1, color: paint });
    let light = [0.52, 0.60, 0.68]; let dark = [0.20, 0.26, 0.33];
    for s in [-1, 1] {
        let line = |q, r, color, lift| o.tube(resample_curve(catmull_rom(q.map(|p| vec3(p[0], p[1] * 100.0, 0)), 5), 30).map(|p| on_jeans(w, g, s, p.x, p.y / 100.0, lift).point), r, "stitch", #{ segs: 5, color: color });
        // Front pocket: a scoop from the belt to the side seam, with its double stitch.
        line.call([[36, 0.905], [42, 0.880], [58, 0.866], [88, 0.862]], 0.0012, dark, 0.0035);
        line.call([[33, 0.905], [39, 0.875], [57, 0.859], [88, 0.855]], 0.0008, light, 0.0035);
        // Back pocket and yoke.
        for q in [[0.0010, 0], [0.0007, 3]] { line.call([[158 - q[1], 0.868 - q[1] * 0.0015], [122 + q[1], 0.872 - q[1] * 0.0015]], q[0], light, 0.0035); }
        for r in [[158, 0.868, 154, 0.806], [154, 0.806, 140, 0.792], [140, 0.792, 124, 0.808], [124, 0.808, 122, 0.872]] { o.tube(linspace(0, 1, 8).map(|t| on_jeans(w, g, s, lerp(r[0], r[2], t), lerp(r[1], r[3], t), 0.0035).point), 0.0010, "stitch", #{ segs: 5, color: light }); }
        line.call([[178, 0.878], [140, 0.892], [95, 0.898]], 0.0008, dark, 0.0035);
        // Belt loops.
        for a in [30] { let p = linspace(0.932, 0.886, 6).map(|y| on_jeans(w, g, s, a, y, 0.010)); o.strap(p.map(|q| q.point), p.map(|q| q.normal), 0.010, 0.003, "denim", #{}); }
    }
    // Fly: the seam in the middle and the curved stitch on her left.
    o.tube(linspace(0.915, 0.772, 14).map(|y| on_jeans(w, g, 1, 0.5, y, 0.0030).point), 0.0012, "stitch", #{ segs: 5, color: dark });
    o.tube(catmull_rom([[17, 0.905], [17, 0.86], [16, 0.83], [10, 0.812], [2, 0.803]].map(|p| on_jeans(w, g, 1, p[0], p[1], 0.0035).point), 6), 0.0009, "stitch", #{ segs: 5, color: light });
    o.tube(linspace(0.915, 0.78, 12).map(|y| on_jeans(w, g, 1, 179.5, y, 0.0030).point), 0.0012, "stitch", #{ segs: 5, color: dark });
    // Turned-up hems: one closed profile around the end of each leg, paler because it is the inside of the denim.
    for s in [-1, 1] {
        let ring = linspace(0, 350, 36).map(|a| on_jeans(w, g, s, if a > 270 { a - 360 } else { a }, 0.200, 0.0).point);
        let c = vec3(0, 0, 0); for p in ring { c += p; } c = c / 36.0; let rows = [];
        for q in [[-0.004, 0.196], [0.004, 0.201], [0.009, 0.198], [0.0095, 0.178], [0.0085, 0.158], [0.004, 0.152], [-0.003, 0.155], [-0.004, 0.170]] {
            rows.push(ring.map(|p| { let d = vec3(p.x - c.x, 0, p.z - c.z); let n = normalize(d); let r = d + n * q[0]; vec3(c.x + 0.002 * s + r.x, q[1] - 0.05 * s * r.x + 0.002 * sin(p.x * 90.0), c.z + r.z) })); }
        o.rings(rows, "turnup", #{ cap: false });
    }
}

// ---------- Belt ----------
fn tight(points) { linspace(0, 354, 60).map(|a| { let d = vec3(sin(radians(a)), 0, cos(radians(a))); let best = points[0]; for p in points { if dot(p, d) > dot(best, d) { best = p; } } best }) }
fn belt(o, w, g) {
    let y = 0.909; let points = [];
    for s in [-1, 1] { for a in linspace(0, 180, 31) { points.push(on_jeans(w, g, s, a, y, 0.003).point); } }
    let line = smooth_path(tight(points.map(|p| vec3(p.x, y, p.z))), 2);
    o.strap(line, line.map(|p| normalize(vec3(p.x, 0, p.z + 0.006))), 0.031, 0.004, "hide", #{ gap: 0.002, closed: true });
    let front = line[0]; let b = object("buckle"); let z = 0.0085;
    // Frame with a hole: a round bar bent to a D, then the prong and the holes of the strap.
    b.tube([[-0.004, 0.019, 0], [-0.020, 0.019, 0], [-0.0235, 0.015, 0], [-0.0235, -0.015, 0], [-0.020, -0.019, 0], [0.018, -0.019, 0]], 0.0023, "brass", #{ segs: 8 });
    b.tube([[-0.004, 0.019, 0], [0.018, 0.019, 0]], 0.0023, "brass", #{ segs: 8 });
    b.tube([[-0.0235, 0.001, 0.001], [-0.002, 0.001, 0.003]], 0.0018, "brass", #{ segs: 8 });
    b.box([0.012, 0, -0.001], [0.046, 0.029, 0.005], "hide", #{ bevel: 0.0015, color: [1.12, 1.1, 1.08] });
    b.box([0.040, 0, 0.0], [0.007, 0.034, 0.006], "hide", #{ bevel: 0.0015, color: [0.8, 0.8, 0.8] });
    for x in [0.010, 0.053] { b.box([x, 0.002, 0.002], [0.003, 0.004, 0.003], "band", #{ color: [0.4, 0.4, 0.4] }); }
    o.add(b, #{ at: front + vec3(0, 0, z), rot: facing([0, 1, 0], [0, 0, 1]) });
    // What the sweater has to go around: the belt and the fullest part of the seat under it.
    for y in [0.905, 0.885, 0.865] { for s in [-1, 1] { for a in linspace(0, 180, 31) { points.push(on_jeans(w, g, s, a, y, 0.002).point); } } }
    tight(points)
}

// ---------- Sweater ----------
// The ribs are rings of our own; the knit is cloth pinned to them, longer than the distance, so it puffs over.
// Turn 0 is the front, 90 her left.
fn neck_ring(h, a, t) {
    // t 0 at the seam with the knit, 1 at the free edge.
    let b = abs(if a > 180 { a - 360 } else { a });
    let y = lerp(interp(b, [0, 25, 50, 90, 130, 180], [1.286, 1.291, 1.307, 1.329, 1.330, 1.325]), interp(b, [0, 25, 50, 90, 130, 180], [1.308, 1.312, 1.325, 1.342, 1.346, 1.345]), t);
    let d = vec3(sin(radians(a)), 0, cos(radians(a))); let c = vec3(0, y, -0.022);
    let want = lerp(interp(b, [0, 45, 90, 135, 180], [0.098, 0.098, 0.097, 0.074, 0.054]), interp(b, [0, 45, 90, 135, 180], [0.078, 0.078, 0.076, 0.056, 0.042]), t);
    let hit = 0.0; try { hit = length(h.posed_cast(c + d * 0.5, d * -1.0).point - c); } catch { }
    c + d * (if b < 60 || b > 130 { fmax(want, hit + 0.008) } else { want })
}
fn hem_ring(line, a, t) {
    // t 0 at the free edge, 1 at the seam. `line` is the belt: the rib goes around it.
    let b = abs(if a > 180 { a - 360 } else { a });
    let y = lerp(interp(b, [0, 20, 45, 90, 135, 180], [0.930, 0.918, 0.900, 0.886, 0.874, 0.868]), interp(b, [0, 20, 45, 90, 135, 180], [0.944, 0.944, 0.938, 0.926, 0.918, 0.914]), t);
    let d = vec3(sin(radians(a)), 0, cos(radians(a))); let r = 0.0;
    for p in line { r = fmax(r, dot(vec3(p.x, 0, p.z), d) - 0.0); }
    // Support distance to polar radius, near enough for a rounded outline.
    let q = 0.0; for p in line { let l = length(vec3(p.x, 0, p.z)); let c = dot(vec3(p.x, 0, p.z), d) / l; if c > 0.994 { q = fmax(q, l * c); } }
    r = if q > 0.0 { q } else { r }; r += interp(b, [0, 60, 90, 180], [0.011, 0.004, -0.004, 0.006]) + 0.003 * t;
    vec3(d.x * r, y, d.z * r)
}
// Middle and axes of the forearm where the cuff starts and ends: the flesh is not centered on the bone.
fn cuff_frame(h, s) {
    let k = side(s); let e = h.joint("lowerarm_" + k); let w = h.joint("hand_" + k); let re = h.rest_joint("lowerarm_" + k); let rw = h.rest_joint("hand_" + k); let ends = [];
    for y in [0.942, 0.984] { let ring = h.section(lerp(re, rw, (e.y - y) / (e.y - w.y)), rw - re, 36).points; let c = vec3(0, 0, 0); for p in ring { c += p; } ends.push(c / 36.0); }
    let along = normalize(w - e); let front = normalize(cross(vec3(s, 0, 0), along)) * s; if front.z < 0.0 { front = front * -1.0; }
    let out = normalize(cross(along, front)); if out.x * s < 0.0 { out = out * -1.0; }
    #{ low: ends[0], high: ends[1], front: front, out: out }
}
fn cuff_ring(q, a, t) { let r = lerp(0.0325, 0.0365, t); lerp(q.low, q.high, t) + q.front * (cos(radians(a)) * r) + q.out * (sin(radians(a)) * r) }
// Ribbed band between two rings, `count` ribs around. ring(a, t) gives points, `flip` when t runs up.
fn ribbed(o, ring, count, away) {
    let n = count * 8; let tilt = |a, t| { let p = ring.call(a, t); p };
    let rows = []; let tones = []; let c0 = vec3(0, 0, 0); for i in 0..12 { c0 += ring.call(i * 30.0, 0.5); } c0 = c0 / 12.0;
    for t in linspace(0, 1, 7) { let row = [];
        for i in 0..=n { let a = 360.0 * (i % n) / n; let p = ring.call(a, t); let q = i % 8; let g = [1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0][q];
            let o_ = if away == "up" { normalize(normalize(vec3(p.x - c0.x, 0, p.z - c0.z)) + vec3(0, 1, 0)) } else { normalize(p - c0 - vec3(0, (p.y - c0.y), 0)) };
            row.push(p + o_ * (0.004 * sin(PI() * t) - 0.0014 * g + if away == "up" { 0.007 } else { 0.004 }));
            tones.push(shade([0.895, 0.845, 0.765], 1.0 - 0.24 * g)); }
        rows.push(row); }
    o.sheet(rows, 0.005, "rib", #{ away: [c0.x, if away == "up" { c0.y - 0.10 } else { c0.y }, c0.z], colors: tones, lining: [0.80, 0.73, 0.66] });
}
fn sweater(h, hip, under) {
    let t = sewing(h); t.wear_over(under); let flip = |l| reversed(l.map(|p| [-p[0], p[1]]));
    // Half outlines at x > 0, from the drawing: half a girth wide, longer than the drawn length for the puff.
    let shoulder = curve([[0.100, 1.338], [0.145, 1.322], [0.188, 1.268]], 5);
    let arm = curve([[0.188, 1.268], [0.178, 1.195], [0.200, 1.120]], 5);
    let side_ = curve([[0.200, 1.120], [0.208, 1.040], [0.244, 0.960], [0.250, 0.872]], 5);
    for q in [["front", 0.150, 1.284, 0.884], ["back", -0.150, 1.322, 0.872]] {
        let nk = curve([[0.100, 1.338], [0.074, lerp(q[2], 1.338, 0.36)], [0.040, lerp(q[2], 1.338, 0.07)], [0, q[2]], [-0.040, lerp(q[2], 1.338, 0.07)], [-0.074, lerp(q[2], 1.338, 0.36)], [-0.100, 1.338]], 4);
        t.piece(q[0], [["neck", reversed(nk)], ["shoulder_l", shoulder], ["arm_l", arm], ["side_l", side_], ["hem", curve([[0.250, 0.872], [0.12, q[3]], [0, q[3]], [-0.12, q[3]], [-0.250, 0.872]], 4)],
            ["side_r", flip.call(side_)], ["arm_r", flip.call(arm)], ["shoulder_r", flip.call(shoulder)]], #{ place: |x, y| vec3(x, y + 0.01, q[1] * smoothstep(1.36, 1.24, y) + 0.02 * sign(q[1]) - 0.005) });
        t.pin(q[0] + ".neck", #{ path: linspace(-1, 1, 25).map(|u| if q[1] > 0 { neck_ring(h, (90.0 * u + 360.0) % 360.0, -0.12) } else { neck_ring(h, 180.0 - 90.0 * u, -0.12) }) });
        t.pin(q[0] + ".hem", #{ path: linspace(1, -1, 41).map(|u| if q[1] > 0 { hem_ring(hip, (90.0 * u + 360.0) % 360.0, 1.0) } else { hem_ring(hip, 180.0 - 90.0 * u, 1.0) }) });
        for e in ["shoulder", "side"] { if q[1] < 0 { for k in ["_l", "_r"] { t.sew("front." + e + k, "back." + e + k); } } }
    }
    // Sleeves: two halves each, laid along the arm, wide above the cuff.
    for s in [-1, 1] { let k = if s > 0 { "_l" } else { "_r" };
        let m = |l| l.map(|p| [p[0] * s, p[1]]); let frame = cuff_frame(h, s);
        let cap = curve([[0.206, 1.262], [0.170, 1.200], [0.124, 1.132]], 5);
        let inner = curve([[0.124, 1.132], [0.122, 1.060], [0.128, 1.000], [0.152, 0.940]], 5);
        let outer = curve([[0.282, 0.998], [0.304, 1.045], [0.286, 1.100], [0.240, 1.190], [0.206, 1.262]], 5);
        for q in [["fs", 0.085, "front"], ["bs", -0.085, "back"]] {
            t.piece(q[0] + k, [["cap", m.call(cap)], ["inner", m.call(inner)], ["cuff", m.call([[0.152, 0.940], [0.225, 0.965], [0.282, 0.998]])], ["outer", m.call(outer)]], #{ place: |x, y| vec3(x, y + 0.01, q[1] - 0.01) });
            t.sew(q[0] + k + ".cap", [0, 1], q[2] + ".arm" + k, if s > 0 { [0, 1] } else { [1, 0] });
            t.pin(q[0] + k + ".cuff", #{ path: linspace(-90, 90, 19).map(|a| cuff_ring(frame, if q[1] > 0 { a } else { 180 - a }, 1.0)) });
        }
        t.sew("fs" + k + ".outer", "bs" + k + ".outer"); t.sew("fs" + k + ".inner", "bs" + k + ".inner");
    }
    t
}
fn wear_sweater(o, w, h, hip) {
    // The soft shadows and creases of the drawing, on the pattern.
    let crease = |a, b, p, q, thick| { let d = vec3(q[0] - p[0], q[1] - p[1], 0); let t = clamp(((a - p[0]) * d.x + (b - p[1]) * d.y) / dot(d, d), 0.0, 1.0); exp(-((length(vec3(a - p[0] - d.x * t, b - p[1] - d.y * t, 0)) / (thick * (1.15 - abs(2.0 * t - 1.0)))) ** 2.0)) };
    let paint = |piece, a, b, band| { let k = 1.0; let x = abs(a);
        if piece == "front" { k -= 0.07 * smoothstep(1.150, 1.115, b + 0.010 * cos(a * 40.0)) * smoothstep(0.975, 1.02, b - 0.6 * x) * smoothstep(0.150, 0.120, x) + 0.10 * smoothstep(0.150, 0.205, x) * smoothstep(1.22, 1.12, b);
            k -= 0.05 * crease.call(a, b, [-0.010, 1.140], [0.038, 1.020], 0.014); }
        else if piece == "back" { k -= 0.06 * smoothstep(1.10, 1.02, b + 0.3 * x) + 0.10 * smoothstep(0.160, 0.205, x) + 0.10 * crease.call(x, b, [0.170, 1.220], [0.160, 1.120], 0.008); }
        else { k -= 0.12 * smoothstep(0.170, 0.130, x) + 0.09 * crease.call(x, b, [0.170, 1.040], [0.245, 1.010], 0.011) + 0.08 * smoothstep(0.995, 0.960, b); }
        mix([1, 1, 1], [0.80, 0.70, 0.64], (1.0 - k) * 2.0) };
    o.cloth(w, [], "knit", #{ thickness: 0.004, refine: 1, color: paint });
    for k in ["_l", "_r"] { for q in ["fs", "bs"] { o.tube(w.edge(q + k + ".cap", 0.003).points, 0.0010, "rib", #{ segs: 5, color: [0.72, 0.64, 0.57] }); } }
    ribbed(o, |a, t| neck_ring(h, a, lerp(-0.15, 1.0, t)), 28, "up");
    ribbed(o, |a, t| hem_ring(hip, a, t * 1.1), 56, "side");
    for s in [-1, 1] { let frame = cuff_frame(h, s); ribbed(o, |a, t| cuff_ring(frame, a, t * 1.1), 15, "side"); }
}

// ---------- Pendant and bracelets ----------
fn pendant(o, h, w) {
    // Depth of whatever is in front at x, y: points of the knit and of the collar near it, or the skin.
    let near = [];
    for v in linspace(1.28, 1.10, 40) { for x in linspace(-0.06, 0.06, 25) { near.push(w.at("front", x, v, 0.0045).point); } }
    for a in linspace(-50, 50, 41) { for t in linspace(0, 1, 6) { near.push(neck_ring(h, (a + 360.0) % 360.0, t) + vec3(0, 0.004, 0.011)); } }
    let on = |x, y| { let z = h.posed_cast([x, y, 0.5], [0, 0, -1]).point.z + 0.003; for p in near { if abs(p.x - x) < 0.006 && abs(p.y - y) < 0.006 { z = fmax(z, p.z); } } vec3(x, y, z) };
    for s in [-1, 1] { o.tube(smooth_path(linspace(0, 1, 22).map(|t| on.call(s * lerp(0.050, 0.0015, t) - 0.004 * sin(PI() * t) * s, lerp(1.352, 1.262, t))), 2), 0.0011, "silver", #{ segs: 5, color: [0.75, 0.70, 0.62] }); }
    let p = on.call(0, 1.250);
    o.box(p + vec3(0, 0.010, 0.003), [0.004, 0.005, 0.003], "silver", #{ bevel: 0.001 });
    let drop = object("drop"); drop.lathe([[0.0, -0.0035], [0.0058, -0.0025], [0.0072, 0.0], [0.0058, 0.0025], [0.0, 0.0035]], "silver", #{ segs: 24, rot: rot(90, 0, 0) });
    o.add(drop, #{ at: p + vec3(0, -0.003, 0.002), scale: [1.0, 1.45, 1.0] });
}
fn bracelets(o, h) {
    let e = h.rest_joint("lowerarm_l"); let w = h.rest_joint("hand_l"); let d = normalize(w - e);
    for q in [[0.018, 0.010, "band"], [0.030, 0.011, "band"], [0.024, 0.004, "hide"]] {
        let s = h.section(w - d * q[0], d + vec3(0, 0.06, 0), 40);
        o.strap(s.points, s.normals, q[1], 0.004, q[2], #{ gap: if q[2] == "hide" { 0.0005 } else { 0.0015 }, closed: true });
        if q[2] == "hide" { let best = 0; for i in 0..40 { if s.points[i].x > s.points[best].x { best = i; } }
            o.box(s.points[best] + s.normals[best] * 0.006, [0.012, 0.017, 0.005], "silver", #{ bevel: 0.002, rot: facing([0.2, -1, 0], s.normals[best]) }); }
    }
}

// ---------- Shoes: outside x, up, forward z from the ankle ----------
// [z, inner half width, outer half width, top].
const SHOE = [[-0.066, 0.0, 0.0, 0.040], [-0.062, 0.018, 0.018, 0.084], [-0.048, 0.031, 0.033, 0.094], [-0.020, 0.036, 0.039, 0.086], [0.015, 0.038, 0.042, 0.090], [0.045, 0.038, 0.043, 0.087], [0.080, 0.040, 0.047, 0.070], [0.115, 0.042, 0.048, 0.055], [0.145, 0.038, 0.042, 0.050], [0.166, 0.026, 0.026, 0.043], [0.176, 0.0, 0.0, 0.022]];
fn shoe_row(z) { let S = global::SHOE; let zs = S.map(|r| r[0]); [interp(z, zs, S.map(|r| r[1] * 0.92)), interp(z, zs, S.map(|r| r[2] * 0.90)), interp(z, zs, S.map(|r| r[3]))] }
// Upper at z, turn 0 inside .. 90 top .. 180 outside.
fn instep(s, z, a, lift) {
    let r = shoe_row(z); let c = cos(radians(a)); let e = sin(radians(a)); let half = if c > 0.0 { r[0] } else { r[1] };
    let box = smoothstep(0.075, 0.015, z);
    // Boxy around the ankle, where the opening is; round over the toes.
    vec3(-s * sign(c) * (half * abs(c) ** lerp(0.75, 0.45, box) + lift * abs(c)), 0.021 + (r[2] - 0.021) * e ** lerp(0.80, 0.40, box) + lift * e, z + if z < -0.05 { -lift } else { 0.0 })
}
fn shoe(o, h, s) {
    let part = object("shoe"); let zs = catmull_rom(global::SHOE.map(|r| vec3(r[0], 0, 0)), 4).map(|p| p.x);
    part.grid(zs.map(|z| resample_curve(linspace(0, 180, 61).map(|a| instep(s, z, a, 0.0)), 41)), "canvas", #{ away: [0, 0.03, 0.05] });
    // Sole: the outline of the foot, a little wider, at four heights.
    let rows = []; let n = zs.len();
    for q in [[0.000, -0.001], [0.004, 0.003], [0.019, 0.0035], [0.025, 0.002], [0.026, -0.004]] { let row = [];
        for i in 0..n { let z = zs[i]; row.push(vec3(s * (shoe_row(z)[1] + q[1]), q[0] + 0.006 * smoothstep(0.13, 0.176, z), z + q[1] * lerp(-1.0, 1.0, frac(i, n - 1)))); }
        for i in 0..n { let k = n - 1 - i; let z = zs[k]; row.push(vec3(-s * (shoe_row(z)[0] + q[1]), q[0] + 0.006 * smoothstep(0.13, 0.176, z), z + q[1] * lerp(-1.0, 1.0, frac(k, n - 1)))); }
        rows.push(row); }
    part.rings(rows, "rubber", #{});
    let ink = [0.62, 0.61, 0.62]; let seam = |pts| part.tube(pts, 0.0008, "stitch", #{ segs: 5, color: ink });
    // Toe cap, eyelet panels.
    seam.call(linspace(12, 168, 21).map(|a| instep(s, 0.128 - 0.022 * abs(cos(radians(a))) ** 1.5 * 1.6 - 0.004, a, 0.0004)));
    for a in [58, 122] { seam.call(linspace(0, 1, 14).map(|t| instep(s, lerp(0.112, 0.020, t), a + 6.0 * (t - 0.5) * sign(90 - a) * -1.0, 0.0006))); }
    // Padded opening and tongue.
    let rim = linspace(0, 360, 37).map(|a| { let c = cos(radians(a)); let x = sin(radians(a)); vec3(s * x * 0.0315, 0.087 + 0.007 * fmax(-c, 0.0) ** 2.0 + 0.008 * fmax(c, 0.0) ** 2.0, -0.010 + c * 0.040) });
    part.tube(rim, 0.0045, "canvas", #{ segs: 8 });
    part.sheet(linspace(0, 1, 9).map(|t| linspace(-1, 1, 11).map(|u| { let w = lerp(0.021, 0.027, t) * (1.0 - 0.25 * smoothstep(0.75, 1.0, t)); vec3(u * w, lerp(0.078, 0.126, t) - 0.010 * u * u - 0.004 * smoothstep(0.7, 1.0, t) * abs(u) ** 3.0, lerp(0.068, 0.036, t) - 0.012 * u * u) })), 0.005, "canvas", #{ away: [0, 0.05, -0.02] });
    // Laces: bars across the throat, then the bow.
    for i in 0..6 { let z = lerp(0.104, 0.034, i / 5.0); let tilt = if i % 2 == 0 { 0.004 } else { -0.004 };
        part.tube(linspace(56, 124, 9).map(|a| instep(s, z + tilt * (a - 90) / 34.0, a, 0.0045 + 0.002 * i / 5.0)), 0.0023, "canvas", #{ segs: 6 });
        if i < 5 { part.tube(linspace(60, 120, 9).map(|a| instep(s, z - 0.007 - tilt * 1.6 * (a - 90) / 30.0, a, 0.0035)), 0.0022, "canvas", #{ segs: 6, color: [0.93, 0.93, 0.93] }); } }
    let knot = instep(s, 0.040, 90, 0.018);
    for d in [-1, 1] {
        part.tube(catmull_rom([[0, 0, 0], [0.012, 0.007, 0.002], [0.026, 0.005, 0.000], [0.031, -0.006, 0.002], [0.022, -0.012, 0.008], [0.009, -0.006, 0.007], [0, 0, 0.002]].map(|p| knot + vec3(d * p[0], p[1], p[2])), 5), 0.0024, "canvas", #{ segs: 6 });
        part.tube(catmull_rom([[0, 0, 0.002], [0.010, -0.012, 0.012], [0.018, -0.026, 0.024]].map(|p| knot + vec3(d * p[0], p[1], p[2])), 5), 0.0022, "canvas", #{ segs: 6 });
    }
    part.box(knot + vec3(0, 0, 0.002), [0.008, 0.008, 0.007], "canvas", #{ bevel: 0.002 });
    let a = h.joint("foot_" + side(s)); o.add(part, #{ at: [a.x, 0, a.z], rot: [0, s * 20, 0] });
}

// ---------- Head: local frame, chin at -0.128, crown at 0.146 ----------
// Rows from the drawing: [height, half width, front, back].
const HEAD = [[-0.1280, 0.0025, 0.0690, 0.0580], [-0.1250, 0.0118, 0.0735, 0.0470], [-0.1180, 0.0240, 0.0775, 0.0270], [-0.1090, 0.0368, 0.0815, 0.0000], [-0.1000, 0.0470, 0.0860, -0.0240], [-0.0900, 0.0565, 0.0905, -0.0480], [-0.0780, 0.0655, 0.0945, -0.0680],
    [-0.0660, 0.0715, 0.0957, -0.0830], [-0.0500, 0.0762, 0.0950, -0.0970], [-0.0280, 0.0800, 0.0928, -0.1080], [0.0000, 0.0825, 0.0940, -0.1160], [0.0300, 0.0870, 0.0980, -0.1190], [0.0650, 0.0900, 0.0950, -0.1180], [0.1000, 0.0820, 0.0790, -0.1085], [0.1220, 0.0650, 0.0520, -0.0870], [0.1380, 0.0410, 0.0200, -0.0590], [0.1460, 0.0070, -0.0140, -0.0280]];
fn head_shape() {
    let a = catmull_rom(global::HEAD.map(|r| vec3(r[1], r[0], r[2])), 5); let b = catmull_rom(global::HEAD.map(|r| vec3(r[3], r[0], 0)), 5);
    #{ y: a.map(|p| p.y), w: a.map(|p| fmax(p.x, 0.002)), f: a.map(|p| p.z), b: b.map(|p| p.x) }
}
fn relief(x, y) {
    let r = abs(x); let n = if y > -0.056 { smoothstep(-0.014, -0.056, y) ** 1.5 } else { smoothstep(-0.066, -0.056, y) };
    0.0125 * n * exp(-((r / lerp(0.0042, 0.0070, n)) ** 2.0)) - 0.0024 * exp(-(((r - 0.045) / 0.021) ** 2.0) - (((y + 0.020) / 0.018) ** 2.0))
        + 0.0014 * exp(-((r / 0.014) ** 2.0) - (((y + 0.0865) / 0.008) ** 2.0))
}
fn middle(f, b) { fmax(fmin(0.014, f - 0.014), b + 0.42 * (f - b)) }
fn front_z(H, x, y) {
    let w = interp(y, H.y, H.w); let f = interp(y, H.y, H.f); let m = middle(f, interp(y, H.y, H.b));
    m + (f - m) * (fmax(0.0, 1.0 - (fmin(abs(x) / w, 1.0)) ** 2.5)) ** 0.42 + relief(x, y)
}
// Everything drawn on the face uses front_z, so nothing sinks in or floats. open: 1 to 0 closes the lids.
fn head(open) {
    let o = object("head"); let H = head_shape(); let rows = []; let tones = []; let n = 72;
    for k in 0..H.y.len() {
        let y = H.y[k]; let w = H.w[k]; let m = middle(H.f[k], H.b[k]); let row = [];
        for i in 0..=n {
            let t = i * 2.0 / n - 1.0; let a = PI() * (0.45 * t + 0.55 * t * t * t); let x = w * sin(a);
            let z = if cos(a) > 0.0 { front_z(H, x, y) } else { m - (m - fmin(H.b[k], m - 0.004)) * (abs(cos(a)) ** 0.9) };
            row.push(vec3(x, y, z)); let q = abs(x);
            let blush = 0.30 * exp(-(((q - 0.052) / 0.015) ** 2.0) - (((y + 0.056) / 0.010) ** 2.0));
            let dark = fmax(smoothstep(0.022, -0.030, z) * smoothstep(-0.050, -0.068, y), smoothstep(-0.123, -0.1275, y)); let under = 0.8 * smoothstep(0.004, 0.030, y);
            tones.push(mix(mix([1, 1, 1], [1.0, 0.83, 0.79], blush), [0.93, 0.83, 0.81], fmax(dark, under)));
        }
        rows.push(row);
    }
    o.grid(rows, "face", #{ away: [0, 0.01, 0], colors: tones });
    for s in [-1, 1] { eye(o, H, s, open); }
    let at = |x, y, k| vec3(x, y, front_z(H, x, y) + k);
    // Mouth: a calm line that lifts at the ends, faint in the middle. Nose: one short stroke.
    o.tube(linspace(-1, 1, 17).map(|t| at.call(t * 0.0200, -0.0862 + 0.0026 * abs(t) ** 2.0, 0.0005)), linspace(-1, 1, 17).map(|t| 0.0003 + 0.0007 * smoothstep(0.2, 0.7, abs(t)) * smoothstep(1.08, 0.8, abs(t))), "ink", #{ segs: 5, color: [0.63, 0.36, 0.28] });
    o.tube([at.call(-0.0016, -0.0600, 0.0004), at.call(0.0016, -0.0606, 0.0004)], 0.0007, "ink", #{ segs: 4, color: [0.72, 0.45, 0.38] });
    // Ears: a shell with a hollow.
    for s in [-1, 1] {
        let ear = object("ear");
        ear.lathe([[0.0, 0.0030], [0.62, 0.0034], [0.80, 0.0068], [0.95, 0.0062], [1.0, 0.0030], [0.90, -0.0020], [0.0, -0.0040]], "face", #{ segs: 32, rot: rot(90, 0, 0) });
        ear.lathe([[0.0, 0.0042], [0.45, 0.0042], [0.66, 0.0038], [0.60, 0.0020], [0.0, 0.0020]], "face", #{ segs: 24, rot: rot(90, 0, 0), color: [1.0, 0.94, 0.91] });
        // The lathe is one unit wide: scale makes the oval, the normal looks out and a little forward.
        o.add(ear, #{ at: [s * 0.0885, -0.036, -0.016], rot: facing([s * 0.10, 1, -0.20], [s * 0.86, 0, 0.50]), scale: [0.0165, 0.0270, 1.0] });
    }
    o
}
// Layers from back to front: white, iris, pupil, glints, lashes. The lids cut the iris. u: -1 nose, 1 temple.
fn eye(o, H, s, open) {
    let cx = 0.0500; let cy = -0.0225; let w = 0.0230;
    let raised = |u| cy + 0.0160 * (1.0 - abs(u + 0.05) ** 2.6 * if u < -0.05 { 1.10 } else { 0.98 }) - 0.0015 * u;
    let lower = |u| cy - 0.0165 * (1.0 - abs(u - 0.04) ** 2.8 * if u > 0.04 { 1.05 } else { 0.96 }) - 0.0005 * u;
    let upper = |u| lerp(lower.call(u) + 0.0010, raised.call(u), open);
    let at = |u, y, k| { let x = s * (cx + u * w); vec3(x, y, front_z(H, x, y) + k) };
    let us = linspace(-0.97, 0.97, 21); let ts = linspace(0, 1, 9); let tint = [];
    let rows = ts.map(|t| us.map(|u| { tint.push(mix([1, 1, 1], [0.80, 0.72, 0.70], smoothstep(0.60, 0.88, t))); at.call(u, lerp(fmin(lower.call(u), upper.call(u)), upper.call(u), t), 0.0006) }));
    o.grid(rows, "white", #{ along: [0, 0, 1], colors: tint });
    let disc = |mat, rx, ry, dx, dy, k, paint| {
        let v = []; let c = []; let f = []; let n = 36; let rings = [0.0, 0.2, 0.4, 0.55, 0.70, 0.82, 0.90, 1.0];
        for r in rings { for i in 0..n {
            let a = 2.0 * PI() * i / n; let u = clamp((dx + cos(a) * rx * r) / w, -0.95, 0.95); let y = clamp(cy + dy + sin(a) * ry * r, lower.call(u) + 0.0002, upper.call(u) - 0.0002);
            v.push(at.call(u, y, k)); c.push(paint.call(r, sin(a) * r)); } }
        for q in 0..rings.len() - 1 { for i in 0..n { let b = (i + 1) % n; f.push([q * n + i, q * n + n + i, q * n + n + b, q * n + b]); } }
        o.raw(v, f, mat, #{ colors: c, flip: s < 0 }); };
    let green = |r, y| if r > 0.91 { [0.30, 0.31, 0.18] } else { mix(mix([0.72, 0.78, 0.52], [0.43, 0.52, 0.27], smoothstep(-0.85, -0.10, y)), [0.24, 0.22, 0.16], smoothstep(-0.25, 0.45, y)) };
    disc.call("ink", 0.0139, 0.0176, -0.0050, -0.0005, 0.0012, green);
    disc.call("ink", 0.0050, 0.0066, -0.0050, 0.0005, 0.0017, |r, y| [0.20, 0.21, 0.12]);
    disc.call("glint", 0.0030, 0.0038, -0.0050 - s * 0.0058, 0.0070, 0.0023, |r, y| [1, 1, 1]);
    disc.call("ink", 0.0036, 0.0020, -0.0050 + s * 0.0028, -0.0108, 0.0021, |r, y| [0.86, 0.91, 0.68]);
    let line = |c, from, to, dy, radii, k, color| {
        let list = linspace(from, to, 21); o.sweep(list.map(|u| at.call(u, c.call(clamp(u, -1.0, 1.0)) + dy.call(u), k)), list.map(|u| [radii.call(u), 0.0008]), "ink", #{ segs: 6, color: color }); };
    line.call(upper, -1.02, 1.20, |u| 0.0014 - 0.016 * fmax(0.0, u - 0.97), |u| 0.0007 + 0.0031 * smoothstep(-1.0, 0.45, u) * smoothstep(1.22, 0.85, u), 0.0022, [0.25, 0.15, 0.10]);
    line.call(lower, -0.35, 0.95, |u| -0.0003, |u| 0.0003 + 0.0005 * smoothstep(0.1, 0.85, u), 0.0012, [0.50, 0.30, 0.22]);
    line.call(upper, -0.55, 0.98, |u| 0.0052, |u| 0.0004, 0.0004, [0.78, 0.55, 0.45]);
    let ts = linspace(0, 1, 13);
    o.sweep(ts.map(|t| { let x = s * lerp(0.0225, 0.0720, t); let y = 0.0155 + 0.0040 * sin(PI() * (0.15 + 0.75 * t)); vec3(x, y, front_z(H, x, y) + 0.0012) }), ts.map(|t| [0.0011 * smoothstep(-0.2, 0.25, t) * (1.0 - 0.6 * t) + 0.0002, 0.0008]), "ink", #{ segs: 6, color: [0.36, 0.23, 0.17] });
}

// ---------- Hair ----------
// Locks are traced in pixels on crops of the drawing (front 7 times larger from [200, 55], back 6 times from [1035, 55])
// and lifted onto a shell around the skull: an ellipsoid above its widest level, a tube below it.
const HAIR = [0.575, 0.435, 0.355];
fn SHELL() { #{ y: 0.000, z: -0.012, r: vec3(0.126, 0.149, 0.134) } }
fn shell_level(p) { let c = SHELL(); let q = vec3(p.x / c.r.x, fmax(p.y - c.y, 0.0) / c.r.y, (p.z - c.z) / c.r.z); fmax(length(q), 0.0001) }
fn to_shell(p, k) { let c = SHELL(); let f = k / shell_level(p); vec3(p.x * f, if p.y > c.y { c.y + (p.y - c.y) * f } else { p.y }, c.z + (p.z - c.z) * f) }
fn shell_out(p) { let c = SHELL(); normalize(vec3(p.x / c.r.x ** 2.0, fmax(p.y - c.y, 0.0) / c.r.y ** 2.0, (p.z - c.z) / c.r.z ** 2.0)) }
fn trace(view, px, py, k) {
    let c = SHELL(); let m = 1.65 / 646.0; let zoom = if view == "back" { 6.0 } else { 7.0 };
    let y = (661.0 - py / zoom) * m - 1.504; let x = if view == "back" { (366.0 - px) / 6.0 * m } else { (px - 411.0) / 7.0 * m };
    let v = fmax(y - c.y, 0.0) / c.r.y; let part = fmax(k * k - v * v - (x / c.r.x) ** 2.0, 0.0) ** 0.5;
    vec3(x, y, c.z + if view == "back" { -c.r.z * part } else { interp(y, [-0.070, -0.035, 0.0, 0.053], [0.109, 0.113, 0.122, 0.134]) * part })
}
// One lock: pixels (a third number sets the depth), half widths in pixels, layer, tone.
fn lock(o, view, s, pts, half, layer, tone) {
    let zoom = if view == "back" { 6.0 } else { 7.0 }; let m = 1.65 / 646.0 / zoom;
    let list = pts.map(|p| { let q = trace(view, p[0], p[1], layer); if p.len() == 3 { q.z = p[2]; } vec3(q.x * s, q.y, q.z) }); let widths = half.map(|w| vec3(w * m, 0, 0));
    if list[0].y > 0.110 { let c = SHELL(); list.insert(0, to_shell(vec3(list[0].x * 0.25, c.y + c.r.y, lerp(if view == "back" { 0.030 } else { -0.004 }, list[0].z, 0.35)), layer - 0.02)); widths.insert(0, widths[0] * 1.1); }
    strand(o, list, widths, if view == "back" { vec3(0, 0.2, -1) } else { vec3(0, 0.2, 1) }, tone, 0.16)
}
// Skin of a lock: wide and flat, it lies on the shell and turns to the viewer where it leaves the head.
fn strand(o, list, widths, eye, tone, full) {
    let path = catmull_rom(list, 15); let wide = catmull_rom(widths, 15); let n = 20; let rows = []; let colors = []; let end = path.len() - 1;
    for i in 0..=end {
        let c = path[i]; let along = normalize(path[fmin(i + 1, end).to_int()] - path[fmax(i - 1, 0).to_int()]); let level = shell_level(c); let skin = shell_out(c);
        let free = fmax(smoothstep(1.12, 1.30, level), 0.85 * smoothstep(0.72, 0.30, dot(skin, normalize(eye))) * smoothstep(0.02, -0.04, c.y)); let out = normalize(lerp(skin, eye, free)); let side = normalize(cross(along, out));
        let w = fmax(wide[i].x, 0.0002); let t = frac(i, end); let row = [];
        for k in 0..n {
            let a = 2.0 * PI() * k / n; let q = c + side * (w * cos(a)); let rise = sin(a) * if sin(a) > 0.0 { 0.0006 + full * w } else { 0.0004 + 0.4 * full * w };
            let p = lerp(to_shell(q, level + rise / 0.12), q + out * rise, free); row.push(p);
            let base = shade(global::HAIR, tone * (0.90 + 0.10 * smoothstep(0.0, 0.35, t)) * (1.0 - 0.30 * abs(cos(a)) ** 6.0));
            // Painted shine: short strokes at one height.
            if tone > 0.97 && p.y > 0.05 { let up = fmax(sin(a), 0.0); let teeth = 0.5 + 0.5 * sin(k * 2.2 + p.x * 700.0); base = mix(base, [0.80, 0.66, 0.57], 0.62 * up * exp(-(((p.y - 0.082 - 0.006 * teeth) / 0.0055) ** 2.0)) * smoothstep(0.25, 0.7, teeth)); }
            colors.push(base);
        }
        rows.push(row);
    }
    o.rings(rows, "hair", #{ colors: colors });
}
fn hair() {
    let o = object("hair"); let H = head_shape(); let rows = [];
    // Two smooth layers first, so no gap ever shows skin: the volume of the hair down to the hairline, then the nape on the skull.
    let c = SHELL();
    for i in 0..=24 { let row = []; for k in 0..=72 {
        let d = k * 5.0; let b = abs(d - 180.0); let low = interp(b, [0, 50, 75, 95, 112, 135, 180], [-0.034, -0.030, -0.012, 0.004, 0.030, 0.076, 0.084]);
        let e = radians(lerp(90.0, degrees(asin(clamp(low / c.r.y, -1.0, 1.0))), i / 24.0)); let y = c.y + c.r.y * sin(e) * 0.985; let q = cos(fmax(e, 0.0)) * 0.975; let a = radians(d);
        row.push(vec3(sin(a) * c.r.x * q, y, c.z + cos(a) * c.r.z * q)); } rows.push(row); }
    o.grid(rows, "hair", #{ away: [0, 0.03, -0.005], color: shade(global::HAIR, 0.93) });
    rows = [];
    for i in 0..=10 { let row = []; for k in 0..=30 {
        let d = lerp(104.0, 256.0, k / 30.0); let b = abs(d - 180.0); let low = interp(b, [0, 40, 62, 76], [-0.090, -0.082, -0.056, -0.020]); let y = lerp(0.03, low, i / 10.0);
        let w = interp(y, H.y, H.w) + 0.006; let g = interp(y, H.y, H.b); let mid = middle(interp(y, H.y, H.f), g); let a = radians(d);
        row.push(vec3(sin(a) * w, y, mid - (mid - g + 0.008) * abs(cos(a)) ** 0.9)); } rows.push(row); }
    o.grid(rows, "hair", #{ away: [0, 0.0, 0.0], color: shade(global::HAIR, 0.86) });
    // Back: every lock combed from the crown to the tie.
    for s in [-1, 1] { let m = |l| l.map(|p| [366 + s * (p[0] - 366), p[1]]);
        for q in [[[[212, 555], [255, 556], [300, 538], [345, 508]], [10, 24, 26, 14], 0.78, 0.84], [[[128, 420], [175, 500], [250, 530], [340, 505]], [20, 46, 40, 14], 0.88, 0.90],
                  [[[150, 200], [112, 330], [170, 440], [255, 495], [340, 500]], [40, 62, 56, 40, 14], 0.97, 0.94], [[[210, 130], [165, 280], [215, 400], [340, 496]], [60, 70, 54, 14], 1.00, 0.98],
                  [[[285, 95], [250, 260], [285, 390], [350, 490]], [64, 66, 50, 14], 1.02, 1.01]] { lock(o, "back", 1, m.call(q[0]), q[1], q[2], q[3]); } }
    lock(o, "back", 1, [[362, 90], [360, 260], [362, 390], [365, 490]], [60, 84, 66, 16], 1.04, 1.03);
    // Ponytail: hangs free behind the neck.
    let y = |v| (661.0 - v / 6.0) * 1.65 / 646.0 - 1.504; let x = |v| (366.0 - v) / 6.0 * 1.65 / 646.0; let u = 1.65 / 646.0 / 6.0;
    for q in [[[[340, 520, -0.148], [275, 680, -0.183], [225, 850, -0.178], [262, 995, -0.163]], [18, 42, 34, 0], 0.90], [[[392, 520, -0.148], [455, 680, -0.183], [500, 850, -0.178], [455, 990, -0.163]], [18, 42, 34, 0], 0.90],
              [[[366, 515, -0.146], [350, 700, -0.178], [340, 900, -0.170], [390, 1060, -0.158]], [26, 80, 80, 0], 0.92],
              [[[350, 510, -0.154], [300, 680, -0.194], [285, 860, -0.192], [340, 1000, -0.180], [312, 1122, -0.168]], [18, 52, 58, 44, 0], 1.0], [[[384, 510, -0.154], [430, 680, -0.194], [440, 860, -0.192], [400, 990, -0.180], [462, 1092, -0.168]], [18, 52, 60, 42, 0], 1.0],
              [[[366, 508, -0.158], [368, 660, -0.204], [372, 820, -0.204], [385, 960, -0.194]], [18, 50, 48, 0], 1.04],
              // One strand that escapes.
              [[[345, 520, -0.154], [290, 640, -0.178], [225, 715, -0.188], [152, 736, -0.198]], [12, 24, 14, 0], 0.98]] {
        strand(o, q[0].map(|p| vec3(x.call(p[0]), y.call(p[1]), p[2])), q[1].map(|w| vec3(w * u, 0, 0)), vec3(0, 0.1, -1), q[2], 0.55); }
    for k in [0, 1] { let c = vec3(0, -0.0265 - 0.007 * k, -0.145 - 0.004 * k); o.tube(linspace(0, 360, 29).map(|a| c + vec3(sin(radians(a)) * 0.0225, cos(radians(a)) * -0.010, cos(radians(a)) * 0.020)), 0.0048, "hair", #{ segs: 8, color: [0.34, 0.20, 0.16] }); }
    // Sides seen from the side: combed back over the ear to the tie. [turn, height], then half widths in meters.
    let sh = |a, y, k| { let c = SHELL(); let v = clamp((y - c.y) / c.r.y, 0.0, 1.0); let r = (1.0 - v * v) ** 0.5 * k; vec3(sin(radians(a)) * c.r.x * r, y, c.z + cos(radians(a)) * c.r.z * r) };
    for d in [-1, 1] { for q in [[[[62, 0.060], [88, 0.022], [115, -0.002], [145, -0.022], [174, -0.030]], [0.012, 0.022, 0.022, 0.018, 0.006], 0.93, 0.92], [[[40, 0.100], [72, 0.055], [105, 0.018], [140, -0.010], [174, -0.026]], [0.016, 0.028, 0.028, 0.022, 0.006], 0.95, 0.96],
              [[[22, 0.135], [55, 0.105], [90, 0.062], [130, 0.018], [172, -0.022]], [0.016, 0.030, 0.032, 0.026, 0.006], 0.97, 1.0]] {
        let pts = q[0]; let k = q[2]; strand(o, pts.map(|p| sh.call(d * p[0], p[1], k)), q[1].map(|w| vec3(w, 0, 0)), vec3(d, 0.2, -0.3), q[3], 0.16); } }
    // Locks in front of the ears: free, so they have a body of their own. Pixels of the front crop, then depth.
    let hang = |q, eye, tone| strand(o, q[0].map(|p| { let r = trace("front", p[0], p[1], 1.0); vec3(r.x, r.y, p[2]) }), q[1].map(|w| vec3(w * 1.65 / 646.0 / 7.0, 0, 0)), eye, tone, 0.45);
    for q in [[[[175, 330, 0.028], [142, 560, 0.032], [142, 720, 0.036], [152, 842, 0.040]], [20, 32, 24, 0]], [[[185, 360, 0.050], [165, 600, 0.054], [182, 760, 0.058], [228, 902, 0.062]], [24, 42, 36, 0]],
              [[[640, 330, 0.028], [690, 560, 0.032], [700, 720, 0.036], [676, 846, 0.040]], [20, 30, 22, 0]], [[[630, 360, 0.050], [665, 600, 0.054], [654, 760, 0.058], [606, 902, 0.062]], [24, 42, 38, 0]]] { hang.call(q, vec3(0, 0.1, 1), 0.93); }
    for d in [-1, 1] { strand(o, [vec3(d * 0.092, 0.035, 0.046), vec3(d * 0.099, -0.020, 0.044), vec3(d * 0.098, -0.070, 0.046), vec3(d * 0.090, -0.112, 0.050)], [0.010, 0.017, 0.013, 0.0].map(|w| vec3(w, 0, 0)), vec3(d, 0, 0), 0.92, 0.35); }
    // Outline of the drawing, then the fringe from back to front.
    for q in [[[[330, 100], [190, 220], [108, 370], [74, 500], [96, 620]], [40, 58, 44, 26, 0], 1.0, 0.97], [[[500, 100], [630, 220], [709, 370], [742, 490], [738, 602]], [40, 58, 44, 26, 0], 1.0, 0.97],
              [[[340, 110], [215, 250], [152, 420], [165, 560], [230, 664]], [40, 72, 62, 38, 0], 1.03, 1.0], [[[500, 110], [600, 250], [665, 420], [665, 560], [608, 664]], [40, 72, 58, 38, 0], 1.03, 1.0],
              [[[370, 105], [275, 230], [235, 370], [212, 520]], [36, 60, 46, 0], 1.05, 1.01], [[[480, 105], [560, 240], [612, 380], [632, 510]], [34, 54, 44, 0], 1.05, 1.01],
              [[[390, 100], [335, 240], [316, 380], [300, 516]], [32, 52, 38, 0], 1.06, 1.02], [[[470, 100], [512, 190], [535, 300], [585, 420]], [30, 40, 26, 0], 1.045, 1.0], [[[455, 100], [492, 230], [482, 390], [424, 520]], [32, 36, 32, 0], 1.055, 1.02],
              [[[420, 98], [425, 230], [410, 390], [346, 526]], [36, 74, 60, 0], 1.075, 1.04]] { lock(o, "front", 1, q[0], q[1], q[2], q[3]); }
    o
}

// ---------- Together ----------
fn person() {
    let h = figure(); let g = jean_lines(h);
    let b = object("body"); let l = object("jeans"); let c = object("sweater"); let e = object("shoes"); let a = object("trinkets");
    let at = h.joint("head"); at = vec3(0, 1.504, at.z - 0.004);
    skin(b, h); neck(b, h, at); for s in [-1, 1] { ankle(b, h, s); }
    let legs = jeans(h); wear_jeans(l, legs, g); let hip = belt(l, legs, g);
    let top = sweater(h, hip, legs).drape(#{ res: 0.012, gap: 0.007, bend: 0.5, friction: 0.1, gravity: 12, sew: 60, settle: 160, fold: true });
    wear_sweater(c, top, h, hip);
    pendant(a, h, top); bracelets(a, h);
    for s in [-1, 1] { shoe(e, h, s); }
    let face = head(1.0); let locks = hair();
    b.finish(#{ ao: 0.2, ao_distance: 0.03, sharp_angle: 80 }); l.finish(#{ ao: 0.3, ao_distance: 0.05, sharp_angle: 75 }); c.finish(#{ ao: 0.3, ao_distance: 0.05, sharp_angle: 75 });
    e.finish(#{ ao: 0.25, ao_distance: 0.03, sharp_angle: 50 }); a.finish(#{ sharp_angle: 50 }); face.finish(#{ sharp_angle: 80 }); locks.finish(#{ ao: 0.25, ao_distance: 0.03, sharp_angle: 80 });
    face.place(at); locks.place(at);
    #{ human: h, head: at, list: [b, l, c, a, e, face, locks] }
}
fn build() { person().list }
