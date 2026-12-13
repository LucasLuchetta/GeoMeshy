"""Coordinate frames. TripoSR native: Z up, +X toward the viewer(front), Y lateral.
GeoMeshy: Y up, +Z front, +X = Y x Z, meters, feet on y=0, centered on x/z.
(x_n, y_n, z_n) -> (X, Y, Z) = (y_n, z_n, x_n): a proper rotation (det +1), so winding is kept.
"""

import numpy as np

NATIVE_TO_GEO = np.array([[0, 1, 0], [0, 0, 1], [1, 0, 0]], float)


def to_geo(v, height=1.75, ref_bounds=None):
    """Apply the axis permutation, then scale/center. Pass ref_bounds (min,max of the
    *permuted* reference) so every variant of one subject shares the same transform."""
    p = np.asarray(v, float) @ NATIVE_TO_GEO.T
    lo, hi = (p.min(0), p.max(0)) if ref_bounds is None else ref_bounds
    s = height / (hi[1] - lo[1])
    c = np.array([(lo[0] + hi[0]) / 2, lo[1], (lo[2] + hi[2]) / 2])
    return ((p - c) * s).astype(np.float32), {"scale": float(s), "origin": c.tolist(), "height_m": height}


def permuted_bounds(v):
    p = np.asarray(v, float) @ NATIVE_TO_GEO.T
    return p.min(0), p.max(0)


def from_geo(p, info):
    """Inverse of to_geo for points (so the neural field can be queried in GeoMeshy frame)."""
    c = np.asarray(info["origin"], float)
    return ((np.asarray(p, float) / info["scale"]) + c) @ NATIVE_TO_GEO
