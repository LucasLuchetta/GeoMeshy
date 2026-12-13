// Node-and-edge modeling: a symmetric torso with arms, built from a skeleton graph.
// Nodes carry a radius plus width/depth multipliers; Catmull-Rom interpolation keeps
// limbs smooth between nodes. Branches (fingers, wings, tails) are just more edges.
const TITLE = "Skeleton graph torso and arms";
const STYLE = "toon";

fn build() {
    let g = skeleton_graph();
    g.node("pelvis",   [0, 0.90, 0],    0.15, 1.2, 0.8);
    g.node("waist",    [0, 1.04, 0],    0.12, 1.0, 0.75);
    g.node("chest",    [0, 1.25, 0],    0.19, 1.2, 0.8);
    g.node("neck",     [0, 1.43, 0],    0.06);
    g.node("head",     [0, 1.58, 0],    0.12, 0.9, 1.0);
    g.chain(["pelvis", "waist", "chest", "neck", "head"]);

    g.node("shoulder", [0.23, 1.35, 0], 0.07);
    g.node("elbow",    [0.46, 1.10, 0], 0.045);
    g.node("wrist",    [0.68, 0.92, 0], 0.028, 1.2, 0.7);
    g.node("thumb",    [0.74, 0.88, 0.04], 0.012);
    g.node("finger",   [0.78, 0.84, 0],    0.012);
    g.chain(["chest", "shoulder", "elbow", "wrist"]);
    g.edge("wrist", "thumb");
    g.edge("wrist", "finger");
    g.mirror_x();

    g.build(#{ sides: 14, samples: 6, color: 0xc89878 }).shade_smooth()
}
