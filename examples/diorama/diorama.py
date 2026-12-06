"""Scenery example: a cut-out diorama tile in four biomes.

    MESHCRAFT_BIOME=autumn python -m meshcraft build examples/diorama/diorama.py

One generator, four palettes: spring, autumn, winter, desert. The terrain
block shows its soil strata on the sides, a river falls from the back
plateau as a waterfall, and the props change with the biome.
Snow is not modelled: it is painted on every face that looks up (snow()).
"""
import os

import numpy as np

from meshcraft import Mesh, prims as P
from meshcraft import scenery as Sc
from meshcraft.noise import Rng, fbm
from meshcraft.scenery import hx, mix

BIOME = os.environ.get("MESHCRAFT_BIOME", "spring")
SEED = int(os.environ.get("MESHCRAFT_SEED", "3"))
TITLE = f"Diorama · {BIOME}"
NOTES = ["Heightfield block with strata, river + waterfall carved from one path",
         "Biome = palette + prop set; snow is painted by face normal"]

HALF, RES, BOTTOM = 20.0, 0.4, -4.5

BIOMES = {
    "spring": dict(grass=[0x5c8f2e, 0x73a83a, 0x8fbf4a], dry=0xa9b85a, soil=0x7a5536, rock=0x8d8a80,
                   water=0x5fc3d6, deep=0x2f8fb0, leaves=[[0x3f7a2a, 0x5a9a35, 0x86c04a],
                                                         [0xc0608a, 0xe08aaa, 0xf6c3d3]], snow=0.0,
                   house="cabin", trees=("round", "round", "pine", "blossom"), flowers=0xf2e6a0),
    "autumn": dict(grass=[0x8a8f34, 0xa39a3c, 0xb8a446], dry=0xc49a4a, soil=0x6e4a30, rock=0x8a857a,
                   water=0x58a9c0, deep=0x2c7593, leaves=[[0x9a3a1c, 0xc8582a, 0xeb8c3a],
                                                          [0xa8781c, 0xd6a52c, 0xf2cf5a]], snow=0.0,
                   house="cabin", trees=("round", "round2", "pine", "round"), flowers=0xd8572a),
    "winter": dict(grass=[0xdfe8ef, 0xeef3f7, 0xffffff], dry=0xc8d6e2, soil=0x5e4a3c, rock=0x7f8691,
                   water=0x9fd6e8, deep=0x6aaed0, leaves=[[0x2c4d3c, 0x3b6249, 0x4d7a5a],
                                                          [0x2c4d3c, 0x3b6249, 0x4d7a5a]], snow=0.55,
                   house="cabin", trees=("pine", "pine", "pine", "round"), flowers=None),
    "desert": dict(grass=[0xd9b779, 0xe4c58a, 0xeed49c], dry=0xc79a5c, soil=0xa8683a, rock=0xb3764a,
                   water=0x3fbfc0, deep=0x1f8f9a, leaves=[[0x3d7a3a, 0x52963f, 0x6cb04c],
                                                          [0x3d7a3a, 0x52963f, 0x6cb04c]], snow=0.0,
                   house="adobe", trees=("cactus", "cactus", "palm", "cactus"), flowers=0xe0604a),
}
B = BIOMES[BIOME]


# ----------------------------------------------------------------- terrain
def river_path():
    z = np.linspace(-HALF - 1, HALF + 1, 120)
    x = 5.0 * np.sin(z * 0.16 + SEED) + 2.0 * np.sin(z * 0.41 + 2 * SEED) - 3
    return np.stack([x, z], 1)


RIVER = river_path()


def river_dist(x, z):
    # river is a function of z, so distance ~ |x - x(z)| scaled by slope
    xr = np.interp(z, RIVER[:, 1], RIVER[:, 0])
    slope = np.gradient(RIVER[:, 0], RIVER[:, 1])
    s = np.interp(z, RIVER[:, 1], slope)
    return np.abs(x - xr) / np.sqrt(1 + s * s)


def base_height(x, z):
    hills = 1.6 * fbm(x * 0.06, z * 0.06, SEED, 4)
    plateau = 5.0 / (1 + np.exp((z + 9.0) * 1.4))         # back third is a cliff-top plateau
    ridge = 2.5 * np.clip((x - 8) / 12, 0, 1) ** 2          # rises toward the right edge
    return 1.0 + hills + plateau + ridge


