"""Paladin of the Order: a stylized RTS hero, every armor piece its own part.

Built over seven critique rounds against two reference sheets (kept local).
What each round fixed, in order:
  1. kit: closed helm with face opening, plume, pointed pennant, gold trims,
     keeled chest, wide belt, scabbard, boot cuffs
  2. mass: limbs ~1.6x thicker, plume as a fan of feathers, wide cape
  3. fit: cape close to the back, scabbard outside it, flatter chest
  4. legs: boots lowered so the greaves show
  5. palette: navy under-cloth, gold band on every plate end, visor with
     eye slits, gold cross of the Order on chest, pennant and cape
  6. marks: crosses large enough to read at game scale
  7. silhouette: trapezoid chest, gauntlets with cuff and fingers, winged
     pauldrons, cuisses on the outer thigh
Team colors: MESHCRAFT_TEAM=red|white.
"""
import os

import numpy as np

from meshcraft import Mesh, prims as P, sdf as S

TITLE = "Paladin of the Order"
EXPECT = {"height": (1.8, 2.15)}
RULER = 0.28
STYLE = "toon"
VIEWS = ("front", "side", "back", "three_quarter", "game")
NOTES = ["Heroic 6-head canon; every armor piece is a part, so the ink lines describe the armor",
         "Team colors: MESHCRAFT_TEAM=red|white"]

H = 0.28
PALETTES = {
    "red": dict(cloth=(0.62, 0.13, 0.15), tabard=(0.62, 0.13, 0.15)),
    "white": dict(cloth=(0.88, 0.86, 0.80), tabard=(0.90, 0.88, 0.82)),
}
T = PALETTES[os.environ.get("MESHCRAFT_TEAM", "red")]
SKIN = (0.93, 0.74, 0.60)
PLUME = (0.78, 0.16, 0.13)
STEEL = (0.74, 0.77, 0.80)
STEEL_D = (0.42, 0.45, 0.50)
LEATHER = (0.45, 0.28, 0.17)
BROWN = (0.36, 0.22, 0.15)
GOLD = (0.90, 0.70, 0.28)
NAVY = (0.14, 0.17, 0.27)
DARK = (0.07, 0.07, 0.09)
SKIRT = (0.30, 0.10, 0.12)


def j(x, y, z=0.0):
    """Body units (one head = 0.28 m) to meters."""
    return np.array((x * H, y * H, z * H))


HEAD_C = j(0, 5.55, 0.0)
SHOULDER, ELBOW, WRIST = j(1.12, 4.45, -0.05), j(1.38, 3.5, -0.08), j(1.45, 2.72, 0.08)
HIP, KNEE, ANKLE = j(0.5, 3.0), j(0.62, 1.62, 0.08), j(0.68, 0.38, -0.02)
m2 = S.mirror_x


def part(f, color, name, res=0.0055):
    return S.mesh(f, res=res, color=color).named(name)


# ---------------------------------------------------------------- helpers
def keeled(f, depth, slope):
    """Push the front of a shape forward at x=0: a central ridge, the look of plate armor."""
    return lambda q: f(q - np.stack([0 * q[..., 0], 0 * q[..., 0], depth - slope * np.abs(q[..., 0])], -1))


def taper(f, y_bot, y_top, bottom_scale):
    """Narrow a shape toward y_bot: x is scaled from bottom_scale (at y_bot) to 1 (at y_top)."""
    def g(q):
        t = np.clip((q[..., 1] - y_bot) / (y_top - y_bot), 0, 1)
        s = bottom_scale + (1 - bottom_scale) * t
        return f(np.stack([q[..., 0] / s, q[..., 1], q[..., 2]], -1)) * np.minimum(s, 1)
    return g


def lame(center, radii, gap, y_cut):
    """A curved armor plate: thin shell of an ellipsoid, open below y_cut."""
    e = S.ellipsoid(center, radii)
    return S.slab_y(S.cut(S.shell(e, gap), e), y0=y_cut)


def gold_ends(m: Mesh, band=0.018) -> Mesh:
    """Gold band at the top and bottom of a plate."""
    y0, y1 = m.v[:, 1].min(), m.v[:, 1].max()
    return m.paint_where(lambda q: (q[..., 1] > y1 - band) | (q[..., 1] < y0 + band), GOLD)


def cross(cx, cy, s, side):
    """Mask of the Order's cross at (cx, cy), size s; `side` picks the cloth face."""
    def f(q):
        x, y = q[..., 0] - cx, q[..., 1] - cy
        v = (np.abs(x) < 0.16 * s) & (np.abs(y) < s)
        h = (np.abs(y - 0.3 * s) < 0.16 * s) & (np.abs(x) < 0.6 * s)
        tips = (np.hypot(np.abs(x) - 0.6 * s, y - 0.3 * s) < 0.2 * s) | (np.hypot(x, y - s) < 0.2 * s)
        return side(q) & (v | h | tips)
    return f


