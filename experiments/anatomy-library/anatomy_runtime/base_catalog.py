"""Select installed anatomy references by stable ID, not by source file path."""
import argparse
import hashlib
import io
import json
import os
import struct
from pathlib import Path

import numpy as np
import trimesh

CATALOG = {
    "anatomia_02": {
        "sha256": "3a98adb76e0c0672aae2cc8d33e5a8bf6208947507e1731e6a4e20ca0d37cbf4",
        "source_sha256": "510ec0b29f7647ab92cc7072f6fedb860eb4620b6216ca8df032e834ecb906aa",
        "triangles": 50000,
        "height_m": 1.75,
        "license": "unverified",
        "distribution": "local_only",
        "uv": "original",
    },
    "ghibli_01": {
        "sha256": "8ee1e31e1785570e088f44404628d2eb36836c989514c95b1315925b0c76ffc1",
        "source_sha256": "aeef90e945502f26af4950a7bf07d3edf032c97a709090b278b923cbfc6f8f8b",
        "triangles": 49774,
        "height_m": 1.2,
        "license": "unverified",
        "distribution": "local_only",
        "uv": "original",
        "kind": "clothed_character_reference",
        "style": "stylized_chibi_fantasy",
        "source_front": "+Z",
        "independent_garments": False,
        "rigged": False,
    },
    "knight_01": {
        "sha256": "87ce8955ac11f77ed6b235516df15960ca2572a792083f1750cbb32e771f899c",
        "source_sha256": "9f111d9572011361d500bd3dec13887d10a18999b7499778ed72af65b9cc6ec1",
        "triangles": 23102,
        "exported_vertices": 17821,
        "height_m": 1.8,
        "yaw_degrees": -45,
        "license": "unverified",
        "distribution": "local_only",
        "uv": "original",
        "kind": "clothed_character_reference",
        "style": "stylized_medieval_fantasy",
        "source_front": "+Z_approximate",
        "independent_garments": False,
        "rigged": False,
    },
    "knight_02": {
        "sha256": "bc1424a355e026b82932935c108ef62fa03f4a106ebb66d3f97fd8b6d5d7f395",
        "source_sha256": "9f111d9572011361d500bd3dec13887d10a18999b7499778ed72af65b9cc6ec1",
        "triangles": 26898,
        "exported_vertices": 20687,
        "height_m": 1.8,
        "yaw_degrees": 45,
        "license": "unverified",
        "distribution": "local_only",
        "uv": "original",
        "kind": "clothed_character_reference",
        "style": "stylized_medieval_fantasy",
        "source_front": "+Z_approximate",
        "independent_garments": False,
        "rigged": False,
    },
}


def asset_root(root=None):
    return Path(root or os.environ.get("GEOMESHY_ANATOMY_DIR") or
                Path(__file__).resolve().parents[1] / "outputs" / "anatomy-assets")


def entry(base):
    if base not in CATALOG:
        raise ValueError(f"unknown local anatomy: {base}")
    return CATALOG[base]


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def install(base, source, root=None):
    meta = entry(base)
    raw = Path(source).read_bytes()
    if digest(raw) != meta["sha256"]:
        raise ValueError("expected the exact normalized anatomy GLB from the local asset pack")
    target = asset_root(root) / base / "anatomy.glb"
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.exists():
        if digest(target.read_bytes()) != meta["sha256"]:
            raise ValueError("installed asset differs; remove it explicitly before reinstalling")
    else:
        target.write_bytes(raw)
    return target


def installed_bytes(base, root=None, triangle_budget=20000):
    meta = entry(base)
    if type(triangle_budget) is not int or triangle_budget < meta["triangles"]:
        raise ValueError(f"{base} requires {meta['triangles']} triangles; budget={triangle_budget}")
    path = asset_root(root) / base / "anatomy.glb"
    if not path.is_file():
        raise FileNotFoundError(f"{base} is not installed; run the catalog install command once")
    raw = path.read_bytes()
    if digest(raw) != meta["sha256"]:
        raise ValueError("installed anatomy hash mismatch")
    return raw


