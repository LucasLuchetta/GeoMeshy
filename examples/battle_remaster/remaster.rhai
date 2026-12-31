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
fn build_animations(actors) { let moves = k::build_animations([actors[0], actors[1], actors[2]]); moves + [["crate", "freeze", "ridge", "kick"].map(|n| actors[3].perform(n, 4.8, 12, |t| #{ move: #{} }))] }
const HOT = [1.0, 0.45, 0.14]; const COLD = [0.25, 0.75, 1.0];
const STAGE = v::STAGE + #{ fires: v::STAGE.fires + [#{ on: "torch", light: 0.35, sparks: 8, lick: 1.5 }, #{ on: "aura", light: 0.6, sparks: 26, lick: 1.7 }, #{ on: "trail", light: 0.4, sparks: 6, lick: 1.4 }] };
// Few cameras, each with one slow move, so the acting is what moves.
const FILM = #{ fps: 60, shots: [
    #{ clip: "crate", at: 0.0, seconds: 2.0, stage: #{ camera: #{ from: [5.4, 0.60, -2.2], to: [0, 1.55, -2.3], fov: 44 } }, end: #{ camera: #{ from: [4.6, 0.55, 1.8], to: [0, 1.20, 2.3] } } },
    #{ clip: "crate", at: 2.0, seconds: 2.4, stage: #{ camera: #{ from: [4.6, 0.50, -2.4], to: [0, 1.10, -2.6], fov: 44 } }, end: #{ camera: #{ from: [4.8, 0.50, 4.6], to: [0, 1.15, 4.8] } } },
    #{ clip: "freeze", at: 0.0, seconds: 1.9, stage: #{ camera: #{ from: [4.0, 0.65, -1.0], to: [0, 1.15, -0.8], fov: 43 } }, end: #{ camera: #{ from: [3.8, 0.55, 0.5], to: [0, 1.15, 0.6] } } },
    #{ clip: "freeze", at: 1.9, seconds: 2.4, stage: #{ camera: #{ from: [3.7, 0.45, 0.2], to: [0, 1.20, 0.5], fov: 44 } }, end: #{ camera: #{ from: [4.4, 0.50, 1.2], to: [0, 1.05, 1.5] } } },
    #{ clip: "ridge", at: 0.0, seconds: 1.1, stage: #{ camera: #{ from: [3.4, 0.55, 2.4], to: [0, 1.30, 3.4], fov: 43 } }, end: #{ camera: #{ from: [3.2, 0.50, 2.0], to: [0, 1.05, 3.1] } } },
    #{ clip: "ridge", at: 1.1, seconds: 2.5, stage: #{ camera: #{ from: [5.4, 0.45, -4.2], to: [0, 1.30, -2.0], fov: 49 } }, end: #{ camera: #{ from: [5.8, 0.50, -4.4], to: [0, 1.30, -3.2] } } },
    #{ clip: "kick", at: 0.1, seconds: 1.6, stage: #{ camera: #{ from: [5.0, 0.50, -4.6], to: [0, 1.20, -5.0], fov: 46 } }, end: #{ camera: #{ from: [4.6, 0.55, 1.6], to: [0, 1.50, 1.6] } } },
    #{ clip: "kick", at: 1.7, seconds: 1.9, stage: #{ camera: #{ from: [4.6, 0.55, 1.6], to: [0, 1.50, 1.6], fov: 46 } }, end: #{ camera: #{ from: [4.4, 0.55, 2.2], to: [0, 1.10, 2.6] } } },
] };
