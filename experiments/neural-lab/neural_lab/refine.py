"""Adaptive QEM and scale-independent, editable feature controls (Y up, +Z front)."""

import numpy as np
import trimesh
from scipy.spatial import cKDTree

from . import optimize


def ramp(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def deform(v, controls):
    """Compact Wendland interpolation. Landmarks are fractions of character height."""
    if not controls:
        return v.copy()
    anchors = np.asarray([row["source"] for row in controls], float)
    targets = np.asarray([row["target"] for row in controls], float)
    radii = np.asarray([row["radius"] for row in controls], float)
    if (
        anchors.shape != (len(controls), 3)
        or targets.shape != anchors.shape
        or not np.isfinite([anchors, targets]).all()
        or not np.isfinite(radii).all()
        or (radii <= 0).any()
        or len(controls) > 128
    ):
        raise ValueError("Invalid facial landmarks")

    def basis(p):
        d = np.linalg.norm(p[:, None] - anchors, axis=2) / radii
        return np.maximum(1 - d, 0) ** 4 * (1 + 4 * d)

    coef = np.linalg.solve(basis(anchors), targets - anchors)
    return np.vstack([p + basis(p) @ coef for p in np.array_split(v, len(v) // 8192 + 1)])


def sculpt(v, profile):
    p = deform(v, profile.get("landmarks", []))
    if "cheek" in profile:
        rx, cy, ry, cz = profile["cheek"]
        x, y, z = p.T
        # Compress depth outliers without changing the silhouette.
        target = np.maximum(cz - 0.014 * (x / rx) ** 2, 0.01)
        weight = (1 - ramp(abs(x), rx * 0.55, rx)) * (1 - ramp(abs(y - cy), ry * 0.48, ry))
        z += 0.65 * weight * (np.where(z < target, np.maximum(z, 0) / target, 1.0) * (target - z))
    if "tip" in profile:
        tip = profile["tip"]
        x, y, z = p.T
        cx, cy, cz = tip["center"]
        rx, ry = tip["width"], tip["height"]
        r = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2
        target = cz + tip["depth"] * np.exp(-0.79 * r) - 0.008 * ((x - cx) / rx) ** 2
        w = ramp(z, cz - 0.015, cz + 0.006) * (1 - ramp(r, 1.0, 2.9))
        z += 0.82 * w * (target - z)
    return p


def check_mesh(v, f, limit):
    mesh = trimesh.Trimesh(v, f, process=False)
    if (
        not np.isfinite(v).all()
        or len(f) > limit
        or not mesh.is_volume
        or mesh.body_count != 1
        or mesh.area_faces.min() <= 1e-12
    ):
        raise ValueError("Expected one closed oriented nondegenerate mesh within budget")
    return {
        "triangles": len(f),
        "vertices": len(v),
        "volume": float(mesh.volume),
        "min_area": float(mesh.area_faces.min()),
        "watertight": mesh.is_watertight,
    }


def refine(source, budget, profile):
    v, f = np.asarray(source.vertices), np.asarray(source.faces)
    height = np.ptp(v[:, 1])
    origin = np.array([0, v[:, 1].min(), 0])
    unit = (v - origin) / height
    # Increase the cost of collapsing small changes above the neck. Undo
    # the metric change before projecting along the local normal.
    neck = profile["neck"]
    warped = unit.copy()
    warped[:, 1] += 2 * np.maximum(0, unit[:, 1] - neck)
    for agg in (4, 7, 3, 5, 6):
        low, faces, _ = optimize.decimate(warped, f, budget, agg=agg)
        candidate = trimesh.Trimesh(low, faces, process=False)
        if candidate.is_volume and candidate.euler_number == source.euler_number and len(faces) <= budget:
            break
    else:
        raise ValueError("No topology-preserving reduction within budget")
    low[:, 1] -= 2 / 3 * np.maximum(0, low[:, 1] - neck)
    low = optimize.smooth_masked(low, faces, np.ones(len(low)), iters=5, mu=-0.24)
    normal = trimesh.Trimesh(low, faces, process=False).vertex_normals
    distance, idx = cKDTree(unit).query(low)
    offset = ((unit[idx] - low) * normal).sum(1)
    low += normal * np.clip(offset, -0.002, 0.002)[:, None] * 0.48
    low = sculpt(low, profile)
    head = ramp(low[:, 1], neck - 0.04, neck + 0.03)
    low = optimize.smooth_masked(low, faces, 0.45 + 0.55 * head, iters=5, mu=-0.29)
    dense = sculpt(unit, profile)
    out = (low * height + origin).astype(np.float32)
    stats = check_mesh(out, faces, budget)
    stats.update(
        p95_snap_m=float(np.percentile(distance, 95) * height),
        head_triangles=int((low[faces, 1].mean(1) > neck).sum()),
    )
    return out, faces, dense * height + origin, stats
