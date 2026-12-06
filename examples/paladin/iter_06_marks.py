"""Paladin · iteration 6: marks that read.

Critique of 05 (out/iter_05_order.png):
  1. chest cross is a speck -> 2x, it is the emblem of the Order
  2. cape cross is small and cut by the scabbard strap -> larger, higher
  3. gold ends on vambraces / greaves hide under sleeves and cuffs -> wider bands
Kept from 05 (imported): everything else.
"""
import iter_05_order as k5
from meshcraft import Mesh

TITLE = "Paladin · 06 marks"
EXPECT, RULER, STYLE, VIEWS = k5.EXPECT, k5.RULER, "toon", k5.VIEWS
NOTES = ["Fixes from 05: speck chest cross, hidden cape cross, invisible gold ends"]
H = k5.H


def build_parts() -> dict:
    p = k5.build_parts()
    p["breastplate"] = p["breastplate"].paint_where(k5.cross(0, 4.15 * H, 0.11, lambda q: q[..., 2] > 0.04), k5.GOLD)
    p["cape"] = p["cape"].paint_where(k5.cross(0, 3.55 * H, 0.2, lambda q: q[..., 2] < -0.1), k5.GOLD)
    for k in ("vambraces", "greaves"):
        p[k] = k5.gold_ends(p[k], 0.035)
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
