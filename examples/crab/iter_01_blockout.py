"""Mechanical crab · iteration 1: blockout from the reference sheet.

Reading of the reference (examples/crab/reference.png, kept local):
  - silhouette: wide low dome, two big claws in front, six thin legs, a
    backpack tank and a lamp on a bent arm. Width ~1.6x height.
  - shell: faceted orange plates with seams (not a smooth dome), two light
    stripes on top -> low-poly sphere split into panels, each its own part,
    so the toon ink draws the seams
  - visor: octagonal brass frame, dark glass, glowing cyan eye
  - claws: faceted wedges with a notch, dark arm, brass joint cap
  - legs: orange segments, dark joints, dark pointed feet
  - palette: orange, teal, dark grey, light metal, cyan, brass
Units: meters; the crab is about 0.6 m tall to the lamp.
"""
import numpy as np

from meshcraft import Mesh, prims as P, sdf as S

TITLE = "Mechanical crab · 01 blockout"
EXPECT = {"height": (0.5, 0.8), "width": (0.8, 1.3)}
RULER = 0.1
STYLE = "toon"
VIEWS = ("front", "side", "back", "three_quarter", "game")
NOTES = ["Target: examples/crab/reference.png (kept local)",
         "Shell panels are separate parts: the ink line draws the plate seams"]

ORANGE = (0.93, 0.42, 0.12)
ORANGE_L = (1.0, 0.66, 0.42)
TEAL = (0.12, 0.62, 0.62)
DARK = (0.2, 0.2, 0.23)
METAL = (0.75, 0.76, 0.78)
CYAN = (0.35, 1.0, 0.98)
BRASS = (0.85, 0.6, 0.2)
GLASS = (0.06, 0.08, 0.1)
LEATHER = (0.42, 0.28, 0.18)
LAMP = (1.0, 0.82, 0.3)

BODY_Y = 0.24


def shell() -> list:
    dome = P.sphere(1.0, 12, 8, ORANGE).scale(0.3, 0.22, 0.29).move(0, BODY_Y, 0)
    dome = dome.drop_where(lambda q: q[..., 1] < BODY_Y + 0.005)
    panels = []
    cen = lambda q: np.arctan2(q[..., 0], q[..., 2])  # noqa: E731  angle around Y, 0 = front
    top = lambda q: q[..., 1] > BODY_Y + 0.19  # noqa: E731
    sectors = [(-np.pi, -np.pi / 2), (-np.pi / 2, -0.35), (-0.35, 0.35), (0.35, np.pi / 2), (np.pi / 2, np.pi)]
    for i, (a, b) in enumerate(sectors):
        m = dome.drop_where(lambda q, a=a, b=b: top(q) | (cen(q) < a) | (cen(q) >= b))
        panels.append(m.named(f"shell_{i}"))
    cap = dome.drop_where(lambda q: ~top(q))
    cap = cap.paint_where(lambda q: (np.abs(np.abs(q[..., 0]) - 0.045) < 0.016) & (q[..., 2] > -0.05), ORANGE_L)
    panels.append(cap.named("shell_top"))
    return panels


def visor() -> list:
    z = 0.255
    frame = P.cylinder(0.095, 0.05, 8, BRASS).rotate("y", 22.5).rotate("x", 90).move(0, BODY_Y + 0.07, z - 0.02)
    glass = P.cylinder(0.075, 0.02, 8, GLASS).rotate("y", 22.5).rotate("x", 90).move(0, BODY_Y + 0.07, z + 0.035)
    eye = P.sphere(1, 16, 10, CYAN).scale(0.032, 0.048, 0.012).move(0, BODY_Y + 0.07, z + 0.04)
    return [frame.named("visor_frame"), glass.named("visor_glass"), eye.named("eye")]


def claw(side: int) -> list:
    s = side
    sh = np.array([0.24 * s, BODY_Y - 0.02, 0.17])
    el = np.array([0.36 * s, BODY_Y - 0.06, 0.3])
    arm = P.tube([sh, el], [0.04, 0.036], 10, DARK).named("claw_arm")
    cap = P.cylinder(0.05, 0.03, 10, BRASS).rotate("z", 90).move(*(sh + np.array([0.02 * s, 0, 0]))).named("claw_cap")
    c = el + np.array([0.02 * s, 0.02, 0.1])
    upper = S.ellipsoid(c + np.array([0, 0.025, 0]), (0.085, 0.07, 0.13))
    notch = S.box(c + np.array([0, -0.005, 0.1]), (0.2, 0.022, 0.09))
    pincer = S.cut(upper, notch)
    m = S.mesh(pincer, res=0.016, color=ORANGE).named("claw")
    joint = P.sphere(0.042, 10, 6, DARK).move(*el).named("claw_joint")
    return [arm, cap, m, joint]


