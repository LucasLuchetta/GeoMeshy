"""East Asian architecture kit: curved roofs, columned halls, walls, towers.

Ported from the RTS "Ascensão das Seitas" (same author, same shapes):
roofs with upturned eaves and tile grooves, bodies with red columns,
lattice windows and dougong brackets, stone platforms, stairs, balustrades,
rammed-earth walls with crenellations, lanterns, banners, guardian lions.

Every generator returns a Mesh standing on y = 0, front facing +Z.
"""
from __future__ import annotations

from dataclasses import dataclass, field, replace

import numpy as np

from .mesh import Mesh
from .noise import Rng
from .scenery import hx

V = np.array
X, Y, Z = V([1.0, 0, 0]), V([0, 1.0, 0]), V([0, 0, 1.0])


def mix(a, b, t):
    t = float(np.clip(t, 0, 1))
    return tuple(float(a[i] + (b[i] - a[i]) * t) for i in range(3))


RED, RED_D = hx(0xbd3a2e), hx(0x86241c)
GOLD, GOLD_D = hx(0xe3b84e), hx(0xa8842e)
PLASTER, PLASTER_D = hx(0xe8e0cc), hx(0xb9b09c)
WOOD, WOOD_D = hx(0x7a5232), hx(0x4e331e)
STONE, STONE_D = hx(0xa9aca2), hx(0x74776e)
TEAL, DARK = hx(0x2f7a76), hx(0x24180f)
TILE_GREEN = (hx(0x3d6b46), hx(0x2b5134))
TILE_GREY = (hx(0x5b6168), hx(0x3e434a))
TERRACOTTA = (hx(0xc0603a), hx(0x8e3f25))
TEAM_RED = hx(0xc0302a)


def _hash(a, b):
    h = (a * 374761393 + b * 668265263) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFFFF) / float(0xFFFFFF)


def sides(hx_, hz):
    """Four sides of a rectangle: (side center, outward normal, tangent, half length)."""
    return [(V([0, 0, -hz]), -Z, X, hx_), (V([hx_, 0, 0]), X, Z, hz),
            (V([0, 0, hz]), Z, -X, hx_), (V([-hx_, 0, 0]), -X, -Z, hz)]


class Kit:
    """Triangle soup with per-face color and guaranteed outward winding."""

    def __init__(self):
        self.p, self.c = [], []

    def tri(self, a, b, c, col, out):
        a, b, c = V(a, float), V(b, float), V(c, float)
        if np.cross(b - a, c - a) @ V(out, float) < 0:
            b, c = c, b
        self.p += [a, b, c]
        self.c.append(col)

    def quad(self, a, b, c, d, col, out):
        self.tri(a, b, c, col, out)
        self.tri(a, c, d, col, out)

    def box(self, o, eu, ev, u, v, z, col, dark):
        """Box in a local frame (origin o, axes eu/ev, Y up): u, v, z are (min, max)."""
        o, eu, ev = V(o, float), V(eu, float), V(ev, float)

        def p(a, b, h):
            return o + eu * a + ev * b + Y * h
        (u0, u1), (v0, v1), (z0, z1) = u, v, z
        top = mix(col, (1, 1, 1), 0.12)
        self.quad(p(u0, v0, z1), p(u1, v0, z1), p(u1, v1, z1), p(u0, v1, z1), top, Y)
        self.quad(p(u0, v0, z0), p(u1, v0, z0), p(u1, v1, z0), p(u0, v1, z0), dark, -Y)
        self.quad(p(u1, v0, z0), p(u1, v1, z0), p(u1, v1, z1), p(u1, v0, z1), col, eu)
        self.quad(p(u0, v0, z0), p(u0, v1, z0), p(u0, v1, z1), p(u0, v0, z1), dark, -eu)
        self.quad(p(u0, v1, z0), p(u1, v1, z0), p(u1, v1, z1), p(u0, v1, z1), col, ev)
        self.quad(p(u0, v0, z0), p(u1, v0, z0), p(u1, v0, z1), p(u0, v0, z1), dark, -ev)

    def tube(self, pts, r0, r1, n, colors):
        pts = [V(q, float) for q in pts]
        rings = []
        for k, q in enumerate(pts):
            d = (pts[k + 1] - q) if k + 1 < len(pts) else (q - pts[k - 1])
            d = d / (np.linalg.norm(d) + 1e-12)
            ref = X if abs(d[0]) < 0.9 else Y
            a = np.cross(d, ref)
            a /= np.linalg.norm(a)
            b = np.cross(d, a)
            r = r0 + (r1 - r0) * k / (len(pts) - 1)
            rings.append([q + (a * np.cos(t) + b * np.sin(t)) * r for t in np.linspace(0, 2 * np.pi, n, endpoint=False)])
        for k in range(len(pts) - 1):
            mid = (pts[k] + pts[k + 1]) / 2
            for i in range(n):
                j = (i + 1) % n
                a, b, c, d = rings[k][i], rings[k][j], rings[k + 1][j], rings[k + 1][i]
                out = (a + c) / 2 - mid
                col = colors(k, out) if callable(colors) else colors
                self.quad(a, b, c, d, col, out)

    def blob(self, c, radii, tones, rng: Rng, speckle=None):
        c, radii = V(c, float), V(radii, float)
        lat, lon = 5, 8
        v = np.zeros((lat + 1, lon, 3))
        for i in range(lat + 1):
            th = i / lat * np.pi
            for j in range(lon):
                ph = j / lon * 2 * np.pi
                k = 1.0 if i in (0, lat) else rng.range(0.85, 1.12)
                v[i, j] = c + V([np.sin(th) * np.cos(ph), np.cos(th), np.sin(th) * np.sin(ph)]) * radii * k
        for i in range(lat):
            for j in range(lon):
                jj = (j + 1) % lon
                a, b, cc, d = v[i, j], v[i, jj], v[i + 1, jj], v[i + 1, j]
                out = (a + cc) / 2 - c
                ny = out[1] / (np.linalg.norm(out) + 1e-12)
                t = tones[2] if ny > 0.45 else tones[1] if ny > -0.25 else tones[0]
                if speckle and rng.f() < speckle[1]:
                    t = speckle[0]
                if i == 0:
                    self.tri(a, cc, d, t, out)
                elif i == lat - 1:
                    self.tri(a, b, cc, t, out)
                else:
                    self.quad(a, b, cc, d, t, out)

    def mesh(self, name="") -> Mesh:
        p = np.array(self.p).reshape(-1, 3)
        return Mesh(p, np.arange(len(p)).reshape(-1, 3), np.array(self.c), name)


