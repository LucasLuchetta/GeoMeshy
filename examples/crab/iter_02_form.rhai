// Mechanical crab · iteration 2: form.
//
// Critique of 01 (out/iter_01_blockout.png next to the reference):
//   1. dome is low and flat; the reference's is tall (height ~0.75 of width)
//      with a big visor taking a third of the front -> taller shell, bigger visor
//   2. cyan eye hidden behind the glass -> eye in front of the glass
//   3. claws are blobs with ragged SDF edges -> faceted jaws swept as 6-sided
//      tubes along an arc (upper jaw big, lower small), pincer open
//   4. legs too long, thin and splayed -> shorter, thicker, tucked under the shell
// Kept from 01 (imported): palette, backpack, lamp, antenna.

import "iter_01_blockout" as c1;

export const TITLE = "Mechanical crab · 02 form";
export const EXPECT = c1::EXPECT;
export const RULER = c1::RULER;
export const STYLE = "toon";
export const VIEWS = c1::VIEWS;
export const NOTES = ["Fixes from 01: flat dome, hidden eye, blob claws, spider legs"];

fn shell() {
    let Y = c1::BODY_Y;
    let dome = sphere(1.0, 12, 8, c1::ORANGE).scale(0.3, 0.3, 0.29).move(0, Y, 0);
    dome = dome.drop_where(|q| q.y < Y + 0.005);
    let ang = |q| atan2(q.x, q.z);
    let top = |q| q.y > Y + 0.26;
    let out = [];
    for (s, i) in [[-PI(), -PI() / 2], [-PI() / 2, -0.4], [-0.4, 0.4], [0.4, PI() / 2], [PI() / 2, PI()]] {
        let a = s[0];
        let b = s[1];
        out.push(dome.drop_where(|q| top.call(q) || ang.call(q) < a || ang.call(q) >= b).named(`shell_${i}`));
    }
    let cap = dome.drop_where(|q| !top.call(q));
    cap = cap.paint_where(|q| abs(abs(q.x) - 0.04) < 0.014, c1::ORANGE_L);
    out.push(cap.named("shell_top"));
    out
}

fn octagon(r, d, c) {
    cylinder(r, d, 8, c).rotate("y", 22.5).rotate("x", 90)
}

fn visor() {
    let y = c1::BODY_Y + 0.1;
    let z = 0.25;
    let frame = octagon(0.115, 0.06, c1::BRASS);
    frame = frame.move(0, y - frame.mean().y, z - frame.bounds()[0].z);
    let glass = octagon(0.09, 0.02, c1::GLASS);
    glass = glass.move(0, y - glass.mean().y, frame.bounds()[1].z - 0.012 - glass.bounds()[0].z);
    let eye = sphere(1, 16, 10, c1::CYAN).scale(0.036, 0.055, 0.014);
    eye = eye.move(0, y, glass.bounds()[1].z + 0.004);
    [frame.named("visor_frame"), glass.named("visor_glass"), eye.named("eye")]
}

// Faceted jaw: a 6-sided tube, flattened across its plane.
fn jaw(points, radii, flat) {
    let m = tube(points, radii, 6, c1::ORANGE);
    let c = m.mean();
    m.map_vertices(|p| {
        let v = p - c;
        vec3(v.x, v.y * flat, v.z) + c
    })
}

fn claw(s) {
    let Y = c1::BODY_Y;
    let sh = vec3(0.25 * s, Y - 0.02, 0.15);
    let el = vec3(0.33 * s, Y - 0.08, 0.28);
    let arm = tube([sh, el], [0.045, 0.04], 8, c1::DARK).named("claw_arm");
    let cap = cylinder(0.055, 0.035, 8, c1::BRASS).rotate("z", 90).move(sh + vec3(0.015 * s, 0, 0)).named("claw_cap");
    let base = el + vec3(0.01 * s, 0.0, 0.03);
    let t = linspace(0, 1, 6);
    // upper jaw: big arc forward and curling in
    let up = t.map(|u| base + vec3(s * (0.05 * sin(PI() * u) - 0.06 * u), 0.02 + 0.06 * sin(PI() * u * 0.9), 0.2 * u));
    let lo = t.extract(0, 4).map(|u| base + vec3(s * (0.03 * u), -0.03 - 0.01 * u, 0.13 * u));
    let upper = jaw(up, [0.075, 0.08, 0.075, 0.06, 0.04, 0.012], 0.55).named("claw_upper");
    let lower = jaw(lo, [0.05, 0.045, 0.035, 0.01], 0.55).named("claw_lower");
    let joint = sphere(0.05, 8, 6, c1::DARK).move(el).named("claw_joint");
    [arm, cap, upper, lower, joint]
}

fn leg(angle_deg, s, length) {
    let Y = c1::BODY_Y;
    let a = radians(angle_deg);
    let d = vec3(cos(a) * s, 0, sin(a));
    let hip = vec3(0, Y - 0.04, 0) + d * 0.2;
    let knee = d * 0.33 * length + vec3(0, Y + 0.03, 0);
    let foot = d * 0.4 * length;
    let mid = knee + (foot - knee) * 0.55;
    [tube([hip, knee], [0.042, 0.038], 8, c1::ORANGE).named("leg_upper"),
     sphere(0.045, 10, 6, c1::DARK).move(knee).named("leg_joint"),
     tube([knee, mid], [0.04, 0.045], 8, c1::ORANGE).named("leg_lower"),
     tube([mid, foot], [0.04, 0.006], 8, c1::DARK).named("leg_foot")]
}

fn build_parts() {
    let Y = c1::BODY_Y;
    let parts = [cylinder(0.24, 0.1, 16, c1::DARK).move(0, Y - 0.095, 0).named("base"),
                 cylinder(0.255, 0.02, 16, c1::METAL).move(0, Y - 0.02, 0).named("base_ring")];
    let lift = 0.08;  // pack, lamp, antenna sit on the taller dome
    parts += shell();
    parts += visor();
    for m in c1::backpack() + c1::lamp_and_antenna() {
        parts.push(m.move(0, lift, -0.02));
    }
    for s in [-1, 1] {
        parts += claw(s);
        for al in [[10, 1.0], [-25, 1.05], [-55, 1.0]] {
            parts += leg(al[0], s, al[1]);
        }
    }
    c1::keyed(parts, "")
}

fn build() {
    join(build_parts().values())
}