def leg(angle_deg: float, side: int, length=1.0) -> list:
    a = np.radians(angle_deg)
    d = np.array([np.cos(a) * side, 0, np.sin(a)])
    hip = np.array([0, BODY_Y - 0.03, 0]) + d * 0.2
    knee = d * 0.36 * length + np.array([0, BODY_Y + 0.08, 0])
    foot = d * 0.5 * length + np.array([0, 0.0, 0])
    mid = knee + (foot - knee) * 0.6
    upper = P.tube([hip, knee], [0.03, 0.026], 8, ORANGE).named("leg_upper")
    kj = P.sphere(0.034, 10, 6, DARK).move(*knee).named("leg_joint")
    lower = P.tube([knee, mid], [0.03, 0.034], 8, ORANGE).named("leg_lower")
    tip = P.tube([mid, foot], [0.03, 0.004], 8, DARK).named("leg_foot")
    return [upper, kj, lower, tip]


def backpack() -> list:
    y = BODY_Y + 0.25
    base = P.box(0.28, 0.07, 0.16, DARK).move(0, y - 0.07, -0.1).named("pack_base")
    tank = P.cylinder(0.065, 0.3, 14, TEAL).rotate("z", 90).move(0.15, y + 0.02, -0.1).named("tank")
    bands = [P.cylinder(0.072, 0.025, 14, BRASS).rotate("z", 90).move(x + 0.0125, y + 0.02, -0.1).named("tank_band")
             for x in (-0.12, -0.012, 0.1)]
    caps = [P.cylinder(0.05, 0.02, 14, DARK).rotate("z", 90).move(x, y + 0.02, -0.1).named("tank_cap") for x in (-0.15, 0.17)]
    pouch = P.box(0.06, 0.1, 0.12, LEATHER).move(-0.31, BODY_Y + 0.12, -0.08).named("pouch")
    return [base, tank, *bands, *caps, pouch]


def lamp_and_antenna() -> list:
    ant = P.tube([(-0.08, BODY_Y + 0.28, -0.05), (-0.08, BODY_Y + 0.42, -0.05)], 0.008, 6, DARK).named("antenna")
    tip = P.sphere(0.022, 12, 8, CYAN).move(-0.08, BODY_Y + 0.44, -0.05).named("antenna_tip")
    path = [(0.12, BODY_Y + 0.28, -0.04), (0.13, BODY_Y + 0.42, -0.02), (0.18, BODY_Y + 0.47, 0.0), (0.24, BODY_Y + 0.44, 0.01)]
    arm = P.tube(path, 0.012, 8, DARK).named("lamp_arm")
    lx, ly, lz = 0.25, BODY_Y + 0.38, 0.01
    hood = P.cone(0.04, 0.035, 8, DARK).move(lx, ly + 0.04, lz).named("lamp_hood")
    glass = P.cylinder(0.027, 0.05, 8, LAMP).move(lx, ly - 0.01, lz).named("lamp_glass")
    rim = P.cylinder(0.033, 0.012, 8, BRASS).move(lx, ly - 0.02, lz).named("lamp_rim")
    return [ant, tip, arm, hood, glass, rim]


def build_parts() -> dict:
    parts = []
    parts.append(P.cylinder(0.24, 0.09, 16, DARK).move(0, BODY_Y - 0.085, 0).named("base"))
    parts.append(P.cylinder(0.255, 0.02, 16, METAL).move(0, BODY_Y - 0.02, 0).named("base_ring"))
    parts += shell() + visor() + backpack() + lamp_and_antenna()
    for s in (-1, 1):
        parts += claw(s)
        for ang, ln in ((25, 1.0), (-5, 1.05), (-38, 0.95)):
            parts += leg(ang, s, ln)
    out = {}
    for i, m in enumerate(parts):
        out[f"{m.name}_{i:02}"] = m
    return out


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