# ---------------------------------------------------------------- head
def helm() -> list:
    outer = S.ellipsoid(HEAD_C + np.array([0, 0.01, -0.005]), (0.135, 0.155, 0.145))
    shell = S.slab_y(S.cut(outer, S.ellipsoid(HEAD_C, (0.118, 0.137, 0.128))), y0=HEAD_C[1] - 0.11)

    def window(q):  # face opening, closed by the visor
        dx = np.abs(q[..., 0]) - 0.078
        dy = np.abs(q[..., 1] - (HEAD_C[1] - 0.035)) - 0.07
        return np.maximum(np.maximum(dx, dy), 0.03 - q[..., 2])
    shell = S.cut(shell, window)
    brow = S.slab_y(S.cut(S.ellipsoid(HEAD_C + np.array([0, 0.045, 0.012]), (0.142, 0.05, 0.152)),
                          S.ellipsoid(HEAD_C, (0.125, 0.16, 0.135))), y0=HEAD_C[1] + 0.01)
    brow_front = lambda q: np.maximum(brow(q), 0.02 - q[..., 2])  # noqa: E731
    m = part(S.union(shell, brow_front), STEEL, "helm", 0.0045)
    m = m.paint_where(lambda q: (q[..., 2] > 0.05) & (np.abs(q[..., 0]) < 0.015) & (q[..., 1] > HEAD_C[1] + 0.04), GOLD)
    discs = m2(S.capsule(HEAD_C + np.array([0.13, -0.02, 0.0]), HEAD_C + np.array([0.155, -0.02, 0.0]), 0.032))

    vis = S.slab_y(S.cut(S.ellipsoid(HEAD_C + np.array([0, -0.03, 0.01]), (0.14, 0.13, 0.155)),
                         S.ellipsoid(HEAD_C, (0.128, 0.15, 0.142))), HEAD_C[1] - 0.11, HEAD_C[1] + 0.04)
    visor = part(lambda q: np.maximum(vis(q), 0.035 - q[..., 2]), STEEL, "visor", 0.004)

    def slits(q):
        y = q[..., 1] - HEAD_C[1]
        eye = (np.abs(y - 0.005) < 0.008) & (np.abs(q[..., 0]) < 0.085)
        vents = (np.abs(q[..., 0]) < 0.06) & (y < -0.035) & (np.abs(((q[..., 0] + 0.06) % 0.024) - 0.012) < 0.004)
        return (q[..., 2] > 0.08) & (eye | vents)
    visor = visor.paint_where(slits, DARK).paint_where(lambda q: q[..., 1] > HEAD_C[1] + 0.03, GOLD)
    return [m.metallic(), part(discs, GOLD, "helm_discs", 0.004), visor.metallic()]


def plume() -> Mesh:
    """Five feather chains in a fan, curling back past the nape."""
    chain = np.array([(0, 0.14, 0.03), (0, 0.27, 0.0), (0, 0.33, -0.12), (0, 0.3, -0.25),
                      (0, 0.19, -0.33), (0, 0.07, -0.34), (0, 0.0, -0.28)])
    feathers = []
    for s in (-2, -1, 0, 1, 2):
        pts = HEAD_C + chain * np.array([1, 1 - 0.07 * abs(s), 1 - 0.1 * abs(s)])
        pts[:, 0] += np.linspace(0, 0.022 * s, len(pts)) + 0.012 * s
        for i in range(len(pts) - 1):
            r = 0.058 - 0.0065 * i - 0.005 * abs(s)
            feathers.append(S.capsule(pts[i], pts[i + 1], max(r, 0.014), max(r - 0.006, 0.01)))
    return part(S.smooth(*feathers, k=0.035), PLUME, "plume", 0.0045)


# ---------------------------------------------------------------- torso
def breastplate() -> Mesh:
    chest = taper(S.box(j(0, 4.2, 0.02), (0.25, 0.2, 0.085), 0.075), 3.55 * H, 4.6 * H, 0.68)
    m = gold_ends(part(keeled(chest, 0.05, 0.26), STEEL, "breastplate"), 0.022)
    return m.paint_where(cross(0, 4.15 * H, 0.11, lambda q: q[..., 2] > 0.04), GOLD).metallic()