def height(x, z):
    h = base_height(x, z)
    d = river_dist(x, z)
    return h - 1.1 * np.clip(1 - d / 2.6, 0, 1) ** 1.5


def ground_color(x, z, y, n):
    g = np.array([hx(c) for c in B["grass"]])
    t = fbm(x * 0.15, z * 0.15, SEED + 3) * 2.99
    i = t.astype(int)
    c = mix(g[i], g[np.minimum(i + 1, 2)], t - i)
    c = mix(c, hx(B["dry"]), (fbm(x * 0.07 + 9, z * 0.07, SEED + 4) - 0.55) * 2.2)
    steep = n[:, 1] < 0.72
    band = 0.5 + 0.5 * np.sin(y * 3.1 + 2 * fbm(x * 0.3, z * 0.3, SEED + 5))
    cliff = mix(mix(hx(B["rock"]), hx(B["soil"]), 0.25), mix(hx(B["rock"]), (1, 1, 1), 0.18), band)
    c = np.where(steep[:, None], cliff, c)
    bank = river_dist(x, z) < 2.4
    c = np.where(bank[:, None], mix(c, hx(B["dry"]), 0.6), c)
    if B["flowers"]:
        fl = fbm(x * 1.9, z * 1.9, SEED + 8) > 0.79
        c = np.where((fl & ~steep & ~bank)[:, None], hx(B["flowers"]), c)
    return c


def terrain() -> Mesh:
    n = int(2 * HALF / RES)
    xs = np.linspace(-HALF, HALF, n + 1)
    X, Z = np.meshgrid(xs, xs, indexing="ij")
    Y = height(X, Z)
    v = np.stack([X, Y, Z], -1).reshape(-1, 3)
    idx = np.arange((n + 1) ** 2).reshape(n + 1, n + 1)
    a, b, c, d = idx[:-1, :-1], idx[1:, :-1], idx[1:, 1:], idx[:-1, 1:]
    f = np.concatenate([np.stack([a, c, b], -1).reshape(-1, 3), np.stack([a, d, c], -1).reshape(-1, 3)])
    m = Mesh(v, f)
    up = m.face_normals()[:, 1] < 0
    m.f[up] = m.f[up][:, ::-1]
    cen = m.v[m.f].mean(1)
    m.c = ground_color(cen[:, 0], cen[:, 2], cen[:, 1], m.face_normals())
    return m.named("ground").shade_smooth()


def strata(depth, x):
    """Soil layers on the cut sides: topsoil, soil bands, rock, bedrock."""
    wob = 0.35 * np.sin(x * 0.7) + 0.25 * np.sin(x * 1.9 + 1)
    d = depth + wob
    soil, rock = hx(B["soil"]), hx(B["rock"])
    layers = [(0.45, mix(hx(B["grass"][0]), soil, 0.35)), (1.6, soil), (2.2, mix(soil, rock, 0.35)),
              (3.6, mix(soil, rock, 0.15)), (4.8, rock), (99, mix(rock, (0.25, 0.24, 0.26), 0.25))]
    out = np.zeros(np.shape(d) + (3,))
    done = np.zeros(np.shape(d), bool)
    for lim, col in layers:
        sel = (d < lim) & ~done
        out[sel] = col
        done |= sel
    return out


def sides() -> Mesh:
    """Four cut walls from the terrain edge down to BOTTOM, colored by depth."""
    parts = []
    xs = np.linspace(-HALF, HALF, int(2 * HALF / RES) + 1)
    rows = np.array([0, 0.45, 1.6, 2.2, 3.6, 4.8])  # depths below the surface for each band row
    for axis, sgn in ((0, -1), (0, 1), (1, -1), (1, 1)):
        for a0, a1 in zip(xs[:-1], xs[1:]):
            ps = []
            for t in (a0, a1):
                x, z = (sgn * HALF, t) if axis == 0 else (t, sgn * HALF)
                ps.append((x, float(height(np.array(x), np.array(z))), z))
            ys = [[p[1] - r for r in rows] + [BOTTOM] for p in ps]
            for k in range(len(rows)):
                q = [(ps[0][0], ys[0][k], ps[0][2]), (ps[1][0], ys[1][k], ps[1][2]),
                     (ps[1][0], ys[1][k + 1], ps[1][2]), (ps[0][0], ys[0][k + 1], ps[0][2])]
                mid_depth = (rows[k] + (rows[k + 1] if k + 1 < len(rows) else 6.0)) / 2
                col = strata(np.array([mid_depth]), np.array([a0 + 0.3 * sgn]))[0]
                parts.append(Mesh(q, [(0, 1, 2), (0, 2, 3)], col))
    m = Mesh.join(parts)
    cen, nrm = m.v[m.f].mean(1), m.face_normals()
    bad = (nrm[:, 0] * cen[:, 0] + nrm[:, 2] * cen[:, 2]) < 0
    m.f[bad] = m.f[bad][:, ::-1]
    bottom = P.box(2 * HALF, 0.2, 2 * HALF, (0.35, 0.33, 0.33)).move(0, BOTTOM - 0.1, 0)
    return Mesh.join([m, bottom])


