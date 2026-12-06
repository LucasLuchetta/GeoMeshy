"""Knight · iteration 3: polish at game scale.

Critique of 02 (mostly from the 'game' view) -> fixes:
  1. shaved sides read as a brown helmet -> stubble close to skin tone, wider crest
  2. legs thin and stick-like             -> thicker thighs and greaves
  3. sword too small for the style         -> greatsword: longer, wider blade
  4. pauldrons plain                       -> gold trim rim
  5. belt empty                            -> pouch on the hip
Kept from 02 (imported): stance, face, cape, palette.
"""
import numpy as np

import iter_01_parts as b1
import iter_02_character as b2
from meshcraft import Mesh, prims as P, sdf as S

TITLE = "Knight · 03 polish (game scale)"
EXPECT = {"height": (1.6, 1.95)}
RULER = b1.RULER
STYLE = "toon"
VIEWS = b2.VIEWS
NOTES = ["Fixes from 02: helmet-like stubble, stick legs, small sword, plain pauldrons, empty belt",
         "Same file, MESHCRAFT_TEAM=white -> the other side's knight"]

H, j, T = b1.H, b1.j, b1.T


def build_parts() -> dict:
    p = b2.build_parts()
    m2, part = b2.m2, b2.part
    stub = (0.78, 0.58, 0.48)
    cap = S.slab_y(S.shell(b2.skull(), 0.003), 5.62 * H)
    p["stubble"] = part(S.cut(cap, S.box(j(0, 5.9, 0.0), (0.045, 0.1, 0.2))), stub, "stubble", 0.0045)
    spikes = []
    for side in (-1, 0, 1):
        for i in range(6):
            z = 0.35 - 0.2 * i
            y = 5.95 + 0.06 * np.sin(i * 0.9) - 0.06 * abs(side)
            spikes.append(S.capsule(j(side * 0.09, y - 0.25, z), j(side * 0.14, y + 0.35 - 0.04 * i - 0.08 * abs(side), z - 0.38), 0.03, 0.006))
    p["hair"] = part(S.smooth(*spikes, S.ellipsoid(j(0, 5.95, -0.1), (0.05, 0.07, 0.11)), k=0.02), b1.HAIR, "hair", 0.0045)
    p["thighs"] = part(m2(S.capsule(b2.HIP, b2.KNEE, 0.098, 0.074)), T["cloth"], "thighs")
    p["greaves"] = part(m2(S.capsule(b2.KNEE, b2.ANKLE + j(0, 0.25), 0.074, 0.062)), b1.STEEL, "greaves")
    rim = m2(S.slab_y(S.cut(S.shell(S.ellipsoid(b2.SHOULDER + j(0.05, 0.12), (0.11, 0.08, 0.1)), 0.006),
                            S.ellipsoid(b2.SHOULDER + j(0.05, 0.12), (0.11, 0.08, 0.1))), y1=b2.SHOULDER[1] + 0.12 * H - 0.004))
    p["trim"] = part(S.slab_y(rim, b2.SHOULDER[1] + 0.12 * H - 0.03), b1.GOLD, "trim", 0.005)
    p["pouch"] = part(S.box(j(0.38, 3.15, 0.25), (0.035, 0.045, 0.03), 0.012), b1.LEATHER, "pouch")
    blade = Mesh.join([P.box(0.075, 1.1, 0.014, b1.STEEL),
                       P.cone(0.053, 0.1, 4, b1.STEEL).scale(1, 1, 0.26).rotate("y", 45).move(0, -0.55, 0).rotate("x", 180)
                       .move(0, -1.1, 0)]).named("blade")
    fuller = P.box(0.016, 0.9, 0.016, b1.STEEL_D).move(0, 0.05, 0).named("fuller")
    hilt = Mesh.join([P.box(0.26, 0.035, 0.045, b1.GOLD).move(0, 0.57, 0), P.cylinder(0.02, 0.22, 8, b1.LEATHER).move(0, 0.58, 0),
                      P.sphere(0.035, 10, 6, b1.GOLD).move(0, 0.81, 0)]).named("hilt")
    p["sword"] = Mesh.join([blade, fuller, hilt]).rotate("z", 28).move(0.04, 1.02, -0.22)
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
