"""Iteration 6 · body and clothes as separate layers.

Critique of 05 -> fixes:
  - body and robe were ONE surface: no outfit swaps, no cloth animation,
    editing the body meant re-doing the costume
      -> a full anatomical body (legs, torso, arms) is its own layer;
         clothes are SHELLS of the body (sdf.shell) plus their own volumes,
         so they follow the body when proportions change
  - nothing guaranteed clothes stay outside the body
      -> extra_checks(): check.penetration() per clothing layer must be 0
  - hidden body triangles cost polygons
      -> body faces under the robe are culled (game version)
  - first run of the check: 2204 robe / 1916 sash / 398 boot vertices inside the
    body (up to 80 mm). Cause: the flat caps of slab cuts (neckline, sash edges,
    boot tops) sit inside the body -> trim() drops buried cloth faces
Each layer is a named GLB node: body, robe, sash, boots, hair, hairpin, sword.
"""
import numpy as np

import iter_03_robes as b3
import iter_04_final as b4
import iter_05_polish as b5
from meshcraft import Mesh, check, sdf as S

TITLE = "Cultivator · 06 layers (body + separate clothes)"
EXPECT = {"height": (1.70, 1.95), "width": (0.50, 0.85)}
RULER = 0.237
NOTES = ["Layers: body · robe · sash · boots · hair · hairpin · sword (separate GLB nodes)",
         "Clothes = sdf.shell(body, gap) + own volumes; check.penetration reports any poke-through"]

H, j = b3.H, b3.j
SKIN, ROBE, JADE, SASH, HAIR, BOOT = b3.SKIN, b3.ROBE, b3.JADE, b3.SASH, b3.HAIR, b3.BOOT
SHOULDER, ELBOW, HANDS = b4.SHOULDER, b4.ELBOW, b4.HANDS
WRIST = HANDS + np.array((0.045, -0.01, -0.07))
HIP, KNEE, ANKLE = j(0.38, 3.85), j(0.40, 2.05, 0.05), j(0.38, 0.35, -0.05)


# ------------------------------------------------------------------ body
def head():
    sockets = S.mirror_x(S.sphere(j(0.16, 6.88, 0.47), 0.018))
    skull = S.smooth(S.ellipsoid(j(0, 6.92, 0.02), (0.083, 0.108, 0.1)),
                     S.ellipsoid(j(0, 6.64, 0.1), (0.058, 0.06, 0.058)),
                     S.capsule(j(-0.28, 7.02, 0.40), j(0.28, 7.02, 0.40), 0.018),
                     S.capsule(j(0, 6.92, 0.44), j(0, 6.72, 0.52), 0.012, 0.02), k=0.02)
    return S.cut(skull, sockets)


def torso():
    return S.smooth(S.capsule(j(0, 6.0), j(0, 6.55, 0.04), 0.06),
                    S.capsule(j(-0.55, 6.0), j(0.55, 6.0), 0.05),
                    S.ellipsoid(j(0, 5.45), (0.165, 0.16, 0.095)),
                    S.ellipsoid(j(0, 4.7), (0.13, 0.14, 0.09)),
                    S.ellipsoid(j(0, 4.0), (0.155, 0.12, 0.1)), k=0.05)


def arm():
    return S.smooth(S.capsule(SHOULDER, ELBOW, 0.046, 0.04),
                    S.capsule(ELBOW, WRIST, 0.04, 0.03), k=0.02)


def leg():
    return S.smooth(S.capsule(HIP, KNEE, 0.08, 0.055), S.capsule(KNEE, ANKLE, 0.052, 0.035),
                    S.box((ANKLE[0], 0.035, 0.04), (0.04, 0.035, 0.11), 0.03), k=0.025)


