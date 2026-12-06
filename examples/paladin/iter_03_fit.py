"""Paladin · iteration 3: fit. Mass is close; now the cloth and the plume.

Critique of 02 (out/compare_02.png):
  1. back view: the cape is a red box twice the hip width and swallows the
     scabbard -> cape hangs close to the back (center z -0.08, not -0.25),
     narrower, flares only at the hem; scabbard moved outside it
  2. plume splits into tentacles from behind -> feathers packed tighter and
     blended, so it reads as one curling mass with a ragged edge
  3. breastplate still a ball from the front -> flatter (depth 0.11), keel
     stronger, so the specular band splits into two planes
Kept from 02 (imported): limbs, pauldrons, pennant, helm, belt, boots.
"""
import numpy as np

import iter_02_mass as k2
from meshcraft import Mesh, prims as P, sdf as S

TITLE = "Paladin · 03 fit (cape, plume, chest planes)"
EXPECT = k2.EXPECT
RULER = k2.RULER
STYLE = "toon"
VIEWS = k2.VIEWS
NOTES = ["Fixes from 02: cape too wide and over the scabbard, tentacle plume, ball chest",
         "Target: examples/paladin/reference.png"]

H, j, T, b1 = k2.H, k2.j, k2.T, k2.b1
GOLD, BROWN, STEEL = k2.GOLD, k2.BROWN, k2.STEEL
part = k2.part


def cape():
    back = S.ellipsoid(j(0, 3.0, -0.1), (0.3, 1.25, 0.16))
    wall = S.cut(S.shell(back, 0.011), back)

    def flare(q):
        t = np.clip((3.0 * H - q[..., 1]) / (1.4 * H), 0, 1)
        return np.stack([q[..., 0] / (1 + 0.28 * t), q[..., 1], q[..., 2] / (1 + 0.15 * t)], -1)
    f = lambda q: np.maximum(wall(flare(q)), q[..., 2] + 0.02)  # noqa: E731
    m = part(S.slab_y(f, 1.65 * H, 4.5 * H), T["cloth"], "cape", 0.006)
    return m.paint_where(lambda q: q[..., 1] < 1.65 * H + 0.028, GOLD)


def plume():
    hc = k2.k1.HC
    chain = np.array([(0, 0.14, 0.03), (0, 0.27, 0.0), (0, 0.33, -0.12), (0, 0.3, -0.25),
                      (0, 0.19, -0.33), (0, 0.07, -0.34), (0, 0.0, -0.28)])
    feathers = []
    for s in (-2, -1, 0, 1, 2):
        pts = hc + chain * np.array([1, 1 - 0.07 * abs(s), 1 - 0.1 * abs(s)])
        pts[:, 0] += np.linspace(0, 0.022 * s, len(pts)) + 0.012 * s
        for i in range(len(pts) - 1):
            r = 0.058 - 0.0065 * i - 0.005 * abs(s)
            feathers.append(S.capsule(pts[i], pts[i + 1], max(r, 0.014), max(r - 0.006, 0.01)))
    return part(S.smooth(*feathers, k=0.035), b1.HAIR, "plume", 0.0045)


def build_parts() -> dict:
    p = k2.build_parts()
    p["cape"] = cape()
    p["plume"] = plume()
    chest = S.ellipsoid(j(0, 4.2, 0.0), (0.25, 0.2, 0.11))
    p["breastplate"] = part(k2.keeled(chest, 0.05, 0.28), STEEL, "breastplate").paint_where(
        lambda q: (q[..., 1] < 3.62 * H) & (q[..., 2] > 0), GOLD).metallic()
    sc = Mesh.join([P.box(0.095, 1.12, 0.035, BROWN), P.cone(0.05, 0.12, 8, GOLD).rotate("x", 180).move(0, -0.56, 0),
                    P.box(0.11, 0.05, 0.045, GOLD).move(0, 0.54, 0)])
    p["scabbard"] = sc.rotate("z", 28).move(0.04, 1.02, -0.3).named("scabbard")
    p["sword"] = p["sword"].move(0, 0, -0.06)
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
