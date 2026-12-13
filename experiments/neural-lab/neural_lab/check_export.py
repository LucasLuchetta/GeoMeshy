"""Replay the keys in a generated GLB using its own joints, weights and UV splits."""

import argparse
import json
from pathlib import Path

import numpy as np

from . import review, validation
from .refine import check_mesh


def verify(path, exe, budget=55000):
    doc, a, faces, img, acc = review.read(path)
    if min(img.shape[:2]) < 2048 or len(doc["images"]) != 2:
        raise ValueError("Missing high-resolution maps")
    if not all(np.isfinite(x).all() for x in a.values()):
        raise ValueError("Non-finite attribute")
    v, ids, inv = np.unique(a["POSITION"], axis=0, return_index=True, return_inverse=True)
    f = inv[faces]
    check_mesh(v, f, budget)
    for key in ["WEIGHTS_0", "JOINTS_0", "NORMAL"]:
        if not np.array_equal(a[key][ids][inv], a[key]):
            raise ValueError(f"UV seam changes {key}")
    peak = 0
    with validation.checker(exe, v, f) as check:
        for frame, p in enumerate(review.frames(doc, a, acc)):
            q = p[ids]
            count, _, _ = check(q)
            if count:
                raise ValueError(f"Frame {frame}: {count} nonadjacent contacts")
            movement = float(np.linalg.norm(q - v, axis=1).max())
            peak = max(peak, movement)
            if frame in (0, 80) and movement > 1e-5:
                raise ValueError("Clip must start and end at rest")
    if peak < 0.01:
        raise ValueError("No significant deformation")
    result = dict(
        frames=frame + 1,
        contacts=0,
        peak_displacement_m=peak,
        joints=len(doc["skins"][0]["joints"]),
        seam_duplicates=len(inv) - len(v),
    )
    path.with_suffix(".replay.json").write_text(json.dumps(result, indent=2))
    return result


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("glb", type=Path)
    ap.add_argument("checker", type=Path)
    args = ap.parse_args()
    print(verify(args.glb, args.checker.resolve()))
