"""Reference-aware diagnostics for registered foreground masks and landmarks.

Masks must be aligned orthographic views with foreground white and background
black. No automatic camera matching or artistic judgment is implied.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import numpy as np
from PIL import Image


def compare_masks(reference, candidate):
    a = np.asarray(Image.open(reference).convert("L")) >= 128
    b = np.asarray(Image.open(candidate).convert("L")) >= 128
    if a.shape != b.shape or not a.any() or not b.any():
        raise ValueError("masks must share a resolution and contain foreground")
    union = np.count_nonzero(a | b)
    return {"iou": float(np.count_nonzero(a & b) / union),
            "missing_fraction": float(np.count_nonzero(a & ~b) / a.sum()),
            "extra_fraction": float(np.count_nonzero(b & ~a) / b.sum())}


def landmark_errors(reference, candidate):
    errors = {}
    if set(reference) != set(candidate):
        raise ValueError("landmark names must match")
    for name in sorted(reference):
        a, b = np.asarray(reference[name], float), np.asarray(candidate[name], float)
        if a.shape != (2,) or b.shape != (2,) or not np.isfinite([a, b]).all() or not ((0 <= a) & (a <= 1) & (0 <= b) & (b <= 1)).all():
            raise ValueError("landmarks must be normalized 2D coordinates")
        errors[name] = float(np.linalg.norm(a - b))
    return errors


def diagnose(reference_mask, candidate_mask, reference_landmarks=None,
             candidate_landmarks=None, *, view="front", iou_min=0.85,
             landmark_max=0.05):
    metrics = compare_masks(reference_mask, candidate_mask)
    issues = []
    if metrics["iou"] < iou_min:
        issues.append({"severity": "high", "part": "silhouette", "view": view,
                       "evidence": metrics, "fix": "review missing and excess silhouette regions"})
    if (reference_landmarks is None) != (candidate_landmarks is None):
        raise ValueError("provide both landmark sets")
    landmarks = landmark_errors(reference_landmarks, candidate_landmarks) if reference_landmarks is not None else {}
    for name, error in landmarks.items():
        if error > landmark_max:
            issues.append({"severity": "medium", "part": name, "view": view,
                           "evidence": {"normalized_distance": error},
                           "fix": "inspect alignment and adjust the named landmark"})
    return {"view": view, "metrics": metrics, "landmarks": landmarks, "issues": issues,
            "requires_visual_review": True}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("reference", type=Path)
    p.add_argument("candidate", type=Path)
    p.add_argument("--view", default="front")
    p.add_argument("--landmarks", type=Path, help="JSON with reference and candidate maps")
    a = p.parse_args()
    data = json.loads(a.landmarks.read_text(encoding="utf-8")) if a.landmarks else {}
    print(json.dumps(diagnose(a.reference, a.candidate, data.get("reference"),
                              data.get("candidate"), view=a.view), indent=2))


if __name__ == "__main__":
    main()
