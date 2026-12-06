"""Named-component diagnostics and deterministic revision guards.

Reports measure geometry, not artistic quality. Intentional separations and
intersections are common in game assets; they are not automatic failures.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

import numpy as np

from . import check
from .mesh import Mesh

SCHEMA = 1


def _fingerprint(triangles, colors):
    # Independent of vertex indexing, face order and cyclic triangle rotation.
    # Preserve winding and face colors; quantize to 10 micrometers.
    rows = []
    for tri, color in zip(np.round(triangles, 5), np.round(colors, 5)):
        points = [tuple(float(x) if x else 0.0 for x in p) for p in tri]
        order = min(tuple(points[i:] + points[:i]) for i in range(3))
        rows.append(tuple(x for p in order for x in p) +
                    tuple(float(x) if x else 0.0 for x in color))
    return hashlib.sha256(repr(sorted(rows)).encode("ascii")).hexdigest()


def component_report(mesh: Mesh) -> dict:
    """Aggregate repeated names, using only vertices referenced by each part."""
    groups = {}
    for name, start, stop in mesh._grp():
        if stop > start:
            groups.setdefault(name, []).append(np.arange(start, stop))
    components = {}
    for name, spans in sorted(groups.items()):
        ix = np.concatenate(spans)
        faces = mesh.f[ix]
        used, inverse = np.unique(faces, return_inverse=True)
        vertices = mesh.v[used]
        colors = mesh.c[ix]
        part = Mesh(vertices, inverse.reshape(-1, 3), colors, name)
        info = check.report(part)
        lo, hi = part.bounds()
        components[name] = {
            "triangles": info["triangles"],
            "bounds_m": [lo.tolist(), hi.tolist()],
            "size_m": info["size_m"],
            "connected_components": info["parts"],
            "open_edges": info["open_edges"],
            "nonmanifold_edges": info["nonmanifold_edges"],
            "degenerate_tris": info["degenerate_tris"],
            "fingerprint": _fingerprint(vertices[part.f], colors),
            "smooth": name in mesh.smooth,
            "metal": name in mesh.metal,
            "glow": name in mesh.glow,
        }
    return {"schema": SCHEMA, "components": components}


def compare_reports(before, after, *, allow_changes=None, allow_removals=(),
                    min_triangle_ratio=0.6):
    """Compare reports; explicit scope protects parts outside a targeted edit.

    A topology increase is a warning, not a universal rejection: open sheets
    and intentional disconnected layers can be valid. Triangle loss is a
    heuristic warning, never a proxy for visual quality.
    """
    if not 0 <= min_triangle_ratio <= 1:
        raise ValueError("min_triangle_ratio must be between 0 and 1")
    if before.get("schema") != SCHEMA or after.get("schema") != SCHEMA:
        raise ValueError("unsupported component report schema; rebuild both models")
    old, new = before["components"], after["components"]
    allowed = None if allow_changes is None else set(allow_changes)
    removals = set(allow_removals)
    removed = sorted(old.keys() - new.keys())
    added = sorted(new.keys() - old.keys())
    changed, unchanged, errors, warnings = [], [], [], []
    for name in removed:
        if name not in removals:
            errors.append({"part": name, "code": "unexpected_removal"})
    for name in sorted(old.keys() & new.keys()):
        a, b = old[name], new[name]
        if all(a.get(k) == b.get(k) for k in ("fingerprint", "smooth", "metal", "glow", "material", "joint", "animation_tracks")):
            unchanged.append(name)
            continue
        changed.append(name)
        if allowed is not None and name not in allowed:
            errors.append({"part": name, "code": "outside_edit_scope"})
        if b["triangles"] < a["triangles"] * min_triangle_ratio:
            warnings.append({"part": name, "code": "triangle_loss",
                             "before": a["triangles"], "after": b["triangles"]})
        for metric in ("open_edges", "nonmanifold_edges", "degenerate_tris",
                       "connected_components"):
            if b[metric] > a[metric]:
                warnings.append({"part": name, "code": metric + "_increased",
                                 "before": a[metric], "after": b[metric]})
    if allowed is not None:
        for name in added:
            if name not in allowed:
                errors.append({"part": name, "code": "unexpected_addition"})
    return {"ok": not errors, "removed": removed, "added": added,
            "changed": changed, "unchanged": unchanged,
            "errors": errors, "warnings": warnings}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path, help="previous build JSON")
    parser.add_argument("after", type=Path, help="candidate build JSON")
    parser.add_argument("--allow-change", action="append", default=None,
                        help="allowed changed/new part; repeat to restrict edit scope")
    parser.add_argument("--allow-removal", action="append", default=[])
    parser.add_argument("--min-triangle-ratio", type=float, default=0.6)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args(argv)
    try:
        before = json.loads(args.before.read_text(encoding="utf-8"))["quality"]
        after = json.loads(args.after.read_text(encoding="utf-8"))["quality"]
        result = compare_reports(before, after, allow_changes=args.allow_change,
                                 allow_removals=args.allow_removal,
                                 min_triangle_ratio=args.min_triangle_ratio)
    except (OSError, ValueError, KeyError, TypeError) as exc:
        parser.error(str(exc))
    output = json.dumps(result, indent=2)
    if args.out:
        args.out.write_text(output + "\n", encoding="utf-8")
    print(output)
    return 0 if result["ok"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
