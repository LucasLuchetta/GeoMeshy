// Four moves with the ideas of the original game and acting of our own: wind-up, blow, follow-through, rest.
// crate: thrown crate, then the run in flames. freeze: closed in ice, broken with a punch.
// ridge: a ridge of crystals from a blow on the ground, a back flip away from it. kick: jump kick over the boulder.
// Film: remaster.rhai. The curves are in motion.rhai.
import "battle" as b;
import "arena" as arena;
import "motion" as mo;
const TITLE = "Original moves, made again";
const STYLE = "anime";
export const MATERIALS = b::MATERIALS;
fn CRYSTALS() { 9 }
fn FLAMES() { 23 }
fn PLANKS() { 18 }
fn T_NAMES() { let l = ["crate", "boulder", "cage", "shock", "flash", "bolt"]; for k in 0..b::SHARDS() { l.push("shard_" + k); } for k in 0..CRYSTALS() { l.push("ridge_" + k); } for k in 0..FLAMES() { l.push("trail_" + k); } for k in 0..PLANKS() { l.push("plank_" + k); } l }
// Crystals that close around a man of 1.75 m: tall behind him and at the sides, low in front, so he shows.
fn cage(k) { b::grown("cage", k, |o| { let r = rng(41); for n in 0..34 { let a = 6.283 * n / 34.0 * 2.0 + r.range(-0.1, 0.1); let row = if n < 17 { 0 } else { 1 }; let front = smoothstep(0.1, 0.9, cos(a)); let d = [0.36, 0.52][row]; let h = lerp([2.05, 1.45][row], [0.80, 0.55][row], front) * r.range(0.85, 1.12); let w = h * 0.09 + 0.06; let body = mix([0.16, 0.66, 0.84], [0.55, 0.93, 1.0], r.f());
    let up = vec3(cos(a) * lerp(-0.10, 0.22, front), 1.0, sin(a) * [-0.08, 0.20][row]); b::prism(o, [cos(a) * d, 0, sin(a) * d * 1.15], up, w, h, 900 + n); } }) }
