"""Convert the raw SF3D surface to a budgeted, textured GLB."""

import argparse
import json
from pathlib import Path

import numpy as np
import trimesh
import xatlas
from PIL import Image
from scipy.ndimage import distance_transform_edt
from scipy.spatial import cKDTree

SIZE = 512


def rasterize(uv, faces, size):
    """Yield covered texels and barycentric coordinates for each triangle."""
    for i, tri in enumerate(uv[faces] * size):
        x0, y0 = np.maximum(np.floor(tri.min(0)).astype(int), 0)
        x1, y1 = np.minimum(np.ceil(tri.max(0)).astype(int), size)
        y, x = np.mgrid[y0:y1, x0:x1]
        a, b, c = tri
        matrix = np.stack([a - c, b - c])
        if abs(np.linalg.det(matrix)) < 1e-9:
            continue
        ab = (np.stack([x, y], -1) + 0.5 - c) @ np.linalg.inv(matrix)
        weights = np.dstack([ab, 1 - ab.sum(-1)])
        inside = (weights >= -1e-7).all(-1)
        if inside.any():
            yield i, y[inside], x[inside], weights[inside]


def project(points, lo, span, size):
    uv = (points[:, :2] - lo[:2]) / span[:2]
    x, y = np.rint(uv * (size - 1)).astype(int).clip(0, size - 1).T
    return size - 1 - y, x


def texture(raw, mesh, image):
    mapping, faces, uv = xatlas.parametrize(
        np.asarray(mesh.vertices, np.float32), np.asarray(mesh.faces, np.uint32)
    )
    vertices = mesh.vertices[mapping]
    normals = mesh.vertex_normals[mapping]
    atlas = np.zeros((SIZE, SIZE, 3), dtype=np.uint8)
    empty = np.ones((SIZE, SIZE), bool)
    tree = cKDTree(raw.vertices)
    colors = raw.visual.vertex_colors[:, :3]
    image = image.crop(image.getchannel("A").getbbox()).resize((SIZE, SIZE))
    photo = np.asarray(image)
    # The input only provides color for visible front-facing surfaces.
    lo = mesh.bounds[0]
    depth = np.full((SIZE, SIZE), -np.inf)
    projected = (mesh.vertices[:, :2] - lo[:2]) / mesh.extents[:2]
    projected[:, 1] = 1 - projected[:, 1]
    for i, y, x, w in rasterize(projected, mesh.faces, SIZE):
        depth[y, x] = np.maximum(depth[y, x], w @ mesh.vertices[mesh.faces[i], 2])
    for i, y, x, w in rasterize(uv, faces, SIZE):
        tri = faces[i]
        p = w @ vertices[tri]
        d, ids = tree.query(p, k=4)
        weights = 1 / (d + 1e-5)
        inferred = (colors[ids] * weights[:, :, None]).sum(1) / weights.sum(1)[:, None]
        py, px = project(p, lo, mesh.extents, SIZE)
        visible = p[:, 2] >= depth[py, px] - 0.01
        sample = photo[py, px]
        alpha = (
            np.clip((w @ normals[tri, 2] - 0.08) * 2.5, 0, 1)
            * visible
            * sample[:, 3]
            / 255
        )
        atlas[y, x] = np.rint(
            inferred + (sample[:, :3] - inferred) * alpha[:, None]
        ).clip(0, 255)
        empty[y, x] = False
    if empty.all():
        raise ValueError("No UV texels covered")
    nearest = distance_transform_edt(empty, return_distances=False, return_indices=True)
    base = Image.fromarray(atlas[tuple(nearest)])
    material = trimesh.visual.material.PBRMaterial(
        baseColorTexture=base, metallicFactor=0.0, roughnessFactor=0.94
    )
    uv[:, 1] = 1 - uv[:, 1]
    visual = trimesh.visual.TextureVisuals(uv=uv, material=material)
    return trimesh.Trimesh(
        vertices, faces, vertex_normals=normals, visual=visual, process=False
    )


def review(mesh):
    """Orthographic CPU previews of the reloaded GLB."""
    tex = np.asarray(mesh.visual.material.baseColorTexture)
    views = []
    for angle in (0, 45, 90, 180):
        rot = trimesh.transformations.rotation_matrix(np.radians(angle), [0, 1, 0])[
            :3, :3
        ]
        p = (mesh.vertices - mesh.bounds.mean(0)) @ rot
        scale = 0.92 / np.ptp(p[:, :2], axis=0).max()
        depth = np.full((SIZE, SIZE), -np.inf)
        canvas = np.full((SIZE, SIZE, 3), [206, 211, 216], np.uint8)
        shade = 0.82 + 0.27 * (mesh.vertex_normals @ rot @ [-0.4, 0.65, 0.6])
        for i, y, x, w in rasterize(p[:, :2] * [scale, -scale] + 0.5, mesh.faces, SIZE):
            tri = mesh.faces[i]
            z = w @ p[tri, 2]
            front = z > depth[y, x]
            u, v = ((w @ mesh.visual.uv[tri]) * SIZE).astype(int).clip(0, SIZE - 1).T
            color = tex[SIZE - 1 - v, u, :3] * (w @ shade[tri])[:, None]
            depth[y[front], x[front]] = z[front]
            canvas[y[front], x[front]] = color[front].clip(0, 255)
        views.append(canvas)
    return Image.fromarray(np.hstack(views))


def export(folder, budget, height):
    if budget < 4 or not np.isfinite(height) or height <= 0:
        raise ValueError(
            "Expected a positive height and a budget of at least four triangles"
        )
    raw = trimesh.load(folder / "raw.ply", process=False)
    parts = raw.split(only_watertight=False)
    hi = max(parts, key=lambda part: part.area)
    hi.vertices = hi.vertices[:, [1, 2, 0]]
    hi.vertices -= hi.bounds.mean(0)
    hi.apply_scale(height / hi.extents[1])
    hi.vertices[:, 1] += height / 2
    mesh = hi.copy()
    if len(mesh.faces) > budget:
        mesh = mesh.simplify_quadric_decimation(face_count=budget)
        trimesh.smoothing.filter_taubin(mesh, lamb=0.42, nu=0.44, iterations=2)
        mesh.apply_scale(height / mesh.extents[1])
        mesh.vertices[:, 1] -= mesh.bounds[0, 1]
    with Image.open(folder / "input.png") as image:
        asset = texture(hi, mesh, image)
    blob = asset.export(file_type="glb")
    from io import BytesIO

    loaded = trimesh.load(BytesIO(blob), file_type="glb", force="mesh", process=False)
    if not 0 < len(loaded.faces) <= budget or not np.isfinite(loaded.vertices).all():
        raise ValueError("Invalid GLB or triangle budget exceeded")
    report = dict(
        raw_triangles=len(raw.faces),
        discarded_components=len(parts) - 1,
        triangle_budget=budget,
        triangles=len(loaded.faces),
        vertices=len(loaded.vertices),
        height_m=float(loaded.extents[1]),
        closed_before_uv_split=bool(mesh.is_volume),
    )
    target = folder / f"budget-{budget}"
    target.mkdir(exist_ok=False)
    review(loaded).save(target / "review.png")
    (target / "model.glb").write_bytes(blob)
    (target / "report.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf8"
    )
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--triangles", type=int, default=1900)
    parser.add_argument("--height", type=float, default=1.75)
    args = parser.parse_args()
    print(export(args.folder, args.triangles, args.height))