# ------------------------------------------------------------------- roof
@dataclass
class Roof:
    hx: float
    hz: float
    eave: float
    height: float
    lift: float = 0.4          # how much the corners turn up
    gable: bool = False        # two slopes with gable walls, else hip roof
    tiles: tuple = TILE_GREEN
    ornate: bool = False       # golden ridge and finials


def roof(k: Kit, c, t: Roof, r: Rng) -> float:
    """Roof whose base (top of the wall) is centered at c. Returns the ridge height."""
    c = V(c, float)
    N = 4
    light, dark = t.tiles
    groove, tip = mix(light, dark, 0.6), mix(dark, (0, 0, 0), 0.35)
    ax0, az0 = t.hx + t.eave, t.hz + t.eave
    rx = ax0 if t.gable else max(ax0 - az0, 0.03)
    z0 = 0.1

    def ring(kk):
        s = kk / N
        return ax0 + (rx - ax0) * s, az0 * (1 - s), z0 + (t.height - z0) * s ** 1.7

    def pt(kk, side, s):
        ax, az, y = ring(kk)
        cs = [(-ax, -az), (ax, -az), (ax, az), (-ax, az)]
        a, b = cs[side], cs[(side + 1) % 4]
        x, z = a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s
        w = {0: 1.0, 1: 0.3}.get(kk, 0.0)
        e = abs(2 * s - 1) ** 5
        fl = 1 + 0.05 * e * w
        return c + V([x * fl, y + t.lift * e * w, z * fl])

    ls = sides(t.hx, t.hz)

    def wall(side, s):
        m, _, tg, h = ls[side]
        return c + m + tg * (-h + 2 * h * s)
    th = 0.17
    for side in range(4):
        n = ls[side][1]
        length = 2 * ax0 if side % 2 == 0 else 2 * az0
        cols = max(int(round(length / 0.42)), 3)
        gable_wall = t.gable and side % 2 == 1
        for j in range(cols):
            s0, s1 = j / cols, (j + 1) / cols
            for kk in range(N):
                a, b, cc, d = pt(kk, side, s0), pt(kk, side, s1), pt(kk + 1, side, s1), pt(kk + 1, side, s0)
                if gable_wall:
                    def f(p):
                        return V([c[0] + n[0] * t.hx, p[1], p[2]])
                    col = WOOD_D if kk == 0 else mix(PLASTER, PLASTER_D, 0.25)
                    k.quad(f(a), f(b), f(cc), f(d), col, n)
                else:
                    k.quad(a, b, cc, d, light if j % 2 == 0 else groove, n + Y)
            a, b = pt(0, side, s0), pt(0, side, s1)
            dn = Y * th
            k.quad(a, b, b - dn, a - dn, tip if j % 2 == 0 else dark, n)
            k.quad(a - dn, b - dn, wall(side, s1), wall(side, s0), hx(0x5e261b), n * 0.3 - Y)
        if t.eave > 0.45:  # rafters under the eave
            m, n2, tg, h = ls[side]
            q = int(2 * h / 0.36)
            for i in range(q + 1):
                u = -h + 2 * h * i / q
                k.box(c + m, tg, n2, (u - 0.05, u + 0.05), (0, t.eave * 0.82), (-0.17, -0.05), hx(0x8c3a26), hx(0x4a1c12))
    for i in range(4):  # hips with upturned tips
        pts = [pt(kk, i, 0.0) + Y * 0.07 for kk in range(N + 1)]
        out = pts[0] - pts[1]
        out /= np.linalg.norm(out) + 1e-12
        pts.insert(0, pts[0] + out * 0.25 + Y * (0.2 + t.lift * 0.4))
        k.tube(pts, 0.07, 0.12, 4, dark)
        if t.ornate:
            k.blob(pts[0] + Y * 0.08, (0.1, 0.1, 0.1), [GOLD_D, GOLD, hx(0xf6d888)], r)
    top = c[1] + t.height
    ridge, ridge_d = (GOLD, GOLD_D) if t.ornate else (dark, tip)
    if rx > 0.2:
        k.box(c, X, Z, (-rx - 0.1, rx + 0.1), (-0.13, 0.13), (t.height - 0.06, t.height + 0.22), ridge, ridge_d)
        k.box(c, X, Z, (-rx, rx), (-0.08, 0.08), (t.height + 0.22, t.height + 0.3), dark, tip)
        for s in (-1, 1):  # chiwen hooks at the ridge ends
            p = c + V([s * (rx + 0.05), t.height + 0.15, 0])
            kk = float(np.clip(t.height * 0.18, 0.35, 0.7))
            k.tube([p, p + Y * kk * 0.8, p + V([-s * 0.15, kk * 1.25, 0]), p + V([s * 0.08, kk * 1.45, 0])], 0.16, 0.05, 5, ridge)
        if t.ornate:
            k.blob(c + Y * (t.height + 0.5), (0.22, 0.22, 0.22), [GOLD_D, GOLD, hx(0xf6d888)], r)
        return top + 0.3
    p = c + Y * (t.height - 0.1)  # pyramidal roof: finial
    k.tube([p, p + Y * 1.2], 0.1, 0.05, 6, GOLD_D)
    for i, rr in enumerate((0.26, 0.2, 0.15)):
        k.blob(p + Y * (0.25 + i * 0.32), (rr, 0.1, rr), [GOLD_D, GOLD, hx(0xf6d888)], r)
    k.blob(p + Y * 1.35, (0.17, 0.17, 0.17), [GOLD_D, GOLD, hx(0xf6d888)], r)
    return top + 1.5