def variant_bytes(raw, width=1., height=1., depth=1.):
    factors = np.asarray([width, height, depth], dtype=float)
    if not np.isfinite(factors).all() or np.any((factors < .7) | (factors > 1.3)):
        raise ValueError("scale factors must be finite and between 0.7 and 1.3")
    if np.array_equal(factors, np.ones(3)):
        return raw
    if struct.unpack_from("<4sII", raw) != (b"glTF", 2, len(raw)):
        raise ValueError("invalid GLB header")
    n, kind = struct.unpack_from("<II", raw, 12)
    if kind != 0x4e4f534a:
        raise ValueError("missing JSON chunk")
    doc = json.loads(raw[20:20+n])
    node = doc["nodes"][0]
    matrix = np.asarray(node["matrix"], dtype=float).reshape(4,4).T
    node["matrix"] = (np.diag([*factors,1.]) @ matrix).T.ravel().tolist()
    js = json.dumps(doc,separators=(",",":")).encode()
    js += b" " * ((-len(js)) % 4)
    remainder = raw[20+n:]
    return struct.pack("<4sIIII", b"glTF", 2, 20+len(js)+len(remainder), len(js), 0x4e4f534a) + js + remainder


def build_scene(base, root=None, triangle_budget=20000, width=1., height=1., depth=1.):
    raw = variant_bytes(installed_bytes(base, root, triangle_budget), width, height, depth)
    loaded = trimesh.load(io.BytesIO(raw), file_type="glb", force="scene", process=False)
    if len(loaded.graph.nodes_geometry) != 1:
        raise ValueError("unexpected mesh count")
    matrix, name = loaded.graph[loaded.graph.nodes_geometry[0]]
    mesh = loaded.geometry[name].copy()
    mesh.apply_transform(matrix)
    if len(mesh.faces) != entry(base)["triangles"] or mesh.visual.kind != "texture":
        raise ValueError("unexpected topology or UVs")
    uv = np.asarray(mesh.visual.uv)
    if uv.shape != (len(mesh.vertices),2) or not np.isfinite(uv).all() or np.any((uv<0)|(uv>1)):
        raise ValueError("invalid UV coordinates")
    scene = trimesh.Scene()
    scene.add_geometry(mesh, node_name="body", geom_name="body")
    scene.metadata["geomeshy_local_base"] = base
    return scene, {"base":base,"triangles":len(mesh.faces),"triangle_budget":triangle_budget,
                   "base_sha256":entry(base)["sha256"],"variant_sha256":digest(raw),
                   "scale":{"width":width,"height":height,"depth":depth},
                   "source_license":entry(base)["license"],"rigged":False,
                   "anatomical_morphs":False,"self_intersection_checked":False}


def export_base(base, destination, root=None, triangle_budget=20000, width=1., height=1., depth=1.):
    raw = variant_bytes(installed_bytes(base, root, triangle_budget), width, height, depth)
    destination = Path(destination)
    if destination.suffix.lower() != ".glb":
        raise ValueError("destination must end in .glb")
    if destination.resolve() == (asset_root(root)/base/"anatomy.glb").resolve():
        raise ValueError("cannot overwrite the immutable catalog asset")
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_bytes(raw)
    return destination


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--asset-dir", type=Path)
    sub = p.add_subparsers(dest="command", required=True)
    sub.add_parser("list")
    i = sub.add_parser("install")
    i.add_argument("base", choices=CATALOG)
    i.add_argument("source", type=Path)
    b = sub.add_parser("build")
    b.add_argument("base", choices=CATALOG)
    b.add_argument("--out", type=Path, required=True)
    b.add_argument("--triangle-budget", type=int, default=20000)
    for key in ("width","height","depth"):
        b.add_argument("--"+key, type=float, default=1.)
    a = p.parse_args()
    if a.command == "list":
        print(json.dumps({key:{**meta,"installed":(asset_root(a.asset_dir)/key/"anatomy.glb").is_file()} for key,meta in CATALOG.items()},indent=2))
    elif a.command == "install":
        print(install(a.base,a.source,a.asset_dir))
    else:
        print(export_base(a.base,a.out,a.asset_dir,a.triangle_budget,a.width,a.height,a.depth))


if __name__ == "__main__":
    main()
