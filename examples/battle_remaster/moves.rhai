// Range of motion of both skeletons: the poses that break bad skinning, one after the other.
// Numbers: geomeshy flex examples/battle_remaster/moves.rhai
// Pictures: geomeshy film examples/battle_remaster/moves.rhai -o out/moves --at 0.5,1.5,2.5
import "caped" as ice;
import "blonde" as fire;
const TITLE = "Range of motion";
export const MATERIALS = ice::MATERIALS + fire::MATERIALS;
fn build_skin() { let a = ice::person(); let b = fire::person();
    [a.human.puppet(a.objects, #{ materials: global::MATERIALS, hold: #{ head: "head" }, on: ice::ice_on(), loose: ice::ice_chains(a), shapes: a.faces }), b.human.puppet(b.objects, #{ materials: global::MATERIALS, hold: #{ head: "head" }, on: fire::fire_on(), loose: fire::fire_chains(b), shapes: b.faces })] }
fn build() { ice::person().objects }
fn MOVES() { let fist = |s| #{ fingers: [0, 0.3, 1], palm: [-s, 0, 0], curl: 1.0 }; let open = |s, f| #{ fingers: f, palm: [0, -0.2, 1], curl: 0.0 }; [
    // Guard, straight punch, uppercut, both arms up.
    #{ aim: #{ upperarm_l: [0.45, -0.75, 0.45], lowerarm_l: [-0.2, 0.7, 0.7], upperarm_r: [-0.45, -0.75, 0.45], lowerarm_r: [0.2, 0.7, 0.7] }, hand_l: fist.call(1), hand_r: fist.call(-1), foot_l: #{ at: [0.06, 0, 0.22] }, foot_r: #{ at: [-0.06, 0, -0.22], pitch: 14 }, move: #{ pelvis: [0, -0.10, 0] } },
    #{ aim: #{ upperarm_l: [0.45, -0.75, 0.2], lowerarm_l: [-0.2, 0.7, 0.7], upperarm_r: [0.05, 0, 1], lowerarm_r: [0.05, 0, 1] }, turn: #{ spine_01: [6, 18, 0], spine_02: [4, 20, 0] }, hand_l: fist.call(1), hand_r: #{ fingers: [0, 0, 1], palm: [0, -1, 0], curl: 1.0 }, foot_l: #{ at: [0.06, 0, 0.35] }, foot_r: #{ at: [-0.06, 0, -0.35], pitch: 30 }, move: #{ pelvis: [0, -0.16, 0.05] } },
    #{ aim: #{ upperarm_l: [0.7, -0.6, -0.3], lowerarm_l: [0.3, -0.3, 0.9], upperarm_r: [-0.1, 0.55, 0.8], lowerarm_r: [0.05, 1, 0.1] }, turn: #{ spine_02: [-12, 22, 0], head: [-14, 0, 0] }, hand_l: fist.call(1), hand_r: #{ fingers: [0, 1, 0], palm: [0, 0, -1], curl: 1.0 }, foot_l: #{ at: [0.05, 0, 0.2] }, foot_r: #{ at: [-0.05, 0, -0.2], pitch: 20 } },
    #{ aim: #{ upperarm_l: [0.35, 0.95, 0], lowerarm_l: [0.1, 1, 0], upperarm_r: [-0.35, 0.95, 0], lowerarm_r: [-0.1, 1, 0] }, hand_l: open.call(1, [0, 1, 0]), hand_r: open.call(-1, [0, 1, 0]) },
    // Kicks: front, high side, knee.
    #{ aim: #{ upperarm_l: [0.6, -0.5, 0.4], lowerarm_l: [0, 0.4, 0.9], upperarm_r: [-0.6, -0.6, -0.3], lowerarm_r: [-0.2, 0.1, 0.9], thigh_r: [-0.05, 0.15, 1], calf_r: [-0.05, 0.1, 1] }, turn: #{ spine_01: [-14, 0, 0] }, hand_l: fist.call(1), hand_r: fist.call(-1), foot_l: #{} },
    #{ aim: #{ upperarm_l: [0.8, -0.3, 0.3], lowerarm_l: [0.2, 0.5, 0.8], upperarm_r: [-0.6, -0.7, 0], lowerarm_r: [-0.2, 0.2, 0.9], thigh_l: [0.85, 0.5, 0.2], calf_l: [0.8, 0.6, 0.1] }, turn: #{ pelvis: [0, 0, 18], spine_01: [0, 0, 14] }, hand_l: fist.call(1), hand_r: fist.call(-1), foot_r: #{} },
    #{ aim: #{ upperarm_l: [0.5, -0.8, 0.3], lowerarm_l: [0, -0.2, 1], upperarm_r: [-0.5, -0.8, 0.3], lowerarm_r: [0, -0.2, 1], thigh_l: [0.05, 0.35, 0.95], calf_l: [0.02, -0.95, -0.25] }, hand_l: fist.call(1), hand_r: fist.call(-1), foot_r: #{ pitch: 25 } },
    // Deep crouch, long lunge, bow, back bend, knock-down curl.
    #{ aim: #{ upperarm_l: [0.5, -0.7, 0.5], lowerarm_l: [-0.1, 0.1, 1], upperarm_r: [-0.5, -0.7, 0.5], lowerarm_r: [0.1, 0.1, 1] }, turn: #{ spine_01: [18, 0, 0], head: [-14, 0, 0] }, hand_l: fist.call(1), hand_r: fist.call(-1), foot_l: #{ at: [0.10, 0, 0.12], yaw: 20 }, foot_r: #{ at: [-0.10, 0, -0.10], pitch: 35, yaw: -20 }, move: #{ pelvis: [0, -0.46, 0] } },
    #{ aim: #{ upperarm_l: [0.9, 0, 0.3], lowerarm_l: [0.9, 0.1, 0.3], upperarm_r: [-0.9, 0, -0.3], lowerarm_r: [-0.9, 0.1, -0.3] }, hand_l: open.call(1, [1, 0, 0.2]), hand_r: open.call(-1, [-1, 0, -0.2]), foot_l: #{ at: [0.02, 0, 0.62] }, foot_r: #{ at: [-0.02, 0, -0.55], pitch: 45 }, move: #{ pelvis: [0, -0.34, 0.05] } },
    #{ aim: #{ upperarm_l: [0.3, -1, 0.2], lowerarm_l: [0, -0.8, 0.6], upperarm_r: [-0.3, -1, 0.2], lowerarm_r: [0, -0.8, 0.6] }, turn: #{ spine_01: [30, 0, 0], spine_02: [22, 0, 0], neck_01: [15, 0, 0] }, hand_l: fist.call(1), hand_r: fist.call(-1), foot_l: #{}, foot_r: #{}, move: #{ pelvis: [0, -0.06, -0.08] } },
    #{ aim: #{ upperarm_l: [0.9, -0.2, -0.5], lowerarm_l: [0.8, 0.2, -0.2], upperarm_r: [-0.9, -0.2, -0.5], lowerarm_r: [-0.8, 0.2, -0.2] }, turn: #{ spine_01: [-20, 0, 0], spine_02: [-20, 0, 0], head: [-16, 0, 0] }, hand_l: open.call(1, [0.8, 0.5, 0]), hand_r: open.call(-1, [-0.8, 0.5, 0]), foot_l: #{ at: [0.05, 0, 0.15] }, foot_r: #{ at: [-0.05, 0, -0.15] }, move: #{ pelvis: [0, -0.08, 0] } },
    #{ aim: #{ upperarm_l: [-0.2, -0.3, 0.9], lowerarm_l: [-0.8, 0.5, 0.3], upperarm_r: [0.2, -0.4, 0.9], lowerarm_r: [0.8, 0.4, 0.3] }, turn: #{ spine_02: [14, -30, 0], head: [0, 40, 0] }, hand_l: fist.call(1), hand_r: fist.call(-1), foot_l: #{ at: [0.05, 0, 0.1] }, foot_r: #{ at: [-0.05, 0, -0.2], pitch: 15 }, move: #{ pelvis: [0, -0.12, 0] } },
] }
// From one pose to the next in a third of a second, as fast as real attacks; then it holds.
fn between(a, b, k) { let m = b; for part in ["aim", "turn", "move"] { let x = if part in a { a[part] } else { #{} }; let y = if part in b { b[part] } else { #{} }; let out = #{}; for n in x.keys() + y.keys() { let u = if n in x { vec3(x[n]) } else if part == "aim" { vec3(y[n]) } else { vec3(0, 0, 0) }; let v = if n in y { vec3(y[n]) } else if part == "aim" { continue; } else { vec3(0, 0, 0) }; if part == "aim" { u = normalize(u); v = normalize(v); } out[n] = lerp(u, v, k); } m[part] = out; } m }
// shift puts the two fighters side by side.
fn play(skin, shift) { let all = MOVES(); skin.perform("range", all.len(), 24, |t| { let i = fmin(floor(t), all.len() - 1.0).to_int(); let m = between(all[if i > 0 { i - 1 } else { 0 }], all[i], smoothstep(0.0, 0.33, t - i)); m.move.root = [shift, 0, 0]; m }) }
fn build_animations(actors) { [[play(actors[0], -0.95)], [play(actors[1], 0.95)]] }
const STAGE = #{ size: [1200, 700], camera: #{ from: [2.6, 1.5, 5.6], to: [0, 0.95, 0], fov: 26 }, key: #{ dir: [0.4, 0.8, 0.7] }, ambient: [0.62, 0.64, 0.72], sky: #{ top: [0.62, 0.66, 0.74], horizon: [0.84, 0.86, 0.90] }, floor: #{ color: [0.55, 0.57, 0.62], mirror: 0, ripple: 0 }, fog: #{ color: [0.84, 0.86, 0.9], near: 20, far: 80 } };
const FILM = #{ fps: 12, shots: [#{ clip: "range", seconds: 12.0 }] };
