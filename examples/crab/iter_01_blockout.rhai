// Mechanical crab · iteration 1: blockout from the reference sheet.
//
// Reading of the reference (examples/crab/reference.png, kept local):
//   - silhouette: wide low dome, two big claws in front, six thin legs, a
//     backpack tank and a lamp on a bent arm. Width ~1.6x height.
//   - shell: faceted orange plates with seams (not a smooth dome), two light
//     stripes on top -> low-poly sphere split into panels, each its own part,
//     so the toon ink draws the seams
//   - visor: octagonal brass frame, dark glass, glowing cyan eye
//   - claws: faceted wedges with a notch, dark arm, brass joint cap
//   - legs: orange segments, dark joints, dark pointed feet
//   - palette: orange, teal, dark grey, light metal, cyan, brass
// Units: meters; the crab is about 0.6 m tall to the lamp.

export const TITLE = "Mechanical crab · 01 blockout";
export const EXPECT = #{ height: [0.5, 0.9], width: [0.8, 1.3] };
export const RULER = 0.1;
export const STYLE = "toon";
export const VIEWS = ["front", "side", "back", "three_quarter", "game"];
export const NOTES = ["Target: examples/crab/reference.png (kept local)",
                      "Shell panels are separate parts: the ink line draws the plate seams"];

export const ORANGE = [0.93, 0.42, 0.12];
export const ORANGE_L = [1.0, 0.66, 0.42];
export const TEAL = [0.12, 0.62, 0.62];
export const DARK = [0.2, 0.2, 0.23];
export const METAL = [0.75, 0.76, 0.78];
export const CYAN = [0.35, 1.0, 0.98];
export const BRASS = [0.85, 0.6, 0.2];
export const GLASS = [0.06, 0.08, 0.1];
export const LEATHER = [0.42, 0.28, 0.18];
export const LAMP = [1.0, 0.82, 0.3];

export const BODY_Y = 0.24;

fn shell() {
    let Y = global::BODY_Y;
    let dome = sphere(1.0, 12, 8, global::ORANGE).scale(0.3, 0.22, 0.29).move(0, Y, 0);
    dome = dome.drop_where(|q| q.y < Y + 0.005);
    let ang = |q| atan2(q.x, q.z);              // angle around Y, 0 = front
    let top = |q| q.y > Y + 0.19;
    let sectors = [[-PI(), -PI() / 2], [-PI() / 2, -0.35], [-0.35, 0.35], [0.35, PI() / 2], [PI() / 2, PI()]];
    let panels = [];
    for (s, i) in sectors {
        let a = s[0];
        let b = s[1];
        let m = dome.drop_where(|q| top.call(q) || ang.call(q) < a || ang.call(q) >= b);
        panels.push(m.named(`shell_${i}`));
    }
    let cap = dome.drop_where(|q| !top.call(q));
    cap = cap.paint_where(|q| abs(abs(q.x) - 0.045) < 0.016 && q.z > -0.05, global::ORANGE_L);
    panels.push(cap.named("shell_top"));
    panels
}

fn visor() {
    let Y = global::BODY_Y;
    let z = 0.255;
    let frame = cylinder(0.095, 0.05, 8, global::BRASS).rotate("y", 22.5).rotate("x", 90).move(0, Y + 0.07, z - 0.02);
    let glass = cylinder(0.075, 0.02, 8, global::GLASS).rotate("y", 22.5).rotate("x", 90).move(0, Y + 0.07, z + 0.035);
    let eye = sphere(1, 16, 10, global::CYAN).scale(0.032, 0.048, 0.012).move(0, Y + 0.07, z + 0.04);
    [frame.named("visor_frame"), glass.named("visor_glass"), eye.named("eye")]
}

