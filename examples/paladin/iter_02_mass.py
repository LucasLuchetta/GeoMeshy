"""Paladin · iteration 2: mass. The kit is right, the body is a stick figure.

Critique of 01 (side by side with the reference, out/compare_01.png):
  1. limbs are half as thick as the reference: vambrace and thigh are about
     as wide as the helm there, ours about 0.45 helm
       -> every limb rebuilt with ~1.6x radii, arms hang outside the pauldrons
  2. plume is a small red hook; the reference's is a fan of feathers about
     one head tall that curls back past the nape
       -> five feather chains in a fan, thick at the root
  3. chest still reads as a ball -> wider, flatter plate, keel kept, big gorget
  4. cape is a narrow board -> wide from pauldron to pauldron, flares at the
     hem, gold border at the bottom
  5. pennant too small -> from belt to below the knees, wider
  6. pauldrons small next to the new arms -> bigger lames
Kept from 01 (imported): helm, discs, belt, buckle, scabbard, palette.
"""
import numpy as np

import iter_01_kit as k1
from meshcraft import Mesh, sdf as S

TITLE = "Paladin · 02 mass (limbs, plume, cape, chest)"
EXPECT = {"height": (1.8, 2.15)}
RULER = k1.RULER
STYLE = "toon"
VIEWS = k1.VIEWS
NOTES = ["Fixes from 01: stick limbs, small plume, ball chest, board cape, small pennant",
         "Target: examples/paladin/reference.png"]

H, j, T, b1, b2 = k1.H, k1.j, k1.T, k1.b1, k1.b2
STEEL, STEEL_D, GOLD, BROWN = k1.STEEL, k1.STEEL_D, k1.GOLD, k1.BROWN
SHOULDER, ELBOW, WRIST = j(1.12, 4.45, -0.05), j(1.38, 3.5, -0.08), j(1.45, 2.72, 0.08)
HIP, KNEE, ANKLE = j(0.5, 3.0), j(0.62, 1.62, 0.08), j(0.68, 0.38, -0.02)
part, m2 = k1.part, S.mirror_x


def keeled(f, depth, slope):
    """Push the front of a shape forward at x=0: a central ridge, the look of plate armor."""
    return lambda q: f(q - np.stack([0 * q[..., 0], 0 * q[..., 0], depth - slope * np.abs(q[..., 0])], -1))


def lame(center, radii, gap, y_cut):
    e = S.ellipsoid(center, radii)
    return S.slab_y(S.cut(S.shell(e, gap), e), y0=y_cut)


def plume():
    hc = k1.HC
    chain = np.array([(0, 0.14, 0.03), (0, 0.27, 0.0), (0, 0.33, -0.12), (0, 0.3, -0.25),
                      (0, 0.19, -0.34), (0, 0.06, -0.36), (0, -0.02, -0.3)])
    feathers = []
    for s in (-2, -1, 0, 1, 2):
        pts = hc + chain * np.array([1, 1 - 0.1 * abs(s), 1 - 0.08 * abs(s)]) + np.array([0.028 * s, 0, 0])
        pts[:, 0] += np.linspace(0, 0.05 * s, len(pts))
        for i in range(len(pts) - 1):
            r = 0.055 - 0.0065 * i - 0.006 * abs(s)
            feathers.append(S.capsule(pts[i], pts[i + 1], max(r, 0.012), max(r - 0.006, 0.008)))
    return part(S.smooth(*feathers, k=0.02), b1.HAIR, "plume", 0.0045)


def cape():
    back = S.ellipsoid(j(0, 3.0, -0.25), (0.4, 1.25, 0.22))
    wall = S.cut(S.shell(back, 0.012), back)

    def flare(q):  # wider toward the hem: scale x by height
        t = np.clip((4.4 * H - q[..., 1]) / (2.8 * H), 0, 1)
        return np.stack([q[..., 0] / (1 + 0.35 * t), q[..., 1], q[..., 2]], -1)
    behind = lambda q: q[..., 2] + 0.05  # noqa: E731
    f = lambda q: np.maximum(wall(flare(q)), behind(q))  # noqa: E731
    m = part(S.slab_y(f, 1.6 * H, 4.45 * H), T["cloth"], "cape", 0.006)
    return m.paint_where(lambda q: q[..., 1] < 1.6 * H + 0.03, GOLD)