def cap(k: Kit, o, eu, ev, u, v, z, alt, tiles):
    """Small two-slope tile cap along u (wall copings, merlons)."""
    o, eu, ev = V(o, float), V(eu, float), V(ev, float)
    (u0, u1), (v0, v1) = u, v
    vm = (v0 + v1) / 2

    def p(a, b, h):
        return o + eu * a + ev * b + Y * h
    n = max(int(round((u1 - u0) / 0.28)), 1)
    groove = mix(tiles[0], tiles[1], 0.6)
    for i in range(n):
        a, b = u0 + (u1 - u0) * i / n, u0 + (u1 - u0) * (i + 1) / n
        col = tiles[0] if i % 2 == 0 else groove
        k.quad(p(a, v0, z), p(b, v0, z), p(b, vm, z + alt), p(a, vm, z + alt), col, Y - ev)
        k.quad(p(a, v1, z), p(b, v1, z), p(b, vm, z + alt), p(a, vm, z + alt), col, Y + ev)
        k.quad(p(a, v0, z), p(b, v0, z), p(b, v0, z - 0.08), p(a, v0, z - 0.08), tiles[1], -ev)
        k.quad(p(a, v1, z), p(b, v1, z), p(b, v1, z - 0.08), p(a, v1, z - 0.08), tiles[1], ev)
    for uu, s in ((u0, -1), (u1, 1)):
        k.tri(p(uu, v0, z), p(uu, v1, z), p(uu, vm, z + alt), tiles[1], eu * s)
    k.box(o, eu, ev, (u0 - 0.04, u1 + 0.04), (vm - 0.06, vm + 0.06), (z + alt - 0.04, z + alt + 0.07), tiles[1], tiles[1])


# ------------------------------------------------------------------- body
@dataclass
class Body:
    hx: float
    hz: float
    h: float
    open_front: bool = False
    door: bool = True
    windows: bool = True
    noble: bool = True         # red columns, teal band, golden brackets
    bay: float = 2.3           # target spacing between columns


