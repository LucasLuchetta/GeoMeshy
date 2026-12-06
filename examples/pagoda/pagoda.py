"""Hard-surface example: a five-tier pagoda from parametric primitives.

Everything is a function of a few numbers: change TIERS or the taper and
the whole building follows.
"""
import numpy as np

from meshcraft import Mesh, prims as P

TITLE = "Pagoda · parametric hard surface"
EXPECT = {"height": (8, 14)}
NOTES = ["Curved roofs are lathe profiles with 4 segments (square plan) and upturned eaves",
         "TIERS, BASE and TAPER drive the whole building"]

TIERS, BASE, TAPER, STORY = 5, 4.2, 0.82, 1.55
WALL, PILLAR, ROOF, STONE, GOLD = (0.86, 0.80, 0.68), (0.62, 0.14, 0.11), (0.20, 0.30, 0.30), (0.62, 0.60, 0.56), (0.85, 0.66, 0.25)


def roof(w, y):
    # square roof = 4-sided lathe rotated 45 deg; profile sags then turns up at the eave
    r = w * 0.78
    prof = [(r * 1.0, 0.10), (r * 0.98, 0.0), (r * 0.80, 0.16), (r * 0.55, 0.42), (r * 0.30, 0.62), (0.0, 0.70)]
    return P.lathe(prof, 4, ROOF).rotate("y", 45).move(0, y, 0)


def build() -> Mesh:
    parts = [P.box(BASE * 1.35, 0.5, BASE * 1.35, STONE).move(0, 0.25, 0),
             P.box(BASE * 1.15, 0.25, BASE * 1.15, STONE).move(0, 0.62, 0)]
    y, w = 0.75, BASE
    for t in range(TIERS):
        core = w * 0.7
        parts.append(P.box(core, STORY * 0.75, core, WALL).move(0, y + STORY * 0.375, 0))
        for sx in (-1, 1):
            for sz in (-1, 1):
                parts.append(P.cylinder(0.07 * w / BASE + 0.03, STORY * 0.75, 10, PILLAR)
                             .move(sx * core / 2, y, sz * core / 2))
        parts.append(P.box(core * 1.08, 0.08, core * 1.08, PILLAR).move(0, y + STORY * 0.75, 0))
        parts.append(roof(w, y + STORY * 0.78))
        y += STORY * 0.95
        w *= TAPER
    spire = P.lathe([(0.12, 0), (0.12, 0.3), (0.22, 0.35), (0.05, 0.45), (0.16, 0.6),
                     (0.05, 0.75), (0.13, 0.9), (0.04, 1.05), (0.0, 1.5)], 16, GOLD)
    parts.append(spire.move(0, y + 0.1, 0))
    return Mesh.join(parts)