def pennant() -> Mesh:
    """Pointed tabard from the belt to below the knees, gold border, cross."""
    top, bot = 2.95 * H, 1.75 * H

    def f(q):
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        return np.maximum.reduce([np.abs(x) - 0.1, y - top, (bot + 0.09) - 0.9 * np.abs(x) - y, np.abs(z - 0.215) - 0.008])
    m = S.mesh(f, res=0.0045, color=T["tabard"])
    m = m.paint_where(lambda q: (q[..., 2] > 0.21) & ((np.abs(q[..., 0]) > 0.082)
                                                     | (q[..., 1] - ((bot + 0.09) - 0.9 * np.abs(q[..., 0])) < 0.02)), GOLD)
    v = m.v.copy()  # longer and wider than the first cut
    v[:, 0] *= 1.3
    v[:, 1] = top + (v[:, 1] - top) * 1.25
    v[:, 2] += 0.03
    m.v = v
    return m.paint_where(cross(0, 2.15 * H, 0.07, lambda q: q[..., 2] > 0.2), GOLD).named("tabard")


def cape() -> Mesh:
    back = S.ellipsoid(j(0, 3.0, -0.1), (0.3, 1.25, 0.16))
    wall = S.cut(S.shell(back, 0.011), back)

    def flare(q):  # wider toward the hem
        t = np.clip((3.0 * H - q[..., 1]) / (1.4 * H), 0, 1)
        return np.stack([q[..., 0] / (1 + 0.28 * t), q[..., 1], q[..., 2] / (1 + 0.15 * t)], -1)
    m = part(S.slab_y(lambda q: np.maximum(wall(flare(q)), q[..., 2] + 0.02), 1.65 * H, 4.5 * H), T["cloth"], "cape", 0.006)
    m = m.paint_where(lambda q: q[..., 1] < 1.65 * H + 0.028, GOLD)
    return m.paint_where(cross(0, 3.55 * H, 0.2, lambda q: q[..., 2] < -0.1), GOLD)


def torso() -> list:
    faulds = [lame(j(0, 3.25 - 0.17 * i), (0.155 + 0.012 * i, 0.09, 0.12 + 0.01 * i), 0.008, (3.17 - 0.17 * i) * H)
              for i in range(3)]
    waist = S.ellipsoid(j(0, 3.12, 0.03), (0.18, 0.3, 0.135))
    return [
        part(S.capsule(j(0, 4.6), j(0, 5.15, 0.05), 0.055), SKIN, "neck", 0.007),
        gold_ends(part(S.slab_y(S.ellipsoid(j(0, 4.85, -0.02), (0.15, 0.12, 0.12)), y0=4.6 * H), STEEL, "gorget"), 0.016).metallic(),
        breastplate(),
        part(S.slab_y(S.shell(S.ellipsoid(j(0, 3.55, 0.04), (0.15, 0.13, 0.11)), 0.006), y1=3.75 * H), STEEL, "plackart", 0.0065).metallic(),
        part(S.union(*faulds), STEEL, "faulds", 0.005).metallic(),
        part(S.slab_y(S.shell(waist, 0.012), 3.03 * H, 3.22 * H), BROWN, "belt"),
        part(S.box(j(0, 3.125, 0.55), (0.032, 0.026, 0.008), 0.004), GOLD, "buckle", 0.004),
        part(S.box(j(0.38, 3.15, 0.25), (0.035, 0.045, 0.03), 0.012), LEATHER, "pouch", 0.0065),
        part(S.cone_y(j(0, 2.35), 0.2, 0.16, 0.85 * H), SKIRT, "skirt", 0.007),
        pennant(),
        cape(),
    ]