def water() -> Mesh:
    """River ribbon following the bed: where the bed drops, it becomes a waterfall."""
    p = RIVER
    t = np.gradient(p, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True)
    nrm = np.stack([-t[:, 1], t[:, 0]], 1)
    w = 1.9
    L, Rr = p + nrm * w, p - nrm * w
    yc = height(p[:, 0], p[:, 1]) + 0.55
    # smooth the surface: water never climbs, it only flows down toward +z
    yc = np.minimum.accumulate(yc)
    v, f = [], []
    for i in range(len(p)):
        v += [(L[i, 0], yc[i], L[i, 1]), (Rr[i, 0], yc[i], Rr[i, 1])]
    for i in range(len(p) - 1):
        a = 2 * i
        f += [(a, a + 2, a + 1), (a + 1, a + 2, a + 3)]
    m = Mesh(v, f)
    m.v[:, 0] = np.clip(m.v[:, 0], -HALF, HALF)
    m.v[:, 2] = np.clip(m.v[:, 2], -HALF, HALF)
    dn = m.face_normals()[:, 1] < 0
    m.f[dn] = m.f[dn][:, ::-1]
    nn = m.face_normals()
    cen = m.v[m.f].mean(1)
    c = mix(hx(B["water"]), hx(B["deep"]), fbm(cen[:, 0] * 0.4, cen[:, 2] * 0.4, SEED + 20))
    foam = nn[:, 1] < 0.8
    c[foam] = (0.92, 0.97, 1.0)
    m.c = c
    # water cross-section on the front cut
    zf = HALF
    xf = np.interp(zf, p[:, 1], p[:, 0])
    yf = float(np.interp(zf, p[:, 1], yc))
    yb = float(height(np.array(xf), np.array(zf)))
    front = Mesh([(xf - w, yf, zf + 0.01), (xf + w, yf, zf + 0.01), (xf + w, yb - 0.2, zf + 0.01),
                  (xf - w, yb - 0.2, zf + 0.01)], [(0, 2, 1), (0, 3, 2)], hx(B["deep"]))
    return Mesh.join([m, front])


# ------------------------------------------------------------------- props
def round_tree(seed, palette, h=None) -> Mesh:
    r = Rng(seed)
    h = h or r.range(2.0, 3.0)
    pal = [hx(c) for c in palette]
    parts = [P.cylinder(0.16, h, 7, hx(0x6b4a32))]
    for _ in range(5):
        s = r.range(0.8, 1.2)
        parts.append(Sc.blob((r.range(-0.5, 0.5), h + r.range(-0.2, 0.7), r.range(-0.5, 0.5)), (s, s * 0.85, s), pal, r))
    return Mesh.join(parts)


def cactus(seed) -> Mesh:
    r = Rng(seed)
    g = hx(0x5f9a48)
    h = r.range(1.8, 3.0)
    parts = [P.lathe([(0.25, 0), (0.25, h), (0.18, h + 0.12), (0, h + 0.2)], 8, g)]
    for s in (-1, 1):
        if r.f() < 0.8:
            y = r.range(0.7, 1.4)
            arm = P.tube([(0, y, 0), (s * 0.55, y, 0), (s * 0.6, y + 0.3, 0), (s * 0.6, y + r.range(0.7, 1.1), 0)], 0.15, 8, g)
            parts.append(arm)
    return Mesh.join(parts)


