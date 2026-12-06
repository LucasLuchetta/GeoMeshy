"""Paladin equipment: sword, heater shield, banner. Swappable props, one part each.

Read off the second reference's 'Equipamentos' panel: gold cross on every
piece, gold rims, dark steel field on the shield, red cloth on the banner.
"""
import numpy as np

from meshcraft import Mesh, prims as P, sdf as S

TITLE = "Paladin · equipment (sword, shield, banner)"
EXPECT = {"height": (1.6, 2.4)}
RULER = 0.28
STYLE = "toon"
VIEWS = ("front", "side", "three_quarter")
NOTES = ["Each prop is its own part and can be attached to any hand or back socket"]

STEEL, STEEL_D, GOLD, RED, LEATHER = (0.78, 0.8, 0.84), (0.3, 0.31, 0.35), (0.86, 0.62, 0.22), (0.66, 0.1, 0.1), (0.4, 0.24, 0.15)
BLUE = (0.2, 0.45, 0.85)


def cross_mask(cy, s, zmin):
    def f(q):
        x, y = q[..., 0], q[..., 1] - cy
        v = (np.abs(x) < 0.16 * s) & (np.abs(y) < s)
        h = (np.abs(y - 0.3 * s) < 0.16 * s) & (np.abs(x) < 0.6 * s)
        tips = (np.hypot(np.abs(x) - 0.6 * s, y - 0.3 * s) < 0.2 * s) | (np.hypot(x, y - s) < 0.2 * s)
        return (q[..., 2] > zmin) & (v | h | tips)
    return f


def sword() -> Mesh:
    blade = Mesh.join([P.box(0.075, 0.85, 0.016, STEEL).move(0, 0.55, 0),
                       P.cone(0.053, 0.14, 4, STEEL).scale(1, 1, 0.3).rotate("y", 45).move(0, 0.975, 0)])
    fuller = P.box(0.018, 0.7, 0.02, STEEL_D).move(0, 0.5, 0)
    guard = S.mesh(S.smooth(S.capsule((-0.14, 0.11, 0), (0.14, 0.11, 0), 0.018, 0.018),
                            S.sphere((0, 0.11, 0), 0.034), k=0.02), res=0.004, color=GOLD)
    gem = P.sphere(0.017, 10, 6, BLUE).move(0, 0.11, 0.03)
    grip = P.cylinder(0.02, 0.18, 10, LEATHER).move(0, -0.0, 0)
    pommel = P.sphere(0.032, 12, 8, GOLD).move(0, -0.03, 0)
    m = Mesh.join([blade.named("blade"), fuller.named("fuller"), guard.named("guard"), gem.named("gem"),
                   grip.named("grip"), pommel.named("pommel")])
    m.metal |= {"blade", "guard"}
    return m


def shield() -> Mesh:
    def heater(q, inset=0.0):
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        w = 0.24 - inset
        top = y - (0.6 - inset)
        side = np.abs(x) - w
        # bottom point: a circle arc from each side meeting at the tip
        r = 0.5
        arc = np.hypot(np.abs(x) - (w - r), y - 0.32) - r
        lower = np.where(y < 0.32, arc + inset * 0.0, side)
        bulge = np.abs(z + 0.25 * (x ** 2) - 0.0) - 0.012
        return np.maximum.reduce([top, np.maximum(side, lower), bulge])
    rim = S.mesh(lambda q: heater(q), res=0.004, color=GOLD).named("rim")
    face = S.mesh(lambda q: heater(q - np.array([0, 0, 0.008]), 0.03), res=0.004, color=STEEL_D)
    face = face.paint_where(cross_mask(0.32, 0.13, 0.005), GOLD).named("shield")
    m = Mesh.join([rim, face]).move(0.0, 0.3, 0)
    m.metal |= {"rim", "shield"}
    return m


def banner() -> Mesh:
    pole = P.cylinder(0.018, 2.0, 10, LEATHER).named("pole")
    finial = P.cone(0.035, 0.12, 4, GOLD).move(0, 2.0, 0).named("finial")
    bar = P.box(0.42, 0.03, 0.03, GOLD).move(0, 1.82, 0).named("bar")

    def cloth(q):
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        side = np.abs(x) - 0.18
        top = y - 1.8
        v = 1.18 - 0.6 * np.abs(x) - y
        return np.maximum.reduce([side, top, v, np.abs(z - 0.03 * np.sin(x * 14)) - 0.006])
    c = S.mesh(cloth, res=0.004, color=RED)
    c = c.paint_where(lambda q: (np.abs(q[..., 0]) > 0.16) | (q[..., 1] - (1.18 - 0.6 * np.abs(q[..., 0])) < 0.025), GOLD)
    c = c.paint_where(cross_mask(1.5, 0.11, -1), GOLD).move(0, 0, 0.03).named("banner")
    return Mesh.join([pole, finial, bar, c])


def build_parts() -> dict:
    return {"sword": sword().move(-0.55, 0.4, 0), "shield": shield().move(0, 0.55, 0), "banner": banner().move(0.55, 0, 0)}


def build() -> Mesh:
    return Mesh.join(list(build_parts().values()))
