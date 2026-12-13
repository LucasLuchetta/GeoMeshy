"""Compare two exported surfaces in the same Y-up metric frame. No fitting."""

import argparse
import json
from pathlib import Path

import trimesh

from . import metrics


def compare(candidate, baseline, samples=200000):
    a, b = [trimesh.load(path, force="mesh", process=False) for path in (candidate, baseline)]
    report = {
        "candidate_triangles": len(a.faces),
        "baseline_triangles": len(b.faces),
        "samples": samples,
        "seed": 0,
    }
    report["distance_m"] = metrics.surface_distance(a.vertices, a.faces, b.vertices, b.faces, samples)
    report["chamfer_noise_floor_m"] = metrics.surface_distance(
        b.vertices, b.faces, b.vertices, b.faces, samples
    )["chamfer"]
    for name, right in [("front", 0), ("side", 2)]:
        ref, bounds = metrics.silhouette(b.vertices, b.faces, 1, right)
        result, _ = metrics.silhouette(a.vertices, a.faces, 1, right, bounds=bounds)
        report[name + "_iou"] = metrics.iou(result, ref)
    return report


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("candidate", type=Path)
    ap.add_argument("baseline", type=Path)
    args = ap.parse_args()
    report = compare(args.candidate, args.baseline)
    args.candidate.with_suffix(".comparison.json").write_text(json.dumps(report, indent=2))
    print(report)
