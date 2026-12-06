"""Iteration 1 · blockout.

Goal: proportions only. 1.78 m tall, 7.5 heads (head = 0.237 m).
Boxes and spheres, one color per body region. No detail yet.
"""
from meshcraft import Mesh, prims as P

TITLE = "Cultivator · 01 blockout (proportions)"
EXPECT = {"height": (1.70, 1.85), "width": (0.40, 0.80)}
RULER = 0.237
NOTES = ["7.5-head canon: chin at 6.5, nipples at 5.5, navel at 4.6, crotch at 3.75 heads",
         "Primitives only: check silhouette and landmarks before any organic work"]

H = 0.237
SKIN, CLOTH, DARK = (0.86, 0.72, 0.60), (0.85, 0.85, 0.82), (0.25, 0.25, 0.28)


def build() -> Mesh:
    head = P.sphere(H * 0.45, color=SKIN).scale(0.85, 1.0, 0.95).move(0, 7.0 * H, 0)
    neck = P.cylinder(0.05, 0.12, color=SKIN).move(0, 6.3 * H, 0)
    chest = P.box(0.38, 0.40, 0.22, CLOTH).move(0, 5.35 * H, 0)
    hips = P.box(0.33, 0.30, 0.21, CLOTH).move(0, 4.1 * H, 0)
    parts = [head, neck, chest, hips]
    for s in (-1, 1):
        parts += [
            P.box(0.10, 0.30, 0.10, CLOTH).move(s * 0.24, 5.0 * H, 0),       # upper arm
            P.box(0.085, 0.27, 0.085, CLOTH).move(s * 0.25, 3.85 * H, 0),    # forearm
            P.box(0.07, 0.16, 0.035, SKIN).move(s * 0.255, 3.05 * H, 0),     # hand
            P.box(0.14, 0.43, 0.14, DARK).move(s * 0.09, 2.85 * H, 0),       # thigh
            P.box(0.11, 0.41, 0.11, DARK).move(s * 0.09, 1.05 * H, 0),       # shin
            P.box(0.10, 0.07, 0.25, DARK).move(s * 0.09, 0.035, 0.04),       # foot
        ]
    return Mesh.join(parts)
