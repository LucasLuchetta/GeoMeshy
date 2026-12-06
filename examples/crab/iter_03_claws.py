"""Mechanical crab · iteration 3: claws and attachments.

Critique of 02 (out/iter_02_form.png):
  1. claws are thin flat blades; in the reference each claw is almost as big
     as the visor and rests near the ground in front -> jaws ~1.7x thicker,
     less flattened, upper jaw curls over the lower
  2. pouch floats beside the shell -> strapped to the back-left of the dome
  3. height check failed at 0.86 m: the range ignored the lamp arm and the
     antenna, which the reference also has above the tank -> range widened to
     0.6-0.95 (the dome itself is 0.54 m)
Kept from 02 (imported): shell, visor, legs, backpack, lamp.
"""
import numpy as np

import iter_01_blockout as c1
import iter_02_form as c2
from meshcraft import Mesh, prims as P

TITLE = "Mechanical crab · 03 claws"
EXPECT = {"height": (0.6, 0.95), "width": (0.8, 1.3)}
RULER, STYLE, VIEWS = c1.RULER, "toon", c1.VIEWS
NOTES = ["Fixes from 02: thin claws, floating pouch, height range ignored lamp and antenna"]
Y = c1.BODY_Y


def claw(s: int) -> list:
    sh = np.array([0.24 * s, Y - 0.03, 0.15])
    el = np.array([0.31 * s, Y - 0.1, 0.3])
    arm = P.tube([sh, el], [0.05, 0.045], 8, c1.DARK).named("claw_arm")
    cap = P.cylinder(0.06, 0.035, 8, c1.BRASS).rotate("z", 90).move(*(sh + np.array([0.02 * s, 0, 0]))).named("claw_cap")
    base = el + np.array([0.0, 0.0, 0.05])
    t = np.linspace(0, 1, 7)
    up = [base + np.array([s * (0.07 * np.sin(np.pi * u) - 0.09 * u), 0.03 + 0.08 * np.sin(np.pi * u * 0.85), 0.26 * u]) for u in t]
    lo = [base + np.array([s * (0.05 * u), -0.045 - 0.01 * u, 0.17 * u]) for u in t[:5]]
    upper = c2.jaw(up, [0.11, 0.125, 0.12, 0.105, 0.08, 0.05, 0.015], 0.8).named("claw_upper")
    lower = c2.jaw(lo, [0.07, 0.068, 0.058, 0.04, 0.01], 0.8).named("claw_lower")
    joint = P.sphere(0.058, 8, 6, c1.DARK).move(*el).named("claw_joint")
    return [arm, cap, upper, lower, joint]


def build_parts() -> dict:
    p = c2.build_parts()
    p = {k: v for k, v in p.items() if not k.startswith(("claw", "pouch"))}
    extra = claw(-1) + claw(1)
    pouch = P.box(0.07, 0.11, 0.13, c1.LEATHER).rotate("y", -35).move(-0.21, Y + 0.17, -0.16).named("pouch")
    strap = P.box(0.075, 0.02, 0.135, c1.BRASS).rotate("y", -35).move(-0.21, Y + 0.2, -0.16).named("pouch_strap")
    for i, m in enumerate(extra + [pouch, strap]):
        p[f"{m.name}_x{i:02}"] = m
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