def body(k: Kit, c, b: Body):
    c = V(c, float)
    col, col_d = (RED, RED_D) if b.noble else (hx(0x6a4226), hx(0x3e2716))
    rc = min(0.09 + b.h * 0.025, 0.2)
    for side, (m, n, tg, h) in enumerate(sides(b.hx, b.hz)):
        nb = max(int(round(2 * h / b.bay)), 1)
        bw = 2 * h / nb
        for i in range(nb):  # columns (the next corner belongs to the next side)
            p = c + m + tg * (-h + i * bw)
            k.box(p, X, Z, (-rc - 0.1, rc + 0.1), (-rc - 0.1, rc + 0.1), (0, 0.16), STONE, STONE_D)
            k.tube([p + Y * 0.16, p + Y * (b.h - 0.3)], rc, rc * 0.92, 8,
                   lambda _, f: col if f[0] + f[2] > 0 else col_d)
        is_open = b.open_front and side == 2
        if not is_open:
            k.box(c + m, tg, n, (-h, h), (-0.16, -0.05), (0, b.h - 0.55), PLASTER, PLASTER_D)
            skirt = hx(0x8a3527) if b.noble else hx(0x6b5a48)
            k.box(c + m, tg, n, (-h, h), (-0.17, -0.02), (0, 0.55), skirt, mix(skirt, DARK, 0.4))
        for i in range(nb):
            uc = -h + (i + 0.5) * bw
            o = c + m
            if side == 2 and b.door and i == nb // 2:
                w, ph = min(bw - 0.6, 1.7) * 0.5, min(b.h - 0.9, 2.5)
                k.box(o, tg, n, (uc - w - 0.12, uc + w + 0.12), (-0.1, 0), (0, ph + 0.14), DARK, DARK)
                for s in (-1, 1):
                    a, z = (uc - w, uc - 0.02) if s < 0 else (uc + 0.02, uc + w)
                    k.box(o, tg, n, (a, z), (-0.08, 0.02), (0.05, ph), hx(0x9a2c20), RED_D)
                    for fy in range(4):
                        for fx in range(2):
                            x, y = a + (z - a) * (0.3 + 0.4 * fx), 0.5 + fy * (ph - 0.8) / 3
                            k.box(o, tg, n, (x - 0.04, x + 0.04), (0, 0.05), (y - 0.04, y + 0.04), GOLD, GOLD_D)
                k.box(o, tg, n, (uc - w - 0.3, uc + w + 0.3), (-0.1, 0.35), (0, 0.12), STONE, STONE_D)
            elif b.windows and not is_open and b.h > 1.6:
                w = max(min(bw - 0.7, 1.5) * 0.5, 0.25)
                y0, y1 = (0.95 if b.h > 3 else 0.75), b.h - 0.85
                if y1 - y0 < 0.4:
                    continue
                grid = hx(0xa8392b) if b.noble else hx(0x8a6a44)
                k.box(o, tg, n, (uc - w, uc + w), (-0.1, 0.01), (y0, y1), hx(0x2a1c14), hx(0x2a1c14))
                for a, z, b0, b1 in ((uc - w - 0.08, uc + w + 0.08, y0 - 0.08, y0), (uc - w - 0.08, uc + w + 0.08, y1, y1 + 0.08),
                                     (uc - w - 0.08, uc - w, y0, y1), (uc + w, uc + w + 0.08, y0, y1)):
                    k.box(o, tg, n, (a, z), (-0.1, 0.06), (b0, b1), grid, mix(grid, DARK, 0.4))
                nv = max(int(2 * w / 0.22), 2)
                for j in range(1, nv):
                    x = uc - w + 2 * w * j / nv
                    k.box(o, tg, n, (x - 0.025, x + 0.025), (-0.05, 0.04), (y0, y1), grid, grid)
                nh = max(int((y1 - y0) / 0.25), 2)
                for j in range(1, nh):
                    y = y0 + (y1 - y0) * j / nh
                    k.box(o, tg, n, (uc - w, uc + w), (-0.05, 0.04), (y - 0.025, y + 0.025), grid, grid)
        if b.noble:  # dougong brackets
            q = int(2 * h / 0.5)
            for i in range(q + 1):
                u = -h + 2 * h * i / q
                cc = GOLD if i % 2 == 0 else TEAL
                k.box(c + m, tg, n, (u - 0.1, u + 0.1), (0.05, 0.3), (b.h - 0.22, b.h - 0.04), cc, mix(cc, DARK, 0.5))
    e = 0.13
    k.box(c, X, Z, (-b.hx - e, b.hx + e), (-b.hz - e, b.hz + e), (b.h - 0.6, b.h - 0.3), col, col_d)
    if b.noble:
        k.box(c, X, Z, (-b.hx - e - 0.01, b.hx + e + 0.01), (-b.hz - e - 0.01, b.hz + e + 0.01), (b.h - 0.52, b.h - 0.4), TEAL, TEAL)
        k.box(c, X, Z, (-b.hx - e, b.hx + e), (-b.hz - e, b.hz + e), (b.h - 0.3, b.h - 0.22), hx(0x2a5f66), hx(0x1d4248))
        k.box(c, X, Z, (-b.hx - 0.3, b.hx + 0.3), (-b.hz - 0.3, b.hz + 0.3), (b.h - 0.05, b.h), RED_D, RED_D)
    else:
        k.box(c, X, Z, (-b.hx - e, b.hx + e), (-b.hz - e, b.hz + e), (b.h - 0.3, b.h), WOOD, WOOD_D)


