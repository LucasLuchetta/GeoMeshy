"""Knight · iteration 2: character, not a mannequin.

Critique of 01 -> fixes:
  1. hair read as a red beanie       -> shaved sides (skin-dark stubble) + a tall
                                        mohawk crest of swept-back spikes
  2. blank face                      -> painted eyes (white + dark iris), heavy brows,
                                        mouth line; brow ridge sculpted
  3. front view: hilt crosses the face -> sword further back, hilt behind the
                                        right shoulder, blade to the left hip
  4. cape was a flat board            -> trapezoid hanging from the shoulders,
                                        slightly curved around the back
  5. stiff pose, thin limbs           -> A-stance (feet apart), arms away from the
                                        body, thicker arms and thighs
Kept from 01: palette, armor pieces, proportions (imported).
"""
import numpy as np

import iter_01_parts as base
from meshcraft import Mesh, prims as P, sdf as S

TITLE = "Knight · 02 character (hair, face, sword, cape, stance)"
EXPECT = {"height": (1.6, 1.9)}
RULER = base.RULER
STYLE = "toon"
VIEWS = ("front", "side", "back", "three_quarter", "game")
NOTES = ["Fixes from 01: beanie hair, blank face, hilt over face, board cape, stiff stance",
         "'game' = the RTS camera at the size a player sees him"]

H, j = base.H, base.j
T = base.T
SKIN, HAIR, STEEL, STEEL_D, LEATHER, GOLD = base.SKIN, base.HAIR, base.STEEL, base.STEEL_D, base.LEATHER, base.GOLD
STUBBLE = (0.55, 0.36, 0.30)

# A-stance and arms away from the body
SHOULDER, ELBOW, WRIST = j(0.95, 4.45, -0.05), j(1.22, 3.6, -0.12), j(1.32, 2.85, 0.2)
HIP, KNEE, ANKLE = j(0.42, 3.0), j(0.6, 1.6, 0.1), j(0.72, 0.35, -0.02)
HEAD_C = j(0, 5.55, 0.0)


def m2(f):
    return S.mirror_x(f)


def part(f, color, name, res=0.007):
    return S.mesh(f, res=res, color=color).named(name)


def skull():
    return S.ellipsoid(HEAD_C, (0.112, 0.13, 0.12))


def face_paint(m: Mesh) -> Mesh:
    def eyes_white(p):
        q = np.abs(p[..., 0])
        return (p[..., 2] > 0.06) & (np.hypot((q - 0.042) / 1.6, p[..., 1] - 5.5 * H) < 0.0085)

    def iris(p):
        q = np.abs(p[..., 0])
        return (p[..., 2] > 0.06) & (np.hypot(q - 0.038, p[..., 1] - 5.5 * H) < 0.0075)

    def brows(p):
        q = np.abs(p[..., 0])
        y = 5.62 * H - 0.25 * (q - 0.02)
        return (p[..., 2] > 0.06) & (q > 0.015) & (q < 0.075) & (np.abs(p[..., 1] - y) < 0.0065)

    def mouth(p):
        return (p[..., 2] > 0.08) & (np.abs(p[..., 0]) < 0.022) & (np.abs(p[..., 1] - 5.2 * H) < 0.0035)
    return (m.paint_where(eyes_white, (0.97, 0.96, 0.92)).paint_where(iris, (0.12, 0.10, 0.12))
             .paint_where(brows, (0.42, 0.10, 0.08)).paint_where(mouth, (0.55, 0.28, 0.25)))


def build_parts() -> dict:
    p = base.build_parts()
    head = S.smooth(skull(),
                    S.ellipsoid(j(0, 5.2, 0.12), (0.085, 0.075, 0.08)),
                    S.capsule(j(-0.25, 5.6, 0.36), j(0.25, 5.6, 0.36), 0.016),           # brow ridge
                    S.capsule(j(0, 5.48, 0.38), j(0, 5.32, 0.46), 0.014, 0.022), k=0.03)
    ears = m2(S.ellipsoid(j(0.4, 5.4, 0.0), (0.018, 0.035, 0.025)))
    p["head"] = face_paint(part(S.smooth(head, ears, k=0.01), SKIN, "head", 0.0045))
    # shaved sides: a thin cap that stops above the ears, then the crest
    cap = S.slab_y(S.shell(skull(), 0.004), 5.62 * H)
    p["stubble"] = part(S.cut(cap, S.box(j(0, 5.9, 0.0), (0.03, 0.1, 0.2))), STUBBLE, "stubble", 0.0045)
    spikes = []
    for i in range(6):
        z = 0.35 - 0.2 * i
        y = 5.95 + 0.06 * np.sin(i * 0.9)
        base_p = j(0, y - 0.25, z)
        tip = j(0, y + 0.35 - 0.04 * i, z - 0.35)
        spikes.append(S.capsule(base_p, tip, 0.032, 0.006))
    p["hair"] = part(S.smooth(*spikes, S.ellipsoid(j(0, 5.95, -0.1), (0.035, 0.07, 0.11)), k=0.02), HAIR, "hair", 0.0045)
    # stance: rebuild limbs with the new joints
    p["sleeves"] = part(m2(S.capsule(SHOULDER, ELBOW, 0.058, 0.05)), T["cloth2"], "sleeves")
    p["vambraces"] = part(m2(S.capsule(ELBOW, WRIST, 0.056, 0.046)), STEEL, "vambraces")
    p["gauntlets"] = part(m2(S.ellipsoid(WRIST + j(0.03, -0.22, 0.03), (0.055, 0.07, 0.06))), STEEL_D, "gauntlets")
    p["thighs"] = part(m2(S.capsule(HIP, KNEE, 0.085, 0.065)), T["cloth"], "thighs")
    p["knees"] = part(m2(S.ellipsoid(KNEE + j(0, 0, 0.18), (0.06, 0.055, 0.045))), STEEL, "knees")
    p["greaves"] = part(m2(S.capsule(KNEE, ANKLE + j(0, 0.25), 0.064, 0.056)), STEEL, "greaves")
    p["boots"] = part(m2(S.smooth(S.capsule(ANKLE + j(0, 0.3), ANKLE, 0.06),
                                  S.box((ANKLE[0], 0.05, 0.05), (0.055, 0.05, 0.13), 0.04), k=0.03)), LEATHER, "boots")
    # cape: trapezoid shell behind the back, from the shoulders to the knees
    back = S.ellipsoid(j(0, 3.2, -0.05), (0.26, 0.9, 0.16))
    cape_shell = S.cut(S.shell(back, 0.01), S.shell(back, -0.004))           # thin wall
    def behind(q):  # keep only the part behind the shoulder blades
        return q[..., 2] + 0.03
    p["cape"] = part(S.slab_y(lambda q: np.maximum(cape_shell(q), behind(q)), 1.5 * H, 4.45 * H),
                     T["cloth"], "cape", 0.006)
    # sword: hilt above the right shoulder, behind the head; blade to the left hip
    blade = P.box(0.05, 0.85, 0.012, STEEL).named("blade")
    hilt = Mesh.join([P.box(0.2, 0.03, 0.04, GOLD).move(0, 0.44, 0), P.cylinder(0.018, 0.17, 8, LEATHER).move(0, 0.45, 0),
                      P.sphere(0.03, 10, 6, GOLD).move(0, 0.63, 0)]).named("hilt")
    p["sword"] = Mesh.join([blade, hilt]).rotate("z", 28).move(0.02, 1.08, -0.21)
    return p


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
