"""Paladin · iteration 1: the reference's kit on the knight's body.

Reading of the reference (examples/paladin/reference.png, kept out of git), worst gap first:
  1. head: closed helm with the face in an opening, brow visor, gold side
     discs, red plume curling back            -> we had bare red hair
  2. tabard: pointed pennant, gold border, white fleur-de-lis -> plain strip
  3. gold trim on every plate edge (pauldron lames, chest)   -> none
  4. breastplate has a central keel (V)                       -> round blob
  5. wide brown belt + big gold buckle                        -> thin belt
  6. sword sits in a brown scabbard with a gold chape         -> bare blade
  7. boots: big, with a turned-down cuff                      -> plain
Kept (imported from examples/knight/iter_05_final): body, stance, arms,
pauldron lames, faulds, legs, cape, palette.
"""
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "knight"))
import iter_01_parts as b1  # noqa: E402
import iter_02_character as b2  # noqa: E402
import iter_04_refine as b4  # noqa: E402
import iter_05_final as b5  # noqa: E402
from meshcraft import Mesh, prims as P, sdf as S  # noqa: E402

TITLE = "Paladin · 01 kit (helm, plume, pennant, gold trim, scabbard)"
EXPECT = {"height": (1.7, 2.1)}
RULER = b1.RULER
STYLE = "toon"
VIEWS = b2.VIEWS
NOTES = ["Target: examples/paladin/reference.png",
         "Fixes: helm + plume, pennant with fleur-de-lis, gold trims, keeled chest, belt, scabbard, boot cuffs"]

H, j, T = b1.H, b1.j, b1.T
STEEL, STEEL_D, GOLD, LEATHER = b1.STEEL, b1.STEEL_D, b1.GOLD, b1.LEATHER
BROWN = (0.36, 0.22, 0.15)
IVORY = (0.95, 0.90, 0.82)
HC = b2.HEAD_C


def part(f, color, name, res=0.0055):
    return S.mesh(f, res=res, color=color).named(name)


def helm():
    outer = S.ellipsoid(HC + np.array([0, 0.01, -0.005]), (0.135, 0.155, 0.145))
    shell = S.slab_y(S.cut(outer, S.ellipsoid(HC, (0.118, 0.137, 0.128))), y0=HC[1] - 0.11)

    def window(q):  # face opening: in front, between chin and brow
        dx = np.abs(q[..., 0]) - 0.078
        dy = np.abs(q[..., 1] - (HC[1] - 0.035)) - 0.07
        return np.maximum(np.maximum(dx, dy), 0.03 - q[..., 2])
    shell = S.cut(shell, window)
    brow = S.slab_y(S.cut(S.ellipsoid(HC + np.array([0, 0.045, 0.012]), (0.142, 0.05, 0.152)),
                          S.ellipsoid(HC, (0.125, 0.16, 0.135))), y0=HC[1] + 0.01)
    brow_f = lambda q: np.maximum(brow(q), 0.02 - q[..., 2])  # noqa: E731  front half only
    disc = S.mirror_x(S.capsule(HC + np.array([0.13, -0.02, 0.0]), HC + np.array([0.155, -0.02, 0.0]), 0.032))
    m_helm = part(S.union(shell, brow_f), STEEL, "helm", 0.0045)
    m_helm = m_helm.paint_where(lambda q: (q[..., 2] > 0.05) & (np.abs(q[..., 0]) < 0.015) & (q[..., 1] > HC[1] + 0.04), GOLD)
    return m_helm.metallic(), part(disc, GOLD, "helm_discs", 0.004)


def plume():
    pts = [HC + np.array(v) for v in ((0, 0.15, 0.02), (0, 0.24, -0.02), (0, 0.27, -0.12), (0, 0.22, -0.22),
                                     (0, 0.12, -0.28), (0, 0.02, -0.26))]
    caps = []
    for i in range(len(pts) - 1):
        r0 = 0.05 - 0.007 * i
        caps.append(S.capsule(pts[i], pts[i + 1], r0, r0 - 0.007))
    curl = S.capsule(pts[-1], pts[-1] + np.array([0, -0.02, 0.06]), 0.016, 0.008)
    flank = [S.capsule(pts[1] + np.array([s * 0.03, -0.02, 0]), pts[3] + np.array([s * 0.05, -0.03, -0.02]), 0.03, 0.012)
             for s in (-1, 1)]
    return part(S.smooth(*caps, curl, *flank, k=0.025), b1.HAIR, "plume", 0.0045)