# ------------------------------------------------------------------- parts
def rammed(k: Kit, c, base, top, y0, y1, course, block, colors):
    """Rammed earth / stone block tapering from base to top half-sizes, in courses."""
    c = V(c, float)
    rows = max(int(round((y1 - y0) / course)), 1)

    def half(y):
        t = (y - y0) / (y1 - y0)
        return (base[0] + (top[0] - base[0]) * t, base[1] + (top[1] - base[1]) * t)
    for f in range(rows):
        ya, yb = y0 + (y1 - y0) * f / rows, y0 + (y1 - y0) * (f + 1) / rows
        ma, mb = half(ya), half(yb)
        for side in range(4):
            def corner(m, i, y):
                cs = [(-m[0], -m[1]), (m[0], -m[1]), (m[0], m[1]), (-m[0], m[1])]
                return c + V([cs[i % 4][0], y, cs[i % 4][1]])
            a0, a1, b0, b1 = corner(ma, side, ya), corner(ma, side + 1, ya), corner(mb, side, yb), corner(mb, side + 1, yb)
            n = sides(1, 1)[side][1]
            length = np.linalg.norm(a1 - a0)
            nb = max(int(round(length / (block if block > 0 else 2.2))), 1)
            shift = 0.5 if block > 0 and f % 2 == 1 else 0.0
            cuts = [0.0] + [s for s in ((i + shift) / nb for i in range(nb)) if 0 < s < 1] + [1.0]
            for w in range(len(cuts) - 1):
                s0, s1 = cuts[w], cuts[w + 1]
                hsh = _hash(f * 31 + side * 7 + int(c[0] * 3), w + int(c[2] * 3))
                col = (mix(colors[0], colors[1], hsh) if block > 0
                       else mix(colors[0], colors[1], 0.15 + hsh * 0.2 if f % 2 == 0 else 0.7 + hsh * 0.3))
                k.quad(a0 + (a1 - a0) * s0, a0 + (a1 - a0) * s1, b0 + (b1 - b0) * s1, b0 + (b1 - b0) * s0, col, n)
    m = top
    k.quad(c + V([-m[0], y1, -m[1]]), c + V([m[0], y1, -m[1]]), c + V([m[0], y1, m[1]]), c + V([-m[0], y1, m[1]]),
           mix(colors[1], (1, 1, 1), 0.1), Y)


def platform(k: Kit, c, hx_, hz, alt) -> float:
    rammed(k, c, (hx_, hz), (hx_, hz), 0, alt - 0.14, 0.3, 1.1, (STONE_D, mix(STONE_D, STONE, 0.4)))
    k.box(c, X, Z, (-hx_ - 0.12, hx_ + 0.12), (-hz - 0.12, hz + 0.12), (alt - 0.16, alt), STONE, STONE_D)
    return alt


def stairs(k: Kit, o, n, width, alt):
    o, n = V(o, float), V(n, float)
    tg = np.cross(Y, n)
    tg /= np.linalg.norm(tg)
    q = max(int(np.ceil(alt / 0.2)), 1)
    tread = 0.34
    for i in range(q):
        col = STONE if i % 2 == 0 else mix(STONE, STONE_D, 0.3)
        k.box(o, tg, n, (-width / 2, width / 2), (-0.1, (i + 1) * tread), (0, alt * (q - i) / q), col, STONE_D)
    length = q * tread
    for s in (-1, 1):
        u = s * (width / 2 + 0.14)

        def p(v, z):
            return o + tg * u + n * v + Y * z
        k.box(o, tg, n, (u - 0.16, u + 0.16), (-0.1, length + 0.15), (0, 0.35), STONE_D, STONE_D)
        k.tube([p(0, alt + 0.25), p(length + 0.1, 0.35)], 0.15, 0.15, 4, STONE)
        k.box(o + n * (length + 0.1), tg, n, (u - 0.18, u + 0.18), (-0.18, 0.18), (0, 0.6), STONE, STONE_D)


def balustrade(k: Kit, c, hx_, hz, gap):
    m_, m_d = hx(0xe6e4da), hx(0xa8a69a)
    c = V(c, float)
    for side, (mm, n, tg, h) in enumerate(sides(hx_, hz)):
        runs = [(-h, -gap / 2), (gap / 2, h)] if side == 2 else [(-h, h)]
        for a, b in runs:
            k.box(c + mm, tg, n, (a, b), (-0.07, 0.07), (0.32, 0.42), m_, m_d)
            k.box(c + mm, tg, n, (a, b), (-0.05, 0.05), (0, 0.1), m_, m_d)
            q = max(int((b - a) / 0.65), 1)
            for i in range(q + 1):
                u = a + (b - a) * i / q
                k.box(c + mm, tg, n, (u - 0.07, u + 0.07), (-0.07, 0.07), (0, 0.55), m_, m_d)


def lantern(k: Kit, p, r: Rng):
    p = V(p, float)
    k.box(p, X, Z, (-0.02, 0.02), (-0.02, 0.02), (-0.35, 0), DARK, DARK)
    c = p - Y * 0.65
    k.box(c, X, Z, (-0.11, 0.11), (-0.11, 0.11), (0.24, 0.32), GOLD, GOLD_D)
    k.box(c, X, Z, (-0.11, 0.11), (-0.11, 0.11), (-0.32, -0.24), GOLD, GOLD_D)
    k.blob(c, (0.22, 0.3, 0.22), [hx(0x8e2018), hx(0xd23a2c), hx(0xf0624c)], r)
    k.box(c, X, Z, (-0.02, 0.02), (-0.02, 0.02), (-0.55, -0.3), GOLD, GOLD)