def build_parts() -> dict:
    p = k1.build_parts()
    for k in ("elbows", "knees", "greaves", "boots", "cuffs", "thighs", "sleeves", "vambraces", "gauntlets"):
        p.pop(k, None)
    # 1. limbs
    p["sleeves"] = part(m2(S.capsule(SHOULDER, ELBOW, 0.088, 0.078)), T["cloth"], "sleeves")
    p["vambraces"] = part(m2(keeled(S.capsule(ELBOW + j(0, -0.15), WRIST + j(0, 0.15), 0.092, 0.08), 0.0, 0.0)),
                          STEEL, "vambraces").metallic()
    p["elbows"] = part(m2(S.ellipsoid(ELBOW + j(0.05, 0, -0.12), (0.075, 0.07, 0.06))), STEEL, "elbows").metallic()
    p["gauntlets"] = part(m2(S.smooth(S.capsule(WRIST + j(0, 0.1), WRIST - j(0, 0.15), 0.085, 0.08),
                                      S.ellipsoid(WRIST - j(0, 0.42, -0.05), (0.075, 0.09, 0.08)), k=0.03)),
                          STEEL_D, "gauntlets")
    p["thighs"] = part(m2(S.capsule(HIP, KNEE, 0.12, 0.1)), T["cloth"], "thighs")
    p["knees"] = part(m2(keeled(S.ellipsoid(KNEE + j(0, 0.05, 0.22), (0.095, 0.085, 0.06)), 0.02, 0.15)),
                      STEEL, "knees").metallic()
    p["greaves"] = part(m2(keeled(S.capsule(KNEE - j(0, 0.2), ANKLE + j(0, 0.55), 0.095, 0.08), 0.015, 0.12)),
                        STEEL, "greaves").metallic()
    boot = S.smooth(S.capsule(ANKLE + j(0, 0.5), ANKLE, 0.09, 0.085),
                    S.box((ANKLE[0], 0.06, 0.07), (0.08, 0.06, 0.16), 0.05), k=0.04)
    p["boots"] = part(m2(boot), b1.LEATHER, "boots")
    p["cuffs"] = part(m2(S.capsule(ANKLE + j(0, 0.72), ANKLE + j(0, 0.5), 0.105, 0.1)), BROWN, "cuffs")
    # 2. plume
    p["plume"] = plume()
    # 3. chest + gorget
    chest = S.ellipsoid(j(0, 4.2, 0.02), (0.25, 0.2, 0.15))
    p["breastplate"] = part(keeled(chest, 0.03, 0.15), STEEL, "breastplate").paint_where(
        lambda q: (q[..., 1] < 3.62 * H) & (q[..., 2] > 0), GOLD).metallic()
    p["gorget"] = part(S.slab_y(S.ellipsoid(j(0, 4.85, -0.02), (0.15, 0.12, 0.12)), y0=4.6 * H), STEEL, "gorget").metallic()
    # 4. cape
    p["cape"] = cape()
    # 5. bigger pennant: scale the iteration-1 one around its top
    tab = p["tabard"]
    top = 2.95 * H
    v = tab.v.copy()
    v[:, 0] *= 1.3
    v[:, 1] = top + (v[:, 1] - top) * 1.25
    v[:, 2] += 0.03
    tab.v = v
    p["tabard"] = tab
    # 6. bigger pauldrons with gold rims
    cuts = [SHOULDER[1] + (0.08 - 0.2 * i) * H for i in range(3)]
    lames = [lame(SHOULDER + j(0.05 + 0.07 * i, 0.2 - 0.2 * i, 0), (0.16, 0.11, 0.14), 0.014, c) for i, c in enumerate(cuts)]
    p["pauldrons"] = part(m2(S.union(*lames)), STEEL, "pauldrons", 0.005).paint_where(
        lambda q: np.min([np.abs(q[..., 1] - c) for c in cuts], axis=0) < 0.014, GOLD).metallic()
    p["rivets"] = part(m2(S.sphere(SHOULDER + j(0.0, 0.25, 0.45), 0.03)), GOLD, "rivets", 0.004)
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
