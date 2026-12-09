"""Partition a single-primitive GLB by externally supplied per-face labels.

Preserves original attribute accessors, material, textures, and node transform.
Does not infer anatomy or cap cut surfaces. No source asset is bundled.
"""
import argparse
import copy
import json
import struct
from pathlib import Path

import numpy as np


def partition(source, labels, destination):
    raw = Path(source).read_bytes()
    if len(raw) < 28 or struct.unpack_from("<4sII", raw) != (b"glTF", 2, len(raw)):
        raise ValueError("expected GLB 2.0")
    size, kind = struct.unpack_from("<II", raw, 12)
    if kind != 0x4e4f534a:
        raise ValueError("missing JSON chunk")
    doc = json.loads(raw[20:20+size])
    offset = 20+size
    length, kind = struct.unpack_from("<II", raw, offset)
    if kind != 0x004e4942 or offset+8+length != len(raw):
        raise ValueError("expected one BIN chunk")
    data = bytearray(raw[offset+8:])
    if len(doc.get("nodes", [])) != 1 or len(doc.get("meshes", [])) != 1 or len(doc.get("buffers", [])) != 1:
        raise ValueError("expected single-node, single-mesh, embedded GLB")
    node = doc["nodes"][0]
    if node.get("mesh") != 0 or node.get("children") or "skin" in node or doc.get("animations"):
        raise ValueError("unsupported hierarchy, skin or animation")
    primitives = doc["meshes"][0]["primitives"]
    if len(primitives) != 1:
        raise ValueError("expected single primitive")
    prim = primitives[0]
    if prim.get("mode", 4) != 4 or "indices" not in prim or prim.get("extensions") or prim.get("targets"):
        raise ValueError("expected uncompressed indexed triangles without morph targets")
    acc = doc["accessors"][prim["indices"]]
    view = doc["bufferViews"][acc["bufferView"]]
    dtype = {5121:"u1", 5123:"<u2", 5125:"<u4"}.get(acc["componentType"])
    if not dtype or acc.get("sparse") or acc["type"] != "SCALAR" or view.get("byteStride") or view["buffer"] != 0:
        raise ValueError("unsupported index accessor")
    start = view.get("byteOffset",0)+acc.get("byteOffset",0)
    if acc["count"] % 3 or start+acc["count"]*np.dtype(dtype).itemsize > view.get("byteOffset",0)+view["byteLength"]:
        raise ValueError("invalid index range")
    faces = np.frombuffer(data, dtype=dtype, count=acc["count"], offset=start).copy().reshape(-1,3)
    labels = np.asarray(labels)
    if labels.shape != (len(faces),) or labels.dtype.kind != "U" or any(not label.strip() for label in labels):
        raise ValueError("expected one nonempty Unicode label per source triangle")
    if not len(faces):
        raise ValueError("empty mesh")
    doc["meshes"], doc["nodes"] = [], []
    for name in sorted(set(labels.tolist())):
        selected = faces[labels == name].astype("<u4")
        data.extend(b"\0"*((-len(data))%4))
        blob = selected.tobytes()
        vi = len(doc["bufferViews"])
        doc["bufferViews"].append({"buffer":0,"byteOffset":len(data),"byteLength":len(blob),"target":34963})
        data.extend(blob)
        ai = len(doc["accessors"])
        doc["accessors"].append({"bufferView":vi,"componentType":5125,"count":selected.size,"type":"SCALAR","min":[int(selected.min())],"max":[int(selected.max())]})
        new_prim = copy.deepcopy(prim)
        new_prim["indices"] = ai
        doc["meshes"].append({"name":name,"primitives":[new_prim]})
        new_node = copy.deepcopy(node)
        new_node.update(name=name,mesh=len(doc["meshes"])-1)
        doc["nodes"].append(new_node)
    doc["scenes"] = [{"nodes":list(range(len(doc["nodes"])))}]
    doc["scene"] = 0
    doc["buffers"][0]["byteLength"] = len(data)
    js = json.dumps(doc,separators=(",",":")).encode()
    js += b" "*((-len(js))%4)
    data.extend(b"\0"*((-len(data))%4))
    destination = Path(destination)
    destination.parent.mkdir(parents=True,exist_ok=True)
    with destination.open("wb") as stream:
        stream.write(struct.pack("<4sII",b"glTF",2,28+len(js)+len(data)))
        stream.write(struct.pack("<II",len(js),0x4e4f534a))
        stream.write(js)
        stream.write(struct.pack("<II",len(data),0x004e4942))
        stream.write(data)
    return {name:int(np.count_nonzero(labels == name)) for name in sorted(set(labels.tolist()))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source",type=Path)
    parser.add_argument("labels",type=Path,help="NPZ containing face_region in source face order")
    parser.add_argument("destination",type=Path)
    args = parser.parse_args()
    with np.load(args.labels,allow_pickle=False) as atlas:
        print(json.dumps(partition(args.source,atlas["face_region"],args.destination),indent=2))


if __name__ == "__main__":
    main()
