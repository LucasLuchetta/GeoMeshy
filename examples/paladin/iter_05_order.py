"""Paladin · iteration 5: the Order (second reference sheet).

Critique of 04 against the second reference -> fixes:
  1. red everywhere: no contrast between cloth and tabard
       -> navy under-cloth (sleeves, thighs); red only on cape and pennant
  2. gold only on the pauldrons -> gold band on the end of every plate
     (vambraces, greaves, knees, gorget, chest), the 'painted trim' look
  3. chest still a ball -> rounded box with a keel: two flat planes
  4. helm open -> closed visor with dark eye slits
  5. fleur-de-lis -> gold cross of the Order on chest, pennant and cape
Kept from 04 (imported): body, limbs, plume, belt, boots, scabbard.
"""
import numpy as np

import iter_04_legs as k4
from meshcraft import Mesh, sdf as S

TITLE = "Paladin · 05 Order (navy, gold edges, visor, cross)"
EXPECT, RULER, STYLE, VIEWS = k4.EXPECT, k4.RULER, "toon", k4.VIEWS
NOTES = ["Fixes from 04: all-red cloth, gold only on pauldrons, ball chest, open helm, fleur",
         "Targets: examples/paladin/reference.png, reference_order.png"]
k2 = k4.k2
k1, b1 = k2.k1, k2.b1
H, j, part = k2.H, k2.j, k2.part
STEEL, GOLD, RED = k2.STEEL, k2.GOLD, k2.T["cloth"]
NAVY = (0.14, 0.17, 0.27)
DARK = (0.07, 0.07, 0.09)


def gold_ends(m: Mesh, band=0.018, top=True, bottom=True) -> Mesh:
    """Paint a gold band at the top and/or bottom of a plate (per mirrored side alike)."""
    y0, y1 = m.v[:, 1].min(), m.v[:, 1].max()
    return m.paint_where(lambda q: (top & (q[..., 1] > y1 - band)) | (bottom & (q[..., 1] < y0 + band)), GOLD)


def cross(cx, cy, s, front):
    """Order cross mask at (cx, cy), size s; `front` filters which side of the cloth."""
    def f(q):
        x, y = q[..., 0] - cx, q[..., 1] - cy
        v = (np.abs(x) < 0.16 * s) & (np.abs(y) < s)
        h = (np.abs(y - 0.3 * s) < 0.16 * s) & (np.abs(x) < 0.6 * s)
        tips = (np.hypot(np.abs(x) - 0.6 * s, y - 0.3 * s) < 0.2 * s) | (np.hypot(x, y - s) < 0.2 * s)
        return front(q) & (v | h | tips)
    return f


def build_parts() -> dict:
    p = k4.build_parts()
    # 1. navy under-cloth
    for k in ("sleeves", "thighs"):
        p[k].c[:] = NAVY
    # 3. chest: rounded box with keel, gold neck and waist bands, cross
    chest = S.box(j(0, 4.2, 0.02), (0.235, 0.19, 0.085), 0.07)
    m = part(k2.keeled(chest, 0.045, 0.24), STEEL, "breastplate")
    m = gold_ends(m, 0.02)
    p["breastplate"] = m.paint_where(cross(0, 4.25 * H, 0.06, lambda q: q[..., 2] > 0.05), GOLD).metallic()
    # 2. gold edges on every plate
    for k in ("vambraces", "greaves", "gorget"):
        p[k] = gold_ends(p[k], 0.016).metallic()
    p["knees"] = gold_ends(p["knees"], 0.014).metallic()
    # 4. visor with eye slits
    hc = k1.HC
    vis = S.slab_y(S.cut(S.ellipsoid(hc + np.array([0, -0.03, 0.01]), (0.14, 0.13, 0.155)),
                         S.ellipsoid(hc, (0.128, 0.15, 0.142))), hc[1] - 0.11, hc[1] + 0.04)
    visor = lambda q: np.maximum(vis(q), 0.035 - q[..., 2])  # noqa: E731
    vm = part(visor, STEEL, "visor", 0.004)

    def slits(q):
        y = q[..., 1] - hc[1]
        eye = (np.abs(y - 0.005) < 0.008) & (np.abs(q[..., 0]) < 0.085)
        vents = (np.abs(q[..., 0]) < 0.06) & (y < -0.035) & (np.abs(((q[..., 0] + 0.06) % 0.024) - 0.012) < 0.004)
        return (q[..., 2] > 0.08) & (eye | vents)
    p["visor"] = vm.paint_where(slits, DARK).paint_where(lambda q: q[..., 1] > hc[1] + 0.03, GOLD).metallic()
    p.pop("head", None)  # face hidden: no need to mesh it
    # 5. cross instead of fleur on the pennant; cross on the cape
    tab = p["tabard"]
    ivory = np.all(np.isclose(tab.c, k1.IVORY, atol=0.02), axis=1)
    tab.c[ivory] = RED
    p["tabard"] = tab.paint_where(cross(0, 2.15 * H, 0.07, lambda q: q[..., 2] > 0.2), GOLD)
    p["cape"] = p["cape"].paint_where(cross(0, 3.3 * H, 0.13, lambda q: q[..., 2] < -0.1), GOLD)
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