# ---------------------------------------------------------------- arms
def arms() -> list:
    cuts = [SHOULDER[1] + (0.12 - 0.17 * i) * H for i in range(3)]
    lames = []
    for i, c in enumerate(cuts):  # winged pauldrons: three lames stepping down and out
        e = S.ellipsoid(SHOULDER + j(0.12 + 0.08 * i, 0.18 - 0.17 * i, 0), (0.18, 0.085, 0.15))
        lames.append(S.slab_y(S.cut(S.shell(e, 0.014), e), y0=c))
    pauldrons = part(m2(S.union(*lames)), STEEL, "pauldrons", 0.005)
    pauldrons = pauldrons.paint_where(lambda q: np.min([np.abs(q[..., 1] - c) for c in cuts], axis=0) < 0.016, GOLD)

    cuff = S.capsule(WRIST + j(0, 0.12), WRIST - j(0, 0.12), 0.07, 0.1)
    hand = S.box(WRIST - j(0, 0.42, -0.05), (0.068, 0.085, 0.06), 0.03)
    thumb = S.capsule(WRIST - j(0.2, 0.3, -0.25), WRIST - j(0.25, 0.5, -0.35), 0.026, 0.022)
    gauntlets = part(m2(S.smooth(cuff, hand, thumb, k=0.015)), STEEL_D, "gauntlets")
    wy = WRIST[1]

    def finger_gaps(q):
        x = np.abs(q[..., 0]) - WRIST[0]
        in_hand = (q[..., 1] < wy - 0.42 * H + 0.03) & (q[..., 1] > wy - 0.42 * H - 0.08)
        return in_hand & (np.abs(((x + 0.06) % 0.034) - 0.017) < 0.003) & (q[..., 2] > WRIST[2])
    gauntlets = gauntlets.paint_where(lambda q: np.abs(q[..., 1] - (wy - 0.12 * H + 0.02)) < 0.012, GOLD)
    gauntlets = gauntlets.paint_where(finger_gaps, DARK)
    return [
        pauldrons.metallic(),
        part(m2(S.sphere(SHOULDER + j(0.12, 0.32, 0.38), 0.038)), GOLD, "rivets", 0.004).metallic(),
        part(m2(S.capsule(SHOULDER, ELBOW, 0.088, 0.078)), NAVY, "sleeves"),
        gold_ends(part(m2(S.capsule(ELBOW + j(0, -0.15), WRIST + j(0, 0.15), 0.092, 0.08)), STEEL, "vambraces"), 0.035).metallic(),
        part(m2(S.ellipsoid(ELBOW + j(0.05, 0, -0.12), (0.075, 0.07, 0.06))), STEEL, "elbows").metallic(),
        gauntlets.metallic(),
    ]


# ---------------------------------------------------------------- legs
def legs() -> list:
    th = S.capsule(HIP + j(0.05, -0.1), KNEE + j(0.02, 0.35), 0.13, 0.115)
    cuisse = S.cut(S.cut(S.shell(th, 0.012), th), lambda q: 0.14 - np.abs(q[..., 0]))  # outer side only
    boot = S.smooth(S.capsule(ANKLE + j(0, 0.28), ANKLE, 0.088, 0.085),
                    S.box((ANKLE[0], 0.06, 0.07), (0.08, 0.06, 0.16), 0.05), k=0.04)
    return [
        part(m2(S.capsule(HIP, KNEE, 0.12, 0.1)), NAVY, "thighs"),
        gold_ends(part(m2(cuisse), STEEL, "cuisses", 0.005), 0.018).metallic(),
        gold_ends(part(m2(keeled(S.ellipsoid(KNEE + j(0, 0.05, 0.22), (0.095, 0.085, 0.06)), 0.02, 0.15)), STEEL, "knees"), 0.014).metallic(),
        gold_ends(part(m2(keeled(S.capsule(KNEE - j(0, 0.15), ANKLE + j(0, 0.45), 0.092, 0.078), 0.015, 0.12)), STEEL, "greaves"), 0.035).metallic(),
        part(m2(boot), LEATHER, "boots"),
        part(m2(S.capsule(ANKLE + j(0, 0.5), ANKLE + j(0, 0.3), 0.104, 0.098)), BROWN, "cuffs"),
    ]


# ---------------------------------------------------------------- sword on the back
def sword() -> list:
    blade = Mesh.join([P.box(0.075, 1.1, 0.014, STEEL),
                       P.cone(0.053, 0.1, 4, STEEL).scale(1, 1, 0.26).rotate("y", 45).move(0, -0.55, 0).rotate("x", 180)
                       .move(0, -1.1, 0)]).named("blade")
    fuller = P.box(0.016, 0.9, 0.016, STEEL_D).move(0, 0.05, 0).named("fuller")
    hilt = Mesh.join([P.box(0.26, 0.035, 0.045, GOLD).move(0, 0.57, 0), P.cylinder(0.02, 0.22, 8, LEATHER).move(0, 0.58, 0),
                      P.sphere(0.035, 10, 6, GOLD).move(0, 0.81, 0)]).named("hilt")
    sw = Mesh.join([blade, fuller, hilt]).rotate("z", 28).move(0.04, 1.02, -0.28)
    sw.metal.add("blade")
    sheath = Mesh.join([P.box(0.095, 1.12, 0.035, BROWN), P.cone(0.05, 0.12, 8, GOLD).rotate("x", 180).move(0, -0.56, 0),
                        P.box(0.11, 0.05, 0.045, GOLD).move(0, 0.54, 0)])
    return [sw, sheath.rotate("z", 28).move(0.04, 1.02, -0.3).named("scabbard")]


def build_parts() -> dict:
    parts = helm() + [plume()] + torso() + arms() + legs() + sword()
    return {m.name or f"part{i}": m for i, m in enumerate(parts)}


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
