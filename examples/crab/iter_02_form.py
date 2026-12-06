"""Mechanical crab · iteration 2: form.

Critique of 01 (out/iter_01_blockout.png next to the reference):
  1. dome is low and flat; the reference's is tall (height ~0.75 of width)
     with a big visor taking a third of the front -> taller shell, bigger visor
  2. cyan eye hidden behind the glass -> eye in front of the glass
  3. claws are blobs with ragged SDF edges -> faceted jaws swept as 6-sided
     tubes along an arc (upper jaw big, lower small), pincer open
  4. legs too long, thin and splayed -> shorter, thicker, tucked under the shell
Kept from 01 (imported): palette, backpack, lamp, antenna.
"""
import numpy as np

import iter_01_blockout as c1
from meshcraft import Mesh, prims as P

TITLE = "Mechanical crab · 02 form"
EXPECT, RULER, STYLE, VIEWS = c1.EXPECT, c1.RULER, "toon", c1.VIEWS
NOTES = ["Fixes from 01: flat dome, hidden eye, blob claws, spider legs"]
ORANGE, DARK, BRASS, CYAN, GLASS = c1.ORANGE, c1.DARK, c1.BRASS, c1.CYAN, c1.GLASS
Y = c1.BODY_Y


def shell() -> list:
    dome = P.sphere(1.0, 12, 8, ORANGE).scale(0.3, 0.3, 0.29).move(0, Y, 0)
    dome = dome.drop_where(lambda q: q[..., 1] < Y + 0.005)
    ang = lambda q: np.arctan2(q[..., 0], q[..., 2])  # noqa: E731
    top = lambda q: q[..., 1] > Y + 0.26  # noqa: E731
    out = []
    for i, (a, b) in enumerate([(-np.pi, -np.pi / 2), (-np.pi / 2, -0.4), (-0.4, 0.4), (0.4, np.pi / 2), (np.pi / 2, np.pi)]):
        out.append(dome.drop_where(lambda q, a=a, b=b: top(q) | (ang(q) < a) | (ang(q) >= b)).named(f"shell_{i}"))
    cap = dome.drop_where(lambda q: ~top(q))
    cap = cap.paint_where(lambda q: (np.abs(np.abs(q[..., 0]) - 0.04) < 0.014), c1.ORANGE_L)
    return out + [cap.named("shell_top")]


def visor() -> list:
    y, z = Y + 0.1, 0.25
    oct_ = lambda r, d, c: P.cylinder(r, d, 8, c).rotate("y", 22.5).rotate("x", 90)  # noqa: E731
    frame = oct_(0.115, 0.06, BRASS)
    frame = frame.move(0, y - frame.v[:, 1].mean(), z - frame.v[:, 2].min())
    glass = oct_(0.09, 0.02, GLASS)
    glass = glass.move(0, y - glass.v[:, 1].mean(), frame.v[:, 2].max() - 0.012 - glass.v[:, 2].min())
    eye = P.sphere(1, 16, 10, CYAN).scale(0.036, 0.055, 0.014)
    eye = eye.move(0, y, glass.v[:, 2].max() + 0.004)
    return [frame.named("visor_frame"), glass.named("visor_glass"), eye.named("eye")]


def jaw(points, radii, flat=0.55):
    """Faceted jaw: a 6-sided tube, flattened across its plane."""
    m = P.tube(points, radii, 6, ORANGE)
    c = m.v.mean(0)
    v = m.v - c
    v[:, 1] *= flat
    m.v = v + c
    return m


def claw(s: int) -> list:
    sh = np.array([0.25 * s, Y - 0.02, 0.15])
    el = np.array([0.33 * s, Y - 0.08, 0.28])
    arm = P.tube([sh, el], [0.045, 0.04], 8, DARK).named("claw_arm")
    cap = P.cylinder(0.055, 0.035, 8, BRASS).rotate("z", 90).move(*(sh + np.array([0.015 * s, 0, 0]))).named("claw_cap")
    base = el + np.array([0.01 * s, 0.0, 0.03])
    t = np.linspace(0, 1, 6)
    # upper jaw: big arc forward and curling in
    up = [base + np.array([s * (0.05 * np.sin(np.pi * u) - 0.06 * u), 0.02 + 0.06 * np.sin(np.pi * u * 0.9), 0.2 * u]) for u in t]
    lo = [base + np.array([s * (0.03 * u), -0.03 - 0.01 * u, 0.13 * u]) for u in t[:4]]
    upper = jaw(up, [0.075, 0.08, 0.075, 0.06, 0.04, 0.012]).named("claw_upper")
    lower = jaw(lo, [0.05, 0.045, 0.035, 0.01]).named("claw_lower")
    joint = P.sphere(0.05, 8, 6, DARK).move(*el).named("claw_joint")
    return [arm, cap, upper, lower, joint]


def leg(angle_deg: float, s: int, length=1.0) -> list:
    a = np.radians(angle_deg)
    d = np.array([np.cos(a) * s, 0, np.sin(a)])
    hip = np.array([0, Y - 0.04, 0]) + d * 0.2
    knee = d * 0.33 * length + np.array([0, Y + 0.03, 0])
    foot = d * 0.4 * length
    mid = knee + (foot - knee) * 0.55
    return [P.tube([hip, knee], [0.042, 0.038], 8, ORANGE).named("leg_upper"),
            P.sphere(0.045, 10, 6, DARK).move(*knee).named("leg_joint"),
            P.tube([knee, mid], [0.04, 0.045], 8, ORANGE).named("leg_lower"),
            P.tube([mid, foot], [0.04, 0.006], 8, DARK).named("leg_foot")]


def build_parts() -> dict:
    parts = [P.cylinder(0.24, 0.1, 16, DARK).move(0, Y - 0.095, 0).named("base"),
             P.cylinder(0.255, 0.02, 16, c1.METAL).move(0, Y - 0.02, 0).named("base_ring")]
    lift = 0.08  # pack, lamp, antenna sit on the taller dome
    parts += shell() + visor() + [m.move(0, lift, -0.02) for m in c1.backpack() + c1.lamp_and_antenna()]
    for s in (-1, 1):
        parts += claw(s)
        for ang, ln in ((10, 1.0), (-25, 1.05), (-55, 1.0)):
            parts += leg(ang, s, ln)
    return {f"{m.name}_{i:02}": m for i, m in enumerate(parts)}


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
