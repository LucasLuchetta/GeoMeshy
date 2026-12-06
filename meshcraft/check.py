"""Geometric checks: numbers the agent reads next to the renders."""
from __future__ import annotations

import numpy as np

from .mesh import Mesh


def report(m: Mesh, expect: dict | None = None) -> dict:
    """Facts about a mesh, plus pass/fail for expected ranges.

    expect: {"height": (1.6, 1.9), "width": (0.4, 0.8), ...} in meters.
    """
    lo, hi = m.bounds()
    dims = hi - lo
    # weld by position to count open edges and loose parts
    key = np.round(m.v, 5)
    _, inv = np.unique(key, axis=0, return_inverse=True)
    f = inv.reshape(-1)[m.f]
    e = np.sort(np.vstack([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]]), 1)
    _, ec = np.unique(e, axis=0, return_counts=True)
    parts = _components(f, inv.max() + 1)
    area = np.linalg.norm(np.cross(m.v[m.f[:, 1]] - m.v[m.f[:, 0]],
                                   m.v[m.f[:, 2]] - m.v[m.f[:, 0]]), axis=1) / 2
    r = {
        "triangles": int(len(m.f)),
        "size_m": {"width": round(float(dims[0]), 3), "height": round(float(dims[1]), 3),
                   "depth": round(float(dims[2]), 3)},
        "ground_y": round(float(lo[1]), 3),
        "open_edges": int((ec == 1).sum()),
        "nonmanifold_edges": int((ec > 2).sum()),
        "parts": int(parts),
        "degenerate_tris": int((area < 1e-10).sum()),
        "colors": int(len(np.unique(np.round(m.c, 3), axis=0))),
        "checks": {},
    }
    for k, (a, b) in (expect or {}).items():
        val = r["size_m"].get(k, r.get(k))
        r["checks"][k] = {"value": val, "range": [a, b], "ok": bool(a <= val <= b)}
    return r


def _components(f, n):
    parent = np.arange(n)

    def find(x):
        while parent[x] != x:
            parent[x] = parent[parent[x]]
            x = parent[x]
        return x
    for a, b, c in f:
        ra, rb, rc = find(a), find(b), find(c)
        parent[rb] = ra
        parent[find(rc)] = ra
    used = np.unique(f)
    return len({find(x) for x in used})


def penetration(outer: Mesh, inner_sdf, tol=0.001) -> dict:
    """Layer check: vertices of an outer layer (clothes) that sit inside an
    inner one (body). Any hit means the body pokes through the cloth."""
    v = outer.v[np.unique(outer.f)]
    d = inner_sdf(v)
    bad = d < -tol
    r = {"vertices": int(len(d)), "inside": int(bad.sum()),
         "worst_mm": round(float(-d.min() * 1000), 1) if bad.any() else 0.0}
    if bad.any():
        lo, hi = v[bad].min(0), v[bad].max(0)
        r["where"] = {"from": np.round(lo, 3).tolist(), "to": np.round(hi, 3).tolist()}
    return r
