// The four moves of the original in their own place, seen low and close.
// Frames: geomeshy film examples/battle_remaster/remaster.rhai -o FRAMES --size 1280x720 --ss 1
// Then:   python3 examples/battle_remaster/before_after.py ORIGINAL.mp4 FRAMES out.mp4
import "battle" as b;
import "takes" as k;
import "volcano" as v;
const TITLE = "Before and after";
const STYLE = "anime";
export const MATERIALS = b::MATERIALS + v::MATERIALS;
fn build() { v::build() }
fn build_skin() { let still = #{}; for n in v::SCENES() { still[n] = "root"; } b::fighters() + [k::take_props(false), human(#{ height: 1.7 }).puppet(v::scene(), #{ materials: global::MATERIALS, hold: still })] }
fn build_animations(actors) { let moves = k::build_animations([actors[0], actors[1], actors[2]]); moves + [["crate", "freeze", "ridge", "kick"].map(|n| actors[3].perform(n, 2.8, 24, |t| #{ move: #{} }))] }
const HOT = [1.0, 0.45, 0.14]; const COLD = [0.25, 0.75, 1.0];
const STAGE = v::STAGE + #{ fires: v::STAGE.fires + [#{ on: "torch", light: 0.35, sparks: 8, lick: 1.5 }, #{ on: "aura", light: 0.6, sparks: 26, lick: 1.7 }, #{ on: "trail", light: 0.4, sparks: 6, lick: 1.4 }] };
const FILM = #{ fps: 24, shots: [
    // Crate thrown, hit, run in flames, what is left.
    #{ clip: "crate", at: 0.02, seconds: 0.50, speed: 0.8, stage: #{ camera: #{ from: [2.9, 0.40, -1.5], to: [0, 1.60, -3.0], fov: 54 } }, end: #{ camera: #{ from: [2.6, 0.45, -1.2] } } },
    #{ clip: "crate", at: 0.42, seconds: 0.90, speed: 0.42, stage: #{ camera: #{ from: [2.8, 0.60, 1.2], to: [0, 1.35, 2.5], fov: 50 } }, end: #{ camera: #{ from: [3.1, 0.50, 1.5], to: [0, 1.35, 2.8] } } },
    #{ clip: "crate", at: 0.74, seconds: 1.15, speed: 0.85, stage: #{ camera: #{ from: [2.5, 0.40, -2.2], to: [0, 1.05, -3.2], fov: 55 } }, end: #{ camera: #{ from: [2.8, 0.40, 3.6], to: [0, 1.0, 4.3] } } },
    #{ clip: "crate", at: 1.72, seconds: 0.70, stage: #{ camera: #{ from: [6.8, 0.45, 1.0], to: [0, 1.75, 1.6], fov: 48 } }, end: #{ camera: #{ from: [6.3, 0.45, 1.2] } } },
    // Cold blast, closed in ice, broken with a punch.
    #{ clip: "freeze", at: 0.05, seconds: 0.40, stage: #{ camera: #{ from: [1.9, 0.60, -0.2], to: [0, 1.15, -1.4], fov: 48 }, lamps: [#{ at: [0.5, 1.0, -1.0], color: COLD, power: 1.0, reach: 0.9 }] }, end: #{ camera: #{ from: [1.7, 0.60, 0.0] } } },
    #{ clip: "freeze", at: 0.28, seconds: 0.80, speed: 0.6, stage: #{ camera: #{ from: [2.9, 0.50, 0.4], to: [0, 1.15, 1.2], fov: 50 }, lamps: [#{ at: [0.8, 0.8, 0.8], color: COLD, power: 0.8, reach: 1.2 }] }, end: #{ camera: #{ from: [2.5, 0.60, 0.8], to: [0, 1.20, 1.4] } } },
    #{ clip: "freeze", at: 0.98, seconds: 1.00, speed: 0.40, stage: #{ camera: #{ from: [2.7, 0.45, 0.0], to: [0, 1.25, 0.9], fov: 52 } }, end: #{ camera: #{ from: [3.3, 0.40, 0.6], to: [0, 1.50, 1.6] } } },
    #{ clip: "freeze", at: 1.72, seconds: 0.50, stage: #{ camera: #{ from: [4.8, 0.40, 1.0], to: [0, 1.35, 1.5], fov: 46 } }, end: #{ camera: #{ from: [4.5, 0.40, 1.0] } } },
    // Fist on the ground, the ridge comes at the camera, he leaps over.
    #{ clip: "ridge", at: 0.08, seconds: 0.50, stage: #{ camera: #{ from: [2.2, 0.45, 2.1], to: [0, 1.25, 3.4], fov: 50 } }, end: #{ camera: #{ from: [2.0, 0.40, 2.2], to: [0, 0.95, 3.3] } } },
    #{ clip: "ridge", at: 0.48, seconds: 1.05, speed: 0.75, stage: #{ camera: #{ from: [2.7, 0.35, -1.5], to: [0, 1.15, 1.6], fov: 56 } }, end: #{ camera: #{ from: [4.4, 0.40, -3.2], to: [0, 1.85, -0.9] } } },
    #{ clip: "ridge", at: 1.28, seconds: 0.70, stage: #{ camera: #{ from: [7.6, 0.50, -1.0], to: [0, 1.95, -0.6], fov: 48 } }, end: #{ camera: #{ from: [7.0, 0.50, -1.0] } } },
    // Jump kick over the boulder.
    #{ clip: "kick", at: 0.20, seconds: 0.55, speed: 0.9, stage: #{ camera: #{ from: [2.5, 0.35, 0.6], to: [0, 1.45, -1.9], fov: 54 } }, end: #{ camera: #{ from: [2.7, 0.35, 1.3], to: [0, 1.80, 0.0] } } },
    #{ clip: "kick", at: 0.68, seconds: 1.00, speed: 0.38, stage: #{ camera: #{ from: [3.0, 0.60, 0.9], to: [0, 1.50, 1.6], fov: 50 } }, end: #{ camera: #{ from: [3.4, 0.45, 1.4], to: [0, 1.35, 2.3] } } },
    #{ clip: "kick", at: 1.12, seconds: 1.10, stage: #{ camera: #{ from: [5.6, 0.45, 1.2], to: [0, 1.55, 1.6], fov: 48 } }, end: #{ camera: #{ from: [4.8, 0.45, 1.4], to: [0, 1.45, 1.8] } } },
] };
