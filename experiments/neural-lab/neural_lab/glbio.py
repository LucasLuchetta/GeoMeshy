"""Minimal glTF 2.0 binary writer: meshes, vertex colors, PBR textures, skins, animations.

Indexed writer for xatlas output, retaining shared vertices within each chart.
Everything written here can be re-read with trimesh / three.js GLTFLoader.
"""

import io
import json
import struct

import numpy as np
from PIL import Image


class GLB:
    def __init__(self, generator="geomeshy-neural-lab"):
        self.doc = {
            "asset": {"version": "2.0", "generator": generator},
            "scene": 0,
            "scenes": [{"nodes": []}],
            "nodes": [],
            "meshes": [],
            "accessors": [],
            "bufferViews": [],
            "buffers": [{"byteLength": 0}],
            "materials": [],
            "images": [],
            "textures": [],
            "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 33071, "wrapT": 33071}],
        }
        self.bin = bytearray()

    # -- low level -------------------------------------------------------
    def _view(self, data: bytes, target=None):
        self.bin.extend(b"\x00" * ((-len(self.bin)) % 4))
        v = {"buffer": 0, "byteOffset": len(self.bin), "byteLength": len(data)}
        if target:
            v["target"] = target
        self.bin.extend(data)
        self.doc["bufferViews"].append(v)
        return len(self.doc["bufferViews"]) - 1

    def accessor(self, arr, comp, kind, target=None, minmax=False, normalized=False):
        a = np.ascontiguousarray(arr)
        d = {
            "bufferView": self._view(a.tobytes(), target),
            "componentType": comp,
            "count": len(a),
            "type": kind,
        }
        if normalized:
            d["normalized"] = True
        if minmax:
            d["min"] = a.reshape(len(a), -1).min(0).astype(float).tolist()
            d["max"] = a.reshape(len(a), -1).max(0).astype(float).tolist()
        self.doc["accessors"].append(d)
        return len(self.doc["accessors"]) - 1

    def image(self, img: Image.Image, srgb_name="img"):
        b = io.BytesIO()
        img.save(b, "PNG")
        self.doc["images"].append(
            {"bufferView": self._view(b.getvalue()), "mimeType": "image/png", "name": srgb_name}
        )
        self.doc["textures"].append({"sampler": 0, "source": len(self.doc["images"]) - 1})
        return len(self.doc["textures"]) - 1

    # -- high level ------------------------------------------------------
    def material(
        self,
        name="mat",
        base_tex=None,
        normal_tex=None,
        orm_tex=None,
        rough=0.9,
        metal=0.0,
        vertex_colors=False,
    ):
        pbr = {"metallicFactor": metal, "roughnessFactor": rough}
        if base_tex is not None:
            pbr["baseColorTexture"] = {"index": base_tex}
        m = {"name": name, "pbrMetallicRoughness": pbr, "doubleSided": False}
        if normal_tex is not None:
            m["normalTexture"] = {"index": normal_tex}
        if orm_tex is not None:
            m["occlusionTexture"] = {"index": orm_tex}
        self.doc["materials"].append(m)
        return len(self.doc["materials"]) - 1

    def mesh(
        self,
        name,
        v,
        f,
        normals=None,
        colors=None,
        uv=None,
        tangents=None,
        material=None,
        joints=None,
        weights=None,
    ):
        v = np.asarray(v, "<f4")
        f = np.asarray(f, "<u4")
        at = {"POSITION": self.accessor(v, 5126, "VEC3", 34962, minmax=True)}
        if normals is not None:
            at["NORMAL"] = self.accessor(np.asarray(normals, "<f4"), 5126, "VEC3", 34962)
        if colors is not None:
            c = np.asarray(colors, dtype=np.float64)[:, :3]
            if c.max() > 1.0:
                c = c / 255.0
            c = np.clip(c, 0, 1)
            # glTF COLOR_0 is LINEAR; our colors are sRGB. Float32 keeps dark-tone precision.
            lin = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
            c = np.concatenate([lin, np.ones((len(c), 1))], 1).astype("<f4")
            at["COLOR_0"] = self.accessor(c, 5126, "VEC4", 34962)
        if uv is not None:
            at["TEXCOORD_0"] = self.accessor(np.asarray(uv, "<f4"), 5126, "VEC2", 34962)
        if tangents is not None:
            at["TANGENT"] = self.accessor(np.asarray(tangents, "<f4"), 5126, "VEC4", 34962)
        if joints is not None:
            at["JOINTS_0"] = self.accessor(np.asarray(joints, "<u2"), 5123, "VEC4", 34962)
            at["WEIGHTS_0"] = self.accessor(np.asarray(weights, "<f4"), 5126, "VEC4", 34962)
        prim = {"attributes": at, "indices": self.accessor(f.reshape(-1), 5125, "SCALAR", 34963), "mode": 4}
        if material is not None:
            prim["material"] = material
        self.doc["meshes"].append({"name": name, "primitives": [prim]})
        self.doc["nodes"].append({"name": name, "mesh": len(self.doc["meshes"]) - 1})
        n = len(self.doc["nodes"]) - 1
        self.doc["scenes"][0]["nodes"].append(n)
        return n

    def skeleton(self, names, parents, joints_world, mesh_node, ibm_bind=None):
        """Add joint nodes (local translations from world joints) and a skin bound to mesh_node."""
        base = len(self.doc["nodes"])
        for i, p in enumerate(parents):
            t = joints_world[i] if p < 0 else joints_world[i] - joints_world[p]
            node = {"name": names[i], "translation": [float(x) for x in t]}
            ch = [base + int(c) for c in np.flatnonzero(np.asarray(parents) == i)]
            if ch:
                node["children"] = ch
            self.doc["nodes"].append(node)
        root = base + int(np.flatnonzero(np.asarray(parents) < 0)[0])
        self.doc["scenes"][0]["nodes"].append(root)
        ibm = np.repeat(np.eye(4, dtype="<f4")[None], len(names), 0)
        ibm[:, 3, :3] = -np.asarray(joints_world, "<f4")  # column-major translation(-joint)
        skin = {
            "name": "skin",
            "joints": list(range(base, base + len(names))),
            "skeleton": root,
            "inverseBindMatrices": self.accessor(ibm, 5126, "MAT4"),
        }
        self.doc.setdefault("skins", []).append(skin)
        for mn in [mesh_node] if isinstance(mesh_node, int) else mesh_node:
            self.doc["nodes"][mn]["skin"] = len(self.doc["skins"]) - 1
        return base

    def animation(self, name, joint_base, tracks, fps=30):
        """tracks: {joint_index: (times[n], quats_xyzw[n,4])} rotation channels; optional
        key ('t', joint_index) -> (times, translations)."""
        samplers, channels = [], []
        for key, (t, val) in tracks.items():
            path, j = ("rotation", key) if not isinstance(key, tuple) else ("translation", key[1])
            tin = self.accessor(np.asarray(t, "<f4"), 5126, "SCALAR", minmax=True)
            out = self.accessor(np.asarray(val, "<f4"), 5126, "VEC4" if path == "rotation" else "VEC3")
            samplers.append({"input": tin, "output": out, "interpolation": "LINEAR"})
            channels.append({"sampler": len(samplers) - 1, "target": {"node": joint_base + j, "path": path}})
        self.doc.setdefault("animations", []).append(
            {"name": name, "samplers": samplers, "channels": channels}
        )

    def tobytes(self):
        d = {k: v for k, v in self.doc.items() if v != [] or k in ("scenes", "nodes")}
        for k in ("images", "textures", "materials"):
            if not d.get(k):
                d.pop(k, None)
        if not d.get("images"):
            d.pop("samplers", None)
        self.bin.extend(b"\x00" * ((-len(self.bin)) % 4))
        d["buffers"] = [{"byteLength": len(self.bin)}]
        js = json.dumps(d, separators=(",", ":")).encode()
        js += b" " * ((-len(js)) % 4)
        return (
            struct.pack("<4sII", b"glTF", 2, 28 + len(js) + len(self.bin))
            + struct.pack("<I4s", len(js), b"JSON")
            + js
            + struct.pack("<I4s", len(self.bin), b"BIN\x00")
            + bytes(self.bin)
        )

    def save(self, path):
        data = self.tobytes()
        with open(path, "wb") as fh:
            fh.write(data)
        return len(data)


def vertex_normals(v, f):
    v = np.asarray(v, float)
    t = v[f]
    fn = np.cross(t[:, 1] - t[:, 0], t[:, 2] - t[:, 0])
    n = np.zeros_like(v)
    for k in range(3):
        np.add.at(n, f[:, k], fn)
    return (n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)).astype(np.float32)
