"""Surface extraction from a TripoSR density field. Pure numpy/skimage except narrowband.

All functions return (vertices, faces) in the model's native frame: cube [-radius, radius]^3.
"""

import numpy as np
import trimesh
from scipy import ndimage
from skimage.measure import marching_cubes


def _orient_outward(v, f):
    """Make triangle winding point outward (positive signed volume)."""
    tri = v[f]
    vol = np.einsum("ij,ij->i", tri[:, 0], np.cross(tri[:, 1], tri[:, 2])).sum() / 6
    return f if vol >= 0 else f[:, ::-1].copy()


def mc_uniform(density, radius, threshold=25.0):
    """Classic marching cubes on a full grid (what upstream TripoSR does)."""
    res = density.shape[0]
    pad = np.pad(density, 1, constant_values=0.0)  # close surfaces touching the bounds
    v, f, _, _ = marching_cubes(pad, level=threshold)
    v = (v - 1) / (res - 1) * 2 * radius - radius
    return v.astype(np.float32), _orient_outward(v, f.astype(np.int64))


def weld(v, f, tol=1e-5):
    """Merge vertices closer than `tol` (cluster by KD-tree); drops collapsed faces."""
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components
    from scipy.spatial import cKDTree

    pairs = cKDTree(v).query_pairs(tol, output_type="ndarray")
    n = len(v)
    g = coo_matrix((np.ones(len(pairs)), (pairs[:, 0], pairs[:, 1])), shape=(n, n))
    _, lab = connected_components(g, directed=False)
    first = np.full(lab.max() + 1, -1, np.int64)
    first[lab[::-1]] = np.arange(n)[::-1]  # lowest original index represents each cluster
    rep = first[lab]
    f2 = rep[f]
    keep = (f2[:, 0] != f2[:, 1]) & (f2[:, 1] != f2[:, 2]) & (f2[:, 0] != f2[:, 2])
    return v, f2[keep]


def clean(v, f, keep_largest=True, min_fraction=0.0, tol=1e-5):
    """Weld near-duplicate vertices, drop degenerate faces, keep significant components."""
    v, f = weld(np.asarray(v), np.asarray(f), tol)
    m = trimesh.Trimesh(v, f, process=False)
    m.update_faces(m.nondegenerate_faces())
    m.remove_unreferenced_vertices()
    comps = m.split(only_watertight=False)
    if len(comps) > 1:
        sizes = np.array([len(c.faces) for c in comps])
        if keep_largest:
            keep = [comps[int(sizes.argmax())]]
        else:
            keep = [c for c, s in zip(comps, sizes) if s >= min_fraction * sizes.sum()]
        m = trimesh.util.concatenate(keep)
    return np.asarray(m.vertices, np.float32), np.asarray(m.faces, np.int64)


def make_manifold(v, f, max_iter=8):
    """Drop the smallest face on every edge shared by >2 faces until none remain.

    Leaves a tiny hole instead of a non-manifold fin; callers re-check boundary edges."""
    v = np.asarray(v, float)
    f = np.asarray(f, np.int64)
    for _ in range(max_iter):
        e = np.sort(f[:, [0, 1, 1, 2, 2, 0]].reshape(-1, 2), axis=1)
        key = e[:, 0] * (len(v) + 1) + e[:, 1]
        uk, inv, cnt = np.unique(key, return_inverse=True, return_counts=True)
        bad = np.flatnonzero(cnt > 2)
        if not len(bad):
            break
        tri = v[f]
        area = np.linalg.norm(np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]), axis=1)
        face_of = np.repeat(np.arange(len(f)), 3)
        drop = set()
        for b in bad:
            fs = face_of[(inv == b)]
            drop.add(int(fs[np.argmin(area[fs])]))
        keep = np.ones(len(f), bool)
        keep[list(drop)] = False
        f = f[keep]
    return f


def active_blocks(coarse, thr, lo_frac=0.15, dilate=1, deep_frac=4.0):
    """Cells of a coarse grid that may contain the surface.

    Active when the 8 corners straddle the threshold, or when the strongest corner has at
    least `lo_frac * thr` density: density is exp-activated, so a feature thinner than a
    coarse cell shows up as a weak-but-nonzero corner value long before it crosses thr.
    Cells whose corners are ALL >= deep_frac * thr are interior (no surface inside unless a
    void smaller than a coarse cell exists) and are skipped; the dilation re-adds the
    neighbours of the shell. Set deep_frac=inf to disable.
    """
    n = coarse.shape[0] - 1
    corners = np.stack(
        [coarse[i : n + i, j : n + j, k : n + k] for i in (0, 1) for j in (0, 1) for k in (0, 1)]
    )
    straddle = (corners.min(0) < thr) & (corners.max(0) >= thr)
    weak = corners.max(0) >= lo_frac * thr
    deep = corners.min(0) >= deep_frac * thr
    act = (straddle | weak) & ~deep
    return ndimage.binary_dilation(act, iterations=dilate) if dilate else act


def mc_narrowband(
    query_fn,
    coarse_density,
    radius,
    factor,
    threshold=25.0,
    guard=None,
    roi=None,
    roi_factor=None,
    lo_frac=0.15,
    dilate=1,
    deep_frac=4.0,
):
    """Adaptive marching cubes: refine only blocks near the surface.

    coarse_density: (N+1)^3 grid. Each active coarse cell is subdivided `factor`^3 (or
    `roi_factor` if its centre lies inside roi=(lo,hi) in model coordinates) and queried
    with `query_fn(points)->density`. Blocks are meshed independently and welded.
    Returns (v, f, stats). Cracks may appear where blocks of different factors meet.
    """
    N = coarse_density.shape[0] - 1
    h = 2 * radius / N
    act = active_blocks(coarse_density, threshold, lo_frac, dilate, deep_frac)
    idx = np.argwhere(act)
    verts, faces, off, queried = [], [], 0, 0
    for b, (i, j, k) in enumerate(idx):
        lo = np.array([i, j, k]) * h - radius
        fct = factor
        if roi is not None and roi_factor:
            c = lo + h / 2
            if np.all(c >= roi[0]) and np.all(c <= roi[1]):
                fct = roi_factor
        ax = [np.linspace(lo[d], lo[d] + h, fct + 1, dtype=np.float32) for d in range(3)]
        g = np.stack(np.meshgrid(*ax, indexing="ij"), -1).reshape(-1, 3)
        d = query_fn(g).reshape(fct + 1, fct + 1, fct + 1)
        queried += len(g)
        if d.min() >= threshold or d.max() < threshold:
            continue
        try:
            v, f, _, _ = marching_cubes(d, level=threshold, spacing=(h / fct,) * 3)
        except (ValueError, RuntimeError):
            continue
        verts.append(v + lo)
        faces.append(f + off)
        off += len(v)
        if guard and b % 64 == 0:
            guard.check()
    if not verts:
        return np.zeros((0, 3), np.float32), np.zeros((0, 3), np.int64), {"queried_points": queried}
    v, f = np.concatenate(verts), np.concatenate(faces)
    v, f = clean(v, f, keep_largest=False, min_fraction=0.0)
    f = _orient_outward(v, f)
    return (
        v,
        f,
        {
            "queried_points": int(queried),
            "active_blocks": int(len(idx)),
            "total_blocks": int(N**3),
            "factor": factor,
        },
    )
