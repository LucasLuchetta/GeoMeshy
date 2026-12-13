"""Objective mesh metrics. Every number comes from the mesh, nothing is estimated."""

import numpy as np
from PIL import Image, ImageDraw
from scipy.spatial import cKDTree


def sample_surface(v, f, n, seed=0):
    rng = np.random.default_rng(seed)
    tri = np.asarray(v, float)[np.asarray(f)]
    area = np.linalg.norm(np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]), axis=1)
    idx = rng.choice(len(f), n, p=area / area.sum())
    r1, r2 = rng.random(n), rng.random(n)
    s = np.sqrt(r1)
    return (
        (1 - s)[:, None] * tri[idx, 0]
        + (s * (1 - r2))[:, None] * tri[idx, 1]
        + (s * r2)[:, None] * tri[idx, 2]
    )


def surface_distance(va, fa, vb, fb, n=100000, seed=0):
    """Symmetric Chamfer, Hausdorff and 95th percentile (same units as the meshes)."""
    pa, pb = sample_surface(va, fa, n, seed), sample_surface(vb, fb, n, seed + 1)
    d_ab = cKDTree(pb).query(pa)[0]
    d_ba = cKDTree(pa).query(pb)[0]
    return {
        "chamfer": float((d_ab.mean() + d_ba.mean()) / 2),
        "hausdorff": float(max(d_ab.max(), d_ba.max())),
        "p95": float(np.percentile(np.concatenate([d_ab, d_ba]), 95)),
        "a_to_b_mean": float(d_ab.mean()),
        "b_to_a_mean": float(d_ba.mean()),
    }


def silhouette(v, f, axis_up, axis_right, size=(512, 768), pad=0.02, bounds=None):
    """Orthographic silhouette mask (painter fill, no shading). Returns (mask, bounds)."""
    v = np.asarray(v, float)
    p = np.stack([v[:, axis_right], v[:, axis_up]], 1)
    if bounds is None:
        lo, hi = p.min(0), p.max(0)
        bounds = (lo, hi)
    lo, hi = bounds
    scale = min(size[0] * (1 - 2 * pad) / (hi[0] - lo[0]), size[1] * (1 - 2 * pad) / (hi[1] - lo[1]))
    c = (lo + hi) / 2
    px = (p - c) * scale
    x = px[:, 0] + size[0] / 2
    y = size[1] / 2 - px[:, 1]
    im = Image.new("L", size, 0)
    d = ImageDraw.Draw(im)
    for t in np.asarray(f):
        d.polygon([(x[t[0]], y[t[0]]), (x[t[1]], y[t[1]]), (x[t[2]], y[t[2]])], fill=255)
    return np.asarray(im) > 127, bounds


def iou(a, b):
    a, b = a.astype(bool), b.astype(bool)
    u = (a | b).sum()
    return float((a & b).sum() / u) if u else 1.0