def body_sdf():
    limbs = S.mirror_x(S.union(arm(), leg()))
    return S.scene([
        S.part(head(), SKIN, "head"),
        S.part(torso(), SKIN, "torso", k=0.04),
        S.part(limbs, SKIN, "limbs", k=0.035),
        S.part(S.mirror_x(S.ellipsoid(HANDS, (0.05, 0.045, 0.045))), SKIN, "fists", k=0.02),
        S.part(S.mirror_x(S.ellipsoid(j(0.16, 6.88, 0.40), (0.016, 0.011, 0.012))), (0.95, 0.94, 0.9), "eyes", k=0.0),
    ], k=0.04)


# --------------------------------------------------------------- clothes
def robe_sdf(body):
    upper = S.slab_y(S.shell(S.smooth(torso(), S.mirror_x(S.capsule(SHOULDER, ELBOW, 0.046, 0.04)), k=0.05), 0.014),
                     y1=6.12 * H)                                            # neckline
    sleeves = S.mirror_x(S.capsule(ELBOW, WRIST - (0.01, -0.005, 0.03), 0.055, 0.085))
    skirt = b3.oval(S.cone_y(j(0, 0.14), 0.30, 0.15, 4.45 * H), 1.35)
    return S.smooth(upper, sleeves, skirt, k=0.04)


def sash_sdf():
    return S.slab_y(S.shell(torso(), 0.03), 4.45 * H, 5.0 * H)


def boots_sdf():
    return S.mirror_x(S.shell(S.box((ANKLE[0], 0.035, 0.04), (0.04, 0.035, 0.11), 0.03), 0.008))


def hair_sdf():
    return S.smooth(S.slab_y(S.shell(S.ellipsoid(j(0, 6.92, 0.02), (0.083, 0.108, 0.1)), 0.008), 6.75 * H),
                    S.sphere(j(0, 7.45, -0.12), 0.055),
                    S.capsule(j(0, 7.2, -0.45), j(0, 5.2, -0.62), 0.035, 0.018), k=0.02)


def hairline(p):  # same shape as 04, only on the hair layer now: cut the face out of the cap
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    return (z > 0.03) & (y < 7.12 * H - 0.25 * np.abs(x))


_cache = {}


def layers():
    if not _cache:
        body = body_sdf()
        _cache.update(body=body, robe=robe_sdf(body), sash=sash_sdf(), boots=boots_sdf(), hair=hair_sdf())
    return _cache


def trim(m: Mesh, body) -> Mesh:
    """Drop cloth faces buried in the body (the caps of slab cuts): never visible."""
    return m.drop_where(lambda p: body(p) < -0.003)


def build() -> Mesh:
    L = layers()
    bd = L["body"]
    under = S.union(L["robe"], L["sash"], L["boots"])
    body = (S.mesh(L["body"], res=0.006)
            .drop_where(lambda p: under(p) < -0.004)                         # culled under clothes
            .paint_where(lambda p: b4.eyes_brows_lips(p)[0], b4.EYE)
            .paint_where(lambda p: b4.eyes_brows_lips(p)[1], b4.LIP)
            .named("body"))
    robe = (S.mesh(L["robe"], res=0.006, color=ROBE)
            .paint_where(b3.collar, JADE).paint_where(b5.robe_hem, JADE).paint_where(b5.cuffs, JADE)
            .pipe(trim, bd).named("robe"))
    sash = trim(S.mesh(L["sash"], res=0.006, color=SASH), bd).named("sash")
    boots = trim(S.mesh(L["boots"], res=0.005, color=BOOT), bd).named("boots")
    hair = S.mesh(L["hair"], res=0.005, color=HAIR).drop_where(hairline).named("hair")
    sword = (b4.flying_sword().move(0.30, -1.45, 0.28).scale(0.8).rotate("y", -12)
             .rotate("z", 22).rotate("y", 12).move(-0.26, 1.35, -0.42)).named("sword")
    return Mesh.join([body, robe, sash, boots, hair, b3.hairpin().named("hairpin"), sword])


def extra_checks(m: Mesh) -> dict:
    L = layers()
    body = L["body"]
    return {f"penetration_{n}": check.penetration(m.layer(n), body) for n in ("robe", "sash", "boots")}
