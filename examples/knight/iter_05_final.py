"""Knight · iteration 5: hair that sits on the head, tabard in front.

Critique of 04 -> fixes:
  1. hair floats above the skull: a crown in front view, a beret in side view
       -> hair is now a shell of the skull (follows it down to the ears and
          the nape), the forehead is cut out, and the locks sweep back from it
     (second pass: locks first pointed up and read as a flame crown from the
     game camera -> they now sweep back and down)
  2. the tabard hides behind the dark skirt panel
       -> tabard is a cloth panel hung in front of the skirt, tilted with the
          legs; skirt front panel removed
Kept from 04 (imported): arms, plates, pauldrons, metal, palette.
"""
import numpy as np

import iter_01_parts as b1
import iter_02_character as b2
import iter_04_refine as b4
from meshcraft import Mesh, prims as P, sdf as S

TITLE = "Knight · 05 final"
EXPECT = {"height": (1.6, 1.95)}
RULER = b1.RULER
STYLE = "toon"
VIEWS = b2.VIEWS
NOTES = ["Fixes from 04: hair floating above the skull, tabard hidden behind the skirt",
         "Every armor piece is a part: the ink lines describe the armor"]

H, j, T = b1.H, b1.j, b1.T


def build_parts() -> dict:
    p = b4.build_parts()
    skull = b2.skull()
    cap = S.slab_y(S.shell(skull, 0.016), y0=5.42 * H)

    def face_zone(q):  # negative below the hairline and in front: cut out of the cap
        hair_line = 5.72 * H - 0.35 * np.abs(q[..., 0])
        return np.maximum(q[..., 1] - hair_line, 0.02 - q[..., 2])
    cap = S.cut(cap, face_zone)
    locks = []
    for x in (-0.26, -0.09, 0.09, 0.26):
        locks.append(S.capsule(j(x, 5.9, 0.22), j(x * 1.35, 5.72, -0.55), 0.042, 0.016))  # swept back and down
    locks.append(S.capsule(j(0, 5.92, -0.1), j(0, 5.55, -0.6), 0.05, 0.018))
    fringe = S.capsule(j(0.06, 5.92, 0.34), j(0.24, 5.72, 0.42), 0.028, 0.01)
    p["hair"] = S.mesh(S.smooth(cap, *locks, fringe, k=0.025), res=0.0045, color=b1.HAIR).named("hair")
    p.pop("stubble", None)
    # tabard: a cloth panel in front of the skirt, tilted forward with the legs
    cy = 2.35 * H
    tab = S.mesh(S.box((0, cy, 0.205), (0.1, 0.3, 0.009), 0.006), res=0.005, color=T["tabard"])
    tab = tab.paint_where(lambda q: ((np.abs(np.abs(q[..., 0]) - 0.085) < 0.011) | (q[..., 1] < cy - 0.275))
                          & (q[..., 2] > 0.2), b1.GOLD)
    p["tabard"] = tab.named("tabard")
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
