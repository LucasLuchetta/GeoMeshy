"""Iteration 4 · face, hands, hair, flying sword.

Critique of 03 -> fixes:
  - hands lost inside the sleeves        -> wrists forward/down, hands clasped in a salute
  - blank face                           -> brow ridge, nose, eye sockets + painted eyes/brows/lips
  - side view: bald forehead             -> hairline moved forward, long ponytail down the back
  - chest too full for a male cultivator -> chest flatter, broader
  - static silhouette                    -> flying sword hovering behind the shoulder
Kept from 03 (imported, not rewritten): palette, robe, sash, collar, hem, hairpin.
"""
import numpy as np

import iter_03_robes as base
from meshcraft import Mesh, prims as P, sdf as S

TITLE = "Cultivator · 04 face, hands, flying sword"
EXPECT = {"height": (1.70, 1.95), "width": (0.50, 1.00)}
RULER = 0.237
NOTES = ["Fixes from 03: hidden hands, blank face, bald forehead, chest, static pose",
         "03 is imported, not rewritten: what already worked is preserved"]

H, j = base.H, base.j
SKIN, ROBE, JADE, SASH, HAIR, BOOT = base.SKIN, base.ROBE, base.JADE, base.SASH, base.HAIR, base.BOOT
EYE, LIP, STEEL = (0.08, 0.06, 0.06), (0.70, 0.38, 0.34), (0.78, 0.84, 0.86)

SHOULDER, ELBOW = j(0.72, 5.95), j(0.88, 4.85, 0.25)
HANDS = j(0.12, 4.65, 0.95)  # in front of the chest, cupped fist salute


def figure() -> S.Scene:
    arm = S.scene([
        S.part(S.capsule(SHOULDER, ELBOW, 0.05, 0.048), ROBE, "upper sleeve"),
        S.part(S.capsule(ELBOW, HANDS + (0.06, -0.02, -0.12), 0.05, 0.085), ROBE, "bell sleeve", k=0.03),
        S.part(S.ellipsoid(HANDS, (0.05, 0.045, 0.045)), SKIN, "fist", k=0.0),
        S.part(S.box((0.09, 0.035, 0.05), (0.045, 0.035, 0.12), 0.03), BOOT, "boot", k=0.0),
    ], k=0.03)
    face = [
        S.part(S.capsule(j(-0.28, 7.02, 0.40), j(0.28, 7.02, 0.40), 0.018), SKIN, "brow ridge", k=0.02),
        S.part(S.capsule(j(0, 6.92, 0.44), j(0, 6.72, 0.52), 0.012, 0.02), SKIN, "nose", k=0.015),
    ]
    sockets = S.mirror_x(S.sphere(j(0.16, 6.88, 0.47), 0.018))
    head = S.cut(S.smooth(S.ellipsoid(j(0, 6.92, 0.02), (0.083, 0.108, 0.1)),
                          S.ellipsoid(j(0, 6.64, 0.1), (0.058, 0.06, 0.058)), k=0.04), sockets)
    return S.scene([
        S.part(head, SKIN, "head"),
        *face,
        S.part(S.mirror_x(S.ellipsoid(j(0.16, 6.88, 0.40), (0.016, 0.011, 0.012))), (0.95, 0.94, 0.9), "eyeballs", k=0.0),
        S.part(S.capsule(j(0, 6.0), j(0, 6.55, 0.04), 0.062), SKIN, "neck", k=0.03),
        S.part(S.capsule(j(-0.55, 6.0), j(0.55, 6.0), 0.058), ROBE, "trapezius", k=0.05),
        S.part(S.ellipsoid(j(0, 5.45, 0.0), (0.18, 0.17, 0.10)), ROBE, "chest", k=0.05),
        S.part(S.ellipsoid(j(0, 4.7), (0.14, 0.14, 0.1)), SASH, "sash", k=0.03),
        S.part(base.oval(S.cone_y(j(0, 0.12), 0.30, 0.14, 4.45 * H), 1.35), ROBE, "robe", k=0.04),
        S.part(S.mirror_scene(arm), ROBE, "limbs", k=0.03),
        S.part(S.ellipsoid(j(0, 7.02, -0.02), (0.091, 0.105, 0.104)), HAIR, "hair", k=0.0),
        S.part(S.sphere(j(0, 7.45, -0.12), 0.055), HAIR, "bun", k=0.02),
        S.part(S.capsule(j(0, 7.2, -0.45), j(0, 5.2, -0.62), 0.035, 0.018), HAIR, "ponytail", k=0.03),
    ], k=0.03)


def hairline(p):
    """Hair covers the cranium above a line that dips at the temples."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    cap = (y > 7.12 * H - 0.25 * np.abs(x)) & (y > 6.75 * H)
    return cap & (z > -0.02) & (np.hypot(x, z - 0.005) < 0.13) & (y < 7.6 * H)


def eyes_brows_lips(p):
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    ax = np.abs(x)
    face = z > 0.07
    pupil = face & (np.hypot(ax - 0.16 * H, y - 6.88 * H) < 0.008)
    brow = face & (np.abs(y - (7.0 * H + 0.12 * (ax - 0.1 * H))) < 0.0045) & (ax > 0.06 * H) & (ax < 0.3 * H)
    lips = face & (np.abs(y - 6.58 * H) < 0.005) & (ax < 0.12 * H)
    return pupil | brow, lips


def flying_sword() -> Mesh:
    blade = P.box(0.034, 0.80, 0.008, STEEL)
    tip = P.cone(0.024, 0.07, 4, STEEL).scale(1, 1, 0.33).rotate("y", 45).move(0, 0.40, 0)
    guard = P.box(0.12, 0.022, 0.035, JADE).move(0, -0.41, 0)
    grip = P.cylinder(0.014, 0.16, 12, SASH).move(0, -0.58, 0)
    pommel = P.sphere(0.022, 12, 8, JADE).move(0, -0.59, 0)
    tassel = P.tube([(0, -0.6, 0), (0.02, -0.68, 0.01), (0.0, -0.78, 0.03)], 0.006, color=SASH)
    s = Mesh.join([blade, tip, guard, grip, pommel, tassel])
    # hovering diagonally behind the right shoulder, point up
    return s.rotate("z", -38).rotate("y", 12).move(-0.30, 1.45, -0.28)


def build() -> Mesh:
    m = S.mesh(figure(), res=0.006)
    m = m.paint_where(base.collar, JADE).paint_where(base.hem, JADE)
    m = m.paint_where(hairline, HAIR)
    m = m.paint_where(lambda p: eyes_brows_lips(p)[0], EYE)
    m = m.paint_where(lambda p: eyes_brows_lips(p)[1], LIP)
    return Mesh.join([m, base.hairpin(), flying_sword()])
