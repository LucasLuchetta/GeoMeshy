"""Iteration 3 · the character: hanfu robe, wide sleeves, sash, hair.

Critique of 02 -> fixes:
  - shoulder caps bulged above the trapezius -> shoulder joint lowered/inward, trapezius added
  - neck too thin and long                    -> thicker neck, head lowered 0.1 head
  - reads as a mannequin, not a cultivator    -> robe flaring to the ankles, bell sleeves,
                                                 crimson sash, crossed collar trim, hair bun
Kept from 02: landmarks, leg/arm joints, cranium + jaw construction.
"""
import numpy as np

from meshcraft import Mesh, prims as P, sdf as S

TITLE = "Cultivator · 03 robes, sleeves, sash, hair"
EXPECT = {"height": (1.70, 1.90), "width": (0.50, 0.85)}
RULER = 0.237
NOTES = ["Fixes from 02: shoulder bulge, thin neck, no costume",
         "Collar and trims are painted on the surface (paint_where), not modelled"]

H = 0.237
SKIN = (0.88, 0.74, 0.62)
ROBE = (0.90, 0.91, 0.86)
JADE = (0.22, 0.48, 0.42)
SASH = (0.62, 0.16, 0.13)
HAIR = (0.10, 0.09, 0.10)
BOOT = (0.20, 0.18, 0.17)


def j(x, y, z=0.0):
    return np.array((x * H, y * H, z * H))


SHOULDER, ELBOW, WRIST = j(0.72, 5.95), j(0.95, 4.7, -0.05), j(1.02, 3.65, 0.12)


def oval(f, sz):
    """Squash a shape along Z (robes are oval in section, not round)."""
    return S.warp(f, lambda p: p * (1, 1, sz))


def figure() -> S.Scene:
    arm = S.scene([
        S.part(S.capsule(SHOULDER, ELBOW, 0.05, 0.045), ROBE, "upper sleeve"),
        # bell sleeve: narrow at the elbow, wide past the wrist
        S.part(S.capsule(ELBOW, WRIST + (0.0, -0.05, 0.0), 0.05, 0.10), ROBE, "bell sleeve", k=0.03),
        S.part(S.ellipsoid(j(1.03, 3.38, 0.18), (0.03, 0.08, 0.045)), SKIN, "hand", k=0.0),
        S.part(S.box((0.09, 0.035, 0.05), (0.045, 0.035, 0.12), 0.03), BOOT, "boot", k=0.0),
    ], k=0.03)
    return S.scene([
        S.part(S.ellipsoid(j(0, 6.92, 0.02), (0.085, 0.108, 0.1)), SKIN, "cranium"),
        S.part(S.ellipsoid(j(0, 6.64, 0.1), (0.058, 0.06, 0.058)), SKIN, "jaw", k=0.04),
        S.part(S.capsule(j(0, 6.0), j(0, 6.55, 0.04), 0.062), SKIN, "neck", k=0.03),
        S.part(S.capsule(j(-0.55, 6.0), j(0.55, 6.0), 0.055), ROBE, "trapezius", k=0.05),
        S.part(S.ellipsoid(j(0, 5.45, 0.02), (0.17, 0.17, 0.115)), ROBE, "chest", k=0.05),
        S.part(S.ellipsoid(j(0, 4.7), (0.14, 0.14, 0.1)), SASH, "sash", k=0.03),
        S.part(oval(S.cone_y(j(0, 0.12), 0.30, 0.14, 4.45 * H), 1.35), ROBE, "robe", k=0.04),
        S.part(S.mirror_scene(arm), ROBE, "limbs", k=0.03),
        # hair: a cap over the cranium (shifted back) + a bun
        S.part(S.ellipsoid(j(0, 7.0, -0.06), (0.092, 0.11, 0.1)), HAIR, "hair", k=0.0),
        S.part(S.sphere(j(0, 7.45, -0.12), 0.055), HAIR, "bun", k=0.02),
    ], k=0.03)


def collar(p):
    """Crossed collar (left over right): two diagonal bands meeting at the sash."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    y0, top = 4.95 * H, 6.15 * H
    front = (z > 0.02) & (y > y0) & (y < top)
    d1 = np.abs(x - (y - y0) * 0.5)                      # left lapel, goes all the way
    d2 = np.abs(x + (y - y0) * 0.5)                      # right lapel, hidden under the left
    return front & ((d1 < 0.02) | ((d2 < 0.02) & (x < -0.02)))


def hem(p):
    y = p[..., 1]
    return (y < 0.2 * H + 0.11) & (y > 0.2 * H + 0.08) | ((p[..., 1] < 3.25 * H) & (p[..., 1] > 3.1 * H) & (np.abs(p[..., 0]) > 0.17))


def hairpin() -> Mesh:
    pin = P.tube([(-0.12, 0, 0), (0.12, 0, 0)], 0.006, color=JADE)
    bead = P.sphere(0.012, color=SASH).move(0.125, 0, 0)
    return (pin + bead).rotate("z", 15).move(*j(0, 7.5, -0.12))


def build() -> Mesh:
    m = S.mesh(figure(), res=0.008)
    m = m.paint_where(collar, JADE).paint_where(hem, JADE)
    return Mesh.join([m, hairpin()])
