// Four moves of the original game, made again beat by beat: same side of the screen, same timing.
// Film: geomeshy film examples/battle_remaster/takes.rhai -o out/takes.mp4
// crate: thrown crate, then the run in flames. freeze: frozen in a block, broken with a punch.
// ridge: a ridge of crystals from a blow on the ground. kick: jump kick over the boulder.
import "battle" as b;
import "arena" as arena;
const TITLE = "Original moves, made again";
const STYLE = "anime";
export const MATERIALS = b::MATERIALS;
fn CRYSTALS() { 9 }
fn FLAMES() { 23 }
fn PLANKS() { 18 }
fn T_NAMES() { let l = ["crate", "boulder", "cage", "shock", "flash", "bolt"]; for k in 0..b::SHARDS() { l.push("shard_" + k); } for k in 0..CRYSTALS() { l.push("ridge_" + k); } for k in 0..FLAMES() { l.push("trail_" + k); } for k in 0..PLANKS() { l.push("plank_" + k); } l }
// Crystals that close around a man of 1.75 m: tall behind him and at the sides, low in front, so he shows.
fn cage(k) { b::grown("cage", k, |o| { let r = rng(41); for n in 0..34 { let a = 6.283 * n / 34.0 * 2.0 + r.range(-0.1, 0.1); let row = if n < 17 { 0 } else { 1 }; let front = smoothstep(0.1, 0.9, cos(a)); let d = [0.36, 0.52][row]; let h = lerp([2.05, 1.45][row], [0.80, 0.55][row], front) * r.range(0.85, 1.12); let w = h * 0.09 + 0.06; let body = mix([0.16, 0.66, 0.84], [0.55, 0.93, 1.0], r.f());
    let up = normalize(vec3(cos(a) * lerp(-0.10, 0.22, front), 1.0, sin(a) * [-0.08, 0.20][row])); o.lathe([[w * 0.7, -0.15], [w, h * 0.35], [w * 0.8, h * 0.72], [0, h]], "ice", #{ segs: 6, flat: true, at: [cos(a) * d, 0, sin(a) * d * 1.15], rot: facing(up, [0, 0.1, 1]), colors: [shade(body, 0.7), body, mix(body, [0.85, 1, 1], 0.45), [0.95, 1, 1]] }); } }) }
fn boulder() { let o = object("boulder"); let rows = []; let colors = []; for e in linspace(-88, 88, 21) { let row = []; for a in linspace(0, 360, 37) { let d = vec3(cos(radians(e)) * sin(radians(a)), sin(radians(e)), cos(radians(e)) * cos(radians(a))); let k = 1.2; for n in 0..22 { let y = 1.0 - 2.0 * (n + 0.5) / 22.0; let q = (1.0 - y * y) ** 0.5; let t = dot(d, vec3(q * cos(2.4 * n), y, q * sin(2.4 * n))); if t > 0.05 { k = fmin(k, (0.90 + 0.06 * sin(n * 4.1)) / t); } } row.push(d * (0.66 * k)); colors.push(mix(shade([0.60, 0.56, 0.42], 0.8 + 0.4 * noise3(d * 4.0, 3)), [0.42, 0.52, 0.20], smoothstep(0.6, 0.95, d.y + 0.5 * (noise3(d * 3.0, 7) - 0.4)))); } rows.push(row); } o.grid(rows, "stone", #{ away: [0, 0, 0], colors: colors }); o }
fn t_plank(k) { let o = object("plank_" + k); let r = rng(500 + k); o.box([0, 0, 0], [r.range(0.09, 0.20), r.range(0.35, 1.0), 0.035], "wood", #{ bevel: 0.005, color: shade([0.55, 0.36, 0.18], r.range(0.75, 1.15)) }); o }
fn props() {
    let c = object("crate"); let q = object("part"); arena::crate(q); c.add(q, #{ scale: 1.65 }); let bolt = object("bolt"); bolt.add(b::spike("part", 5), #{ scale: 0.42, rot: [-90, 0, 0] });
    let l = [c, boulder(), cage(0.02), b::wave_ring(0.1), b::ball("flash", 0.05, "core", 26), bolt];
    for k in 0..b::SHARDS() { l.push(b::shard("shard_" + k, 100 + k)); }
    for k in 0..CRYSTALS() { let o = object("ridge_" + k); o.add(b::spike("part", 60 + k), #{ scale: 0.75 + 0.22 * k, rot: [6.0 + 2.6 * k, k * 7 - 20, 0] }); l.push(o); }
    for k in 0..FLAMES() { let o = object("trail_" + k); b::egg(o, [0.10 * sin(k * 2.1), 0, 0], 0.30, 0.78 + 0.34 * abs(sin(k * 1.7))); l.push(o); }
    for k in 0..PLANKS() { l.push(t_plank(k)); } l
}
fn build() { arena::place() + props() }
// What the takes throw and break; with the clearing too, or alone.
fn take_props(with_place) {
    let set = if with_place { arena::place() } else { [] }; let still = #{}; if with_place { for n in arena::PLACES() { still[n] = "root"; } } let free = #{}; for n in T_NAMES() { free[n] = [0, 0, 0]; }
    human(#{ height: 1.7 }).puppet(set + props(), #{ materials: global::MATERIALS, hold: still, free: free, shapes: #{ cage: [cage(1.0)], shock: [b::wave_ring(6.0)], flash: [b::ball("flash", 3.0, "core", 26)] } })
}
fn build_skin() { b::fighters() + [take_props(true)] }

// ---------- Acting ----------
fn SM(a, z, t) { smoothstep(a, z, t) }
fn field(t) { let m = #{ move: #{}, turn: #{}, face: #{} }; for n in T_NAMES() { m.move[n] = vec3(0, -9, 0); } m }
// yaw 0 looks to the left of the screen, 180 to the right.
fn who(t, z, yaw) { let m = b::actor(t, z, yaw); m.wind = vec3(0.6, 0.5, 0); m.move.root = b::V(m.move.root); m }
fn hoist() { [[0.36, 0.90, 0.22], [-0.12, 1.0, 0.10], [0.0, 0.45, 0.9], [0, 1, -0.4], 0.0, [-0.36, 0.90, 0.22], [0.12, 1.0, 0.10], [0.0, 0.45, 0.9], [0, 1, -0.4], 0.0] }
fn throw_end() { [[0.25, -0.15, 1.0], [0.0, -0.35, 1.0], [0, -0.3, 1.0], [0, -1, 0], 0.1, [-0.25, -0.15, 1.0], [0.0, -0.35, 1.0], [0, -0.3, 1.0], [0, -1, 0], 0.1] }
// Legs in the air by direction, k: how much they replace the feet on the ground.
fn legs(m, tl, cl, tr, cr) { m.remove("foot_l"); m.remove("foot_r"); m.aim.thigh_l = b::V(tl); m.aim.calf_l = b::V(cl); m.aim.thigh_r = b::V(tr); m.aim.calf_r = b::V(cr); m }
// Knocked over backward: u seconds since the blow, from z by way meters, high in the middle; then he lies.
fn knocked(m, u, z, way, high) {
    let long = 0.62; let k = clamp(u / long, 0.0, 1.0); let lie = SM(0.75, 1.0, k); let tilt = SM(0.0, 0.85, k); let bump = if u > long { 0.10 * exp(-6.0 * (u - long)) * abs(sin((u - long) * 11.0)) } else { 0.0 };
    m = b::arms(m, [[0.55, 0.10, 0.75], [0.35, 0.30, 0.80], [0.3, 0.4, 0.8], [-0.5, -0.6, 0.2], 0.4, [-0.55, 0.10, 0.75], [-0.35, 0.30, 0.80], [-0.3, 0.4, 0.8], [0.5, -0.6, 0.2], 0.4], [[0.90, -0.25, -0.08], [0.80, 0.45, 0.0], [0.7, 0.7, 0.0], [0.1, -0.1, 1.0], 0.35, [-0.95, -0.10, -0.08], [-0.75, -0.60, 0.0], [-0.6, -0.8, 0.0], [-0.1, -0.1, 1.0], 0.35], lie);
    m = legs(m, lerp(vec3(0.10, -0.75, 0.70), vec3(0.16, -1, 0.10), lie), lerp(vec3(0.06, -0.85, 0.45), vec3(0.14, -1, -0.06), lie), lerp(vec3(-0.12, -0.90, 0.40), vec3(-0.10, -0.94, 0.34), lie), lerp(vec3(-0.06, -0.9, 0.10), vec3(-0.12, -0.92, -0.38), lie));
    m.turn.root = [-90.0 * tilt, m.turn.root[1], 0]; m.move.root = vec3(0, 4.0 * high * k * (1.0 - k) + 0.13 * SM(0.0, 1.0, k) + bump, z + way * (1.0 - (1.0 - k) ** 1.6)); m.move.pelvis = vec3(0, 0, 0);
    for n in ["pelvis", "spine_01", "spine_02", "spine_03"] { m.turn[n] = vec3(14, 0, 0) * (1.0 - lie); } m.turn.neck_01 = vec3(8, 0, 0); m.turn.head = vec3(12, 14, 0) * lie; m.face.blink = lie; m.face.shout = (1.0 - lie) * 0.8; m
}
fn DASH_Z(t) { -3.4 + 8.6 * SM(0.85, 1.72, t) }
fn dash_since(z, t) { if DASH_Z(t) < z { return -1.0; } let a = 0.85; let c = 1.72; for i in 0..14 { let q = (a + c) / 2.0; if DASH_Z(q) < z { a = q; } else { c = q; } } t - a }
fn since_flight(t, a, long) { clamp((t - a) / long, 0.0, 1.0) }
fn RIDGE_T(k) { 0.52 + 0.075 * k }

fn build_animations(actors) { let snow = actors[0]; let ember = actors[1]; let place = actors[2]; [
    [
        snow.perform("crate", 2.8, 24, |t| { let m = b::stance(who(t, 2.9, 180), t, 0.15, -30); m = b::act(m, t, [[0.0, "rest"], [0.44, "cross", 0.14]]); if t > 0.60 { m = knocked(m, t - 0.60, 2.9, 0.75, 0.60); m.move.root.x = -0.40 * SM(0.60, 0.88, t); } m }),
        snow.perform("freeze", 2.8, 24, |t| { let punch = SM(1.06, 1.16, t); let m = b::stance(who(t, -1.45 + 1.60 * SM(0.60, 1.00, t) + 0.28 * SM(1.02, 1.16, t), 0), t, 0.55 - 0.4 * SM(0.5, 0.8, t) + 0.3 * SM(0.95, 1.1, t) * SM(1.9, 1.5, t), 30); m = b::act(m, t, [[0.0, "charge"], [0.27, "push", 0.10], [0.70, "rest", 0.22], [0.92, "wind", 0.16], [1.08, "jab", 0.08], [1.60, "rest", 0.4]]);
            m.face.orb = (0.5 + 0.8 * SM(0.0, 0.25, t)) * SM(0.36, 0.28, t); m.face.shout = SM(0.24, 0.3, t) * SM(0.7, 0.55, t) + punch * SM(1.5, 1.3, t); m = b::plus(m, "spine_02", vec3(4, 26, 0) * (punch * SM(1.6, 1.3, t))); if t > 0.64 && t < 0.96 { let step = b::run(who(t, 0, 0), t, 15.0); m.remove("foot_l"); m.remove("foot_r"); for n in ["thigh_l", "calf_l", "thigh_r", "calf_r"] { m.aim[n] = step.aim[n]; } } m }),
        snow.perform("ridge", 2.4, 24, |t| { let down = SM(0.34, 0.48, t) * SM(1.75, 1.35, t); let m = b::stance(who(t, 3.6, 180), t, 0.25 + 1.45 * down, -30); m = b::act(m, t, [[0.0, "rest"], [0.04, "lift", 0.22], [0.36, "slam", 0.12], [1.40, "rest", 0.4]]); m.face.orb = SM(0.05, 0.25, t) * SM(0.50, 0.44, t); m = b::plus(m, "spine_01", vec3(18, 0, 0) * down); m = b::plus(m, "spine_02", vec3(10, 0, 0) * down); m = b::plus(m, "head", vec3(-22, 0, 0) * down); m.face.shout = SM(0.32, 0.4, t) * SM(1.1, 0.9, t); m }),
        snow.perform("kick", 2.4, 24, |t| { let m = b::stance(who(t, 2.5, 180), t, 0.18, -30); m = b::act(m, t, [[0.0, "rest"], [0.62, "cross", 0.12]]); if t > 0.80 { m = knocked(m, t - 0.80, 2.5, 0.6, 0.55); } m }),
    ], [
        ember.perform("crate", 2.8, 24, |t| { let toss = SM(0.20, 0.32, t); let runs = t > 0.86 && t < 1.70; let m = who(t, DASH_Z(t), 0); m.move.root.x = 0.28 * SM(0.9, 1.1, t);
            if runs { m = b::run(m, t, 17.0); } else { m = b::stance(m, t, 0.10 + 0.55 * toss * SM(0.7, 0.5, t) + 0.8 * SM(0.60, 0.80, t) * SM(1.9, 1.65, t), 26); m = b::act(m, t, [[0.0, hoist()], [0.20, throw_end(), 0.11], [0.55, "burst", 0.18], [1.70, "wind"], [1.85, "rest", 0.35]]); m = b::plus(m, "spine_01", vec3(18, 0, 0) * (toss * SM(0.7, 0.45, t)) - vec3(8, 0, 0) * (1.0 - toss)); }
            m.face.aura = 2.0 * SM(0.62, 0.86, t) * SM(2.1, 1.65, t); m.face.torch = SM(0.58, 0.75, t) * SM(2.6, 2.0, t); m.face.shout = SM(0.18, 0.24, t) * SM(0.5, 0.4, t) + SM(0.65, 0.75, t) * SM(1.8, 1.5, t); m }),
        // The cold stops him in the middle of his guard.
        ember.perform("freeze", 2.8, 24, |t| { let s = fmin(t, 0.42); let m = b::stance(who(s, 1.45, 180), s, 0.20 + 0.25 * SM(0.25, 0.42, s), -26); m = b::act(m, s, [[0.0, "rest"], [0.26, "cross", 0.16]]); m.face.torch = 0.7 * SM(0.40, 0.30, t); m.face.shout = SM(0.28, 0.38, t); if t > 0.42 && t < 1.12 { m.wind = vec3(0, 0, 0); } if t > 1.12 { m = knocked(m, t - 1.12, 1.45, 1.6, 0.85); } m }),
        ember.perform("ridge", 2.4, 24, |t| { let k = since_flight(t, 0.56, 0.76); let air = SM(0.0, 0.12, k) * SM(1.0, 0.90, k); let m = b::stance(who(t, -3.4 - 1.7 * k, 0), t, 0.2 + 0.75 * SM(0.42, 0.60, t) * SM(0.70, 0.62, t) + 0.8 * SM(1.26, 1.34, t) * SM(1.75, 1.45, t), 26); m = b::act(m, t, [[0.0, "rest"], [0.60, [[0.75, 0.10, 0.10], [0.45, 0.55, 0.45], [0.3, 0.7, 0.5], [-0.6, 0, 0.3], 0.5, [-0.75, 0.10, 0.10], [-0.45, 0.55, 0.45], [-0.3, 0.7, 0.5], [0.6, 0, 0.3], 0.5], 0.16], [1.28, "rest", 0.3]]);
            if air > 0.5 { m = legs(m, [0.10, -0.35, 0.95], [0.05, -0.90, -0.35], [-0.12, -0.75, 0.60], [-0.06, -0.75, -0.65]); m = b::plus(m, "spine_01", vec3(14, 0, 0)); } m.move.root.y = 4.0 * 2.2 * k * (1.0 - k); m.face.torch = 0.5; m.face.shout = SM(0.5, 0.6, t) * SM(1.3, 1.1, t); m }),
        ember.perform("kick", 2.4, 24, |t| { let k = since_flight(t, 0.34, 0.62); let up = t > 0.34 && t < 0.95; let z = -4.6 + 6.6 * fmin(t, 0.34) + 4.35 * k; let m = who(t, z, 0);
            if up { let x = SM(0.15, 0.55, k); m = b::arms(m, "wind", [[0.55, -0.45, 0.30], [0.20, 0.45, 0.85], [0.1, 0.6, 0.75], [-0.9, 0, 0.2], 1.0, [-0.60, -0.50, -0.55], [-0.45, 0.15, 0.20], [-0.4, 0.3, 0.4], [0.9, 0, 0.1], 1.0], x); m = legs(m, lerp(vec3(0.06, -0.8, 0.5), vec3(0.10, -0.55, 0.60), x), lerp(vec3(0.05, -0.8, -0.6), vec3(0.05, -0.35, -0.95), x), lerp(vec3(-0.05, -0.3, 0.9), vec3(-0.03, -0.02, 1.0), x), lerp(vec3(-0.05, -0.9, -0.3), vec3(-0.02, 0.0, 1.0), x)); m.turn.root = [-14.0 * x, 0, 0]; m.move.root.y = 4.0 * 1.25 * k * (1.0 - k) - 0.35 * SM(0.5, 0.75, k) * SM(1.0, 0.8, k) + 0.25 * SM(0.9, 0.6, k) * x; m.turn.spine_01 = [18.0 * x, 0, 0]; m.move.pelvis = [0, 0, 0]; }
            else if t < 0.34 { m = b::run(m, t, 17.0); } else { m = b::stance(m, t, 0.2 + 0.9 * SM(1.45, 1.02, t), 26); m = b::arms(m, "wind", "rest", SM(1.0, 1.45, t)); }
            m.face.torch = 0.8; m.face.shout = SM(0.3, 0.4, t) * SM(1.2, 1.0, t); m }),
    ], [
        place.perform("crate", 2.8, 24, |t| { let m = field(t);
            if t < 0.22 { m.move.crate = vec3(0, 2.50 - 0.02 * sin(t * 20.0), -3.32); } else if t < 0.60 { let k = (t - 0.22) / 0.38; m.move.crate = vec3(0, 2.50 - 1.20 * k * k + 0.35 * sin(PI() * k), -3.25 + 5.55 * k); m.turn.crate = [150.0 * k, 20.0 * k, 0]; }
            let u = t - 0.60; for k in 0..PLANKS() { m = b::fly(m, "plank_" + k, 700 + k, vec3(0, 1.25, 2.3), vec3(0, 0.2, 1.2), u); } m = b::hit(m, vec3(0.1, 1.30, 2.35), u, 1.3); m = b::wave(m, [0, 0, -3.4], t - 0.72, 0.45, 0.4);
            for k in 0..FLAMES() { let z = -3.2 + 0.36 * k; let q = dash_since(z + 0.3, t); if q > 0.0 { m.move["trail_" + k] = vec3(0.20, -0.8 * (1.0 - b::pop(q * 1.3)), z); } } m }),
        place.perform("freeze", 2.8, 24, |t| { let m = field(t); let u = t - 0.30; if u > 0.0 && u < 0.10 { m.move.bolt = vec3(0, 1.12, -0.80 + 20.0 * u); } if u > 0.0 && u < 0.6 { for i in 0..22 { m = b::fly(m, "shard_" + (38 + i), 40 + i, vec3(0, 1.0, 0.5), vec3(0, -0.4, 2.8), u); } }
            if u > 0.08 && t < 1.12 { m.move.cage = vec3(0, 0, 1.45); m.face.cage = 0.98 * b::pop((u - 0.08) * 1.7); } m = b::hit(m, vec3(0.1, 1.15, 1.05), t - 1.12, 1.2); m = b::wave(m, [0, 0, 1.4], t - 1.12, 0.45, 0.5); if t > 1.12 { m = b::burst(m, 60, 3000, vec3(0, 1.05, 1.45), vec3(0, 0.6, 1.4), t - 1.12, 0); } m }),
        place.perform("ridge", 2.4, 24, |t| { let m = field(t); m = b::wave(m, [0, 0, 3.0], t - 0.47, 0.55, 0.45); for k in 0..CRYSTALS() { let g = b::pop((t - RIDGE_T(k)) * 1.25); if g > 0.0 { m.move["ridge_" + k] = vec3(0.06 * sin(k * 2.3), -(1.1 + 0.32 * k) * (1.0 - g), 2.65 - 0.48 * k); m.turn["ridge_" + k] = [0, 180, 0]; } let q = t - RIDGE_T(k); if q > 0.0 { m = b::burst(m, 4, 5000 + 10 * k, vec3(0, 0.5 + 0.15 * k, 2.4 - 0.48 * k), vec3(0, 0.2, -1.6), q, 4 * k); } } m }),
        // The ridge of the move before still stands behind him.
        place.perform("kick", 2.4, 24, |t| { let m = field(t); m.move.boulder = vec3(-0.05, 0.58, -0.95); for k in 0..CRYSTALS() { m.move["ridge_" + k] = vec3(-1.45, 0, 7.7 - 0.48 * k); m.turn["ridge_" + k] = [0, 180, 0]; } m = b::hit(m, vec3(0.12, 1.30, 2.15), t - 0.80, 1.4); m = b::wave(m, [0, 0, 1.9], t - 0.98, 0.45, 0.5); for i in 0..14 { m = b::fly(m, "shard_" + i, 90 + i, vec3(-0.6, 0.9, 3.6), vec3(0, 0.2, 0.4), t - 1.05); } m }),
    ]] }
const HOT = [1.0, 0.55, 0.20]; const COLD = [0.35, 0.85, 1.0];
const STAGE = b::STAGE + #{ camera: #{ from: [5.0, 1.25, 0.4], to: [0, 1.15, 0.4], fov: 40 } };
// The original shows 24 m across the screen: a fighter is 7.5 percent of the width. The camera keeps that scale.
const FILM = #{ fps: 24, shots: [
    #{ clip: "crate", at: 0.0, seconds: 2.6, stage: #{ camera: #{ from: [21.0, 3.6, 0.3], to: [0, 2.7, 0.3], fov: 27 } }, end: #{ camera: #{ from: [20.4, 3.5, 0.7], to: [0, 2.7, 0.7] } } },
    #{ clip: "freeze", at: 0.0, seconds: 2.6, stage: #{ camera: #{ from: [21.0, 3.6, 0.3], to: [0, 2.7, 0.3], fov: 27 }, lamps: [#{ at: [0.4, 1.1, 0.4], color: COLD, power: 0.7, reach: 0.8 }] }, end: #{ camera: #{ from: [20.4, 3.5, 0.6], to: [0, 2.7, 0.6] }, lamps: [#{ power: 0.0 }] } },
    #{ clip: "ridge", at: 0.0, seconds: 2.2, stage: #{ camera: #{ from: [21.0, 3.6, 0.0], to: [0, 2.7, 0.0], fov: 27 } }, end: #{ camera: #{ from: [20.4, 3.5, -0.4], to: [0, 2.7, -0.4] } } },
    #{ clip: "kick", at: 0.0, seconds: 2.2, stage: #{ camera: #{ from: [21.0, 3.6, 0.0], to: [0, 2.7, 0.0], fov: 27 } }, end: #{ camera: #{ from: [20.4, 3.5, 0.6], to: [0, 2.7, 0.6] } } },
] };
