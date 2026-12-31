// Fire against ice, cut for impact: the clips of battle.rhai and takes.rhai under a stormy sunset, seen low and close.
// Frames: geomeshy film examples/battle_remaster/trailer.rhai -o FRAMES --size 960x540 --ss 1
// Then:   python3 examples/battle_remaster/impact.py FRAMES out.mp4   (shake, speed lines, impact frames, titles)
import "battle" as b;
import "takes" as k;
const TITLE = "Fire against ice: trailer";
const STYLE = "anime";
export const MATERIALS = b::MATERIALS;
fn build() { b::build() }
fn build_skin() { b::build_skin() + [k::take_props(false)] }
fn build_animations(actors) { let one = b::build_animations([actors[0], actors[1], actors[2]]); let two = k::build_animations([actors[0], actors[1], actors[3]]); let rest = ["freeze", "kick"].map(|n| actors[2].perform(n, 2.8, 24, |t| b::world(t))); [one[0] + two[0], one[1] + two[1], one[2] + rest, two[2]] }
const HOT = [1.0, 0.50, 0.16]; const COLD = [0.30, 0.80, 1.0];
const STAGE = b::STAGE + #{ camera: #{ from: [6.0, 0.4, 0], to: [0, 1.3, 0], fov: 40 },
    key: #{ dir: [0.75, 0.42, 0.45], color: [1.0, 0.88, 0.80], power: 1.12 }, ambient: [0.36, 0.34, 0.58],
    rims: [#{ dir: [-0.6, 0.35, 0.8], color: [1.0, 0.46, 0.18], power: 1.3 }, #{ dir: [-0.6, 0.45, -0.8], color: [0.35, 0.75, 1.0], power: 1.2 }],
    sky: #{ top: [0.09, 0.09, 0.24], horizon: [0.98, 0.42, 0.26], smoke: #{ color: [0.62, 0.26, 0.36], power: 1.0, size: 1.0, seed: 4 } },
    shafts: #{ dir: [-0.62, 0.95, -0.55], color: [1.0, 0.55, 0.30], power: 0.45, reach: 1.5, seed: 3 }, fog: #{ color: [0.62, 0.30, 0.36], near: 9, far: 120 },
    sparks: #{ count: 160, color: [1.0, 0.62, 0.25], size: 0.010, low: [-4, 0.1, -5], high: [3, 4, 5], seed: 3 },
    post: #{ bloom: 1.3, vignette: 0.5, line: 1.3, plain: ["grass", "leaf", "petal", "hill", "mist", "ground", "bark"] } };
const FILM = #{ fps: 24, shots: [
    // 0-2: the two and the distance between them.
    #{ clip: "stare", at: 1.70, seconds: 1.0, stage: #{ camera: #{ from: [1.15, 0.95, 1.75], to: [0, 1.50, 2.70], fov: 40 } }, end: #{ camera: #{ from: [0.85, 1.10, 1.95], to: [0, 1.56, 2.70] } } },
    #{ clip: "stare", at: 3.10, seconds: 1.0, stage: #{ camera: #{ from: [1.15, 0.95, -1.75], to: [0, 1.50, -2.70], fov: 40 } }, end: #{ camera: #{ from: [0.85, 1.10, -1.95], to: [0, 1.56, -2.70] } } },
    #{ clip: "stare", at: 4.00, seconds: 0.75, stage: #{ camera: #{ from: [6.4, 0.30, 0.0], to: [0, 1.5, 0], fov: 46 } }, end: #{ camera: #{ from: [4.6, 0.30, 0] } } },
    // 3-5: spikes out of the ground, the run through them, the punch.
    #{ clip: "dash", at: 0.40, seconds: 0.60, stage: #{ camera: #{ from: [1.5, 0.35, -1.0], to: [0, 0.95, -2.7], fov: 52 } }, end: #{ camera: #{ from: [1.9, 0.30, -0.4], to: [0, 0.80, -2.3] } } },
    #{ clip: "dash", at: 0.92, seconds: 1.05, speed: 0.70, stage: #{ camera: #{ from: [1.9, 0.35, 0.5], to: [0, 1.05, 2.5], fov: 58 } }, end: #{ camera: #{ from: [1.9, 0.35, -2.7], to: [0, 1.05, -0.9] } } },
    #{ clip: "dash", at: 1.64, seconds: 0.85, speed: 0.38, stage: #{ camera: #{ from: [1.9, 0.75, -1.2], to: [0, 1.25, -2.0], fov: 50 } }, end: #{ camera: #{ from: [2.3, 0.65, -1.4], to: [0, 1.25, -2.2] } } },
    // 6-8: trade of blows.
    #{ clip: "melee", at: 0.10, seconds: 0.38, stage: #{ camera: #{ from: [1.5, 1.05, 1.0], to: [0, 1.30, -0.3], fov: 50 } }, end: #{ camera: #{ from: [1.4, 1.10, 0.6] } } },
    #{ clip: "melee", at: 0.58, seconds: 0.38, stage: #{ camera: #{ from: [1.5, 0.90, -1.6], to: [0, 1.30, -0.3], fov: 50 } }, end: #{ camera: #{ from: [1.4, 0.95, -1.3] } } },
    #{ clip: "melee", at: 1.18, seconds: 0.70, speed: 0.55, stage: #{ camera: #{ from: [1.9, 0.35, -0.9], to: [0, 1.15, 0.0], fov: 54 } }, end: #{ camera: #{ from: [2.2, 0.35, -0.5], to: [0, 1.15, 0.3] } } },
    // 9-10: jump kick over the boulder.
    #{ clip: "kick", at: 0.34, seconds: 0.65, speed: 0.75, stage: #{ camera: #{ from: [2.1, 0.30, 1.0], to: [0, 1.30, -1.8], fov: 56 } }, end: #{ camera: #{ from: [2.1, 0.30, 1.7], to: [0, 1.65, 0.9] } } },
    #{ clip: "kick", at: 0.77, seconds: 0.85, speed: 0.36, stage: #{ camera: #{ from: [2.2, 0.80, 1.7], to: [0, 1.40, 2.0], fov: 52 } }, end: #{ camera: #{ from: [2.6, 0.60, 1.9], to: [0, 1.25, 2.4] } } },
    // 11-13: frozen, a breath, broken.
    #{ clip: "freeze", at: 0.16, seconds: 0.45, stage: #{ camera: #{ from: [1.4, 0.80, -0.2], to: [0, 1.25, 1.3], fov: 54 } }, end: #{ camera: #{ from: [1.6, 0.70, 0.0] } } },
    #{ clip: "freeze", at: 0.52, seconds: 0.60, speed: 0.6, stage: #{ camera: #{ from: [2.1, 0.55, 0.7], to: [0, 1.15, 1.45], fov: 48 } }, end: #{ camera: #{ from: [1.7, 0.75, 0.9], to: [0, 1.30, 1.45] } } },
    #{ clip: "freeze", at: 1.05, seconds: 0.95, speed: 0.38, stage: #{ camera: #{ from: [2.4, 0.45, 0.4], to: [0, 1.25, 1.0], fov: 54 } }, end: #{ camera: #{ from: [3.0, 0.40, 0.8], to: [0, 1.45, 1.5] } } },
    // 14-18: both load, the beams meet, everything blows up.
    #{ clip: "clash", at: 0.80, seconds: 0.60, stage: #{ camera: #{ from: [1.5, 0.60, 1.9], to: [0, 1.25, 2.9], fov: 48 }, lamps: [#{ at: [0.4, 0.9, 2.6], color: HOT, power: 0.4, reach: 0.9 }] }, end: #{ camera: #{ from: [1.2, 0.70, 2.0] }, lamps: [#{ power: 1.4 }] } },
    #{ clip: "clash", at: 0.95, seconds: 0.60, stage: #{ camera: #{ from: [1.5, 0.60, -1.9], to: [0, 1.25, -2.9], fov: 48 }, lamps: [#{ at: [0.4, 0.9, -2.6], color: COLD, power: 0.4, reach: 0.9 }] }, end: #{ camera: #{ from: [1.2, 0.70, -2.0] }, lamps: [#{ power: 1.4 }] } },
    #{ clip: "clash", at: 1.52, seconds: 1.10, stage: #{ camera: #{ from: [3.9, 0.35, 0.0], to: [0, 1.30, 0], fov: 56 }, lamps: [#{ at: [0.5, 1.2, 1.4], color: HOT, power: 1.6, reach: 1.4 }, #{ at: [0.5, 1.2, -1.4], color: COLD, power: 1.6, reach: 1.4 }] }, end: #{ camera: #{ from: [3.3, 0.35, 0.0] } } },
    #{ clip: "clash", at: 3.20, seconds: 0.60, stage: #{ camera: #{ from: [0.95, 1.55, 4.1], to: [-0.1, 1.2, 0.6], fov: 56 }, lamps: [#{ at: [0.4, 1.2, 1.6], color: HOT, power: 1.6, reach: 1.3 }] }, end: #{ camera: #{ from: [0.85, 1.50, 3.8] } } },
    #{ clip: "clash", at: 4.28, seconds: 1.60, speed: 0.72, stage: #{ camera: #{ from: [4.4, 0.35, 0], to: [0, 1.60, 0], fov: 54 }, lamps: [#{ at: [0.6, 1.2, 0.3], color: HOT, power: 1.8, reach: 2.6 }, #{ at: [0.6, 1.0, -1.5], color: COLD, power: 1.0, reach: 1.6 }] }, end: #{ camera: #{ from: [7.0, 0.45, 0], to: [0, 1.9, 0] } } },
    // 19: what is left; the title goes over it.
    #{ clip: "after", at: 2.60, seconds: 2.20, stage: #{ camera: #{ from: [5.2, 0.40, 0], to: [0, 1.75, 0], fov: 46 } }, end: #{ camera: #{ from: [5.9, 0.45, 0] } } },
] };