def banner(k: Kit, p, alt, team, r: Rng):
    p = V(p, float)
    k.box(p, X, Z, (-0.22, 0.22), (-0.22, 0.22), (0, 0.3), STONE, STONE_D)
    k.tube([p, p + Y * alt], 0.07, 0.05, 6, WOOD_D)
    k.blob(p + Y * (alt + 0.12), (0.12, 0.12, 0.12), [GOLD_D, GOLD, hx(0xf6d888)], r)
    top = p + Y * (alt - 0.15)
    w = 0.85
    k.box(top, X, Z, (0, w + 0.1), (-0.03, 0.03), (-0.04, 0.04), WOOD_D, WOOD_D)
    length, q = alt * 0.5, 6
    edge = mix(team, DARK, 0.45)
    for i in range(q):
        y0, y1 = length * i / q, length * (i + 1) / q

        def wave(y):
            return np.sin(y * 3) * 0.06
        for a, b, col in ((0.06, 0.16, GOLD), (0.16, w - 0.1, team), (w - 0.1, w, edge)):
            k.quad(top + V([a, -y0, wave(y0)]), top + V([b, -y0, wave(y0)]), top + V([b, -y1, wave(y1)]),
                   top + V([a, -y1, wave(y1)]), col, Z)
            k.quad(top + V([a, -y0, wave(y0)]), top + V([b, -y0, wave(y0)]), top + V([b, -y1, wave(y1)]),
                   top + V([a, -y1, wave(y1)]), col, -Z)
    y = length
    k.tri(top + V([0.06, -y, 0]), top + V([w / 2, -y, 0]), top + V([0.06, -y - 0.3, 0]), team, Z)
    k.tri(top + V([w / 2, -y, 0]), top + V([w, -y, 0]), top + V([w, -y - 0.3, 0]), edge, Z)


def lion(k: Kit, p, r: Rng):
    p = V(p, float)
    k.box(p, X, Z, (-0.4, 0.4), (-0.5, 0.5), (0, 0.6), STONE, STONE_D)
    tones = [hx(0x6e6f68), hx(0x9a9c92), hx(0xc4c6bc)]
    k.blob(p + V([0, 0.95, -0.1]), (0.32, 0.4, 0.38), tones, r)
    k.blob(p + V([0, 1.45, 0.12]), (0.3, 0.28, 0.28), tones, r)


def censer(k: Kit, p, r: Rng):
    p = V(p, float)

    def br(_, f):
        return hx(0x8a6a3a) if f[0] + f[2] > 0 else hx(0x5a4426)
    for dx, dz in ((-0.35, -0.35), (0.35, -0.35), (0.35, 0.35), (-0.35, 0.35)):
        k.tube([p + V([dx, 0, dz]), p + V([dx * 0.8, 0.5, dz * 0.8])], 0.06, 0.08, 4, br)
    k.tube([p + Y * 0.45, p + Y * 0.7, p + Y * 1.05], 0.45, 0.6, 8, br)
    for s in (-1, 1):
        k.box(p, X, Z, (s * 0.5 - 0.05, s * 0.5 + 0.05), (-0.2, 0.2), (1.0, 1.3), hx(0x8a6a3a), hx(0x5a4426))
    for i in range(3):
        k.blob(p + V([r.range(-0.1, 0.1), 1.5 + i * 0.45, r.range(-0.1, 0.1)]), (0.2 + i * 0.07,) * 3,
               [hx(0xb8bcbc), hx(0xd8dcdc), hx(0xf0f2f2)], r)


def firewood(k: Kit, p, eu, r: Rng):
    p, eu = V(p, float), V(eu, float)
    ev = np.cross(Y, eu)
    for f in range(3):
        for i in range(5 - f):
            q = p + ev * ((i - (4 - f) * 0.5) * 0.2) + Y * (0.1 + f * 0.17)
            tone = mix(hx(0x8a6440), hx(0xc49a68), r.f())
            k.tube([q - eu * 0.5, q + eu * 0.5], 0.09, 0.09, 5, lambda _, o, t=tone: t if o[1] > 0.03 else mix(t, DARK, 0.3))


def barrel(k: Kit, p, rr, h):
    p = V(p, float)
    k.tube([p, p + Y * h * 0.5, p + Y * h], rr, rr * 0.9, 8, lambda _, f: WOOD if f[0] > 0 else WOOD_D)
    k.box(p, X, Z, (-rr * 0.85, rr * 0.85), (-rr * 0.85, rr * 0.85), (h - 0.03, h), hx(0x2a3a44), hx(0x2a3a44))
    for y in (0.15, h - 0.2):
        k.tube([p + Y * y, p + Y * (y + 0.06)], rr * 1.04, rr, 8, hx(0x3a3a3a))


# --------------------------------------------------------------- buildings
WALL_H = 4.2


