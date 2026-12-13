"""Read our packed GLB back, evaluate animation keys and rasterize orthographic views."""

import argparse
import io
import json
from pathlib import Path
import struct

import numpy as np
from PIL import Image
from scipy.spatial.transform import Rotation

from .rig import Rig


def read(path):
    raw = path.read_bytes()
    magic, version, length, n, tag = struct.unpack_from("<4sIII4s", raw)
    if (magic, version, length, tag) != (b"glTF", 2, len(raw), b"JSON"):
        raise ValueError("Invalid GLB")
    doc = json.loads(raw[20 : 20 + n])

    def data(index):
        view = doc["bufferViews"][index]
        start = n + 28 + view.get("byteOffset", 0)
        return raw[start : start + view["byteLength"]]

    def acc(index):
        a = doc["accessors"][index]
        dtype = {5126: "<f4", 5125: "<u4", 5123: "<u2", 5121: "u1"}[a["componentType"]]
        return np.frombuffer(data(a["bufferView"]), dtype).reshape(a["count"], -1)

    prim = doc["meshes"][0]["primitives"][0]
    attrs = {k: acc(i) for k, i in prim["attributes"].items()}
    img = Image.open(io.BytesIO(data(doc["images"][0]["bufferView"]))).convert("RGB")
    return doc, attrs, acc(prim["indices"]).reshape(-1, 3), np.asarray(img), acc


def frames(doc, attrs, acc):
    skin = doc["skins"][0]
    ids = skin["joints"]
    nodes = doc["nodes"]
    names = tuple(nodes[i]["name"] for i in ids)
    parent = {c: i for i in ids for c in nodes[i].get("children", [])}
    parents = np.array([ids.index(parent[i]) if i in parent else -1 for i in ids])
    rig = Rig(names, parents, -acc(skin["inverseBindMatrices"])[:, 12:15].astype(float))
    for i, node in enumerate(ids):
        rel = rig.joints[i] - (0 if parents[i] < 0 else rig.joints[parents[i]])
        np.testing.assert_allclose(rel, nodes[node]["translation"], atol=1e-6)
    clip = doc["animations"][0]
    tracks = {}
    for c in clip["channels"]:
        sampler = clip["samplers"][c["sampler"]]
        np.testing.assert_allclose(acc(sampler["input"]).ravel(), np.arange(81) / 24, atol=1e-6)
        tracks[nodes[c["target"]["node"]]["name"]] = Rotation.from_quat(acc(sampler["output"])).as_matrix()
    for i in range(81):
        yield rig.deform(
            attrs["POSITION"],
            attrs["JOINTS_0"],
            attrs["WEIGHTS_0"],
            {name: track[i] for name, track in tracks.items()},
        )


def render(v, f, uv, image, yaw=0, head=False, width=420, height=500):
    a = np.radians(yaw)
    rot = np.array([[np.cos(a), 0, -np.sin(a)], [0, 1, 0], [np.sin(a), 0, np.cos(a)]])
    points = (v - [0, 1.53 if head else 0.88, 0.06 if head else 0]) @ rot.T
    points[:, :2] = points[:, :2] * [1, -1] * height / (0.59 if head else 2.08) + [width / 2, height / 2]
    out = np.full((height, width, 3), [47, 50, 55], dtype=np.uint8)
    depth = np.full((height, width), -np.inf)
    for part in np.array_split(f, len(f) // 256 + 1):
        tri = points[part]
        lo = np.maximum(0, np.floor(tri[:, :, :2].min(1)).astype(int))
        hi = np.minimum([width, height], np.ceil(tri[:, :, :2].max(1)).astype(int))
        w, h = np.maximum(hi - lo, 0).T
        total = w * h
        ix = np.repeat(np.arange(len(part)), total)
        if not len(ix):
            continue
        k = np.arange(len(ix)) - (np.cumsum(total) - total)[ix]
        x, y = lo[ix].T
        x = x + k % w[ix]
        y = y + k // w[ix]
        p, q, r = tri[ix].transpose(1, 0, 2)
        ax, ay, _ = (p - r).T
        bx, by, _ = (q - r).T
        det = ax * by - ay * bx
        det[abs(det) < 1e-10] = np.nan
        u = ((x + 0.5 - r[:, 0]) * by - (y + 0.5 - r[:, 1]) * bx) / det
        t = (ax * (y + 0.5 - r[:, 1]) - ay * (x + 0.5 - r[:, 0])) / det
        bary = np.column_stack([u, t, 1 - u - t])
        z = (bary * tri[ix, :, 2]).sum(1)
        ok = (bary.min(1) >= 0) & (z > depth[y, x])
        keep = np.flatnonzero(ok)
        keep = keep[z[keep].argsort()]
        px = np.einsum("ij,ijk->ik", bary[keep], uv[part[ix[keep]]])
        col, row = (
            np.clip(px * [image.shape[1], image.shape[0]], 0, np.array(image.shape[1::-1]) - 1).astype(int).T
        )
        out[y[keep], x[keep]] = image[row, col]
        depth[y[keep], x[keep]] = z[keep]
    return Image.fromarray(out)


def sheet(path):
    doc, a, f, img, acc = read(path)
    views = Image.new("RGB", (1680, 500))
    pose = next(p for i, p in enumerate(frames(doc, a, acc)) if i == 20)
    for i, (v, angle, head) in enumerate(
        [(a["POSITION"], 0, False), (pose, 32, False), (a["POSITION"], 160, False), (a["POSITION"], 28, True)]
    ):
        views.paste(render(v, f, a["TEXCOORD_0"], img, angle, head), (420 * i, 0))
    views.save(path.with_suffix(".png"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("glb", type=Path)
    sheet(parser.parse_args().glb)
