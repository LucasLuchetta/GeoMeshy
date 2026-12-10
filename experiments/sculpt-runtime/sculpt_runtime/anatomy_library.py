"""Experimental reference-backed anatomy atlas and deterministic morph runtime.

Presets retain source connectivity; they are not independent anatomical scans.
All coordinates are in meters, Y up. The reference stays in its rest pose.
"""
import argparse
import hashlib
import json
from pathlib import Path

import numpy as np
import trimesh

ROOT = Path(__file__).resolve().parents[1] / "reference"
PARAMETERS = {
    "head": (0.75, 2.2), "shoulders": (0.75, 1.5),
    "chest": (0.75, 1.5), "waist": (0.7, 1.4),
    "hips": (0.75, 1.3), "legs": (0.5, 1.3),
    "arm_span": (0.6, 1.3), "depth": (0.8, 1.3),
}


def load_library():
    atlas = json.loads((ROOT / "anatomy_library_v1.json").read_text())
    ref = atlas["reference"]
    if ref["file"] != "quaternius_template.json":
        raise ValueError("unrecognized reference")
    raw = (ROOT / ref["file"]).read_bytes()
    source = json.loads(raw)
    if source["source_git_blob"] != ref["source_git_blob"] or source["license"] != "CC0-1.0":
        raise ValueError("atlas/reference provenance mismatch")
    return atlas, source, hashlib.sha256(raw).hexdigest()


def parameters(preset, overrides=None):
    atlas, _, _ = load_library()
    if preset not in atlas["presets"]:
        raise ValueError(f"unknown preset: {preset}")
    values = dict(atlas["presets"][preset])
    values.update(overrides or {})
    if set(values) != set(PARAMETERS):
        raise ValueError("unknown or missing morph parameter")
    for key, (lo, hi) in PARAMETERS.items():
        v = values[key]
        if isinstance(v, bool) or not isinstance(v, (float, int)) or not np.isfinite(v) or not lo <= v <= hi:
            raise ValueError(f"{key} must be in [{lo}, {hi}]")
    return values


def morph(vertices, p):
    """Continuous, bilateral deformation shared by all mesh primitives."""
    src = np.asarray(vertices, dtype=float)
    if src.ndim != 2 or src.shape[1] != 3 or not np.isfinite(src).all():
        raise ValueError("expected finite Nx3 vertices")
    x, y, z = src.T
    floor = -0.00951
    hip = 0.95
    neck = 1.60
    # Preserve the ground plane, translate the upper body with leg length,
    # scale the head relative to the neck rather than the world origin.
    shift = (hip-floor)*(p["legs"]-1)
    ty = np.where(y < hip, floor+(y-floor)*p["legs"], y+shift)
    ty += np.maximum(y-neck, 0)*(p["head"]-1)
    anchors = [floor, .55, .85, 1.03, 1.12, 1.28, 1.43, 1.53, 1.60, 1.65, 1.82]
    widths = [1, 1, p["hips"], p["hips"], p["waist"], p["chest"],
              p["shoulders"], p["shoulders"], 1, p["head"], p["head"]]
    width = np.interp(y, anchors, widths)
    ax = np.abs(x)
    # Arms are horizontally extended in this reference. Anchor the span
    # adjustment at the shoulders, without scaling the entire torso.
    arm_weight = np.clip((y-1.22)/.08, 0, 1)*np.clip((1.59-y)/.05, 0, 1)
    delta = np.maximum(ax-.20, 0)*(p["arm_span"]-width)*arm_weight
    tx = np.sign(x)*(ax*width+delta)
    depth = np.interp(y, [floor, 1.25, 1.53, 1.60, 1.65, 1.82],
                      [p["depth"], p["depth"], p["depth"], 1, p["head"], p["head"]])
    return np.column_stack((tx, ty, z*depth))


def degenerates(vertices, faces):
    t = vertices[faces]
    return int(np.count_nonzero(np.linalg.norm(np.cross(t[:, 1]-t[:, 0], t[:, 2]-t[:, 0]), axis=1) <= 1e-12))


def build(preset="neutral", overrides=None, triangle_budget=20000):
    atlas, source, digest = load_library()
    p = parameters(preset, overrides)
    if isinstance(triangle_budget, bool) or not isinstance(triangle_budget, int) or triangle_budget <= 0:
        raise ValueError("triangle_budget must be a positive integer")
    total = sum(len(part["faces"])//3 for part in source["parts"])
    if total > triangle_budget:
        raise ValueError(f"reference requires {total} triangles; budget={triangle_budget}")
    scene = trimesh.Scene()
    audits = []
    for part in source["parts"]:
        original = np.asarray(part["vertices"], dtype=float)*source["source_quantization_m"]
        faces = np.asarray(part["faces"], dtype=np.int64).reshape(-1, 3)
        if np.any(faces < 0) or np.any(faces >= len(original)):
            raise ValueError("invalid source indices")
        result = morph(original, p)
        before, after = degenerates(original, faces), degenerates(result, faces)
        if not np.isfinite(result).all() or after > before:
            raise ValueError(f"invalid deformation: {part['name']}")
        mesh = trimesh.Trimesh(vertices=result, faces=faces, process=False)
        mesh.visual = trimesh.visual.ColorVisuals(mesh, vertex_colors=[222, 216, 202, 255])
        scene.add_geometry(mesh, node_name=part["name"], geom_name=part["name"])
        welded = mesh.copy()
        welded.merge_vertices()
        audits.append({"name": part["name"], "vertices": len(result),
                       "triangles": len(faces), "degenerate_before": before,
                       "degenerate_after": after,
                       "watertight_raw": bool(mesh.is_watertight),
                       "watertight_welded": bool(welded.is_watertight),
                       "winding_consistent": bool(welded.is_winding_consistent)})
    return scene, {"preset": preset, "parameters": p, "triangles": total,
                   "triangle_budget": triangle_budget, "reference": atlas["reference"],
                   "reference_sha256": digest, "parts": audits,
                   "topology_preserved": True, "rig_preserved": False,
                   "self_intersection_checked": False, "artistic_approval": False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--preset", default="neutral")
    parser.add_argument("--overrides", default="{}", help="JSON object of numeric morph factors")
    parser.add_argument("--triangle-budget", type=int, default=20000)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    if args.list:
        atlas, _, _ = load_library()
        print(json.dumps({"presets": list(atlas["presets"]), "regions": [r["id"] for r in atlas["regions"]]}, indent=2))
        return
    if not args.out or args.out.suffix.lower() != ".glb":
        parser.error("--out must be a GLB path")
    overrides = json.loads(args.overrides)
    if not isinstance(overrides, dict):
        parser.error("--overrides must be a JSON object")
    scene, audit = build(args.preset, overrides, args.triangle_budget)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    scene.export(args.out)
    args.out.with_suffix(".audit.json").write_text(json.dumps(audit, indent=2))
    print(json.dumps(audit, indent=2))


if __name__ == "__main__":
    main()