def hall(seed=1, team=TEAM_RED) -> Mesh:
    """Main sect hall: stone platform, stairs, red columns, two green eaves. ~15 x 13 m, 11 m tall."""
    k, r = Kit(), Rng(seed)
    phx, phz, palt = 7.0, 5.4, 1.1
    platform(k, (0, 0, 0), phx, phz, palt)
    stairs(k, (0, 0, phz + 0.12), Z, 3.6, palt)
    balustrade(k, (0, palt, 0), phx - 0.05, phz - 0.05, 4.2)
    b1 = Body(5.0, 3.3, 4.0, bay=2.0)
    body(k, (0, palt, 0), b1)
    roof(k, (0, palt + b1.h, 0), Roof(b1.hx, b1.hz, 1.35, 1.0, lift=0.55), r)
    b2 = Body(3.9, 2.2, 1.7, door=False, bay=1.3)
    y2 = palt + b1.h + 0.35
    body(k, (0, y2, 0), b2)
    roof(k, (0, y2 + b2.h, 0), Roof(b2.hx, b2.hz, 1.35, 2.7, lift=0.7, ornate=True), r)
    pz = b1.hz + 0.2
    k.box((0, palt + b1.h - 0.95, pz), X, Z, (-0.85, 0.85), (-0.05, 0.05), (-0.42, 0.42), GOLD, GOLD_D)
    k.box((0, palt + b1.h - 0.95, pz), X, Z, (-0.72, 0.72), (0, 0.08), (-0.3, 0.3), hx(0x1f3550), hx(0x1f3550))
    for s in (-1, 1):
        lantern(k, (s * (b1.hx + 0.7), palt + b1.h - 0.1, b1.hz + 0.7), r)
        lantern(k, (s * (b1.hx + 0.7), palt + b1.h - 0.1, -b1.hz - 0.7), r)
        lion(k, (s * 2.6, 0, phz + 1.0), r)
        banner(k, (s * (phx - 0.5), palt, phz - 0.5), 4.2, team, r)
    censer(k, (0, palt, b1.hz + 1.1), r)
    return k.mesh("hall")


def crenellations(k: Kit, o, eu, ev, half, v, alt):
    body_c = (hx(0xb89c72), hx(0x8a7050))
    k.box(o, eu, ev, (-half, half), (v, v + 0.42), (0, 0.55), *body_c)
    q = max(int(round(2 * half / 1.25)), 1)
    step = 2 * half / q
    for i in range(q):
        u = -half + (i + 0.5) * step
        w = step * 0.3
        k.box(o, eu, ev, (u - w, u + w), (v, v + 0.42), (0.55, 0.55 + alt * 0.6), *body_c)
        k.box(o, eu, ev, (u - 0.05, u + 0.05), (v - 0.01, v + 0.43), (0.7, 0.55 + alt * 0.45), DARK, DARK)
        cap(k, o, eu, ev, (u - w - 0.06, u + w + 0.06), (v - 0.1, v + 0.52), 0.55 + alt * 0.6, 0.14, TILE_GREY)


def wall(length=12.0) -> Mesh:
    """Rammed-earth city wall along X, outside (high merlons) facing -Z."""
    k = Kit()
    l = length / 2
    hb, ht, h = 1.45, 1.05, WALL_H
    earth = (hx(0xc2a57a), hx(0x9c8058))
    rammed(k, (0, 0, 0), (l, hb + 0.08), (l, hb + 0.02), 0, 1.0, 0.33, 0.75, (STONE_D, STONE))
    rammed(k, (0, 0, 0), (l, hb), (l, ht), 1.0, h, 0.42, 0, earth)
    k.box((0, 0, 0), X, Z, (-l, l), (-ht, ht), (h, h + 0.08), hx(0x8f8676), hx(0x6a6356))
    crenellations(k, Y * (h + 0.08), X, Z, l, -ht, 1.0)
    k.box((0, 0, 0), X, Z, (-l, l), (ht - 0.32, ht), (h, h + 0.6), hx(0xb89c72), hx(0x8a7050))
    cap(k, (0, 0, 0), X, Z, (-l, l), (ht - 0.45, ht + 0.13), h + 0.6, 0.16, TILE_GREY)
    return k.mesh("wall")


def watchtower(height=12.0) -> Mesh:
    """Rammed base 5 x 5 m with 2-3 stacked pavilions."""
    k, r = Kit(), Rng(77)
    hb = max(height * 0.4, WALL_H + 0.6)
    rammed(k, (0, 0, 0), (2.6, 2.6), (2.5, 2.5), 0, 1.2, 0.3, 0.7, (STONE_D, STONE))
    rammed(k, (0, 0, 0), (2.5, 2.5), (2.2, 2.2), 1.2, hb, 0.42, 0, (hx(0xc2a57a), hx(0x9c8058)))
    for m, n, tg, _ in sides(2.36, 2.36):
        k.box(Y * (hb - 1.4) + m, tg, n, (-0.07, 0.07), (-0.1, 0.06), (0, 0.7), DARK, DARK)
    k.box((0, 0, 0), X, Z, (-2.3, 2.3), (-2.3, 2.3), (hb, hb + 0.12), hx(0x8f8676), hx(0x6a6356))
    for m, n, tg, h in sides(2.3, 2.3):
        crenellations(k, Y * (hb + 0.12) + m, tg, -n, h, 0.0, 0.8)
    floors = 3 if height >= 14 else 2
    y, side = hb + 0.12, 1.5
    for a in range(floors):
        last = a == floors - 1
        h = 2.3 if a == 0 else 1.8
        body(k, (0, y, 0), Body(side, side, h, door=a == 0, bay=1.6))
        t = (Roof(side, side, 0.9, 2.0, lift=0.5, ornate=True) if last else Roof(side, side, 0.9, 0.75, lift=0.45))
        roof(k, (0, y + h, 0), t, r)
        if a == 0:
            for s in (-1, 1):
                lantern(k, (s * (side + 0.6), y + h - 0.1, side + 0.6), r)
        y += h + 0.45
        side *= 0.8
    return k.mesh("watchtower")


