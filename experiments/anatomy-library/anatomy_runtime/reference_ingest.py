"""Measure clothed humanoid GLB references without importing their assets.

Coordinates: glTF world space, Y up, frontal axis supplied by caller.
The profile describes the visible outer shell, not inferred anatomy.
"""
import argparse
import hashlib
import json
from pathlib import Path

import numpy as np
import trimesh


def _envelope(points):
    if not len(points):
        return None
    lo, hi = points.min(axis=0), points.max(axis=0)
    return {"min": lo.round(6).tolist(), "max": hi.round(6).tolist(),
            "extent": (hi-lo).round(6).tolist()}


def measure(scene, front="+Z"):
    if front not in ("+Z", "-Z"):
        raise ValueError("front must be +Z or -Z; input must be Y-up")
    meshes = scene.dump()
    if not len(meshes):
        raise ValueError("empty scene")
    mesh = trimesh.util.concatenate(list(meshes))
    v = np.asarray(mesh.vertices, dtype=float)
    if not len(mesh.faces) or not np.isfinite(v).all():
        raise ValueError("expected finite triangulated geometry")
    lo, hi = v.min(axis=0), v.max(axis=0)
    height = float(hi[1]-lo[1])
    if height <= 0:
        raise ValueError("height must be positive")
    origin = np.array([(lo[0]+hi[0])/2, lo[1], (lo[2]+hi[2])/2])
    v = (v-origin)/height
    if front == "-Z":
        v[:, [0, 2]] *= -1
    surface = trimesh.Trimesh(vertices=v, faces=mesh.faces, process=False)
    welded = surface.copy()
    welded.merge_vertices(merge_tex=True, merge_norm=True, digits_vertex=8)
    sections = []
    for y in np.linspace(.025, .975, 39):
        lines = trimesh.intersections.mesh_plane(surface, [0,1,0], [0,y,0])
        points = lines.reshape(-1,3)
        sections.append({"height_ratio": round(float(y), 6),
                         "full": _envelope(points),
                         "negative_x": _envelope(points[points[:,0]<0]),
                         "positive_x": _envelope(points[points[:,0]>0])})
    arm_planes = []
    for fraction in np.linspace(.35,.98,14):
        for side in (-1,1):
            x = float(fraction * side * np.max(np.abs(v[:,0])))
            lines = trimesh.intersections.mesh_plane(surface, [1,0,0], [x,0,0])
            points = lines.reshape(-1,3)
            arm_planes.append({"x_ratio":round(x,6), "full":_envelope(points)})
    return {"schema": "geomeshy.outer-shell-profile.v1",
            "semantic_status": "unannotated_clothed_outer_shell",
            "orientation": {"up":"+Y", "front":"+Z", "source_front":front,
                            "normalization":"floor=0, height=1, X/Z bounding box centered"},
            "source_geometry": {"vertices":len(v), "triangles":len(mesh.faces),
                                "welded_vertices":len(welded.vertices),
                                "watertight_welded":bool(welded.is_watertight),
                                "winding_consistent":bool(welded.is_winding_consistent),
                                "connected_components_welded":int(len(welded.split(only_watertight=False))),
                                "source_height_units":height},
            "normalized_bounds":_envelope(v),
            "horizontal_sections":sections, "lateral_sections":arm_planes,
            "limitations":["outer shell includes clothing, hair and accessories",
                           "sections are bounding envelopes, not closed contour curves",
                           "no anatomical landmarks or topology correspondence inferred",
                           "no rig or hidden body reconstructed",
                           "no self-intersection assessment"]}


def inspect(path, front="+Z"):
    path = Path(path)
    scene = trimesh.load(path, force="scene", process=False)
    result = measure(scene, front)
    result["source_sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("source", type=Path)
    p.add_argument("--front", choices=["+Z","-Z"], default="+Z")
    p.add_argument("--out", type=Path, required=True)
    a = p.parse_args()
    result = inspect(a.source, a.front)
    a.out.parent.mkdir(parents=True, exist_ok=True)
    a.out.write_text(json.dumps(result, indent=2)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
