"""Knight · iteration 4: refinement against the reference look.

Critique of 03 (two-knight scene at the game camera) -> fixes:
  1. from above, the face hides under thin spikes and reads bald
       -> a real hair mass: crown volume swept back in thick locks, a fringe
          lock over the brow; bigger eyes
  2. arms are straight tubes with balls at the end
       -> elbows bent, forearms forward; gauntlets with a flared cuff and a
          boxy fist
  3. breastplate is a smooth blob
       -> plackart (lower plate) as its own piece + three fauld lames at the
          waist: the ink lines now describe the armor
  4. pauldrons are spheres
       -> three overlapping lames each, stepping down the shoulder
  5. no long tabard in front (the white knight had none to show)
       -> tabard to the knees in team color with a gold border
  Renderer (applies to every toon model): thick silhouette, thin inner lines,
  hard specular band on parts marked .metallic().
Kept from 03 (imported): head, face, stance, legs, cape, greatsword, palette.
"""
import numpy as np

import iter_01_parts as b1
import iter_02_character as b2
import iter_03_polish as b3
from meshcraft import Mesh, sdf as S

TITLE = "Knight · 04 refine (hair, arms, plates, tabard)"
EXPECT = {"height": (1.6, 1.95)}
RULER = b1.RULER
STYLE = "toon"
VIEWS = b2.VIEWS
NOTES = ["Fixes from 03: hidden face, tube arms, blob breastplate, sphere pauldrons, no tabard",
         "Renderer: thick silhouette, thin inner lines, specular band on metal"]

H, j, T = b1.H, b1.j, b1.T
STEEL, STEEL_D, GOLD, LEATHER, HAIR = b1.STEEL, b1.STEEL_D, b1.GOLD, b1.LEATHER, b1.HAIR
SHOULDER = b2.SHOULDER
ELBOW, WRIST = j(1.22, 3.6, -0.22), j(1.08, 2.95, 0.4)
METAL = {"breastplate", "plackart", "faulds", "pauldrons", "vambraces", "gauntlets", "knees", "greaves", "gorget", "blade"}


def m2(f):
    return S.mirror_x(f)


def part(f, color, name, res=0.0065):
    return S.mesh(f, res=res, color=color).named(name)


def lame(center, radii, gap, y_cut):
    """A curved armor plate: thin shell of an ellipsoid, open below y_cut."""
    e = S.ellipsoid(center, radii)
    plate = S.cut(S.shell(e, gap), e)
    return S.slab_y(plate, y0=y_cut)


def build_parts() -> dict:
    p = b3.build_parts()
    # 1. hair mass + fringe, bigger eyes
    locks = [S.ellipsoid(j(0, 5.86, -0.02), (0.118, 0.07, 0.125))]
    for i, (x, z, ang) in enumerate(((-0.22, 0.2, 0.0), (0.0, 0.32, 0.0), (0.22, 0.2, 0.0), (-0.3, -0.1, 0), (0.3, -0.1, 0), (0, -0.2, 0))):
        root = j(x, 5.95, z)
        tip = j(x * 1.25, 6.15 - 0.1 * abs(x), z - 0.55)
        locks.append(S.capsule(root, tip, 0.04, 0.012))
    fringe = S.capsule(j(0.08, 5.95, 0.36), j(0.22, 5.68, 0.43), 0.03, 0.01)
    p["hair"] = part(S.smooth(*locks, fringe, k=0.03), HAIR, "hair", 0.0045)
    head = p["head"]

    def big_eyes(q):
        a = np.abs(q[..., 0])
        return (q[..., 2] > 0.06) & (np.hypot((a - 0.04) / 1.4, q[..., 1] - 5.5 * H) < 0.0105)

    def iris(q):
        a = np.abs(q[..., 0])
        return (q[..., 2] > 0.06) & (np.hypot(a - 0.036, q[..., 1] - 5.49 * H) < 0.0085)
    p["head"] = head.paint_where(big_eyes, (0.97, 0.96, 0.92)).paint_where(iris, (0.10, 0.09, 0.12))
    # 2. bent arms, flared gauntlets
    p["sleeves"] = part(m2(S.capsule(SHOULDER, ELBOW, 0.06, 0.052)), T["cloth2"], "sleeves")
    p["vambraces"] = part(m2(S.capsule(ELBOW, WRIST, 0.058, 0.048)), STEEL, "vambraces")
    cuff = S.capsule(WRIST - j(0.0, -0.05, 0.08), WRIST + j(0, -0.02, 0.04), 0.07, 0.07)
    fist = S.box(WRIST + j(0.0, -0.22, 0.12), (0.05, 0.055, 0.055), 0.03)
    p["gauntlets"] = part(m2(S.smooth(cuff, fist, k=0.02)), STEEL_D, "gauntlets")
    p["elbows"] = part(m2(S.ellipsoid(ELBOW + j(0.05, 0, -0.1), (0.05, 0.05, 0.045))), STEEL, "knees")
    # 3. plackart + faulds
    chest = S.ellipsoid(j(0, 4.15, 0.05), (0.2, 0.17, 0.14))
    p["breastplate"] = part(chest, STEEL, "breastplate")
    p["plackart"] = part(S.slab_y(S.shell(S.ellipsoid(j(0, 3.55, 0.04), (0.15, 0.13, 0.11)), 0.006), y1=3.75 * H), STEEL, "plackart")
    faulds = [lame(j(0, 3.25 - 0.17 * i), (0.155 + 0.012 * i, 0.09, 0.12 + 0.01 * i), 0.008, (3.17 - 0.17 * i) * H) for i in range(3)]
    p["faulds"] = part(S.union(*faulds), STEEL, "faulds", 0.005)
    # 4. layered pauldrons
    lames = [lame(SHOULDER + j(0.08 + 0.06 * i, 0.18 - 0.17 * i, 0), (0.12, 0.085, 0.105), 0.012,
                  SHOULDER[1] + (0.05 - 0.17 * i) * H) for i in range(3)]
    p["pauldrons"] = part(m2(S.union(*lames)), STEEL, "pauldrons", 0.005)
    p.pop("trim", None)
    # 5. long tabard with a gold border, over the skirt
    tab = S.box(j(0, 2.35, 0.42), (0.1, 0.27, 0.014), 0.01)
    p["tabard"] = part(tab, T["tabard"], "tabard").paint_where(
        lambda q: (np.abs(np.abs(q[..., 0]) - 0.085) < 0.009) | (q[..., 1] < 2.35 * H - 0.27 + 0.018), GOLD)
    for k in METAL:
        if k in p:
            p[k] = p[k].metallic()
    p["sword"].metal.add("blade")
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
