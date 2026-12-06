"""Mechanical crab · iteration 4: light and pincers.

Critique of 03 (hero shot next to the reference):
  1. nothing glows: in the reference the eye, the lamp, the antenna tip and
     the energy tank light up -> new renderer feature: `.glowing()` parts are
     unshaded, never in shadow, and get a soft halo; the tank glass is now a
     light cyan with dark end caps
  2. pincers read as wedges -> the upper jaw curls down at the tip and meets
     a lower jaw that curls up: a real hooked pincer, eight sides instead of six
  3. shoulder caps are brass discs -> light-metal hubs with a brass bolt,
     as in the reference's 'Garra' detail
Kept from 03 (imported): shell, visor frame, legs, backpack layout, pouch.
"""
import numpy as np

import iter_01_blockout as c1
import iter_02_form as c2
import iter_03_claws as c3
from meshcraft import Mesh, prims as P

TITLE = "Mechanical crab · 04 glow"
EXPECT, RULER, STYLE, VIEWS = c3.EXPECT, c3.RULER, "toon", c3.VIEWS
NOTES = ["Fixes from 03: nothing glowed, wedge pincers, brass disc shoulders",
         "Renderer: .glowing() parts are unshaded, skip shadows and get a halo"]
Y = c1.BODY_Y
TANK = (0.2, 0.78, 0.8)


def pincer(s: int) -> list:
    sh = np.array([0.24 * s, Y - 0.03, 0.15])
    el = np.array([0.31 * s, Y - 0.1, 0.3])
    arm = P.tube([sh, el], [0.05, 0.045], 8, c1.DARK).named("claw_arm")
    hub = P.cylinder(0.065, 0.04, 12, c1.METAL).rotate("z", 90)
    hub = hub.move(sh[0] + 0.02 * s + (0.04 if s < 0 else 0), sh[1], sh[2]).named("claw_hub")
    bolt = P.cylinder(0.025, 0.012, 8, c1.BRASS).rotate("z", 90).move(sh[0] + 0.06 * s - (0.012 if s < 0 else 0), sh[1], sh[2]).named("claw_bolt")
    base = el + np.array([0.0, 0.0, 0.05])
    t = np.linspace(0, 1, 8)
    up = [base + np.array([s * (0.06 * np.sin(np.pi * u) - 0.08 * u),
                           0.03 + 0.11 * np.sin(np.pi * u * 0.8) - 0.09 * u ** 3, 0.27 * u - 0.03 * u ** 4]) for u in t]
    lo = [base + np.array([s * (0.04 * u), -0.05 + 0.04 * u ** 2, 0.2 * u]) for u in t[:6]]
    upper = c2.jaw(up, [0.1, 0.12, 0.125, 0.115, 0.095, 0.07, 0.042, 0.012], 0.85)
    lower = c2.jaw(lo, [0.07, 0.07, 0.062, 0.05, 0.032, 0.01], 0.85)
    joint = P.sphere(0.058, 8, 6, c1.DARK).move(*el).named("claw_joint")
    return [arm, hub, bolt, upper.named("claw_upper"), lower.named("claw_lower"), joint]


def build_parts() -> dict:
    p = c3.build_parts()
    p = {k: v for k, v in p.items() if not k.startswith("claw")}
    for k in list(p):
        if k.startswith(("eye", "lamp_glass", "antenna_tip")):
            p[k] = p[k].glowing()
        if k.startswith("tank_") and not k.startswith(("tank_band", "tank_cap")):
            m = p[k]
            m.c[:] = TANK
            p[k] = m.glowing()
    for i, m in enumerate(pincer(-1) + pincer(1)):
        p[f"{m.name}_p{i:02}"] = m
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
