// Busts of the human base: shapes that change who it is, then expressions.
// Expressions stay out of the rest shape, so any of them can also be a `shapes` entry of
// h.puppet(): build the same object again with another face and give it a name.
const TITLE = "Faces of the human base";
const VIEWS = ["front", "side"];
const MATERIALS = #{
    skin:  #{ color: 0xd9a27e, roughness: 0.6 },
    white: #{ color: 0xf4f1ec, roughness: 0.3 },
    iris:  #{ color: 0x5a3a24, roughness: 0.2 },
    pupil: #{ color: 0x100c0a, roughness: 0.1 },
    cloth: #{ color: 0x34343c, roughness: 0.8 },
};
fn CELLS() { [
    [#{}, #{ african: 1.0, upper_lip: 0.3 }, #{ asian: 1.0, face_round: 0.4 }, #{ age: 1.0 }, #{ male: 1.0, jaw: 0.8, face_square: 0.6, brow_height: -0.5 }, #{ face_triangular: 0.7, eyes: 0.8, ears_pointed: 1.0, ears_long: 1.0, nose_tip: 0.6 }],
    [#{ eyeBlink: 1.0 }, #{ eyeBlinkLeft: 1.0, mouthSmileLeft: 0.7 }, #{ mouthSmile: 0.8, cheekSquint: 0.6, eyeSquint: 0.4 }, #{ browDown: 1.0, noseSneer: 0.7, mouthFrown: 0.6 }, #{ jawOpen: 0.6, eyeWide: 0.9, browInnerUp: 1.0, browOuterUp: 0.8 }, #{ eyeLookOutLeft: 0.8, eyeLookInRight: 0.8, mouthPucker: 0.7 }],
] }
fn bust(name, options, at) {
    let h = human(options); let o = object(name); let to = #{ at: at };
    let neck = h.rest_joint("neck_01").y; let low = neck - 0.10;
    let within = |p| fmin(p.y - low, 0.150 - abs(p.x));
    o.mesh(h.garment(|p, region| within.call(p), #{ gap: 0.0, thickness: 0, smooth: 0, color: 0xffffff }), "skin", to);
    o.mesh(h.garment(|p, region| fmin(within.call(p), neck - 0.005 - p.y), #{ gap: 0.004, thickness: 0.003, color: 0xffffff }), "cloth", to);
    // Eyeballs come white: the iris is a cap that follows the gaze.
    o.mesh(h.body(0xffffff).layer("eyes"), "white", to);
    for s in ["l", "r"] {
        let e = h.eye(s); let r = e.radius * 1.02; let turn = facing(e.gaze, [0, 1, 0]);
        let cap = |r, to| linspace(to, 0.0, 7).map(|a| [r * fmax(0.0, sin(a)), r * cos(a)]);
        o.lathe(cap.call(r, 0.44), "iris", #{ at: e.center + vec3(at[0], at[1], at[2]), rot: turn, segs: 24 });
        o.lathe(cap.call(r * 1.01, 0.18), "pupil", #{ at: e.center + vec3(at[0], at[1], at[2]), rot: turn, segs: 16 });
    }
    o.finish(#{ ao: 0.5, ao_distance: 0.05 })
}
fn build() {
    let list = []; let rows = CELLS();
    for r in 0..rows.len() { for c in 0..rows[r].len() {
        let o = if r == 0 { rows[r][c] } else { #{ face: rows[r][c] } };
        list.push(bust("bust_" + r + "_" + c, #{ height: 1.68 } + o, [c * 0.34, -r * 0.42, 0]));
    } }
    list
}