fn boulder() { let o = object("boulder"); let rows = []; let colors = []; for e in linspace(-88, 88, 49) { let row = []; for a in linspace(0, 360, 81) { let d = vec3(cos(radians(e)) * sin(radians(a)), sin(radians(e)), cos(radians(e)) * cos(radians(a))); let k = 1.2; let side = 0; for n in 0..22 { let y = 1.0 - 2.0 * (n + 0.5) / 22.0; let q = (1.0 - y * y) ** 0.5; let t = dot(d, vec3(q * cos(2.4 * n), y, q * sin(2.4 * n))); if t > 0.05 { let far = (0.90 + 0.06 * sin(n * 4.1)) / t; if far < k { k = far; side = n; } } } row.push(d * (0.66 * k)); colors.push(shade(mix([0.105, 0.085, 0.135], [0.260, 0.205, 0.300], abs(sin(side * 5.3))), 0.94 + 0.12 * noise3(d * 9.0, 3))); } rows.push(row); } o.grid(rows, "stone", #{ away: [0, 0, 0], colors: colors }); o }
fn t_plank(k) { let o = object("plank_" + k); let r = rng(500 + k); o.box([0, 0, 0], [r.range(0.09, 0.20), r.range(0.35, 1.0), 0.035], "wood", #{ bevel: 0.005, color: shade([0.55, 0.36, 0.18], r.range(0.75, 1.15)) }); o }
fn props() {
    let c = object("crate"); let q = object("part"); arena::crate(q); c.add(q, #{ scale: 1.65 }); let bolt = object("bolt"); bolt.add(b::spike("part", 5), #{ scale: 0.42, rot: [-90, 0, 0] });
    let l = [c, boulder(), cage(0.02), b::wave_ring(0.1), b::star("flash", 0.05), bolt];
    for k in 0..b::SHARDS() { l.push(b::shard("shard_" + k, 100 + k)); }
    for k in 0..CRYSTALS() { let o = object("ridge_" + k); o.add(b::spike("part", 60 + k), #{ scale: 0.75 + 0.22 * k, rot: [6.0 + 2.6 * k, k * 7 - 20, 0] }); l.push(o); }
    for k in 0..FLAMES() { let o = object("trail_" + k); b::egg(o, [0.20 * sin(k * 2.1), 0, 0.10 * sin(k * 4.7)], 0.17 + 0.15 * abs(sin(k * 1.3)), 0.38 + 0.70 * abs(sin(k * 2.3))); l.push(o); }
    for k in 0..PLANKS() { l.push(t_plank(k)); } l
}
fn build() { arena::place() + props() }
// What the takes throw and break; with the clearing too, or alone.
fn take_props(with_place) {
    let set = if with_place { arena::place() } else { [] }; let still = #{}; if with_place { for n in arena::PLACES() { still[n] = "root"; } } let free = #{}; for n in T_NAMES() { free[n] = [0, 0, 0]; }
    human(#{ height: 1.7 }).puppet(set + props(), #{ materials: global::MATERIALS, hold: still, free: free, shapes: #{ cage: [cage(1.0)], shock: [b::wave_ring(6.0)], flash: [b::star("flash", 3.0)] } })
}
fn build_skin() { b::fighters() + [take_props(true)] }

// ---------- Acting ----------
fn SM(a, z, t) { smoothstep(a, z, t) }
fn field(t) { let m = #{ move: #{}, turn: #{}, face: #{} }; for n in T_NAMES() { m.move[n] = vec3(0, -9, 0); } m }
fn hoist() { [[0.36, 0.90, 0.22], [-0.12, 1.0, 0.10], [0.0, 0.45, 0.9], [0, 1, -0.4], 0.0, [-0.36, 0.90, 0.22], [0.12, 1.0, 0.10], [0.0, 0.45, 0.9], [0, 1, -0.4], 0.0] }
fn hoist_back() { [[0.40, 0.92, -0.10], [-0.10, 0.90, -0.42], [0.0, 0.8, 0.3], [0, 0.6, 0.8], 0.0, [-0.40, 0.92, -0.10], [0.10, 0.90, -0.42], [0.0, 0.8, 0.3], [0, 0.6, 0.8], 0.0] }
fn throw_end() { [[0.25, 0.10, 1.0], [0.0, 0.0, 1.0], [0, -0.1, 1.0], [0, -1, 0.2], 0.1, [-0.25, 0.10, 1.0], [0.0, 0.0, 1.0], [0, -0.1, 1.0], [0, -1, 0.2], 0.1] }
fn throw_low() { [[0.38, -0.85, 0.35], [0.15, -0.75, 0.55], [0, -0.7, 0.6], [-0.4, -0.5, -0.5], 0.3, [-0.38, -0.85, 0.35], [-0.15, -0.75, 0.55], [0, -0.7, 0.6], [0.4, -0.5, -0.5], 0.3] }
fn arms_back() { [[0.45, -0.70, -0.60], [0.30, -0.70, -0.20], [0.2, -0.8, 0.1], [-0.8, 0, 0.3], 0.5, [-0.45, -0.70, -0.60], [-0.30, -0.70, -0.20], [-0.2, -0.8, 0.1], [0.8, 0, 0.3], 0.5] }
fn arms_up() { [[0.40, 0.85, 0.25], [0.20, 0.95, 0.15], [0.1, 1, 0.1], [-0.6, 0, 0.6], 0.2, [-0.40, 0.85, 0.25], [-0.20, 0.95, 0.15], [-0.1, 1, 0.1], [0.6, 0, 0.6], 0.2] }
fn arms_tuck() { [[0.30, -0.45, 0.80], [0.10, -0.60, 0.70], [0, -0.6, 0.7], [-0.9, 0, 0], 0.7, [-0.30, -0.45, 0.80], [-0.10, -0.60, 0.70], [0, -0.6, 0.7], [0.9, 0, 0], 0.7] }
fn arms_wide() { [[0.85, -0.25, 0.25], [0.70, 0.10, 0.60], [0.6, 0.2, 0.7], [0, -1, 0.1], 0.3, [-0.85, -0.25, 0.25], [-0.70, 0.10, 0.60], [-0.6, 0.2, 0.7], [0, -1, 0.1], 0.3] }
fn arms_kick() { [[0.55, -0.45, 0.45], [0.10, 0.50, 0.85], [0.0, 0.6, 0.75], [-0.9, 0, 0.2], 1.0, [-0.60, -0.55, -0.50], [-0.45, -0.20, 0.45], [-0.3, 0.1, 0.8], [0.9, 0, 0.1], 1.0] }

// Second of the film to second of the action: the blow slows down and picks up again without a cut.
fn SLOW(name) { switch name { "crate" => [[0.0, 0.0], [1.05, 1.08], [1.75, 1.50], [4.8, 4.4]], "freeze" => [[0.0, 0.0], [2.15, 2.26], [2.90, 2.68], [4.6, 4.2]], "ridge" => [[0.0, 0.0], [1.10, 1.16], [2.10, 1.80], [4.0, 3.6]], _ => [[0.0, 0.0], [0.95, 1.02], [1.95, 1.62], [4.1, 3.7]] } }
fn when(name, t) { mo::mo_num(SLOW(name), t, true) }

// The parts of each fighter. Seconds of the action, meters forward.
fn EMBER_CRATE() { #{ from: -3.4, side: 1,
    path: [[0.0, 0.0], [0.55, -0.16], [0.85, 0.30], [1.15, 0.42], [1.55, 0.20], [1.80, 0.32], [2.10, 1.60], [3.00, 7.40], [3.50, 8.75], [4.0, 8.85], [4.4, 8.80]], x: [[1.8, 0.0], [2.2, 0.32], [4.4, 0.32]],
    l: [[0.50, 0.80, 0.68, 0.10], [2.4, 2.6, 9.22, 0.0]], r: [[1.12, 1.45, 0.02, 0.06], [2.4, 2.6, 8.45, 0.0]], run: [[1.72, 0.0], [2.05, 1.0], [2.95, 1.0], [3.30, 0.0]],
    hip: [[0.0, -0.09], [0.55, -0.11], [0.85, -0.17], [1.15, -0.13], [1.55, -0.30], [1.82, -0.14], [3.0, -0.12], [3.50, -0.38], [4.2, -0.10]],
    bend: [[0.0, -5], [0.55, -20], [0.84, 14], [1.12, 34], [1.55, 24], [1.82, -4], [2.2, 0], [3.0, 0], [3.45, 22], [4.2, 5]], twist: [[0.0, 12], [0.55, 18], [0.85, 0], [1.15, -4], [1.55, 16], [1.9, 24], [4.2, 26]],
    arms: mo::mo_arms([[0.0, hoist()], [0.50, hoist_back()], [0.82, throw_end()], [1.12, throw_low()], [1.52, "cross"], [1.80, "burst"], [3.05, "burst"], [3.50, arms_wide()], [4.15, "rest"]]) } }
fn SNOW_CRATE() { mo::mo_fall(#{ from: 2.9, side: -1, path: [[0.0, 0.0], [0.80, 0.0], [1.20, -0.16], [1.26, -0.18]], r: [[0.86, 1.16, -0.48, 0.05]], x: [[1.25, 0.0], [1.9, -0.40], [4.4, -0.40]],
    hip: [[0.0, -0.09], [0.80, -0.10], [1.20, -0.22], [1.26, -0.22]], bend: [[0.0, 5], [0.80, 4], [1.18, 16], [1.26, 14]], twist: [[0.0, -30], [1.0, -20], [1.26, -10]], arms: mo::mo_arms([[0.0, "rest"], [0.78, "rest"], [1.14, "cross"], [1.26, "cross"]]) }, 1.26, 1.45, 0.26) }
fn SNOW_FREEZE() { #{ from: -1.45, side: 1, path: [[0.0, 0.0], [0.55, -0.14], [0.84, 0.18], [1.10, 0.14], [1.40, 0.28], [1.95, 1.12], [2.18, 1.20], [2.42, 1.72], [2.70, 1.80], [3.40, 1.62], [4.2, 1.60]],
    l: [[0.55, 0.82, 0.48, 0.08], [1.50, 1.85, 1.42, 0.10], [2.12, 2.40, 2.12, 0.10], [3.0, 3.4, 1.88, 0.05]], r: [[1.22, 1.56, 0.62, 0.10], [1.80, 2.12, 0.86, 0.08], [2.44, 2.80, 1.36, 0.05]],
    hip: [[0.0, -0.10], [0.55, -0.20], [0.84, -0.15], [1.4, -0.09], [1.95, -0.12], [2.18, -0.20], [2.42, -0.22], [2.75, -0.24], [3.5, -0.10]], bend: [[0.0, 5], [0.55, 0], [0.84, 16], [1.3, 6], [2.15, 2], [2.42, 16], [2.68, 20], [3.5, 5]],
    twist: [[0.0, 28], [0.55, -12], [0.84, 30], [1.5, 30], [2.16, -14], [2.42, 46], [2.68, 52], [3.5, 30]], arms: mo::mo_arms([[0.0, "rest"], [0.52, "charge"], [0.82, "push"], [1.10, "push"], [1.60, "rest"], [2.14, "wind"], [2.42, "jab"], [2.68, "jab"], [3.4, "rest"]]) } }
// The cold takes him in the middle of his guard: his own time runs out, and starts again when the ice breaks.
fn EMBER_FREEZE() { mo::mo_fall(#{ from: 1.45, side: -1, path: [[0.0, 0.0], [0.60, 0.0], [1.06, -0.10]], hip: [[0.0, -0.09], [0.62, -0.10], [1.06, -0.20]], bend: [[0.0, 5], [0.62, 4], [1.06, 14]], twist: [[0.0, -26], [0.62, -26], [1.06, -12]], arms: mo::mo_arms([[0.0, "rest"], [0.60, "rest"], [0.98, "cross"], [1.06, "cross"]]) }, 1.06, 1.75, 0.42) }
fn SNOW_RIDGE() { #{ from: 3.6, side: -1, path: [[0.0, 0.0], [0.50, -0.15], [0.82, 0.28], [1.60, 0.30], [2.50, 0.02], [3.6, 0.0]], l: [[0.48, 0.78, 0.74, 0.12], [2.05, 2.45, 0.29, 0.07]], hip: [[0.0, -0.09], [0.50, -0.07], [0.82, -0.44], [1.05, -0.46], [1.60, -0.42], [2.4, -0.10], [3.6, -0.09]],
    bend: [[0.0, 5], [0.50, -14], [0.82, 46], [1.0, 50], [1.60, 42], [2.4, 6], [3.6, 5]], twist: [[0.0, -30], [0.50, -44], [0.82, -8], [1.60, -10], [2.5, -30]], arms: mo::mo_arms([[0.0, "rest"], [0.48, "lift"], [0.82, "slam"], [1.60, "slam"], [2.4, "rest"]]) } }
fn EMBER_RIDGE() { #{ from: -3.4, side: 1, path: [[0.0, 0.0], [0.72, 0.0], [1.02, -0.06], [1.18, -0.28], [1.98, -2.15], [2.25, -2.32], [2.9, -2.24]], high: mo::mo_arc(1.15, 1.98, 1.25), tilt: [[1.12, 0.0], [1.30, -48.0], [1.56, -185.0], [1.80, -318.0], [1.98, -360.0]],
    air: [[1.10, 0.0], [1.24, 1.0], [1.86, 1.0], [2.0, 0.0]], legs: [[1.10, [0.0, 0.10, 20.0, 0.0, -0.10, 30.0]], [1.28, [0.10, 0.05, 40.0, 0.06, -0.10, 40.0]], [1.54, [0.50, 0.34, 25.0, 0.46, 0.24, 25.0]], [1.76, [0.30, 0.26, 15.0, 0.24, 0.02, 15.0]], [1.98, [0.0, 0.20, 5.0, 0.0, -0.22, 10.0]]],
    l: [[1.4, 1.6, -1.98, 0.0]], r: [[1.4, 1.6, -2.55, 0.0]], hip: [[0.0, -0.09], [0.72, -0.10], [1.02, -0.36], [1.18, -0.02], [1.9, -0.02], [2.16, -0.40], [2.9, -0.10]], bend: [[0.0, 5], [0.72, 6], [1.02, 28], [1.20, -14], [1.5, 34], [1.9, 14], [2.16, 28], [2.9, 5]], twist: [[0.0, 26], [1.0, 6], [1.98, 6], [2.9, 26]],
    arms: mo::mo_arms([[0.0, "rest"], [0.70, "rest"], [1.0, arms_back()], [1.20, arms_up()], [1.52, arms_tuck()], [1.96, arms_wide()], [2.8, "rest"]]) } }
fn EMBER_KICK() { #{ from: -6.4, side: 1, path: [[-0.6, -3.3], [0.0, 0.0], [0.85, 4.4], [1.50, 7.92], [1.90, 8.55], [2.35, 8.68], [3.3, 8.55]], run: [[0.72, 1.0], [0.92, 0.0]], high: [[0.84, 0.0], [1.03, 0.80], [1.20, 1.02], [1.35, 0.88], [1.50, 0.55], [1.70, 0.22], [1.92, 0.0]], tilt: [[1.05, 0.0], [1.48, -16.0], [1.88, 0.0]],
    air: [[0.78, 0.0], [0.94, 1.0], [1.82, 1.0], [1.96, 0.0]], legs: [[0.80, [0.0, -0.45, 40.0, 0.35, 0.35, 0.0]], [1.05, [0.46, -0.10, 45.0, 0.52, 0.40, 10.0]], [1.32, [0.52, -0.08, 45.0, 0.60, 0.42, 5.0]], [1.48, [0.46, -0.26, 50.0, 0.72, 0.84, -14.0]], [1.58, [0.44, -0.26, 50.0, 0.70, 0.86, -14.0]], [1.80, [0.10, -0.18, 25.0, 0.18, 0.40, 0.0]], [1.96, [0.0, -0.20, 10.0, 0.0, 0.32, -5.0]]],
    l: [[1.2, 1.4, 8.30, 0.0], [2.5, 2.85, 8.82, 0.06]], r: [[1.2, 1.4, 8.88, 0.0], [2.8, 3.15, 8.30, 0.05]], hip: [[0.0, -0.10], [0.70, -0.16], [0.90, 0.0], [1.9, -0.02], [2.14, -0.42], [3.0, -0.10]], bend: [[0.0, 0], [0.85, -6], [1.1, 18], [1.48, 10], [1.9, 20], [2.14, 30], [3.0, 5]], twist: [[0.0, 0], [0.9, 10], [1.25, -14], [1.48, 34], [1.95, 20], [3.0, 26]],
    arms: mo::mo_arms([[0.0, "wind"], [0.88, arms_wide()], [1.20, "wind"], [1.48, arms_kick()], [1.92, arms_wide()], [3.0, "rest"]]) } }
fn SNOW_KICK() { mo::mo_fall(#{ from: 2.5, side: -1, path: [[0.0, 0.0], [0.90, 0.0], [1.30, -0.12], [1.50, -0.16]], hip: [[0.0, -0.09], [0.90, -0.10], [1.32, -0.20], [1.50, -0.22]], bend: [[0.0, 5], [0.90, 4], [1.32, 12], [1.50, 12]], twist: [[0.0, -30], [0.90, -28], [1.32, -14], [1.50, -10]], arms: mo::mo_arms([[0.0, "rest"], [0.92, "rest"], [1.32, "cross"], [1.50, "cross"]]) }, 1.50, 1.45, 0.30) }

fn DASH_Z(t) { -3.4 + mo::mo_num([[1.80, 0.32], [2.10, 1.60], [3.00, 7.40], [3.50, 8.75], [4.0, 8.85]], t, true) }
fn dash_since(z, t) { if t < 1.8 || DASH_Z(t) < z { return -1.0; } let a = 1.8; let c = 3.5; for i in 0..12 { let q = (a + c) / 2.0; if DASH_Z(q) < z { a = q; } else { c = q; } } t - a }
fn RIDGE_T(k) { 0.86 + 0.085 * k }
fn blink(t, n) { let q = (t + n * 1.3) % 2.7; SM(0.0, 0.07, q) * SM(0.22, 0.10, q) }

fn build_animations(actors) { let snow = actors[0]; let ember = actors[1]; let place = actors[2];
    let sc = SNOW_CRATE(); let sf = SNOW_FREEZE(); let sr = SNOW_RIDGE(); let sk = SNOW_KICK(); let ec = EMBER_CRATE(); let ef = EMBER_FREEZE(); let er = EMBER_RIDGE(); let ek = EMBER_KICK(); let F = 48; [
    [
        snow.perform("crate", 4.8, F, |s| { let t = when("crate", s); let m = mo::mo_play(sc, t); m.face.blink = fmax(blink(t, 1), SM(1.7, 2.0, t)); m.face.shout = 0.8 * SM(1.24, 1.32, t) * SM(2.1, 1.7, t); m }),
        snow.perform("freeze", 4.6, F, |s| { let t = when("freeze", s); let m = mo::mo_play(sf, t); m.face.blink = blink(t, 2); m.face.orb = 1.2 * SM(0.10, 0.60, t) * SM(1.0, 0.84, t); m.face.shout = SM(0.62, 0.78, t) * SM(1.4, 1.05, t) + SM(2.25, 2.4, t) * SM(3.1, 2.7, t); m }),
        snow.perform("ridge", 4.0, F, |s| { let t = when("ridge", s); let m = mo::mo_play(sr, t); m.wind = vec3(0.6, 0.5 - 26.0 * SM(0.55, 0.75, t) * SM(1.7, 1.1, t), 0); m.face.blink = blink(t, 0); m.face.orb = SM(0.12, 0.50, t) * SM(0.95, 0.82, t); m.face.shout = SM(0.62, 0.78, t) * SM(1.7, 1.2, t); m }),
        snow.perform("kick", 4.1, F, |s| { let t = when("kick", s); let m = mo::mo_play(sk, t); m.face.blink = fmax(blink(t, 1), SM(1.95, 2.25, t)); m.face.shout = 0.8 * SM(1.48, 1.56, t) * SM(2.3, 1.9, t); m }),
    ], [
        ember.perform("crate", 4.8, F, |s| { let t = when("crate", s); let m = mo::mo_play(ec, t); m.face.blink = blink(t, 0); m.face.aura = 1.15 * SM(1.55, 1.95, t) * SM(3.9, 3.0, t); m.face.torch = SM(1.35, 1.75, t) * SM(4.4, 3.6, t); m.face.shout = SM(0.66, 0.80, t) * SM(1.3, 1.0, t) + SM(1.65, 1.85, t) * SM(3.3, 2.9, t); m }),
        ember.perform("freeze", 4.6, F, |s| { let t = when("freeze", s); let own = if t < 2.42 { mo::mo_num([[0.0, 0.0], [0.90, 0.90], [1.22, 1.06], [2.42, 1.06]], t, true) } else { 1.06 + t - 2.42 }; let m = mo::mo_play(ef, own); if t > 1.0 && t < 2.42 { m.wind = vec3(0, 0, 0); } m.face.torch = 0.7 * SM(1.10, 0.92, t); m.face.shout = SM(0.85, 1.05, t) * SM(3.3, 2.9, t); m.face.blink = SM(2.9, 3.2, t); m }),
        ember.perform("ridge", 4.0, F, |s| { let t = when("ridge", s); let m = mo::mo_play(er, t); m.face.blink = blink(t, 1); m.face.torch = 0.5; m.face.shout = SM(1.02, 1.16, t) * SM(2.2, 1.9, t); m }),
        ember.perform("kick", 4.1, F, |s| { let t = when("kick", s); let m = mo::mo_play(ek, t); m.face.blink = blink(t, 2); m.face.torch = 0.8; m.face.shout = SM(1.1, 1.4, t) * SM(2.3, 1.9, t); m }),
    ], [
        place.perform("crate", 4.8, F, |s| { let t = when("crate", s); let m = field(t);
            if t < 0.82 { let c = mo::mo_track([[0.0, [2.50, -3.32]], [0.55, [2.40, -3.90]], [0.82, [2.38, -2.75]]], t, true); m.move.crate = vec3(0, c[0], c[1]); m.turn.crate = [-16.0 * SM(0.1, 0.55, t) + 34.0 * SM(0.55, 0.82, t), 0, 0]; }
            else if t < 1.26 { let k = (t - 0.82) / 0.44; m.move.crate = vec3(0, 2.38 - 1.05 * k * k + 0.30 * sin(PI() * k), -2.75 + 5.10 * k); m.turn.crate = [18.0 + 150.0 * k, 20.0 * k, 0]; }
            let u = t - 1.26; for k in 0..PLANKS() { m = b::fly(m, "plank_" + k, 700 + k, vec3(0, 1.25, 2.4), vec3(0, 0.2, 1.2), u); } m = b::hit(m, vec3(0.1, 1.30, 2.40), u, 1.0); m = b::wave(m, [0, 0, -3.1], t - 1.78, 0.45, 0.6);
            for k in 0..FLAMES() { let z = -3.0 + 0.36 * k; let q = dash_since(z + 0.3, t); if q > 0.0 { m.move["trail_" + k] = vec3(0.24, -0.8 * (1.0 - SM(0.0, 0.35, q)) - 0.9 * SM(1.1, 2.2, q), z); } } m }),
        place.perform("freeze", 4.6, F, |s| { let t = when("freeze", s); let m = field(t); let u = t - 0.84; if u > 0.0 && u < 0.13 { m.move.bolt = vec3(0, 1.15, -0.55 + 14.0 * u); } if u > 0.05 && t < 2.42 { for i in 0..22 { m = b::fly(m, "shard_" + (38 + i), 40 + i, vec3(0, 1.0, 0.6), vec3(0, -0.4, 2.4), u - 0.05); } }
            if u > 0.13 && t < 2.42 { m.move.cage = vec3(0, 0, 1.52); m.face.cage = 0.98 * SM(0.0, 0.34, u - 0.13); } m = b::hit(m, vec3(0.1, 1.20, 1.08), t - 2.42, 0.9); m = b::wave(m, [0, 0, 1.4], t - 2.42, 0.45, 0.6); if t > 2.42 { m = b::burst(m, 60, 3000, vec3(0, 1.05, 1.52), vec3(0, 0.6, 1.4), t - 2.42, 0); } m }),
        place.perform("ridge", 4.0, F, |s| { let t = when("ridge", s); let m = field(t); m = b::wave(m, [0, 0, 3.0], t - 0.82, 0.55, 0.6); for k in 0..CRYSTALS() { let q = t - RIDGE_T(k); if q > 0.0 { let g = 1.0 - (1.0 - clamp(q / 0.34, 0.0, 1.0)) ** 3.0; m.move["ridge_" + k] = vec3(0.06 * sin(k * 2.3), -(1.1 + 0.32 * k) * (1.0 - g), 2.65 - 0.48 * k); m.turn["ridge_" + k] = [0, 180, 0]; m = b::burst(m, 4, 5000 + 10 * k, vec3(0, 0.5 + 0.15 * k, 2.4 - 0.48 * k), vec3(0, 0.2, -1.6), q, 4 * k); } } m }),
        // The ridge of the move before still stands behind him.
        place.perform("kick", 4.1, F, |s| { let t = when("kick", s); let m = field(t); m.move.boulder = vec3(-0.05, 0.58, -0.95); for k in 0..CRYSTALS() { m.move["ridge_" + k] = vec3(-1.45, 0, 7.7 - 0.48 * k); m.turn["ridge_" + k] = [0, 180, 0]; } m = b::hit(m, vec3(0.12, 1.30, 2.25), t - 1.50, 1.0); m = b::wave(m, [0, 0, 2.1], t - 1.94, 0.45, 0.5); m }),
    ]] }
const HOT = [1.0, 0.55, 0.20]; const COLD = [0.35, 0.85, 1.0];
