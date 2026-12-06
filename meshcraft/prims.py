"""Parametric primitives: hard-surface building blocks.

Every function returns a closed Mesh centered as documented, Y up.
"""
from __future__ import annotations

import numpy as np

from .mesh import Mesh


def box(w=1.0, h=1.0, d=1.0, color=(0.8, 0.8, 0.8)) -> Mesh:
    """Axis-aligned box centered at the origin."""
    x, y, z = w / 2, h / 2, d / 2
    v = [(-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z),
         (-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z)]
    f = [(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7), (0, 1, 5), (0, 5, 4),
         (3, 7, 6), (3, 6, 2), (0, 4, 7), (0, 7, 3), (1, 2, 6), (1, 6, 5)]
    return Mesh(v, f, color).outward()


def lathe(profile, segments=32, color=(0.8, 0.8, 0.8), cap=True) -> Mesh:
    """Revolve a profile [(radius, y), ...] (bottom to top) around the Y axis.

    Radius 0 at the ends closes the shape; otherwise `cap` adds flat caps.
    """
    prof = np.asarray(profile, float)
    n, s = len(prof), segments
    ang = np.linspace(0, 2 * np.pi, s, endpoint=False)
    r, y = prof[:, 0][:, None], prof[:, 1][:, None]
    v = np.stack([r * np.sin(ang), np.repeat(y, s, 1), r * np.cos(ang)], -1).reshape(-1, 3)
    f = []
    for i in range(n - 1):
        for j in range(s):
            a, b = i * s + j, i * s + (j + 1) % s
            c, d = a + s, b + s
            f += [(a, b, d), (a, d, c)]
    v = list(v)
    if cap:
        if prof[0, 0] > 1e-9:
            v.append((0, prof[0, 1], 0))
            ci = len(v) - 1
            f += [(ci, (j + 1) % s, j) for j in range(s)]
        if prof[-1, 0] > 1e-9:
            v.append((0, prof[-1, 1], 0))
            ci, base = len(v) - 1, (n - 1) * s
            f += [(ci, base + j, base + (j + 1) % s) for j in range(s)]
    return Mesh(v, f, color).outward()


def cylinder(r=0.5, h=1.0, segments=24, color=(0.8, 0.8, 0.8)) -> Mesh:
    """Cylinder standing on y=0."""
    return lathe([(r, 0), (r, h)], segments, color)


def cone(r=0.5, h=1.0, segments=24, color=(0.8, 0.8, 0.8)) -> Mesh:
    return lathe([(r, 0), (0, h)], segments, color)


def sphere(r=0.5, segments=24, rings=16, color=(0.8, 0.8, 0.8)) -> Mesh:
    t = np.linspace(np.pi, 0, rings + 1)
    return lathe([(r * np.sin(a), r * np.cos(a)) for a in t], segments, color)


def torus(R=0.5, r=0.1, segments=32, sides=12, color=(0.8, 0.8, 0.8)) -> Mesh:
    """Torus lying in the XZ plane."""
    u = np.linspace(0, 2 * np.pi, segments, endpoint=False)
    w = np.linspace(0, 2 * np.pi, sides, endpoint=False)
    U, W = np.meshgrid(u, w, indexing="ij")
    rr = R + r * np.cos(W)
    v = np.stack([rr * np.sin(U), r * np.sin(W), rr * np.cos(U)], -1).reshape(-1, 3)
    f = []
    for i in range(segments):
        for j in range(sides):
            a = i * sides + j
            b = ((i + 1) % segments) * sides + j
            c = ((i + 1) % segments) * sides + (j + 1) % sides
            d = i * sides + (j + 1) % sides
            f += [(a, c, b), (a, d, c)]
    return Mesh(v, f, color).outward()


def tube(path, radius, sides=12, color=(0.8, 0.8, 0.8)) -> Mesh:
    """Sweep a circle along a polyline. `radius` is a float or one value per point."""
    p = np.asarray(path, float)
    rad = np.broadcast_to(np.asarray(radius, float), (len(p),))
    t = np.gradient(p, axis=0)
    t /= np.linalg.norm(t, axis=1, keepdims=True)
    ref = np.array([0, 1, 0]) if abs(t[0, 1]) < 0.9 else np.array([1, 0, 0])
    rows, n1 = [], None
    for i in range(len(p)):
        # parallel transport frame (no twisting)
        n1 = np.cross(ref, t[i]) if n1 is None else n1 - t[i] * (n1 @ t[i])
        n1 /= np.linalg.norm(n1)
        n2 = np.cross(t[i], n1)
        a = np.linspace(0, 2 * np.pi, sides, endpoint=False)[:, None]
        rows.append(p[i] + rad[i] * (np.cos(a) * n1 + np.sin(a) * n2))
    v = np.vstack(rows)
    f = []
    for i in range(len(p) - 1):
        for j in range(sides):
            a, b = i * sides + j, i * sides + (j + 1) % sides
            f += [(a, b + sides, b), (a, a + sides, b + sides)]
    v = list(v) + [p[0], p[-1]]
    c0, c1 = len(v) - 2, len(v) - 1
    last = (len(p) - 1) * sides
    f += [(c0, j, (j + 1) % sides) for j in range(sides)]
    f += [(c1, last + (j + 1) % sides, last + j) for j in range(sides)]
    return Mesh(v, f, color).outward()
