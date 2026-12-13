"""Project only visible foreground. Preserve neural colour on occluded surfaces."""

import numpy as np
from PIL import Image
from scipy import ndimage
from scipy.spatial import cKDTree

from . import glbio, imageprep, texture
from .refine import ramp


def reference(image, v):
    if image.mode != "RGBA" or image.getextrema()[3][0] == 255:
        image = imageprep.remove_flat_background(image, fill_holes=False)
    rgba = np.asarray(image, np.float32) / 255
    mask = rgba[:, :, 3] > 0.5
    y, x = np.nonzero(mask)
    if not len(x):
        raise ValueError("Empty foreground")
    height = np.ptp(y)
    alpha = ramp(ndimage.distance_transform_edt(mask), 1.0, max(3.0, height * 0.013))
    center = (int(x.min()) + int(x.max())) * 0.5
    return rgba[:, :, :3], alpha, center, y.min(), height / np.ptp(v[:, 1]), v[:, 1].max()


def project(ref, points, normals, visible):
    rgb, mask, cx, top, scale, high = ref
    coords = [top + (high - points[:, 1]) * scale, cx + points[:, 0] * scale]

    def sample(a):
        return ndimage.map_coordinates(a, coords, order=1, mode="constant")

    weight = sample(mask) * ramp(normals[:, 2], 0.005, 0.365) * visible
    return np.column_stack([sample(c) for c in rgb.transpose(2, 0, 1)]), weight, sample(mask)


def unit(a):
    return a / np.maximum(np.linalg.norm(a, axis=1, keepdims=True), 1e-10)


def bake(v, f, dense, source, image, size, guard, profile):
    guard.check()
    vm, idx, uv = texture.unwrap(v, f)
    n = glbio.vertex_normals(v, f)
    N, T, W = texture.tangent_frames(v[vm], idx, uv, n[vm])
    rgb = np.asarray(source.visual.vertex_colors[:, :3], np.float32) / 255
    hn = glbio.vertex_normals(dense, source.faces)
    tree = cKDTree(dense)
    ref = reference(image, v)
    visible = texture.front_visibility(v, [0, 0, 1], res=512, eps=0.042)
    guard.check()
    py, px, fid, bary = texture.rasterize_uv(uv, idx, size)
    guard.check()
    pixels = np.zeros((size, size, 7), np.uint8)
    covered = np.zeros((size, size), bool)
    covered[py, px] = True
    height = np.ptp(v[:, 1])
    for start in range(0, len(fid), 65536):
        guard.check()
        sl = slice(start, start + 65536)
        tri = idx[fid[sl]]
        ids = vm[tri]

        def interp(data, corners=ids, coeff=bary[sl]):
            return np.einsum("ij,ijk->ik", coeff, data[corners])

        pos = interp(v)
        normal = unit(interp(n))
        seen = interp(visible[:, None])[:, 0]
        photo, weight, alpha = project(ref, pos, normal, seen)
        if "face_window" in profile:
            radius, bottom, top, depth = profile["face_window"]
            x, y, z = pos.T / height
            front = (1 - ramp(abs(x), radius * 0.77, radius)) * ramp(y, bottom, bottom + 0.01)
            front *= (1 - ramp(y, top - 0.012, top)) * ramp(z, depth, depth + 0.013)
            weight = np.maximum(weight, front * alpha)
        dist, near = tree.query(pos, k=4)
        w = 1 / np.maximum(dist, 1e-5)
        w /= w.sum(1, keepdims=True)
        field = np.einsum("ij,ijk->ik", w, rgb[near])
        colors = field + (photo - field) * weight[:, None]
        detail = unit(np.einsum("ij,ijk->ik", w, hn[near]))
        tangent = interp(T, tri)
        tangent = unit(tangent - normal * (normal * tangent).sum(1, keepdims=True))
        bitangent = np.cross(normal, tangent) * W[tri[:, 0], None]
        # Limit dense voxel noise, particularly on skin.
        detail = unit(0.72 * normal + 0.28 * detail)
        ts = np.column_stack([(detail * axis).sum(1) for axis in (tangent, bitangent, normal)])
        data = np.column_stack([colors, 0.5 + 0.5 * ts, weight])
        pixels[py[sl], px[sl]] = np.round(255 * np.clip(data, 0, 1)).astype(np.uint8)
    del py, px, fid, bary
    iy, ix = ndimage.distance_transform_edt(~covered, return_distances=False, return_indices=True)
    pixels[~covered] = pixels[iy[~covered], ix[~covered]]
    stats = {
        "size": size,
        "coverage": float(covered.mean()),
        "photo_fraction": float((pixels[:, :, 6][covered] > 127).mean()),
    }
    return dict(
        vm=vm,
        faces=idx,
        uv=uv,
        normals=N,
        tangents=np.column_stack([T, W]),
        albedo=Image.fromarray(pixels[:, :, :3]),
        normal=Image.fromarray(pixels[:, :, 3:6]),
        confidence=Image.fromarray(pixels[:, :, 6]),
        stats=stats,
    )
