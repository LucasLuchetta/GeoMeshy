"""Profiles provide proportions. Cross-sections and surface paths locate the limbs."""

import numpy as np
from scipy.sparse.csgraph import dijkstra

from .optimize import adjacency
from .refine import ramp
from .rig import Rig, HUMANOID, rotation, X, Y, Z
from .validation import checker


def fit(v, f, profile):
    origin = np.array([0, v[:, 1].min(), 0])
    height = np.ptp(v[:, 1])
    p = (v - origin) / height
    x, y, z = p.T
    side = np.abs(x)
    neck, sh, hip, elbow, wrist = [profile[k] for k in ("neck", "shoulder", "hip", "elbow", "wrist")]
    if not 0 < hip < elbow < neck < 1 or not 0 < wrist < elbow or not 0 < sh < 0.5:
        raise ValueError("Invalid joint profile")
    stock = sh > 0.16
    shoulder_y = neck - 0.09
    ankle = 0.085 if stock else 0.073
    knee = (ankle + hip) * 0.5 - 0.018
    graph = adjacency(len(v), f)
    rows, cols = graph.nonzero()
    graph.data[:] = np.linalg.norm(p[rows] - p[cols], axis=1)
    # Two sets of seeds in the lower arm slices. Near-touching fingers
    # cannot borrow the apron weights unless the surface is connected.
    threshold = sh * (1.03 if stock else 1.4)
    cut = (y > wrist - 0.025) & (y < elbow - 0.018)
    arm_seeds = np.flatnonzero(cut & (side > threshold + 0.014))
    trunk_seeds = np.flatnonzero(cut & (side < threshold - 0.021))
    if not len(arm_seeds) or not len(trunk_seeds):
        raise ValueError("No separate arm/trunk seeds; check profile")
    da, dt = [dijkstra(graph, indices=i, min_only=True) for i in (arm_seeds, trunk_seeds)]
    lower = ramp(dt - da, -0.05, 0.05)
    upper = ramp(side, sh * 0.61, sh * 1.28) * (1 - ramp(y, shoulder_y, neck))
    blend = ramp(y, elbow - 0.042, elbow + 0.045)
    arm = lower * (1 - blend) + upper * blend

    trunk = 1 - arm
    pts = {}
    weights = {}

    def add(name, pos, weight):
        pts["joint-" + name] = np.array(pos) * height + origin
        weights[name] = weight

    def center(mask, h):
        section = p[mask & (abs(y - h) < 0.019)]
        if not len(section):
            raise ValueError(f"Empty slice at {h}, check profile")
        a, b = np.percentile(section, [5, 95], axis=0)
        return [(a[0] + b[0]) / 2, h, (a[2] + b[2]) / 2]

    legs = 1 - ramp(y, hip * 0.54, hip * 1.19)
    levels = np.linspace(hip, neck - 0.048, 5)
    steps = [ramp(y, a, b) for a, b in zip(levels, levels[1:])]
    head = ramp(y, neck - 0.016, neck + 0.069) * (1 - ramp(side, sh * 0.75, sh * 1.17))
    for i, h in enumerate(levels):
        w = (1 - legs if not i else steps[i - 1]) - (steps[i] if i < 4 else head)
        add("pelvis" if i == 0 else f"spine-{i}", [0, h, 0], trunk * np.maximum(0, w))
    add("head", [0, neck + 0.01, 0], head * trunk)
    for s, k in (("l", 1), ("r", -1)):
        a = arm * (x * k > 0)
        clav = ramp(y, shoulder_y - 0.055, neck) * 0.76
        fore = np.clip(0.5 + (elbow - y) / (0.166 if stock else 0.119), 0, 1)
        hand = 1 - ramp(y, wrist - 0.035, wrist + 0.025)
        add(s + "-clavicle", [sh * k * 0.32, shoulder_y, 0], a * clav)
        add(s + "-shoulder", [sh * k, shoulder_y, 0], a * (1 - clav - fore))
        for key, h, w in [("elbow", elbow, fore - hand), ("hand", wrist, hand)]:
            add(s + "-" + key, center((k * x > 0) & (arm > 0.55), h), a * w)
        spread = 0.11 if stock else 0.038
        leg = trunk * legs * ramp(k * x, -spread, spread)
        shin = 1 - ramp(y, knee - 0.06, knee + 0.06)
        foot = 1 - ramp(y, ankle - 0.026, ankle + 0.044)
        mask = (k * x > 0.01) & (arm < 0.15)
        toe = center(mask, 0.034)
        toe[2] = np.percentile(z[mask & (y < 0.06)], 90)
        add(s + "-upper-leg", center(mask, hip), leg * (1 - shin))
        add(s + "-knee", center(mask, knee), leg * (shin - foot))
        add(s + "-ankle", center(mask, ankle), leg * foot * 0.85)
        add(s + "-foot-1", toe, leg * foot * 0.15)
    rig = Rig.from_landmarks(pts, HUMANOID)
    return rig, np.maximum(0, np.column_stack([weights[n] for n in rig.names]))


