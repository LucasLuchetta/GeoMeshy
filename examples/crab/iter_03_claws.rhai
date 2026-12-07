// Mechanical crab · iteration 3: claws and attachments.
//
// Critique of 02 (out/iter_02_form.png):
//   1. claws are thin flat blades; in the reference each claw is almost as big
//      as the visor and rests near the ground in front -> jaws ~1.7x thicker,
//      less flattened, upper jaw curls over the lower
//   2. pouch floats beside the shell -> strapped to the back-left of the dome
//   3. height check failed at 0.86 m: the range ignored the lamp arm and the
//      antenna, which the reference also has above the tank -> range widened to
//      0.6-0.95 (the dome itself is 0.54 m)
// Kept from 02 (imported): shell, visor, legs, backpack, lamp.

import "iter_01_blockout" as c1;
import "iter_02_form" as c2;

export const TITLE = "Mechanical crab · 03 claws";
export const EXPECT = #{ height: [0.6, 0.95], width: [0.8, 1.3] };
export const RULER = c1::RULER;
export const STYLE = "toon";
export const VIEWS = c1::VIEWS;
export const NOTES = ["Fixes from 02: thin claws, floating pouch, height range ignored lamp and antenna"];

fn big_claw(s) {
    let Y = c1::BODY_Y;
    let sh = vec3(0.24 * s, Y - 0.03, 0.15);
    let el = vec3(0.31 * s, Y - 0.1, 0.3);
    let arm = tube([sh, el], [0.05, 0.045], 8, c1::DARK).named("claw_arm");
    let cap = cylinder(0.06, 0.035, 8, c1::BRASS).rotate("z", 90).move(sh + vec3(0.02 * s, 0, 0)).named("claw_cap");
    let base = el + vec3(0.0, 0.0, 0.05);
    let t = linspace(0, 1, 7);
    let up = t.map(|u| base + vec3(s * (0.07 * sin(PI() * u) - 0.09 * u), 0.03 + 0.08 * sin(PI() * u * 0.85), 0.26 * u));
    let lo = t.extract(0, 5).map(|u| base + vec3(s * (0.05 * u), -0.045 - 0.01 * u, 0.17 * u));
    let upper = c2::jaw(up, [0.11, 0.125, 0.12, 0.105, 0.08, 0.05, 0.015], 0.8).named("claw_upper");
    let lower = c2::jaw(lo, [0.07, 0.068, 0.058, 0.04, 0.01], 0.8).named("claw_lower");
    let joint = sphere(0.058, 8, 6, c1::DARK).move(el).named("claw_joint");
    [arm, cap, upper, lower, joint]
}

fn build_parts() {
    let Y = c1::BODY_Y;
    let p = c2::build_parts();
    for k in p.keys() {
        if k.starts_with("claw") || k.starts_with("pouch") {
            p.remove(k);
        }
    }
    let extra = big_claw(-1) + big_claw(1);
    extra.push(box(0.07, 0.11, 0.13, c1::LEATHER).rotate("y", -35).move(-0.21, Y + 0.17, -0.16).named("pouch"));
    extra.push(box(0.075, 0.02, 0.135, c1::BRASS).rotate("y", -35).move(-0.21, Y + 0.2, -0.16).named("pouch_strap"));
    p + c1::keyed(extra, "x")
}

fn build() {
    join(build_parts().values())
}
