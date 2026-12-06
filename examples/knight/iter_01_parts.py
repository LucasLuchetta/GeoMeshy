"""Knight · iteration 1: stylized parts, toon look.

Lessons from the cultivator (and from hand-painted action RPG heroes):
  - realistic 7.5-head proportions read as a mannequin at game scale
      -> heroic 6 heads: big head and hands, wide shoulders, narrow waist
  - one continuous surface gives no internal lines
      -> every piece of armor is its own named part: the toon renderer
         draws an ink line around each one, like a comic panel
  - smooth light flattens small characters
      -> 3 flat tones with cool shadows (render style="toon")
Team colors come from one palette dict, so the same knight serves both sides.
"""
import os

import numpy as np

from meshcraft import Mesh, prims as P, sdf as S

TITLE = "Knight · 01 parts + toon"
EXPECT = {"height": (1.6, 1.85)}
RULER = 0.28
NOTES = ["6-head heroic canon, every armor piece a separate part",
         "Toon: 3 tones + ink line per part; judged also at game scale"]
STYLE = "toon"

H = 0.28
TEAM = os.environ.get("MESHCRAFT_TEAM", "red")
PALETTES = {
    "red": dict(cloth=(0.62, 0.13, 0.15), cloth2=(0.30, 0.10, 0.12), tabard=(0.62, 0.13, 0.15)),
    "white": dict(cloth=(0.88, 0.86, 0.80), cloth2=(0.36, 0.30, 0.28), tabard=(0.90, 0.88, 0.82)),
}
T = PALETTES[TEAM]
SKIN = (0.93, 0.74, 0.60)
HAIR = (0.78, 0.16, 0.13)
STEEL = (0.74, 0.77, 0.80)
STEEL_D = (0.42, 0.45, 0.50)
LEATHER = (0.45, 0.28, 0.17)
GOLD = (0.90, 0.70, 0.28)


def j(x, y, z=0.0):
    return np.array((x * H, y * H, z * H))


# landmarks (+X side), heroic canon
SHOULDER, ELBOW, WRIST = j(0.95, 4.45, -0.05), j(1.10, 3.55, -0.1), j(1.15, 2.75, 0.15)
HIP, KNEE, ANKLE = j(0.42, 3.0), j(0.48, 1.6, 0.08), j(0.5, 0.35, -0.02)


def part(f, color, name, res=0.007):
    return S.mesh(f, res=res, color=color).named(name)


def m2(f):
    return S.mirror_x(f)


def build_parts(T=T) -> dict:
    p = {}
    # --- head -----------------------------------------------------------
    head = S.smooth(S.ellipsoid(j(0, 5.55, 0.0), (0.112, 0.13, 0.12)),
                    S.ellipsoid(j(0, 5.2, 0.12), (0.085, 0.075, 0.08)),     # jaw
                    S.capsule(j(0, 5.42, 0.38), j(0, 5.3, 0.45), 0.014, 0.022), k=0.03)
    ears = m2(S.ellipsoid(j(0.4, 5.4, 0.0), (0.018, 0.035, 0.025)))
    p["head"] = part(S.smooth(head, ears, k=0.01), SKIN, "head", 0.005)
    # undercut + red crest swept back
    crest = S.smooth(*[S.ellipsoid(j(0, 6.0 - 0.05 * i, 0.25 - 0.22 * i), (0.05, 0.06, 0.07)) for i in range(5)], k=0.03)
    cap = S.slab_y(S.shell(S.ellipsoid(j(0, 5.55, 0.0), (0.112, 0.13, 0.12)), 0.006), 5.6 * H)
    p["hair"] = part(S.smooth(crest, cap, k=0.02), HAIR, "hair", 0.005)
    p["neck"] = part(S.capsule(j(0, 4.6), j(0, 5.15, 0.05), 0.055), SKIN, "neck")
    # --- torso armor ------------------------------------------------------
    p["gorget"] = part(S.slab_y(S.shell(S.capsule(j(0, 4.6), j(0, 5.15), 0.055), 0.025), 4.6 * H, 4.9 * H), STEEL, "gorget")
    chest = S.smooth(S.ellipsoid(j(0, 4.15, 0.05), (0.2, 0.17, 0.14)),
                     S.ellipsoid(j(0, 3.55, 0.02), (0.15, 0.13, 0.11)), k=0.06)
    p["breastplate"] = part(chest, STEEL, "breastplate")
    p["belt"] = part(S.slab_y(S.shell(S.ellipsoid(j(0, 3.3), (0.15, 0.12, 0.11)), 0.012), 3.15 * H, 3.38 * H), LEATHER, "belt")
    p["buckle"] = part(S.box(j(0, 3.27, 0.42), (0.03, 0.025, 0.01), 0.004), GOLD, "buckle")
    p["tabard"] = part(S.box(j(0, 2.45, 0.38), (0.11, 0.21, 0.015), 0.01), T["tabard"], "tabard")
    p["skirt"] = part(S.cone_y(j(0, 2.35), 0.2, 0.16, 0.85 * H), T["cloth2"], "skirt")
    p["cape"] = part(S.box(j(0, 3.0, -0.48), (0.2, 0.42, 0.012), 0.01), T["cloth"], "cape")
    # --- arms ---------------------------------------------------------------
    p["pauldrons"] = part(m2(S.smooth(S.ellipsoid(SHOULDER + j(0.05, 0.12), (0.11, 0.08, 0.1)),
                                      S.ellipsoid(SHOULDER + j(0.12, -0.12), (0.09, 0.05, 0.085)), k=0.01)), STEEL, "pauldrons")
    p["sleeves"] = part(m2(S.capsule(SHOULDER, ELBOW, 0.05, 0.045)), T["cloth2"], "sleeves")
    p["vambraces"] = part(m2(S.capsule(ELBOW, WRIST, 0.05, 0.042)), STEEL, "vambraces")
    p["gauntlets"] = part(m2(S.ellipsoid(WRIST + j(0.02, -0.25, 0.05), (0.05, 0.065, 0.055))), STEEL_D, "gauntlets")
    # --- legs ---------------------------------------------------------------
    p["thighs"] = part(m2(S.capsule(HIP, KNEE, 0.075, 0.058)), T["cloth"], "thighs")
    p["knees"] = part(m2(S.ellipsoid(KNEE + j(0, 0, 0.16), (0.055, 0.05, 0.04))), STEEL, "knees")
    p["greaves"] = part(m2(S.capsule(KNEE, ANKLE + j(0, 0.25), 0.058, 0.05)), STEEL, "greaves")
    p["boots"] = part(m2(S.smooth(S.capsule(ANKLE + j(0, 0.3), ANKLE, 0.055),
                                  S.box((ANKLE[0], 0.045, 0.05), (0.05, 0.045, 0.12), 0.035), k=0.03)), LEATHER, "boots")
    # --- sword on the back --------------------------------------------------
    blade = P.box(0.05, 0.85, 0.012, STEEL).named("blade")
    hilt = Mesh.join([P.box(0.2, 0.03, 0.04, GOLD).move(0, -0.44, 0), P.cylinder(0.018, 0.17, 8, LEATHER).move(0, -0.62, 0),
                      P.sphere(0.028, 10, 6, GOLD).move(0, -0.63, 0)]).named("hilt")
    sword = Mesh.join([blade, hilt]).rotate("x", 180).rotate("z", 35).move(0.05, 1.05, -0.17)
    p["sword"] = sword
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
