"""Iteration 5 · polish pass driven by the checks.

Critique of 04 -> fixes:
  - EXPECT width FAILED (1.07 m): the sword sticks out and crosses the head in
    the front view                      -> smaller sword, further back, more upright
  - stray jade patches mid-robe: the 03 cuff trim was painted by height, and the
    sleeves moved in 04                 -> trims are now painted relative to the
                                           sleeve opening, robe hem kept
  - sleeve openings untrimmed           -> jade cuff band around the hands
Kept: everything else from 04 (imported).
"""
import numpy as np

import iter_03_robes as b3
import iter_04_final as b4
from meshcraft import Mesh, sdf as S

TITLE = "Cultivator · 05 polish (checks pass)"
EXPECT = {"height": (1.70, 1.95), "width": (0.50, 0.85)}
RULER = 0.237
NOTES = ["Fixes from 04: width check failed (sword), stray trim patches, bare cuffs",
         "Trims follow the part they belong to, not absolute heights"]

H, j = b3.H, b3.j


def robe_hem(p):
    y = p[..., 1]
    return (y > 0.2 * H + 0.08) & (y < 0.2 * H + 0.11)


def cuffs(p):
    """Band on the sleeve just behind each fist."""
    q = p.copy()
    q[..., 0] = np.abs(q[..., 0])
    d = np.linalg.norm(q - (b4.HANDS + (0.02, -0.005, -0.07)), axis=-1)
    return (d > 0.075) & (d < 0.10) & (p[..., 2] > 0.12)


def build() -> Mesh:
    m = S.mesh(b4.figure(), res=0.006)
    m = m.paint_where(b3.collar, b3.JADE).paint_where(robe_hem, b3.JADE).paint_where(cuffs, b3.JADE)
    m = m.paint_where(b4.hairline, b3.HAIR)
    m = m.paint_where(lambda p: b4.eyes_brows_lips(p)[0], b4.EYE)
    m = m.paint_where(lambda p: b4.eyes_brows_lips(p)[1], b4.LIP)
    sword = (b4.flying_sword().move(0.30, -1.45, 0.28)       # back to its own origin
             .scale(0.8).rotate("y", -12).rotate("z", 22)    # 38 -> 16 degrees of tilt
             .rotate("y", 12).move(-0.26, 1.35, -0.42))
    return Mesh.join([m, b3.hairpin(), sword])
