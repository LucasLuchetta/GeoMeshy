// Opt-in higher sampling budget; no automatic topology repair or reduction.
// Continuous stylized anatomy study; no imported mesh, no clothing or rig.
const TITLE = "Graph skin - stylized humanoid HQ";
const STYLE = "toon";

fn build() {
    let g = skeleton_graph();
    g.node("pelvis", [0,0.91,0], 0.12, 1.35, 0.85);
    g.node("waist", [0,1.07,0], 0.105, 1.1, 0.75);
    g.node("chest", [0,1.25,0], 0.14, 1.38, 0.85);
    g.node("neck", [0,1.43,0], 0.055);
    g.node("jaw", [0,1.52,0.015], 0.083, 1.1, 0.85);
    g.node("cranium", [0,1.64,0], 0.123, 0.92, 0.95);
    g.chain(["pelvis","waist","chest","neck","jaw","cranium"]);

    g.node("shoulder", [0.19,1.33,0], 0.071, 1.05, 0.95);
    g.node("biceps", [0.29,1.24,0], 0.061, 1.0, 0.9);
    g.node("elbow", [0.40,1.14,0], 0.042);
    g.node("forearm", [0.48,1.06,0.018], 0.046, 1.0, 0.85);
    g.node("wrist", [0.58,0.97,0.022], 0.028);
    g.node("palm", [0.62,0.93,0.026], 0.039, 1.05, 0.60);
    g.chain(["chest","shoulder","biceps","elbow","forearm","wrist","palm"]);

    g.node("hip", [0.12,0.88,0], 0.10, 1.0, 0.93);
    g.node("thigh", [0.135,0.72,0.008], 0.094, 0.9, 1.0);
    g.node("knee", [0.14,0.48,0.025], 0.056, 1.0, 0.9);
    g.node("calf", [0.145,0.36,-0.02], 0.065, 0.8, 1.0);
    g.node("ankle", [0.15,0.12,0], 0.034);
    g.node("heel", [0.15,0.066,0], 0.042);
    g.node("toe", [0.15,0.054,0.105], 0.043, 1.05, 0.7);
    g.chain(["pelvis","hip","thigh","knee","calf","ankle","heel","toe"]);
    g.mirror_x();

    g.skin_wrap(#{resolution:0.015, smoothness:0.024, samples:4,
        relax:2, max_triangles:250000, max_cells:4000000,
        sampling_budget:1200000000, color:0xc99879})
}
