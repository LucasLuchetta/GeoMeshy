// Mechanical crab · iteration 4: light and pincers.
//
// Critique of 03 (hero shot next to the reference):
//   1. nothing glows: in the reference the eye, the lamp, the antenna tip and
//      the energy tank light up -> new renderer feature: `.glowing()` parts are
//      unshaded, never in shadow, and get a soft halo; the tank glass is now a
//      light cyan with dark end caps
//   2. pincers read as wedges -> the upper jaw curls down at the tip and meets
//      a lower jaw that curls up: a real hooked pincer, eight sides instead of six
//   3. shoulder caps are brass discs -> light-metal hubs with a brass bolt,
//      as in the reference's 'Garra' detail
// Kept from 03 (imported): shell, visor frame, legs, backpack layout, pouch.

import "iter_01_blockout" as c1;
import "iter_02_form" as c2;
import "iter_03_claws" as c3;

const TITLE = "Mechanical crab · 04 glow";
const EXPECT = c3::EXPECT;
const RULER = c3::RULER;
const STYLE = "toon";
const VIEWS = c3::VIEWS;
const NOTES = ["Fixes from 03: nothing glowed, wedge pincers, brass disc shoulders",
               "Renderer: .glowing() parts are unshaded, skip shadows and get a halo"];
const TANK = [0.2, 0.78, 0.8];

fn pincer(s) {
    let Y = c1::BODY_Y;
    let sh = vec3(0.24 * s, Y - 0.03, 0.15);
    let el = vec3(0.31 * s, Y - 0.1, 0.3);
    let arm = tube([sh, el], [0.05, 0.045], 8, c1::DARK).named("claw_arm");
    let hub = cylinder(0.065, 0.04, 12, c1::METAL).rotate("z", 90);
    hub = hub.move(sh.x + 0.02 * s + (if s < 0 { 0.04 } else { 0 }), sh.y, sh.z).named("claw_hub");
    let bolt = cylinder(0.025, 0.012, 8, c1::BRASS).rotate("z", 90)
        .move(sh.x + 0.06 * s - (if s < 0 { 0.012 } else { 0 }), sh.y, sh.z).named("claw_bolt");
    let base = el + vec3(0.0, 0.0, 0.05);
    let t = linspace(0, 1, 8);
    let up = t.map(|u| base + vec3(s * (0.06 * sin(PI() * u) - 0.08 * u),
                                   0.03 + 0.11 * sin(PI() * u * 0.8) - 0.09 * u ** 3, 0.27 * u - 0.03 * u ** 4));
    let lo = t.extract(0, 6).map(|u| base + vec3(s * (0.04 * u), -0.05 + 0.04 * u ** 2, 0.2 * u));
    let upper = c2::jaw(up, [0.1, 0.12, 0.125, 0.115, 0.095, 0.07, 0.042, 0.012], 0.85);
    let lower = c2::jaw(lo, [0.07, 0.07, 0.062, 0.05, 0.032, 0.01], 0.85);
    let joint = sphere(0.058, 8, 6, c1::DARK).move(el).named("claw_joint");
    [arm, hub, bolt, upper.named("claw_upper"), lower.named("claw_lower"), joint]
}

fn build_parts() {
    let p = c3::build_parts();
    for k in p.keys() {
        if k.starts_with("claw") {
            p.remove(k);
            continue;
        }
        if k.starts_with("eye") || k.starts_with("lamp_glass") || k.starts_with("antenna_tip") {
            p[k] = p[k].glowing();
        }
        if k.starts_with("tank_") && !k.starts_with("tank_band") && !k.starts_with("tank_cap") {
            p[k] = p[k].paint(global::TANK).glowing();
        }
    }
    let i = 0;
    for m in pincer(-1) + pincer(1) {
        let n = if i < 10 { `0${i}` } else { `${i}` };
        p[`${m.name}_p${n}`] = m;
        i += 1;
    }
    p
}

fn build() {
    join(build_parts().values())
}