def house(seed=1) -> Mesh:
    """Dwelling: timber frame, plaster, gable roof (grey or green), little yard."""
    k, r = Kit(), Rng(seed * 7 + 3)
    hx_, hz = r.range(1.9, 2.3), r.range(1.4, 1.7)
    base = 0.35
    rammed(k, (0, 0, 0), (hx_ + 0.25, hz + 0.25), (hx_ + 0.2, hz + 0.2), 0, base, 0.35, 0.6, (STONE_D, STONE))
    stairs(k, (0, 0, hz + 0.2), Z, 1.2, base)
    b = Body(hx_, hz, 2.5, noble=False, bay=1.7)
    body(k, (0, base, 0), b)
    green = r.f() < 0.35
    roof(k, (0, base + b.h, 0), Roof(hx_, hz, 0.6, 1.5, lift=0.25, gable=True, tiles=TILE_GREEN if green else TILE_GREY), r)
    cx = r.range(-hx_ * 0.5, hx_ * 0.5)
    k.box((cx, 0, -hz * 0.45), X, Z, (-0.22, 0.22), (-0.22, 0.22), (base + b.h, base + b.h + 1.75), hx(0x8a7a68), hx(0x5e5246))
    k.box((cx, 0, -hz * 0.45), X, Z, (-0.3, 0.3), (-0.3, 0.3), (base + b.h + 1.75, base + b.h + 1.88), TILE_GREY[1], TILE_GREY[1])
    side = -1 if r.f() < 0.5 else 1
    firewood(k, (side * (hx_ + 0.55), 0, 0), Z, r)
    barrel(k, (-side * hx_ * 0.55, 0, hz + 0.75), 0.28, 0.65)
    if r.f() < 0.6:
        lantern(k, (0.9, base + b.h - 0.1, hz + 0.45), r)
    if r.f() < 0.7:  # drying line with cloth
        x0 = side * hx_ * 0.2
        for s in (0.0, 1.6):
            k.box((x0 + side * s, 0, hz + 1.3), X, Z, (-0.04, 0.04), (-0.04, 0.04), (0, 1.5), WOOD_D, WOOD_D)
        k.box((x0 + side * 0.8, 1.45, hz + 1.3), X, Z, (-0.82, 0.82), (-0.02, 0.02), (0, 0.03), DARK, DARK)
        cloth = r.pick([hx(0x4a6fa5), hx(0xd8c8a0), hx(0xa03a30)])
        k.box((x0 + side * 0.8, 1.45, hz + 1.3), X, Z, (-0.4, 0.3), (-0.02, 0.02), (-0.7, 0), cloth, mix(cloth, DARK, 0.3))
    return k.mesh("house")


def pagoda(floors=5) -> Mesh:
    k, r = Kit(), Rng(1234 + floors)
    palt = platform(k, (0, 0, 0), 4.0, 4.0, 0.9)
    stairs(k, (0, 0, 4.1), Z, 2.4, palt)
    balustrade(k, (0, palt, 0), 3.95, 3.95, 2.8)
    y = palt
    n = int(np.clip(floors, 3, 9))
    for a in range(n):
        f = 1 - 0.085 * a
        side = 2.5 * f
        h = 3.0 if a == 0 else 2.0
        body(k, (0, y, 0), Body(side, side, h, door=a == 0, bay=1.7 if a == 0 else 1.4))
        last = a == n - 1
        t = (Roof(side, side, 1.1 * f + 0.2, 2.4, lift=0.6, ornate=True) if last
             else Roof(side, side, 1.25 * f, 0.7, lift=0.5))
        top = roof(k, (0, y + h, 0), t, r)
        e = side + t.eave + 0.1
        for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1)):  # corner bells
            p = V([sx * e, y + h + t.lift - 0.05, sz * e])
            k.box(p, X, Z, (-0.015, 0.015), (-0.015, 0.015), (-0.25, 0), DARK, DARK)
            k.blob(p - Y * 0.35, (0.1, 0.13, 0.1), [GOLD_D, GOLD, hx(0xf6d888)], r)
        if last:
            p = Y * top
            k.tube([p - Y * 0.5, p + Y * 2.2], 0.08, 0.05, 6, GOLD_D)
            for i in range(5):
                k.blob(p + Y * (0.1 + i * 0.35), (0.34 - i * 0.04, 0.07, 0.34 - i * 0.04), [GOLD_D, GOLD, hx(0xf6d888)], r)
            k.blob(p + Y * 2.35, (0.22, 0.22, 0.22), [hx(0xb04030), hx(0xe0503c), hx(0xff9a7a)], r)
        y += h + 0.45
    for s in (-1, 1):
        lion(k, (s * 1.9, 0, 4.9), r)
    return k.mesh("pagoda")
