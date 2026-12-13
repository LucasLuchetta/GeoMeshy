"""CPU atlas baking in glTF UV convention."""

import numpy as np
import xatlas
from scipy import ndimage


def unwrap(v, f):
    vm, idx, uv = xatlas.parametrize(np.asarray(v, np.float32), np.asarray(f, np.uint32))
    return np.asarray(vm, np.int64), np.asarray(idx, np.int64), np.asarray(uv, np.float32)


def rasterize_uv(uv, faces, size):
    """Return arrays (py, px, face_id, bary[n,3]) for every texel center inside a UV triangle."""
    P = uv * size
    out_y, out_x, out_f, out_b = [], [], [], []
    for fi, t in enumerate(faces):
        a, b, c = P[t[0]], P[t[1]], P[t[2]]
        x0, x1 = int(np.floor(min(a[0], b[0], c[0]))), int(np.ceil(max(a[0], b[0], c[0])))
        y0, y1 = int(np.floor(min(a[1], b[1], c[1]))), int(np.ceil(max(a[1], b[1], c[1])))
        x0, y0 = max(x0, 0), max(y0, 0)
        x1, y1 = min(x1, size - 1), min(y1, size - 1)
        if x1 < x0 or y1 < y0:
            continue
        xs, ys = np.meshgrid(np.arange(x0, x1 + 1), np.arange(y0, y1 + 1))
        px, py = xs.ravel() + 0.5, ys.ravel() + 0.5
        d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1])
        if abs(d) < 1e-12:
            continue
        l1 = ((b[1] - c[1]) * (px - c[0]) + (c[0] - b[0]) * (py - c[1])) / d
        l2 = ((c[1] - a[1]) * (px - c[0]) + (a[0] - c[0]) * (py - c[1])) / d
        l3 = 1 - l1 - l2
        m = (l1 >= -1e-6) & (l2 >= -1e-6) & (l3 >= -1e-6)
        if m.any():
            out_y.append(py[m].astype(int) - 0)
            out_x.append(px[m].astype(int) - 0)
            out_f.append(np.full(m.sum(), fi))
            out_b.append(np.stack([l1[m], l2[m], l3[m]], 1))
    return (np.concatenate(out_y), np.concatenate(out_x), np.concatenate(out_f), np.concatenate(out_b))


def tangent_frames(v, f, uv, normals):
    """Per-vertex normal, tangent, handedness for a (post-unwrap) indexed mesh."""
    t = v[f]
    e1, e2 = t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]
    u = uv[f]
    du1, dv1 = u[:, 1, 0] - u[:, 0, 0], u[:, 1, 1] - u[:, 0, 1]
    du2, dv2 = u[:, 2, 0] - u[:, 0, 0], u[:, 2, 1] - u[:, 0, 1]
    r = du1 * dv2 - du2 * dv1
    r = np.where(np.abs(r) < 1e-20, 1e-20, r)
    T = (e1 * dv2[:, None] - e2 * dv1[:, None]) / r[:, None]
    B = (e2 * du1[:, None] - e1 * du2[:, None]) / r[:, None]
    Tn = np.zeros_like(v)
    Bn = np.zeros_like(v)
    for k in range(3):
        np.add.at(Tn, f[:, k], T)
        np.add.at(Bn, f[:, k], B)
    N = normals
    Tn = Tn - N * (N * Tn).sum(1, keepdims=True)
    Tn /= np.maximum(np.linalg.norm(Tn, axis=1, keepdims=True), 1e-12)
    w = np.where((np.cross(N, Tn) * Bn).sum(1) < 0, -1.0, 1.0)
    return N.astype(np.float32), Tn.astype(np.float32), w.astype(np.float32)


def front_visibility(points, front_axis_vec, res=1024, eps=0.01):
    """Orthographic z-buffer along -front: visible[i] True if no point is closer to the camera."""
    d = np.asarray(front_axis_vec, float)
    d /= np.linalg.norm(d)
    helper = np.array([0, 1.0, 0]) if abs(d[1]) < 0.9 else np.array([1.0, 0, 0])
    r = np.cross(helper, d)
    r /= np.linalg.norm(r)
    u = np.cross(d, r)
    P = np.asarray(points, float)
    x, y, z = P @ r, P @ u, P @ d
    x0, y0 = x.min(), y.min()
    s = (res - 1) / max(x.max() - x0, y.max() - y0)
    ix, iy = ((x - x0) * s).astype(int), ((y - y0) * s).astype(int)
    zb = np.full((res, res), -np.inf)
    np.maximum.at(zb, (iy, ix), z)
    zb = ndimage.maximum_filter(zb, size=5)  # close splat holes
    return z >= zb[iy, ix] - eps
