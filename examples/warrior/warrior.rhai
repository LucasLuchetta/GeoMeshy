// Red-headband swordsman: chunky low-poly hero with silver armor, red cape and scarf.
// Built procedurally from a skeleton graph (skin, pants) plus armor primitives.
// Meters, Y up, +Z front. Character's right hand (sword) is at -X, left at +X.
// Style: flat-shaded low poly. Triangle budget: none requested (reported by the CLI).

const TITLE = "Red headband swordsman";
const STYLE = "toon";
const EXPECT = #{ height: [1.7, 2.05] };


fn SKIN() { 0xe0a368 }
fn SILVER() { 0x9d9bab }
fn STEEL() { 0xb4b2c2 }
fn RED() { 0xa8262a }
fn BROWN() { 0x7b4b30 }
fn GOLD() { 0xc9a132 }
fn OLIVE() { 0x6e602a }
fn HAIR() { 0x8a4a22 }
fn DARK() { 0x2a1d18 }

fn arm(s, color) {
    // s = +1 for +X side, -1 for -X side. Muscular, slightly bowed outward.
    let g = skeleton_graph();
    g.node("shoulder", [0.30 * s, 1.44, 0], 0.095);
    g.node("biceps",   [0.37 * s, 1.30, 0.01], 0.108, 1.0, 1.05);
    g.node("elbow",    [0.41 * s, 1.14, 0], 0.07);
    g.node("forearm",  [0.41 * s, 1.00, 0.03], 0.075);
    g.node("wrist",    [0.40 * s, 0.88, 0.04], 0.055);
    g.chain(["shoulder", "biceps", "elbow", "forearm", "wrist"]);
    g.build(#{ sides: 8, samples: 3, color: color })
}

fn bracer(s) {
    tube([vec3(0.41 * s, 1.08, 0.02), vec3(0.40 * s, 0.86, 0.04)], [0.095, 0.075], 8, BROWN())
}

fn hand(s) {
    join([
        box(0.10, 0.11, 0.11, SKIN()).move(0.40 * s, 0.80, 0.045),
        box(0.095, 0.045, 0.10, SKIN()).move(0.40 * s, 0.74, 0.05),
    ])
}

fn leg(s) {
    let g = skeleton_graph();
    g.node("hip",   [0.115 * s, 0.94, 0], 0.14, 1.0, 1.0);
    g.node("thigh", [0.125 * s, 0.76, 0], 0.14);
    g.node("knee",  [0.125 * s, 0.52, 0.01], 0.098);
    g.node("calf",  [0.125 * s, 0.34, 0], 0.085);
    g.node("ankle", [0.125 * s, 0.16, 0], 0.075);
    g.chain(["hip", "thigh", "knee", "calf", "ankle"]);
    g.build(#{ sides: 8, samples: 3, color: OLIVE() })
}

fn boot(s) {
    join([
        cylinder(0.092, 0.26, 8, BROWN()).move(0.125 * s, 0.06, 0),
        cylinder(0.125, 0.10, 8, BROWN()).move(0.125 * s, 0.30, 0),
        roundbox(0.15, 0.11, 0.33, 0.03, BROWN()).move(0.125 * s, 0.055, 0.06),
    ])
}

fn knee_guard(s) {
    join([
        cylinder(0.092, 0.22, 6, STEEL()).move(0.125 * s, 0.40, 0.065).scale(1.0, 1.0, 0.7),
        cone(0.092, 0.10, 6, STEEL()).rotate("x", 180).move(0.125 * s, 0.40, 0.065).scale(1.0, 1.0, 0.7),
    ])
}

fn pauldron(s) {
    join([
        box(0.31, 0.10, 0.28, SILVER()).rotate("z", -22 * s).move(0.37 * s, 1.58, 0),
        box(0.28, 0.09, 0.25, STEEL()).rotate("z", -30 * s).move(0.40 * s, 1.50, 0),
    ])
}

fn tasset(s) {
    join([
        box(0.19, 0.10, 0.03, SILVER()).rotate("z", 6 * s).move(0.15 * s, 0.93, 0.17),
        box(0.18, 0.10, 0.03, STEEL()).rotate("z", 4 * s).move(0.165 * s, 0.84, 0.18),
        box(0.17, 0.10, 0.03, SILVER()).rotate("z", 2 * s).move(0.175 * s, 0.75, 0.19),
    ])
}

fn spike(x, y, z, tx, ty, tz, r) {
    tube([vec3(x, y, z), vec3((x + tx) * 0.5, (y + ty) * 0.5 + 0.01, (z + tz) * 0.5), vec3(tx, ty, tz)],
         [r, r * 0.7, 0.004], 5, HAIR())
}

fn hair() {
    let parts = [sphere(0.145, 10, 7, HAIR()).scale(1.0, 0.85, 1.08).move(0, 1.72, -0.02)];
    // rim of spikes sweeping up and back
    let n = 11;
    for i in 0..n {
        let a = 6.2832 * i / n;
        let bx = 0.1 * sin(a);
        let bz = 0.1 * cos(a) - 0.01;
        let up = 0.07 + 0.035 * (i % 3);
        parts.push(spike(bx * 1.2, 1.80, bz * 1.2, bx * 1.9, 1.82 + up, bz * 1.9 - 0.05, 0.04));
    }
    for i in 0..5 {
        let x = -0.08 + 0.04 * i;
        parts.push(spike(x, 1.84, 0.02, x * 1.4, 1.93 + 0.02 * (i % 2), -0.03, 0.04));
    }
    join(parts).named("hair")
}

fn face() {
    let eye = |x| box(0.03, 0.022, 0.01, DARK()).move(x, 1.682, 0.140);
    let brow = |x, tilt| box(0.055, 0.016, 0.012, DARK()).rotate("z", tilt).move(x, 1.715, 0.143);
    join([
        eye.call(-0.045), eye.call(0.045), brow.call(-0.045, -12), brow.call(0.045, 12),
        box(0.03, 0.05, 0.03, SKIN()).move(0, 1.65, 0.148),
        box(0.05, 0.008, 0.01, DARK()).move(0, 1.60, 0.137),
        // X-shaped scar on the +X cheek
        box(0.045, 0.008, 0.008, RED()).rotate("z", 50).move(0.08, 1.64, 0.135),
        box(0.045, 0.008, 0.008, RED()).rotate("z", -50).move(0.08, 1.64, 0.135),
    ]).named("face")
}

fn headband() {
    let band = torus(0.142, 0.02, 20, 6, RED()).move(0, 1.74, -0.01);
    let tail1 = sweep_profile(
        catmull_rom([[0.07, 1.72, -0.12], [0.22, 1.74, -0.17], [0.36, 1.78, -0.15], [0.46, 1.74, -0.10]], 4),
        rect_profile(0.07, 0.012), [1.0, 1.0], 25, RED());
    let tail2 = sweep_profile(
        catmull_rom([[0.04, 1.71, -0.125], [0.2, 1.68, -0.2], [0.33, 1.66, -0.19]], 4),
        rect_profile(0.06, 0.012), [1.0, 1.0], -20, RED());
    join([band, tail1, tail2]).named("headband")
}

fn scarf() {
    let wrap = sweep_profile(
        catmull_rom([[0.33, 1.55, -0.02], [0.22, 1.57, 0.13], [0.0, 1.55, 0.2], [-0.16, 1.43, 0.215], [-0.27, 1.27, 0.19]], 5),
        rect_profile(0.13, 0.03), [1.0, 1.0], 0, RED());
    let neck = torus(0.095, 0.03, 14, 6, RED()).move(0, 1.52, -0.005);
    let clasp = cylinder(0.04, 0.02, 10, GOLD()).rotate("x", 90).move(0.25, 1.545, 0.15);
    join([wrap.named("scarf"), neck.named("scarf_neck"), clasp.named("clasp")])
}

fn cape() {
    // Sheet hanging from the shoulders, flaring toward the hem.
    let path = catmull_rom([[0, 1.54, -0.15], [0, 1.2, -0.22], [0, 0.85, -0.29], [0, 0.55, -0.34]], 4);
    let n = path.len;
    let widths = [];
    for i in 0..n { widths.push([1.0, 0.56 + 0.42 * i / (n - 1)]); }
    sweep_profile(path, rect_profile(0.03, 1.0), widths, 0, RED()).named("cape")
}

fn sword() {
    let blade = box(0.09, 0.58, 0.024, STEEL()).taper("y", 0.5).move(0, -0.33, 0);
    let tip = cone(0.0425, 0.10, 4, STEEL()).rotate("x", 180).scale(1.0, 1.0, 0.26).move(0, -0.66, 0);
    let guard = box(0.23, 0.035, 0.05, GOLD()).move(0, -0.035, 0);
    let grip = cylinder(0.022, 0.13, 6, DARK()).move(0, -0.02, 0);
    let pommel = sphere(0.032, 6, 4, GOLD()).move(0, 0.115, 0);
    join([blade, tip, guard, grip, pommel])
        .rotate("z", -16)
        .move(-0.405, 0.82, 0.10).named("sword")
}

fn build() {
    let torso = skeleton_graph();
    torso.node("pelvis", [0, 0.97, 0], 0.17, 1.2, 0.85);
    torso.node("waist",  [0, 1.12, 0], 0.15, 1.1, 0.8);
    torso.node("chest",  [0, 1.36, 0], 0.20, 1.55, 0.72);
    torso.node("neck",   [0, 1.52, 0], 0.075);
    torso.chain(["pelvis", "waist", "chest", "neck"]);

    let body = join([
        torso.build(#{ sides: 10, samples: 3, color: SKIN() }).named("torso"),
        sphere(0.135, 10, 8, SKIN()).scale(1.0, 1.1, 1.05).move(0, 1.675, 0).named("head"),
        arm(1, SKIN()).named("arm_l"), arm(-1, SKIN()).named("arm_r"),
        hand(1).named("hand_l"), hand(-1).named("hand_r"),
        leg(1).named("pants_l"), leg(-1).named("pants_r"),
    ]);

    let armor = join([
        roundbox(0.54, 0.40, 0.32, 0.05, SILVER()).taper("y", 1.25).move(0, 1.37, 0.05).named("breastplate"),
        roundbox(0.40, 0.14, 0.26, 0.03, STEEL()).move(0, 1.10, 0.03).named("abdomen_plate"),
        pauldron(1).named("pauldron_l"), pauldron(-1).named("pauldron_r"),
        tasset(1).named("tasset_l"), tasset(-1).named("tasset_r"),
        knee_guard(1).named("knee_l"), knee_guard(-1).named("knee_r"),
    ]).metallic();

    let leather = join([
        cylinder(0.19, 0.07, 12, BROWN()).scale(1.1, 1.0, 0.88).move(0, 1.02, 0).named("belt"),
        box(0.07, 0.06, 0.02, GOLD()).move(0, 1.05, 0.17).named("buckle"),
        box(0.20, 0.30, 0.03, BROWN()).move(0, 0.86, 0.17).named("loincloth"),
        bracer(1).named("bracer_l"), bracer(-1).named("bracer_r"),
        boot(1).named("boot_l"), boot(-1).named("boot_r"),
    ]);

    join([
        body, armor, leather,
        hair(), face(), headband(), scarf(), cape(), sword(),
    ])
}
