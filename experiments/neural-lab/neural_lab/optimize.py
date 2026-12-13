"""Geometry optimization: budgeted decimation with color transfer, masked smoothing, regions."""

import numpy as np
from scipy import sparse
from scipy.spatial import cKDTree

import fast_simplification

from . import surface


def decimate(v, f, target_tris, colors=None, agg=7):
    """Quadric edge-collapse to ~target_tris. Colors follow by nearest source vertex."""
    v = np.asarray(v, np.float32)
    f = np.asarray(f, np.int32)
    if target_tris >= len(f):
        return v, f.astype(np.int64), colors
    red = 1.0 - target_tris / len(f)
    v2, f2 = fast_simplification.simplify(v, f, target_reduction=red, agg=agg)
    f2 = surface.make_manifold(v2, f2.astype(np.int64))
    v2, f2 = surface.clean(v2, f2, keep_largest=False, min_fraction=0.02, tol=1e-7)
    c2 = None
    if colors is not None:
        c2 = np.asarray(colors)[cKDTree(v).query(v2)[1]]
    return v2, f2, c2


def adjacency(n, f):
    e = np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]])
    a = sparse.coo_matrix((np.ones(len(e)), (e[:, 0], e[:, 1])), shape=(n, n)).tocsr()
    a = ((a + a.T) > 0).astype(np.float32)
    return a


def smooth_masked(v, f, weight, iters=10, lam=0.5, mu=-0.53):
    """Taubin smoothing where `weight` in [0,1] per vertex scales the step (0 = frozen)."""
    A = adjacency(len(v), f)
    deg = np.maximum(np.asarray(A.sum(1)).ravel(), 1)
    w = np.asarray(weight, np.float32)[:, None]
    x = np.asarray(v, np.float32).copy()
    for _ in range(iters):
        for k in (lam, mu):
            x += k * w * ((A @ x) / deg[:, None] - x)
    return x


def regions(v, height=None):
    """Anatomical regions from geometry fractions (GeoMeshy frame, feet on y=0, arms along X)."""
    v = np.asarray(v, float)
    H = height or (v[:, 1].max() - v[:, 1].min())
    y = (v[:, 1] - v[:, 1].min()) / H
    ax = np.abs(v[:, 0]) / H
    r = np.full(len(v), "body", dtype=object)
    r[(ax <= 0.2) & (y < 0.47) & (y >= 0.07)] = "leg"
    r[(ax > 0.13) & (y > 0.40) & (y < 0.86)] = "arm"  # |x|/H beyond the shoulder (0.115)
    r[(ax > 0.27) & (y > 0.40) & (y < 0.70)] = "hand"  # beyond the wrist (~0.25-0.28 H)
    r[y > 0.865] = "head"
    r[y < 0.07] = "foot"
    return r


def symmetry_plane(v, f, search=0.03, steps=25, n=60000):
    """Best mirror plane x = c (normal fixed to X for a front-facing pose) by minimizing
    the Chamfer between the mesh and its reflection. Returns (c, error_at_c, error_at_0)."""
    from .metrics import sample_surface

    pts = sample_surface(v, f, n)
    tree = cKDTree(pts)
    best = None
    for c in np.linspace(-search, search, steps):
        m = pts.copy()
        m[:, 0] = 2 * c - m[:, 0]
        e = tree.query(m)[0].mean()
        if best is None or e < best[1]:
            best = (float(c), float(e))
    m = pts.copy()
    m[:, 0] = -m[:, 0]
    return best[0], best[1], float(tree.query(m)[0].mean())


def symmetrize(v, f, c, blend=0.5, iters=2, protect=None, n_dense=300000):
    """Pull every vertex toward the nearest point of the reflected surface.

    Approximate: corrects left/right irregularities, also erases genuine asymmetry
    (hair bun, one-sided details) - callers decide via `protect` (weights in [0,1])."""
    from .metrics import sample_surface

    x = np.asarray(v, np.float32).copy()
    w = np.full(len(x), blend, np.float32) if protect is None else blend * np.asarray(protect, np.float32)
    for _ in range(iters):
        pts = sample_surface(x, f, n_dense)
        mir = pts.copy()
        mir[:, 0] = 2 * c - mir[:, 0]
        q = mir[cKDTree(mir).query(x)[1]]
        x = x + w[:, None] * (q - x)
    return x
