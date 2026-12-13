"""Rebuild just the 512 reference from the saved CPU triplane."""

from pathlib import Path
import argparse

import numpy as np
import trimesh

from . import frames, optimize, reconstruct, surface, triposr
from .memwatch import MemoryGuard


def rebuild(run, target, cfg):
    with MemoryGuard(cfg["memory_limit_gb"]) as guard:
        model, _ = triposr.load_decoder(cfg, cfg["torch_threads"])
        codes, _ = triposr.load_triplane(run / "triplane.npz")
        radius = float(model.renderer.cfg.radius)
        coarse = triposr.query_density(model, codes, 65, guard)
        v, f, _ = surface.mc_narrowband(
            lambda p: triposr.query_points_density(model, codes, p),
            coarse,
            radius,
            8,
            cfg["threshold"],
            guard,
        )
        v, f = surface.clean(v, f)
        rgb = triposr.query_color(model, codes, v, guard)
        raw = trimesh.load(run / "raw/mc_256.ply", process=False)
        v, _ = frames.to_geo(v, ref_bounds=frames.permuted_bounds(raw.vertices))
        plane, _, _ = optimize.symmetry_plane(v, f)
        detail = np.isin(optimize.regions(v), ["head", "hand", "foot"])
        v = optimize.symmetrize(v, f, plane, protect=np.where(detail, 0.35, 1.0))
        v = optimize.smooth_masked(v, f, (~detail).astype(float), iters=8)
        guard.check()
        target.parent.mkdir(exist_ok=True, parents=True)
        reconstruct.save_ply(target, v, f, rgb)
        print(len(f), "dense faces, peak GiB", guard.peak_gb)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("run", type=Path)
    parser.add_argument("target", type=Path)
    args = parser.parse_args()
    rebuild(args.run, args.target, reconstruct.load_cfg())
