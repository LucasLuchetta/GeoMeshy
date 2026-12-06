"""Paladin · iteration 4: legs.

Critique of 03 (out/iter_03_fit.png, front and side):
  1. boots + cuffs climb to 1.3 units and eat the greaves; the reference's
     boots stop at ~0.85 with the cuff, greaves run 0.85-1.6, knee 1.6-2.0
       -> boot shaft and cuff lowered, greave lengthened down to the cuff
Kept from 03 (imported): everything above the knee.
"""
import iter_03_fit as k3
from meshcraft import Mesh, sdf as S

TITLE = "Paladin · 04 legs"
EXPECT, RULER, STYLE, VIEWS = k3.EXPECT, k3.RULER, "toon", k3.VIEWS
NOTES = ["Fix from 03: boots ate the greaves; reference proportions for boot / greave / knee",
         "Target: examples/paladin/reference.png"]
k2 = k3.k2
j, part, m2 = k2.j, k2.part, S.mirror_x
ANKLE, KNEE = k2.ANKLE, k2.KNEE


def build_parts() -> dict:
    p = k3.build_parts()
    boot = S.smooth(S.capsule(ANKLE + j(0, 0.28), ANKLE, 0.088, 0.085),
                    S.box((ANKLE[0], 0.06, 0.07), (0.08, 0.06, 0.16), 0.05), k=0.04)
    p["boots"] = part(m2(boot), k2.b1.LEATHER, "boots")
    p["cuffs"] = part(m2(S.capsule(ANKLE + j(0, 0.5), ANKLE + j(0, 0.3), 0.104, 0.098)), k2.BROWN, "cuffs")
    p["greaves"] = part(m2(k2.keeled(S.capsule(KNEE - j(0, 0.15), ANKLE + j(0, 0.45), 0.092, 0.078), 0.015, 0.12)),
                        k2.STEEL, "greaves").metallic()
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