def pennant():
    cy, top, bot = 2.45 * H, 2.95 * H, 1.75 * H

    def f(q):
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        side = np.abs(x) - 0.1
        up = y - top
        v = (bot + 0.09) - 0.9 * np.abs(x) - y  # pointed bottom
        slab = np.abs(z - 0.215) - 0.008
        return np.maximum.reduce([side, up, v, slab])
    m = S.mesh(f, res=0.0045, color=T["tabard"])

    def border(q):
        x, y = np.abs(q[..., 0]), q[..., 1]
        return (q[..., 2] > 0.21) & ((x > 0.082) | (y - ((bot + 0.09) - 0.9 * x) < 0.02))

    def fleur(q):
        x, y = q[..., 0], q[..., 1] - 2.2 * H
        ok = q[..., 2] > 0.21
        petal_c = (np.abs(x) < 0.011) & (y > -0.01) & (y < 0.07) & (np.abs(x) < 0.013 * (1 - y / 0.075) + 0.004)
        petal_s = np.hypot((np.abs(x) - 0.03) / 0.017, (y - 0.02) / 0.03) < 1
        bar = (np.abs(x) < 0.035) & (np.abs(y + 0.012) < 0.007)
        stem = (np.abs(x) < 0.008) & (y > -0.06) & (y < 0)
        return ok & (petal_c | petal_s | bar | stem)
    del cy
    return m.paint_where(border, GOLD).paint_where(fleur, IVORY).named("tabard")


def build_parts() -> dict:
    p = b5.build_parts()
    for k in ("hair", "stubble"):
        p.pop(k, None)
    p["helm"], p["helm_discs"] = helm()
    p["plume"] = plume()
    p["tabard"] = pennant()
    # keeled breastplate with a gold lower edge
    chest = S.ellipsoid(j(0, 4.15, 0.05), (0.205, 0.175, 0.14))
    keel = lambda q: chest(q - np.stack([0 * q[..., 0], 0 * q[..., 0], 0.035 - 0.18 * np.abs(q[..., 0])], -1))  # noqa: E731
    p["breastplate"] = part(keel, STEEL, "breastplate").paint_where(
        lambda q: (q[..., 1] < 3.66 * H) & (q[..., 2] > 0), GOLD).metallic()
    # gold rim on each pauldron lame
    cuts = [b2.SHOULDER[1] + (0.05 - 0.17 * i) * H for i in range(3)]
    p["pauldrons"] = p["pauldrons"].paint_where(
        lambda q: np.min([np.abs(q[..., 1] - c) for c in cuts], axis=0) < 0.012, GOLD)
    # wide belt + buckle
    waist = S.ellipsoid(j(0, 3.12, 0.03), (0.18, 0.3, 0.135))
    p["belt"] = part(S.slab_y(S.shell(waist, 0.012), 3.03 * H, 3.22 * H), BROWN, "belt")
    p["buckle"] = part(S.box(j(0, 3.125, 0.55), (0.032, 0.026, 0.008), 0.004), GOLD, "buckle", 0.004)
    # boot cuffs
    ank = b2.ANKLE
    p["cuffs"] = part(S.mirror_x(S.capsule(ank + j(0, 0.55), ank + j(0, 0.38), 0.075, 0.07)), BROWN, "cuffs")
    # scabbard over the blade, same transform as the sword
    sc = Mesh.join([P.box(0.095, 1.12, 0.035, BROWN), P.cone(0.05, 0.12, 8, GOLD).rotate("x", 180).move(0, -0.56, 0),
                    P.box(0.11, 0.05, 0.045, GOLD).move(0, 0.54, 0)])
    p["scabbard"] = sc.rotate("z", 28).move(0.04, 1.02, -0.24).named("scabbard")
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
