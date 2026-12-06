"""Paladin · iteration 7: silhouette.

Critique of 06 (front view next to both references):
  1. breastplate is a square box -> inverted trapezoid: wide at the pecs,
     narrow at the waist, keel kept; gold neck and waist bands
  2. gauntlets are grey mittens -> flared cuff with a gold band, boxy hand
     with painted finger gaps, thumb on the inside
  3. pauldrons are smooth domes -> lower and wider, tilted out like wings,
     three lames still, gold rim and a big gold rivet
  4. pennant and cape hide the thighs -> a darker plate on the outer thigh
     (cuisse) so the legs read as armored, not as navy tubes
Kept from 06 (imported): helm, visor, plume, cape, pennant, belt, legs below the knee.
"""
import numpy as np

import iter_06_marks as k6
from meshcraft import Mesh, sdf as S

TITLE = "Paladin · 07 silhouette (chest, gauntlets, pauldrons, cuisses)"
EXPECT, RULER, STYLE, VIEWS = k6.EXPECT, k6.RULER, "toon", k6.VIEWS
NOTES = ["Fixes from 06: box chest, mitten hands, dome pauldrons, bare navy thighs"]
k5 = k6.k5
k2 = k5.k2
H, j, part, m2 = k2.H, k2.j, k2.part, S.mirror_x
STEEL, STEEL_D, GOLD, NAVY = k2.STEEL, k2.STEEL_D, k2.GOLD, k5.NAVY
DARK = k5.DARK


def taper(f, y_bot, y_top, bottom_scale):
    """Narrow a shape toward y_bot: x is scaled from bottom_scale (at y_bot) to 1 (at y_top)."""
    def g(q):
        t = np.clip((q[..., 1] - y_bot) / (y_top - y_bot), 0, 1)
        s = bottom_scale + (1 - bottom_scale) * t
        return f(np.stack([q[..., 0] / s, q[..., 1], q[..., 2]], -1)) * np.minimum(s, 1)
    return g


def build_parts() -> dict:
    p = k6.build_parts()
    # 1. trapezoid chest
    chest = S.box(j(0, 4.2, 0.02), (0.25, 0.2, 0.085), 0.075)
    chest = taper(chest, 3.55 * H, 4.6 * H, 0.68)
    m = part(k2.keeled(chest, 0.05, 0.26), STEEL, "breastplate")
    m = k5.gold_ends(m, 0.022)
    m = m.paint_where(k5.cross(0, 4.15 * H, 0.11, lambda q: q[..., 2] > 0.04), GOLD)
    p["breastplate"] = m.metallic()
    # 2. gauntlets
    w = k2.WRIST
    cuff = S.capsule(w + j(0, 0.12), w - j(0, 0.12), 0.07, 0.1)
    hand = S.box(w - j(0, 0.42, -0.05), (0.068, 0.085, 0.06), 0.03)
    thumb = S.capsule(w - j(0.2, 0.3, -0.25), w - j(0.25, 0.5, -0.35), 0.026, 0.022)
    g = part(m2(S.smooth(cuff, hand, thumb, k=0.015)), STEEL_D, "gauntlets")
    wy = w[1]

    def finger_gaps(q):
        x = np.abs(q[..., 0]) - w[0]
        in_hand = (q[..., 1] < wy - 0.42 * H + 0.03) & (q[..., 1] > wy - 0.42 * H - 0.08)
        return in_hand & (np.abs(((x + 0.06) % 0.034) - 0.017) < 0.003) & (q[..., 2] > w[2])

    g = g.paint_where(lambda q: np.abs(q[..., 1] - (wy - 0.12 * H + 0.02)) < 0.012, GOLD).paint_where(finger_gaps, DARK)
    p["gauntlets"] = g.metallic()
    # 3. winged pauldrons
    sh = k2.SHOULDER
    cuts = [sh[1] + (0.12 - 0.17 * i) * H for i in range(3)]
    lames = []
    for i, c in enumerate(cuts):
        e = S.ellipsoid(sh + j(0.12 + 0.08 * i, 0.18 - 0.17 * i, 0), (0.18, 0.085, 0.15))
        lames.append(S.slab_y(S.cut(S.shell(e, 0.014), e), y0=c))
    pd = part(m2(S.union(*lames)), STEEL, "pauldrons", 0.005)
    pd = pd.paint_where(lambda q: np.min([np.abs(q[..., 1] - c) for c in cuts], axis=0) < 0.016, GOLD)
    p["pauldrons"] = pd.metallic()
    p["rivets"] = part(m2(S.sphere(sh + j(0.12, 0.32, 0.38), 0.038)), GOLD, "rivets", 0.004).metallic()
    # 4. cuisses on the outer thigh
    hip, knee = k2.HIP, k2.KNEE
    th = S.capsule(hip + j(0.05, -0.1), knee + j(0.02, 0.35), 0.13, 0.115)
    cuisse = S.cut(S.shell(th, 0.012), th)
    cuisse = S.cut(cuisse, lambda q: 0.14 - np.abs(q[..., 0]) * 1.0 - 0.0 * q[..., 2] + 0.0)  # keep outer side only
    p["cuisses"] = k5.gold_ends(part(m2(cuisse), STEEL, "cuisses", 0.005), 0.018).metallic()
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
