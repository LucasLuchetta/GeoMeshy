// The ember mage in the caldera of the broken ring, under a black sun.
// Picture: geomeshy stage examples/ember_mage/cinder_ring.rhai -o out/cinder_ring.png
// Trailer: geomeshy film examples/ember_mage/cinder_ring.rhai -o out/cinder_ring.mp4
// Animated GLB: geomeshy skin examples/ember_mage/cinder_ring.rhai -o out/cinder_ring.glb
import "ember_mage" as mage;
const TITLE = "Cinder Ring";
const STYLE = "anime";
export const MATERIALS = mage::MATERIALS + #{
    basalt: #{ color: 0x2b3744, roughness: 0.8 },
    carved: #{ color: 0x35404c, roughness: 0.7 },
    gilt:   #{ color: 0x9a7440, metallic: 0.8, roughness: 0.35 },
    char:   #{ color: 0x141a22, roughness: 0.9 },
    lava:   #{ color: 0xff6a20, glow: 1.0 },
    ember_light: #{ color: 0xffa040, glow: 1.0 },
};
const STAGE = #{
    size: [1080, 1920],
    camera: #{ from: [0.10, 0.80, 5.6], to: [-0.02, 1.0, 0], fov: 22.5 },
    // Pale light in front, ember rims from the sun behind her, a cold one on her right.
    key: #{ dir: [-0.45, 0.62, 0.85], color: [1.0, 0.95, 0.92], power: 0.98 },
    ambient: [0.56, 0.56, 0.68],
    rims: [#{ dir: [-0.9, 0.35, -0.5], color: [0.24, 0.62, 0.78], power: 0.75 }, #{ dir: [0.8, 0.45, -0.6], color: [1.0, 0.50, 0.20], power: 1.0 }],
    lamps: [#{ at: [0.0, 0.02, 0.35], color: [1.0, 0.36, 0.12], power: 0.55, reach: 0.34 }],
    // The tongues of the model place the fire: in her palm, under her steps, on the pillars, in the staff.
    fires: [#{ on: "staff/fire", light: 0.4, sparks: 4 }, #{ on: "crown", width: 0.85, lick: 1.7, sparks: 24 }, #{ on: "/fire" }],
    // Cold ash sky, so the red of the hair and the fire stay the only warm things.
    sky: #{ top: [0.012, 0.040, 0.066], horizon: [0.13, 0.30, 0.34], stars: 0.7, eclipse: #{ at: [2.3, 9.0], size: 1.55, color: [1.0, 0.62, 0.32], disk: [0.008, 0.016, 0.026], power: 0.95 },
        smoke: #{ color: [0.16, 0.34, 0.38], power: 0.9, size: 0.7, seed: 2 } },
    floor: #{ color: [0.022, 0.040, 0.052], mirror: 0.62, ripple: 0.42, cracks: #{ color: [1.0, 0.40, 0.12], cell: 0.85, width: 0.0055, at: [0.0, 0, 0.3], reach: 2.3 } },
    fog: #{ color: [0.11, 0.25, 0.29], near: 9, far: 30 },
    sparks: #{ count: 190, color: [1.0, 0.52, 0.16], size: 0.0036, low: [-1.5, 0.0, -2.5], high: [1.5, 2.3, 1.7], seed: 5 },
    post: #{ bloom: 0.75, blur: 0.9, focus: 9.0, vignette: 0.42, line: 1.1 },
};

// Hexagonal basalt columns: low in front of the sky, higher toward both sides, so they frame her.
fn column(o, x, z, r, h, turn) { o.lathe([[r, -0.4], [r, h - r * 0.10], [r * 0.90, h], [0.0, h + r * 0.02]], "basalt", #{ segs: 6, at: [x, 0, z], rot: [0, turn, 0] }); }
fn caldera() {
    let o = object("caldera"); let step = 0.50;
    for row in 0..24 { for k in -19..=19 {
        let x = (k + 0.5 * (row % 2)) * step; let z = -6.2 - row * step * 0.87; let u = abs(x) / (0.13 * (5.6 - z));
        let n = value_noise(x * 0.9 + 20.0, z * 0.9 + 40.0, 3); let fine = value_noise(x * 5.1, z * 5.3 + 60.0, 4);
        if row < 5 && n + 0.35 * u < 0.62 - 0.05 * row { continue; }
        let h = 0.06 + 0.24 * fine + 0.018 * row + (0.7 + 0.16 * row) * smoothstep(0.45, 1.9, u) ** 1.2 * (0.45 + 1.15 * n + 0.35 * fine);
        column(o, x, z, step * 0.565, h, 0);
        if (k * 7 + row * 5) % 13 == 0 { o.lathe([[step * 0.36, h + 0.008], [step * 0.32, h + 0.02], [0.0, h + 0.022]], "lava", #{ segs: 6, at: [x, 0, z] }); }
    } }
    // Lava pours from the high terraces into the lake.
    for q in [[-2.35, -8.6, 1.35, 0.20], [-2.75, -8.4, 1.1, 0.09], [2.65, -9.6, 1.5, 0.24], [3.6, -10.2, 2.2, 0.30], [-4.4, -11.0, 2.6, 0.34]] {
        let x = q[0]; let z = q[1]; let h = q[2]; let w = q[3];
        for s in 0..4 { let d = (s - 1.5) * w * 0.42; o.tube([[x + d, h, z - 0.5], [x + d * 1.02, h + 0.02, z], [x + d * 1.06, h * 0.72, z + 0.34], [x + d * 1.1, h * 0.3, z + 0.42], [x + d * 1.15, -0.05, z + 0.44]].map(|p| vec3(p[0], p[1], p[2])), [w * 0.24, w * 0.27, w * 0.20, w * 0.17, w * 0.16], if s % 2 == 0 { "lava" } else { "ember_light" }, #{ segs: 7 }); }
    }
    o
}
// Broken ring of an old shrine: carved blocks with a line of embers, turning in the air.
fn RING() { vec3(0.0, 2.45, -8.0) }
fn ring() {
    let o = object("ring"); let c = RING(); let r = 1.22;
    let block = |from, to, inner, outer, deep, mat| {
        let n = max(2, ((to - from) / 5.0 + 0.99).to_int()); let v = []; let f = [];
        for k in 0..=n { let a = radians(lerp(from, to, k * 1.0 / n)); let d = vec3(sin(a), cos(a), 0); for q in [[inner, deep], [outer, deep], [outer, -deep], [inner, -deep]] { v.push(c + d * q[0] + vec3(0, 0, q[1])); } }
        for k in 0..n { for i in 0..4 { let j = (i + 1) % 4; f.push([k * 4 + j, k * 4 + i, k * 4 + 4 + i, k * 4 + 4 + j]); } } f.push([0, 1, 2, 3]); let e = n * 4; f.push([e + 3, e + 2, e + 1, e]);
        o.raw(v, f, mat, #{}); };
    // Angles from the top; the gaps are the broken parts.
    for q in [[4, 40], [44, 86], [90, 118], [140, 176], [180, 214], [232, 262], [266, 308], [312, 352]] {
        block.call(q[0], q[1], r, r + 0.25, 0.10, "carved"); block.call(q[0] + 1.5, q[1] - 1.5, r + 0.085, r + 0.12, 0.108, "lava"); block.call(q[0], q[1], r - 0.035, r + 0.01, 0.12, "gilt"); block.call(q[0], q[1], r + 0.24, r + 0.275, 0.12, "gilt");
        // Marks cut across each block.
        for k in 0..((q[1] - q[0]) / 9).to_int() { let a = q[0] + 6 + 9 * k; block.call(a, a + 1.3, r + 0.155, r + 0.215 - 0.025 * (k % 2), 0.107, "lava"); }
    }
    for q in [[122, 128, 0.10], [131, 136, 0.24], [219, 224, 0.16], [227, 230, 0.34]] { block.call(q[0], q[1], r + q[2] - 0.05, r + q[2] + 0.12, 0.08, "carved"); }
    // Eight spikes point outward.
    for k in 0..8 { let a = 45.0 * k + 22.0; if a > 118 && a < 140 || a > 214 && a < 232 { continue; } let d = vec3(sin(radians(a)), cos(radians(a)), 0); o.crystal(c + d * (r + 0.25), 0.06, 0.34, "gilt", #{ sides: 4, rot: facing(d, [0, 0, 1]) }); }
    o
}
// Rocks that hang in the air, hot underneath.
fn ISLES() { [[-1.95, 3.35, -9.5, 0.36], [2.15, 2.0, -9.0, 0.24], [-2.9, 2.35, -12, 0.42], [2.9, 3.0, -13, 0.62], [1.55, 4.2, -14, 0.34]] }
fn isle(name, q) {
    let o = object(name); let r = q[3]; let c = vec3(q[0], q[1], q[2]);
    for k in 0..19 { let ringk = if k == 0 { 0 } else if k < 7 { 1 } else { 2 }; let a = radians(if ringk == 1 { 60.0 * k } else { 30.0 * k }); let d = r * 0.40 * ringk; let deep = r * (1.5 - 0.52 * ringk + 0.25 * sin(k * 2.9)); let top = r * 0.10 * sin(k * 1.9);
        let p = c + vec3(sin(a) * d, 0, cos(a) * d); let w = r * 0.225;
        o.lathe([[0.0, -deep], [w * 0.35, -deep * 0.80], [w, -deep * 0.45], [w, top], [0.0, top + 0.01]], "basalt", #{ segs: 6, at: p });
        if k % 4 == 1 { o.lathe([[0.0, -deep * 1.22], [w * 0.30, -deep * 0.85], [0.0, -deep * 0.70]], "lava", #{ segs: 6, at: p }); } }
    o
}
// Charred tree whose leaves are embers.
fn limb_of(o, from, dir, len, r, level, seed) {
    let side = normalize(vec3(sin(seed * 5.3), 0.25, cos(seed * 3.1))); let mid = from + dir * (len * 0.5) + side * (len * 0.10); let tip = from + dir * len + vec3(0, len * 0.06, 0);
    o.tube(catmull_rom([from, mid, tip], 5), linspace(1, 0.62, 11).map(|k| r * k), "char", #{ segs: 7 });
    if level == 0 { for k in 0..13 { let a = seed * 7.0 + k * 2.4; let p = lerp(mid, tip, 0.1 * k) + vec3(sin(a), 0.5 * cos(a * 1.7), cos(a)) * (0.06 + 0.05 * abs(sin(a * 3.0)));
            let u = vec3(cos(a), 0.4 * sin(a * 2.0), sin(a * 1.3)) * 0.042; let w = normalize(cross(u, vec3(0.2, 1, 0.3))) * 0.022; o.raw([p - u, p + w, p + u * 1.5, p - w], [[0, 1, 2, 3], [3, 2, 1, 0]], if k % 3 == 0 { "ember_light" } else { "lava" }, #{}); } return; }
    let n = if level > 2 { 3 } else { 2 + (seed * 10.0).to_int() % 2 };
    for k in 0..n { let a = seed * 9.0 + k * 2.1 * 3.0 / n; let out = normalize(dir + vec3(sin(a), 0.15 + 0.1 * sin(a * 3.0), cos(a) * 0.8) * 0.78); limb_of(o, if k == 0 { tip } else { lerp(mid, tip, 0.35 * k) }, out, len * (0.74 + 0.08 * sin(a * 2.0)), r * 0.62, level - 1, seed + 0.37 * k + 0.61); }
}
fn trees() {
    let o = object("trees"); limb_of(o, vec3(-2.15, -0.05, -3.9), normalize(vec3(0.10, 1, 0)), 0.98, 0.105, 4, 0.3); limb_of(o, vec3(3.5, -0.05, -6.2), normalize(vec3(-0.16, 1, 0.05)), 1.15, 0.12, 4, 1.7); o
}
fn place() { let list = [caldera(), ring(), trees()]; let q = ISLES(); for k in 0..q.len() { list.push(isle("isle_" + k, q[k])); } list }
fn build() { mage::dressed(true).list + place() }

// ---------- Performance ----------

// Bundles of basalt that break through the lake around her: [x, z, height, turn, second].
fn SPIRES() { [[-0.66, -1.05, 1.00, 10, 0.50], [0.68, -1.10, 1.15, 35, 0.56], [-0.94, -2.1, 1.90, 50, 0.66], [0.98, -2.2, 2.05, 20, 0.72], [-1.24, -3.3, 2.90, 5, 0.84], [1.28, -3.4, 3.05, 40, 0.90], [-0.57, 0.36, 0.16, 25, 0.44], [0.60, 0.30, 0.20, 0, 0.47]] }
fn spire(name, q) {
    let o = object(name); let w = 0.055 + 0.028 * q[2];
    for k in 0..7 { let a = radians(q[3] + 60.0 * k); let d = if k == 6 { 0.0 } else { w * 1.76 }; let h = q[2] * if k == 6 { 1.0 } else { 0.50 + 0.36 * abs(sin(k * 2.1 + q[3])) }; let x = q[0] + sin(a) * d; let z = q[1] + cos(a) * d;
        o.lathe([[w, -0.1], [w, h - w * 0.12], [w * 0.88, h], [w * 0.55, h], [w * 0.50, h - w * 0.10], [0.0, h - w * 0.10]], "basalt", #{ segs: 6, at: [x, 0, z], rot: [0, q[3] + 30, 0] });
        // Molten heart, and seams where the bundle split.
        o.lathe([[w * 0.52, h - w * 0.09], [0.0, h - w * 0.04]], "ember_light", #{ segs: 6, at: [x, 0, z], rot: [0, q[3] + 30, 0] });
        if k < 6 { let b = a + radians(30.0); let p = vec3(q[0] + sin(b) * w * 1.42, 0, q[1] + cos(b) * w * 1.42); o.tube([p, p + vec3(0, h * 0.55, 0), p + vec3(0, h * 0.86, 0)], [w * 0.34, w * 0.26, 0.001], "lava", #{ segs: 5 }); } }
    o
}
// Fire that sits in the molten heart of each bundle and swings with it.
fn blaze_size(q) { 0.20 + 0.15 * q[2] }
fn blaze() { let o = object("blaze"); for q in SPIRES() { mage::tongues(o, vec3(q[0], q[2] - 0.03, q[1]), blaze_size(q), 6); } o }
fn blaze_chains() { let list = SPIRES(); let out = []; for k in 0..list.len() { let q = list[k]; let h = blaze_size(q); out.push(#{ name: "blaze_" + k, from: "spire_" + k, path: [0.0, 0.3, 0.65, 1.0, 1.35].map(|t| vec3(q[0], q[2] - 0.03 + t * h, q[1])), stiff: 110, drag: 5, hang: 1.0, wind: 1.0 }); } out }
// Crown of small flames that jumps up where a foot lands.
fn crown(name) {
    let o = object(name);
    for k in 0..46 { let a = 2.39996 * k; let d = 0.050 + 0.0034 * k; let h = 0.030 + 0.105 * abs(sin(k * 2.7)) ** 1.6 * (1.0 - k / 70.0); let out = vec3(sin(a), 0, cos(a) * 1.25); let side = vec3(cos(a), 0, -sin(a)) * (0.35 * sin(k * 1.9));
        mage::tongue(o, [out * d + vec3(0, -0.012, 0), out * (d + h * 0.40) + side * (h * 0.6) + vec3(0, h * 0.30, 0), out * (d + h * 0.55) - side * (h * 0.3) + vec3(0, h * 0.68, 0), out * (d + h * 0.95) + side * h + vec3(0, h, 0)], 0.006 + h * 0.085, [1.0, 0.78, 0.30], [0.95, 0.20, 0.06]); }
    o
}

fn build_skin() {
    let still = #{ caldera: "root", trees: "root" }; let free = #{ crown_l: [0, 0, 0], crown_r: [0, 0, 0], ring: RING() }; let more = place() + [crown("crown_l"), crown("crown_r")];
    let q = ISLES(); for k in 0..q.len() { free["isle_" + k] = [q[k][0], q[k][1], q[k][2]]; }
    let list = SPIRES(); for k in 0..list.len() { more.push(spire("spire_" + k, list[k])); free["spire_" + k] = [0, 0, 0]; }
    more.push(blaze()); mage::puppet_of(mage::dressed(true), more, still, free, #{ blaze: blaze_chains() }, global::MATERIALS)
}

// Things that stay under the lake unless a clip lifts them.
fn sunk(m, t) { m.turn.ring = [0, 0, -5.0 * t]; for k in 0..ISLES().len() { m.move["isle_" + k] = [0, 0.09 * sin(t * 1.1 + k * 1.9), 0]; m.turn["isle_" + k] = [0, 6.0 * sin(t * 0.5 + k), 1.5 * sin(t * 0.9 + k)]; }
     for k in 0..SPIRES().len() { m.move["spire_" + k] = [0, -5, 0]; } m.move.crown_l = [0, -1, 0]; m.move.crown_r = [0, -1, 0]; m }
// Lids at a time: shut in 0.08 s, open again in 0.16. Nobody blinks on a clock, so the
// seconds are written by hand: on a turn of the head, never on the beat that matters.
fn blinks(t, list) { let k = 0.0; for s in list { k = fmax(k, smoothstep(s - 0.08, s, t) * smoothstep(s + 0.20, s + 0.04, t)); } k }
// Overshoot and settle, 0 to 1.
fn burst(t) { if t <= 0.0 { 0.0 } else { 1.0 - exp(-9.0 * t) * cos(11.0 * t) } }
fn wave(t, seconds, phase) { sin(2.0 * PI() * (t / seconds + phase)) }
fn blend(a, b, t) { lerp(vec3(a[0], a[1], a[2]), vec3(b[0], b[1], b[2]), t) }
// Left arm: hanging, on the hip, under the flame and offering it: upper arm, forearm, where the
// fingers and the palm look, and how far the fingers curl.
fn ARM(which) { switch which {
    "down" => [[0.36, -0.92, -0.06], [0.20, -0.95, 0.20], [0.10, -0.97, 0.18], [-1, 0, -0.35], 0.30],
    "hip" => [[0.84, -0.50, -0.18], [-0.52, -0.76, 0.42], [-0.62, -0.30, 0.70], [-0.72, 0.0, -0.66], 0.20],
    "cast" => [[0.50, -0.85, 0.12], [0.52, 0.64, 0.52], [0.80, 0.26, 0.50], [-0.15, 1, 0.10], 0.22],
    _ => [[0.70, -0.38, 0.16], [0.56, 0.78, 0.28], [0.84, 0.46, 0.26], [-0.45, 0.9, 0.15], 0.16] } }
fn arm(m, a, b, t) { let p = ARM(a); let q = ARM(b); m.aim.upperarm_l = blend(p[0], q[0], t); m.aim.lowerarm_l = blend(p[1], q[1], t); m.hand_l = #{ fingers: blend(p[2], q[2], t), palm: blend(p[3], q[3], t), curl: lerp(p[4], q[4], t) }; m }
fn more(a, d) { vec3(a[0], a[1], a[2]) + d }
fn moment() { #{ turn: #{}, aim: #{}, move: #{}, foot_l: #{}, foot_r: #{}, face: #{ blink: 0, smile: 0 }, wind: vec3(0.25, 0.1, -0.5) } }

// Catwalk toward the camera: each foot lands on the middle line, hips roll over it.
const PACE = 1.06; const SPEED = 0.80; const START = -2.6;
fn walk_z(t) { global::START + global::SPEED * t }
fn stepping(t, side) {
    let c = t / global::PACE + if side > 0 { 0.0 } else { 0.5 }; let n = floor(c); let f = c - n; let land = |n| walk_z((n - if side > 0 { 0.0 } else { 0.5 }) * global::PACE) + 0.3 * global::PACE * global::SPEED;
    let s = clamp((f - 0.6) / 0.4, 0.0, 1.0);
    let pitch = if f < 0.6 { -9.0 * smoothstep(0.08, 0.0, f) + 40.0 * smoothstep(0.32, 0.6, f) } else { lerp(40.0, -9.0, smoothstep(0.15, 0.95, s)) };
    #{ foot: #{ at: [side * -0.075, 0.065 * sin(PI() * s) ** 1.0, lerp(land.call(n), land.call(n + 1), smoothstep(0.0, 1.0, s))], pitch: pitch, yaw: side * -3.0 }, phase: f, land: land.call(n) }
}
fn walking(t) {
    let m = sunk(moment(), t); let l = stepping(t, 1); let r = stepping(t, -1); let w = 2.0 * PI() * (t / global::PACE);
    m.foot_l = l.foot; m.foot_r = r.foot;
    let over = sin(w + 0.35); let fore = cos(w); // 1 over the left foot; 1 with the left foot in front
    m.move.pelvis = vec3(0.026 * over, -0.030 - 0.011 * cos(2.0 * w), walk_z(t)); m.move.fire = [0, -6, 0];
    m.turn += #{ pelvis: [2, -8.0 * fore, 5.5 * over], spine_01: [0, 3 * fore, -3.0 * over], spine_02: [-2, 5.0 * fore, -3.0 * over], spine_03: [-1, 5.0 * fore, -1.8 * over], neck_01: [2, -3.0 * fore, 1.0 * over], head: [1, -2.0 * fore, 1.6 * over], upperarm_r: [2.5 * fore, 0, 0] };
    m = arm(m, "down", "down", 0.0); m.aim.upperarm_l += vec3(0, 0, -0.26 * fore); m.aim.lowerarm_l += vec3(0, 0, -0.34 * fore + 0.06); m.hand_l.fingers += vec3(0, 0, -0.20 * fore);
    for q in [["crown_l", l, 1], ["crown_r", r, -1]] { let age = q[1].phase * global::PACE; m.move[q[0]] = vec3(q[2] * 0.035, -0.16 + 0.155 * burst(age * 1.6) * smoothstep(0.75, 0.30, age), q[1].land + 0.03); }
    m.face.blink = blinks(t, [0.6, 2.35, 3.9]); m.wind = vec3(0.4, 0.4, -3.2); m
}
// Weight on her left leg, hip out, the free knee in front; k goes from standing to the full pose.
fn standing(t, k) {
    let m = sunk(moment(), t); let b = wave(t, 3.2, 0.0); let s = wave(t, 4.6, 0.2);
    m.move.pelvis = vec3(0.072 * k + 0.006 * s, -0.026 - 0.010 * k - 0.003 * b, 0.0);
    m.foot_l = #{ at: [-0.030, 0, -0.02], yaw: 6 }; m.foot_r = #{ at: [0.02 - 0.035 * k, 0, 0.10 * k], pitch: 16.0 * k, yaw: -16.0 * k };
    m.turn += #{ pelvis: [3 * k, 9.0 * k + s, 11.0 * k], spine_01: [-3 * k, -3.0 * k, -7.0 * k], spine_02: [-3 - 0.7 * b, -5.0 * k, -8.0 * k], spine_03: [-1 - 0.9 * b, -5.0 * k, -4.0 * k], clavicle_l: [0, 0, 1.0 * b], neck_01: [1, 2 * k, 2.0 * k], head: [2 + 0.5 * b, 4.0 * k + s, 5.0 * k] };
    m
}
fn build_animations(skin) {
    [
        skin.perform("walk", 5.0, 30, |t| walking(t)),
        // Hand to the hip.
        skin.perform("pose", 4.0, 30, |t| { let k = smoothstep(0.1, 1.1, t); let m = standing(t, k); m.move.fire = [0, -6, 0]; m = arm(m, "down", "hip", smoothstep(0.2, 1.0, t)); m.face = #{ blink: blinks(t, [0.35, 2.9]), smile: 0.9 * smoothstep(0.9, 1.6, t) }; m.wind = vec3(1.2, 0.3, -1.6); m }),
        // She looks at the flame, then at us.
        skin.perform("cast", 4.0, 30, |t| { let k = 0.55; let m = standing(t, k); m = arm(m, "down", "cast", smoothstep(-0.5, 0.7, t)); let look = smoothstep(0.1, 0.6, t) * smoothstep(2.6, 2.0, t);
            m.turn.neck_01 = more(m.turn.neck_01, vec3(2, 10, 0) * look); m.turn.head = more(m.turn.head, vec3(1, 22, -4) * look); m.face = #{ blink: blinks(t, [0.22, 2.25]), smile: 0.6 * smoothstep(2.2, 2.9, t) }; m.wind = vec3(1.6, 1.2, -1.0); m }),
        // The lake breaks open.
        skin.perform("rise", 4.5, 30, |t| { let up = smoothstep(0.15, 0.65, t); let m = standing(t, 1.0); m = arm(m, "cast", "up", up); let hit = burst((t - 0.5) * 0.7) * smoothstep(3.2, 0.9, t);
            m.turn.spine_02 = more(m.turn.spine_02, vec3(-4, 0, 0) * up); m.turn.head = more(m.turn.head, vec3(-6, 3, 0) * up); m.turn.upperarm_r = vec3(-6, 0, -7) * up;
            let list = SPIRES(); for k in 0..list.len() { let q = list[k]; m.move["spire_" + k] = vec3(0, -(q[2] * 1.05 + 1.6 * blaze_size(q)) * (1.0 - burst((t - q[4]) * 0.8)), 0); }
            m.face.blink = blinks(t, [0.28, 2.7]); m.wind = vec3(1.0, 0.6, -1.0) + vec3(0.5, 9.0, -3.0) * hit; m }),
    ]
}
const FILM = #{ fps: 24, shots: [
    // The lake takes fire under her step.
    #{ clip: "walk", at: 1.20, seconds: 1.5, speed: 0.62, fade: [0.35, 0], stage: #{ camera: #{ from: [1.25, 0.12, -0.35], to: [0.02, 0.19, -1.22], fov: 32 }, post: #{ focus: 2.6, blur: 2.6 }, floor: #{ cracks: #{ at: [0, 0, -1.2], reach: 0.35 } } }, end: #{ camera: #{ from: [1.15, 0.15, -0.20], to: [0.02, 0.21, -1.00] }, floor: #{ cracks: #{ reach: 1.5 } } } },
    #{ clip: "walk", at: 1.60, seconds: 2.3, stage: #{ camera: #{ from: [0.60, 0.55, 4.2], to: [-0.05, 1.12, -1.0], fov: 29 }, floor: #{ cracks: #{ at: [0, 0, -0.8], reach: 1.6 } } }, end: #{ camera: #{ from: [0.20, 0.62, 4.7], to: [-0.08, 1.14, 0] } } },
    #{ clip: "pose", at: 0.0, seconds: 2.4, stage: #{ camera: #{ from: [-1.7, 0.75, 4.7], to: [-0.02, 1.06, 0], fov: 27 } }, end: #{ camera: #{ from: [-0.7, 0.85, 4.6] } } },
    #{ clip: "cast", at: 0.0, seconds: 2.9, stage: #{ camera: #{ from: [-0.80, 1.44, 2.15], to: [0.23, 1.42, 0.05], fov: 32.5 }, post: #{ focus: 3.2, blur: 3.0 } }, end: #{ camera: #{ from: [-0.25, 1.45, 2.05], to: [0.23, 1.43, 0.05] } } },
    #{ clip: "rise", at: 0.0, seconds: 3.6, fade: [0, 0.7], stage: #{ camera: #{ from: [0.35, 0.42, 4.3], to: [0, 1.08, 0], fov: 30 }, sparks: #{ count: 520 }, floor: #{ cracks: #{ reach: 1.4 } },
        lamps: [#{ at: [0.0, 0.02, 0.35], color: [1.0, 0.36, 0.12], power: 0.55, reach: 0.34 }, #{ at: [-0.85, 1.5, -0.8], color: [1.0, 0.42, 0.14], power: 0.0, reach: 0.8 }, #{ at: [0.88, 1.6, -0.8], color: [1.0, 0.42, 0.14], power: 0.0, reach: 0.8 }] },
      end: #{ lamps: [#{}, #{ power: 1.5 }, #{ power: 1.5 }], camera: #{ from: [0.10, 0.50, 5.3], to: [0, 1.22, 0] }, floor: #{ cracks: #{ reach: 5.5 } } } },
] };
