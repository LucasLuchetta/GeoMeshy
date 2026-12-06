"""Declarative component plan for incremental builds."""
from __future__ import annotations

from math import isfinite


def validate_plan(plan):
    if not isinstance(plan, dict) or plan.get("schema") != 1:
        raise ValueError("plan schema must be 1")
    parts = plan.get("parts")
    if not isinstance(parts, list) or not parts:
        raise ValueError("plan requires a nonempty parts list")
    known = set()
    for p in parts:
        if not isinstance(p, dict):
            raise ValueError("part must be an object")
        name = p.get("id")
        if not isinstance(name, str) or not name.strip() or name in known:
            raise ValueError(f"invalid or duplicate part id: {name!r}")
        parent = p.get("parent")
        if parent is not None and parent not in known:
            raise ValueError(f"{name}: parent must precede child")
        for key in ("anchor_m",):
            if key in p:
                v = p[key]
                if not isinstance(v, list) or len(v) != 3 or not all(
                    isinstance(x, (int, float)) and isfinite(x) for x in v
                ):
                    raise ValueError(f"{name}: invalid {key}")
        if "max_triangles" in p and (type(p["max_triangles"]) is not int or p["max_triangles"] < 1):
            raise ValueError(f"{name}: invalid triangle budget")
        if "max_gap_m" in p:
            gap = p["max_gap_m"]
            if parent is None or not isinstance(gap, (int, float)) or not isfinite(gap) or gap < 0:
                raise ValueError(f"{name}: invalid max_gap_m")
        known.add(name)
    return parts


def check_plan(plan, report, *, complete=False):
    parts = validate_plan(plan)
    actual = report["quality"]["components"]
    expected = {p["id"] for p in parts}
    issues = []
    for name in sorted(actual.keys() - expected):
        issues.append({"part": name, "code": "unplanned_part"})
    for p in parts:
        name = p["id"]
        if name not in actual:
            if complete:
                issues.append({"part": name, "code": "missing_part"})
            continue
        parent = p.get("parent")
        if parent and parent not in actual:
            issues.append({"part": name, "code": "missing_parent"})
        if parent in actual and "max_gap_m" in p:
            # AABB gap is a cheap lower bound on surface distance, not contact proof.
            a, b = actual[name]["bounds_m"], actual[parent]["bounds_m"]
            gap = sum(max(0, a[0][i] - b[1][i], b[0][i] - a[1][i]) ** 2 for i in range(3)) ** 0.5
            if gap > p["max_gap_m"] + 1e-9:
                issues.append({"part": name, "code": "parent_bounds_gap", "gap_m": gap})
        if actual[name]["triangles"] > p.get("max_triangles", float("inf")):
            issues.append({"part": name, "code": "triangle_budget"})
    return {"ok": not issues, "issues": issues,
            "missing": [p["id"] for p in parts if p["id"] not in actual],
            "complete": expected == set(actual)}
