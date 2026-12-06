"""Optional PBR materials and rigid pivot animation for GLB exports."""
from __future__ import annotations

import json
import struct
import numpy as np


def unpack_glb(raw):
    magic, version, size = struct.unpack_from("<III", raw)
    if magic != 0x46546C67 or version != 2 or size != len(raw):
        raise ValueError("expected GLB 2.0")
    length, kind = struct.unpack_from("<II", raw, 12)
    if kind != 0x4E4F534A:
        raise ValueError("expected JSON chunk")
    doc = json.loads(raw[20:20 + length])
    offset = 20 + length
    binary_length, kind = struct.unpack_from("<II", raw, offset)
    if kind != 0x004E4942 or offset + 8 + binary_length != len(raw):
        raise ValueError("expected one BIN chunk")
    return doc, bytearray(raw[offset + 8:])


def pack_glb(doc, binary):
    doc["buffers"][0]["byteLength"] = len(binary)
    js = json.dumps(doc, separators=(",", ":"), allow_nan=False).encode()
    js += b" " * (-len(js) % 4)
    binary = bytes(binary) + b"\0" * (-len(binary) % 4)
    body = struct.pack("<II", len(js), 0x4E4F534A) + js
    body += struct.pack("<II", len(binary), 0x004E4942) + binary
    return struct.pack("<III", 0x46546C67, 2, 12 + len(body)) + body


def vector(value, n, label):
    a = np.asarray(value, float)
    if a.shape != (n,) or not np.isfinite(a).all():
        raise ValueError("invalid " + label)
    return a


def factor(value, label):
    value = float(value)
    if not 0 <= value <= 1:
        raise ValueError("invalid " + label)
    return value


def enrich_glb(mesh, materials=None, rig=None):
    doc, binary = unpack_glb(mesh.to_glb())
    nodes = {n["name"]: i for i, n in enumerate(doc["nodes"])}
    if len(nodes) != len(doc["nodes"]):
        raise ValueError("duplicate GLB node names")
    for name, spec in (materials or {}).items():
        if name not in nodes:
            raise ValueError("unknown material part: " + name)
        pbr = {"metallicFactor": factor(spec.get("metallic", 0), "metallic"),
               "roughnessFactor": factor(spec.get("roughness", 0.85), "roughness")}
        color = vector(spec.get("base_color", [1, 1, 1, 1]), 4, "base color")
        emission = vector(spec.get("emissive", [0, 0, 0]), 3, "emissive")
        if not ((0 <= color) & (color <= 1)).all() or not ((0 <= emission) & (emission <= 1)).all():
            raise ValueError("material factors must lie in [0,1]")
        pbr["baseColorFactor"] = color.tolist()
        material = {"name": name, "pbrMetallicRoughness": pbr,
                    "emissiveFactor": emission.tolist()}
        idx = len(doc["materials"])
        doc["materials"].append(material)
        for primitive in doc["meshes"][doc["nodes"][nodes[name]]["mesh"]]["primitives"]:
            primitive["material"] = idx

    if not rig:
        return pack_glb(doc, binary)

    joints = rig.get("joints", {})
    if set(joints) - set(nodes):
        raise ValueError("unknown rig component")
    pivots, parents = {}, {}
    for name in nodes:
        spec = joints.get(name, {})
        pivots[name] = vector(spec.get("pivot", [0, 0, 0]), 3, "pivot")
        parents[name] = spec.get("parent")
        if parents[name] is not None and parents[name] not in nodes:
            raise ValueError("unknown rig parent")
    for name in nodes:
        seen, cur = set(), name
        while cur is not None:
            if cur in seen:
                raise ValueError("cyclic rig")
            seen.add(cur)
            cur = parents[cur]

    wrappers = {}
    for name, i in nodes.items():
        pivot = pivots[name]
        parent = parents[name]
        origin = pivots[parent] if parent is not None else np.zeros(3)
        doc["nodes"][i]["translation"] = (-pivot).tolist()
        wrappers[name] = len(doc["nodes"])
        doc["nodes"].append({"name": name + "_pivot", "translation": (pivot - origin).tolist(),
                             "children": [i]})
    roots = []
    for name, i in wrappers.items():
        parent = parents[name]
        if parent is None:
            roots.append(i)
        else:
            doc["nodes"][wrappers[parent]]["children"].append(i)
    doc["scenes"][0]["nodes"] = roots

    def accessor(values, kind):
        arr = np.asarray(values, dtype="<f4")
        off = len(binary)
        binary.extend(arr.tobytes())
        idx = len(doc["bufferViews"])
        doc["bufferViews"].append({"buffer": 0, "byteOffset": off, "byteLength": arr.nbytes})
        a = {"bufferView": idx, "componentType": 5126, "count": len(arr), "type": kind}
        if kind == "SCALAR":
            a.update(min=[float(arr.min())], max=[float(arr.max())])
        doc["accessors"].append(a)
        return len(doc["accessors"]) - 1

    animations = []
    for clip in rig.get("animations", []):
        samplers, channels = [], []
        seen = set()
        for track in clip["tracks"]:
            part = track["part"]
            if part not in wrappers or part in seen:
                raise ValueError("unknown or repeated animation part")
            seen.add(part)
            axis = vector(track["axis"], 3, "rotation axis")
            norm = np.linalg.norm(axis)
            if norm == 0:
                raise ValueError("zero rotation axis")
            axis /= norm
            keys = np.asarray(track["keys"], dtype=float)
            if keys.ndim != 2 or keys.shape[1] != 2 or not len(keys) or not np.isfinite(keys).all():
                raise ValueError("invalid rotation keys")
            times = keys[:, 0].astype("<f4")
            if not np.isfinite(times).all() or times[0] < 0 or np.any(np.diff(times) <= 0):
                raise ValueError("key times must increase")
            rad = np.radians(keys[:, 1]) / 2
            quat = np.column_stack([np.sin(rad)[:, None] * axis, np.cos(rad)])
            samplers.append({"input": accessor(times, "SCALAR"),
                             "output": accessor(quat, "VEC4"), "interpolation": "LINEAR"})
            channels.append({"sampler": len(samplers) - 1,
                             "target": {"node": wrappers[part], "path": "rotation"}})
        if channels:
            animations.append({"name": clip["name"], "samplers": samplers, "channels": channels})
    if animations:
        doc["animations"] = animations
    return pack_glb(doc, binary)