def palm(seed) -> Mesh:
    r = Rng(seed)
    h = r.range(3.5, 4.5)
    lean = r.range(0.4, 0.9)
    spine = [(lean * (t ** 2), h * t, 0) for t in np.linspace(0, 1, 7)]
    parts = [P.tube(spine, np.linspace(0.18, 0.11, 7), 7, hx(0x8a6a44))]
    top = np.array(spine[-1])
    for k in range(7):
        a = k / 7 * 2 * np.pi
        d = np.array([np.cos(a), 0, np.sin(a)])
        pts = [top, top + d * 0.9 + (0, 0.35, 0), top + d * 1.8 + (0, -0.2, 0)]
        parts.append(P.tube(pts, [0.12, 0.16, 0.03], 4, hx(0x4f9a3a)).scale(1, 0.5, 1).move(0, top[1] * 0.5, 0))
    return Mesh.join(parts)


def tree_for(kind, seed):
    if kind == "pine":
        return Sc.pine(seed).scale(0.75)
    if kind == "cactus":
        return cactus(seed)
    if kind == "palm":
        return palm(seed)
    pal = B["leaves"][1] if kind in ("blossom", "round2") else B["leaves"][0]
    if BIOME == "autumn":  # mixed canopy: each tree picks its own color
        pal = B["leaves"][seed % 2]
    return round_tree(seed, pal)


def gable(w, d, h, color, over=0.35) -> Mesh:
    """Gable roof: two slabs meeting at a ridge along X."""
    ang = np.degrees(np.arctan2(h, d / 2))
    sl = np.hypot(h, d / 2) + over
    slab = P.box(w + 2 * over, 0.14, sl, color)
    a = slab.move(0, 0, sl / 2 - over).rotate("x", -ang).move(0, 0, -d / 2)
    b = slab.move(0, 0, -(sl / 2 - over)).rotate("x", ang).move(0, 0, d / 2)
    return Mesh.join([a.move(0, 0, 0), b])


def cabin(seed) -> Mesh:
    r = Rng(seed)
    w, d, h = 4.2, 3.2, 2.0
    logs = []
    for k in range(int(h / 0.25)):  # alternating log tones
        col = hx(0x8a5a36) if k % 2 else hx(0x7a4d2e)
        logs.append(P.box(w, 0.25, d, col).move(0, 0.125 + k * 0.25, 0))
    tri = Mesh([(-w / 2 + 0.01, h, -d / 2), (-w / 2 + 0.01, h, d / 2), (-w / 2 + 0.01, h + 1.5, 0),
                (w / 2 - 0.01, h, -d / 2), (w / 2 - 0.01, h, d / 2), (w / 2 - 0.01, h + 1.5, 0)],
               [(0, 1, 2), (3, 5, 4)], hx(0x9c6a40))
    roofc = hx(0x8e3b2e) if BIOME != "winter" else hx(0x5a4a42)
    parts = logs + [tri, gable(w, d, 1.5, roofc).move(0, h, 0),
                    P.box(0.6, 2.2, 0.6, hx(0x8d8a80)).move(w * 0.3, h + 0.9, -0.6),
                    P.box(0.8, 1.3, 0.08, hx(0x4a2e1e)).move(0, 0.65, d / 2 + 0.02),
                    P.box(0.7, 0.6, 0.08, hx(0xf2d27a)).move(-1.3, 1.1, d / 2 + 0.02),
                    P.box(0.7, 0.6, 0.08, hx(0xf2d27a)).move(1.3, 1.1, d / 2 + 0.02)]
    return Mesh.join(parts)


def adobe(seed) -> Mesh:
    c = hx(0xd9a46a)
    parts = [P.box(4.0, 2.4, 3.4, c).move(0, 1.2, 0), P.box(2.2, 1.4, 2.2, mix(c, (1, 1, 1), 0.15)).move(-0.8, 3.1, -0.4),
             P.box(0.8, 1.4, 0.08, hx(0x5a3a26)).move(0.6, 0.7, 1.72),
             P.box(0.5, 0.5, 0.08, hx(0x3a2a20)).move(-1.2, 1.5, 1.72)]
    for i in range(5):  # roof beams
        parts.append(P.cylinder(0.07, 0.5, 6, hx(0x7a5232)).rotate("x", 90).move(-1.6 + i * 0.8, 2.2, 1.9))
    return Mesh.join(parts)