def pack(w):
    j = np.argsort(-w, axis=1, kind="stable")[:, :4]
    top = np.take_along_axis(w, j, axis=1)
    if not np.isfinite(top).all() or (top.sum(1) <= 0).any() or (top < 0).any():
        raise ValueError("Invalid weights")
    return j.astype(np.uint16), (top / top.sum(1, keepdims=True)).astype(np.float32)


def mobility(phase):
    t = np.sin(2 * np.pi * phase)
    pose = {"head": rotation(Y, 0.48 * t), "spine-2": rotation(Y, -0.12 * t)}
    for s, k in (("l", 1), ("r", -1)):
        reach, step = max(0, k * t), max(0, -k * t)
        pose[s + "-shoulder"] = rotation(Z, k * 0.55 * abs(t)) @ rotation(X, -0.35 * reach)
        pose[s + "-elbow"] = rotation(X, -1.08 * reach)
        pose[s + "-hand"] = rotation(Y, 0.26 * t)
        pose[s + "-upper-leg"] = rotation(X, -0.365 * step)
        pose[s + "-knee"] = rotation(X, 0.49 * step)
        pose[s + "-ankle"] = rotation(X, -0.125 * step)
    return pose


def optimize_weights(v, f, profile, exe, guard):
    rig, raw = fit(v, f, profile)
    graph = adjacency(len(v), f)
    degree = np.asarray(graph.sum(1)).ravel()[:, None]
    i, j = graph.nonzero()
    i, j = i[i < j], j[i < j]
    rest = np.linalg.norm(v[i] - v[j], axis=1)
    candidates = []
    with checker(exe, v, f) as check:
        if check(v)[0]:
            raise ValueError("Rest mesh self-intersects")

        def measure(joints, weights, frames):
            count = 0
            lo, hi = 1.0, 1.0
            for index in frames:
                guard.check()
                q = rig.deform(v, joints, weights, mobility(index / 80))
                count += check(q)[0]
                ratio = np.linalg.norm(q[i] - q[j], axis=1) / rest
                lo, hi = min(lo, float(ratio.min())), max(hi, float(ratio.max()))
            return {"contacts": count, "min_edge_ratio": lo, "max_edge_ratio": hi}

        for passes in (0, 3, 9, 18):
            smooth = raw.copy()
            for _ in range(passes):
                smooth = 0.5 * smooth + 0.5 * (graph @ smooth) / degree
            joints, weights = pack(smooth)
            score = measure(joints, weights, [20, 60])
            candidates.append(
                (
                    score["contacts"],
                    max(score["max_edge_ratio"], 1 / max(score["min_edge_ratio"], 1e-8)),
                    passes,
                    joints,
                    weights,
                    score,
                )
            )
        for _, _, passes, joints, weights, _ in sorted(candidates, key=lambda c: c[:3]):
            stats = measure(joints, weights, range(81))
            if not stats["contacts"]:
                stats.update(frames=81, smoothing=passes, trials=[c[-1] for c in candidates])
                return rig, joints, weights, stats
    raise ValueError(f"No collision-free candidate: {[c[-1] for c in candidates]}")
