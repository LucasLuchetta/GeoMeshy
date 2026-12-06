"""Iteration 2 · organic base body (SDF + surface nets).

Critique of 01 -> fixes:
  - torso was one block: no shoulders, no waist  -> chest/waist/pelvis ellipsoids blended
  - arms detached at the elbow                    -> tapered capsules sharing joints
  - head was a ball, no jaw                       -> cranium + jaw ellipsoids, neck blends in
Only the +X side is modelled; mirror_x makes it symmetric.
"""
from meshcraft import Mesh, sdf as S

TITLE = "Cultivator · 02 organic base (SDF)"
EXPECT = {"height": (1.70, 1.85), "parts": (1, 1)}
RULER = 0.237
NOTES = ["Fixes from 01: shoulders + waist, joints shared between limbs, cranium/jaw split",
         "Body is one closed surface: parts must be 1, open_edges 0"]

H = 0.237
SKIN, CLOTH, DARK = (0.86, 0.72, 0.60), (0.85, 0.85, 0.82), (0.25, 0.25, 0.28)


def j(x, y, z=0.0):
    """Joint in head units -> meters."""
    return (x * H, y * H, z * H)


# landmarks (+X side)
SHOULDER, ELBOW, WRIST = j(0.78, 6.05), j(0.92, 4.75, -0.05), j(0.98, 3.65, 0.05)
HIP, KNEE, ANKLE = j(0.38, 3.85), j(0.40, 2.05, 0.05), j(0.38, 0.35, -0.05)


def body():
    side = S.scene([
        S.part(S.capsule(SHOULDER, ELBOW, 0.052, 0.042), CLOTH, "upper arm"),
        S.part(S.capsule(ELBOW, WRIST, 0.042, 0.032), CLOTH, "forearm", k=0.015),
        S.part(S.ellipsoid(j(1.0, 3.3, 0.08), (0.032, 0.085, 0.045)), SKIN, "hand", k=0.015),
        S.part(S.capsule(HIP, KNEE, 0.085, 0.055), DARK, "thigh"),
        S.part(S.capsule(KNEE, ANKLE, 0.052, 0.035), DARK, "shin", k=0.02),
        S.part(S.box((ANKLE[0], 0.035, 0.04), (0.045, 0.035, 0.12), 0.03), DARK, "foot", k=0.03),
    ], k=0.03)
    core = S.scene([
        S.part(S.ellipsoid(j(0, 7.0, 0.02), (0.085, 0.11, 0.1)), SKIN, "cranium"),
        S.part(S.ellipsoid(j(0, 6.72, 0.1), (0.06, 0.06, 0.06)), SKIN, "jaw", k=0.04),
        S.part(S.capsule(j(0, 6.1), j(0, 6.65, 0.05), 0.05), SKIN, "neck", k=0.03),
        S.part(S.ellipsoid(j(0, 5.5, 0.02), (0.17, 0.16, 0.11)), CLOTH, "chest", k=0.05),
        S.part(S.ellipsoid(j(0, 4.7), (0.13, 0.14, 0.095)), CLOTH, "waist", k=0.06),
        S.part(S.ellipsoid(j(0, 4.0), (0.16, 0.12, 0.1)), DARK, "pelvis", k=0.05),
    ], k=0.04)
    sym = S.scene([S.Part(S.mirror_x(p.f), p.color, p.name, p.k) for p in side.parts], k=side.k)
    return S.scene(core.parts + [S.Part(sym, CLOTH, "limbs", 0.035)], k=0.04), sym


def build() -> Mesh:
    whole, limbs = body()
    m = S.mesh(whole, res=0.008)
    # recolor limb faces by the limb scene (nested scenes keep their own colors)
    cen = m.v[m.f].mean(1)
    near_limb = limbs(cen) < whole.parts[0].f(cen)
    for p in whole.parts[:-1]:
        near_limb &= limbs(cen) < p.f(cen)
    m.c[near_limb] = limbs.colors(cen[near_limb])
    return m