def windmill() -> Mesh:
    body = P.lathe([(1.4, 0), (1.1, 5.5), (0.0, 5.5)], 8, hx(0xe8dcc0))
    cap = P.cone(1.35, 1.4, 8, hx(0x8e3b2e)).move(0, 5.5, 0)
    hub = P.cylinder(0.25, 0.5, 8, hx(0x5a3a26)).rotate("x", 90).move(0, 5.6, 1.5)
    blades = []
    for k in range(4):
        blades.append(Mesh.join([P.box(0.12, 3.2, 0.06, hx(0x6e4a30)).move(0, 1.7, 0),
                                 P.box(0.9, 2.4, 0.04, hx(0xf3ecd8)).move(0.5, 2.0, 0)]).rotate("z", 90 * k + 20))
    return Mesh.join([body, cap, hub] + [b.move(0, 5.6, 1.75) for b in blades])


def bridge(x, z, ang) -> Mesh:
    y = float(base_height(np.array(x), np.array(z))) - 0.1
    planks = [P.box(0.45, 0.12, 2.0, hx(0x8a6a44) if k % 2 else hx(0x7a5a38)).move(-2.8 + k * 0.5, 0, 0) for k in range(12)]
    rails = [P.box(6.0, 0.1, 0.1, hx(0x5a3a26)).move(0, 0.8, s * 0.95) for s in (-1, 1)]
    posts = [P.box(0.12, 0.8, 0.12, hx(0x5a3a26)).move(px, 0.4, s * 0.95) for px in (-2.8, 0, 2.8) for s in (-1, 1)]
    return Mesh.join(planks + rails + posts).rotate("y", ang).move(x, y, z)


def snow(m: Mesh, amount: float) -> Mesh:
    """Paint snow on faces that look up. amount 0..1 -> how steep snow still sticks."""
    if amount <= 0:
        return m
    m = m.copy()
    up = m.face_normals()[:, 1] > 1 - amount
    m.c[up] = mix(m.c[up], (0.96, 0.98, 1.0), 0.92)
    return m


def put(m, x, z, rot=0.0, s=1.0, sink=0.08):
    return m.scale(s).rotate("y", rot).move(x, float(height(np.array(x), np.array(z))) - sink, z)


def build() -> Mesh:
    r = Rng(SEED + 1)
    parts = [terrain(), sides(), water()]
    props = []
    # village spot: flat-ish ground away from the river, in front of the plateau
    hx_, hz = 9.0, 6.0
    props.append(put(cabin(SEED) if B["house"] == "cabin" else adobe(SEED), hx_, hz, rot=-15))
    if BIOME != "desert":
        props.append(put(windmill(), 12.5, -2.0, rot=200))
    zb = 4.0
    xb = float(np.interp(zb, RIVER[:, 1], RIVER[:, 0]))
    props.append(bridge(xb, zb, 8))
    occupied = [(hx_, hz, 4.0), (12.5, -2.0, 2.5), (xb, zb, 3.5)]
    placed, tries = 0, 0
    while placed < 70 and tries < 3000:
        tries += 1
        x, z = r.range(-HALF + 1.2, HALF - 1.2), r.range(-HALF + 1.2, HALF - 1.2)
        if river_dist(np.array(x), np.array(z)) < 3.2:
            continue
        if any(np.hypot(x - a, z - b) < c for a, b, c in occupied):
            continue
        hh = float(height(np.array(x), np.array(z)))
        e = 0.25
        if abs(float(height(np.array(x + e), np.array(z))) - hh) > 0.25:   # too steep (cliff face)
            continue
        kind = B["trees"][int(fbm(x * 0.08, z * 0.08, SEED + 30) * 3.99)]
        props.append(put(tree_for(kind, SEED * 100 + placed), x, z, r.range(0, 360), r.range(0.8, 1.2)))
        occupied.append((x, z, 1.6))
        placed += 1
    for k in range(14):
        x, z = r.range(-HALF + 1, HALF - 1), r.range(-HALF + 1, HALF - 1)
        if not any(np.hypot(x - a, z - b) < c for a, b, c in occupied):
            props.append(put(Sc.rocks(SEED * 9 + k), x, z, r.range(0, 360), r.range(0.6, 1.0)))
    world = Mesh.join(parts[:1] + props)
    world = snow(world, B["snow"])
    return Mesh.join([world] + parts[1:])