fn claw(s) {
    let Y = global::BODY_Y;
    let sh = vec3(0.24 * s, Y - 0.02, 0.17);
    let el = vec3(0.36 * s, Y - 0.06, 0.3);
    let arm = tube([sh, el], [0.04, 0.036], 10, global::DARK).named("claw_arm");
    let cap = cylinder(0.05, 0.03, 10, global::BRASS).rotate("z", 90).move(sh + vec3(0.02 * s, 0, 0)).named("claw_cap");
    let c = el + vec3(0.02 * s, 0.02, 0.1);
    let upper = sdf::ellipsoid(c + vec3(0, 0.025, 0), [0.085, 0.07, 0.13]);
    let notch = sdf::box(c + vec3(0, -0.005, 0.1), [0.2, 0.022, 0.09]);
    let pincer = sdf::cut(upper, notch);
    let m = sdf::mesh(pincer, #{ res: 0.016, color: global::ORANGE }).named("claw");
    let joint = sphere(0.042, 10, 6, global::DARK).move(el).named("claw_joint");
    [arm, cap, m, joint]
}

fn leg(angle_deg, side, length) {
    let Y = global::BODY_Y;
    let a = radians(angle_deg);
    let d = vec3(cos(a) * side, 0, sin(a));
    let hip = vec3(0, Y - 0.03, 0) + d * 0.2;
    let knee = d * 0.36 * length + vec3(0, Y + 0.08, 0);
    let foot = d * 0.5 * length;
    let mid = knee + (foot - knee) * 0.6;
    [tube([hip, knee], [0.03, 0.026], 8, global::ORANGE).named("leg_upper"),
     sphere(0.034, 10, 6, global::DARK).move(knee).named("leg_joint"),
     tube([knee, mid], [0.03, 0.034], 8, global::ORANGE).named("leg_lower"),
     tube([mid, foot], [0.03, 0.004], 8, global::DARK).named("leg_foot")]
}

fn backpack() {
    let Y = global::BODY_Y;
    let y = Y + 0.25;
    let out = [box(0.28, 0.07, 0.16, global::DARK).move(0, y - 0.07, -0.1).named("pack_base"),
               cylinder(0.065, 0.3, 14, global::TEAL).rotate("z", 90).move(0.15, y + 0.02, -0.1).named("tank")];
    for x in [-0.12, -0.012, 0.1] {
        out.push(cylinder(0.072, 0.025, 14, global::BRASS).rotate("z", 90).move(x + 0.0125, y + 0.02, -0.1).named("tank_band"));
    }
    for x in [-0.15, 0.17] {
        out.push(cylinder(0.05, 0.02, 14, global::DARK).rotate("z", 90).move(x, y + 0.02, -0.1).named("tank_cap"));
    }
    out.push(box(0.06, 0.1, 0.12, global::LEATHER).move(-0.31, Y + 0.12, -0.08).named("pouch"));
    out
}

fn lamp_and_antenna() {
    let Y = global::BODY_Y;
    let ant = tube([[-0.08, Y + 0.28, -0.05], [-0.08, Y + 0.42, -0.05]], 0.008, 6, global::DARK).named("antenna");
    let tip = sphere(0.022, 12, 8, global::CYAN).move(-0.08, Y + 0.44, -0.05).named("antenna_tip");
    let path = [[0.12, Y + 0.28, -0.04], [0.13, Y + 0.42, -0.02], [0.18, Y + 0.47, 0.0], [0.24, Y + 0.44, 0.01]];
    let arm = tube(path, 0.012, 8, global::DARK).named("lamp_arm");
    let lx = 0.25;
    let ly = Y + 0.38;
    let lz = 0.01;
    let hood = cone(0.04, 0.035, 8, global::DARK).move(lx, ly + 0.04, lz).named("lamp_hood");
    let glass = cylinder(0.027, 0.05, 8, global::LAMP).move(lx, ly - 0.01, lz).named("lamp_glass");
    let rim = cylinder(0.033, 0.012, 8, global::BRASS).move(lx, ly - 0.02, lz).named("lamp_rim");
    [ant, tip, arm, hood, glass, rim]
}

// Parts keyed "<name>_<index>" so later iterations can filter by prefix.
fn keyed(parts, suffix) {
    let out = #{};
    for (m, i) in parts {
        let n = if i < 10 { `0${i}` } else { `${i}` };
        out[`${m.name}_${suffix}${n}`] = m;
    }
    out
}

fn build_parts() {
    let Y = global::BODY_Y;
    let parts = [cylinder(0.24, 0.09, 16, global::DARK).move(0, Y - 0.085, 0).named("base"),
                 cylinder(0.255, 0.02, 16, global::METAL).move(0, Y - 0.02, 0).named("base_ring")];
    parts += shell();
    parts += visor();
    parts += backpack();
    parts += lamp_and_antenna();
    for s in [-1, 1] {
        parts += claw(s);
        for al in [[25, 1.0], [-5, 1.05], [-38, 0.95]] {
            parts += leg(al[0], s, al[1]);
        }
    }
    keyed(parts, "")
}

fn build() {
    join(build_parts().values())
}
