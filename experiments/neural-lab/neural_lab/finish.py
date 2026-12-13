"""Produce a textured, skinned character from a local reconstruction."""

import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image
import trimesh

from . import bake, bind, dense, glbio, reconstruct, refine, rig, check_export, review, viewer
from .memwatch import MemoryGuard


def profile_for(source, path=None):
    if path is None:
        # Hands down alongside a broad torso versus a slimmer A stance.
        v = np.asarray(source.vertices)
        h = np.ptp(v[:, 1])
        lower = abs((v[:, 1] - v[:, 1].min()) / h - 0.455) < 0.025
        breadth = np.ptp(v[lower, 0]) / h
        name = "stocky" if breadth > 0.46 else "standard"
        path = Path(__file__).resolve().parents[1] / "configs" / (name + ".json")
    return json.loads(path.read_text(encoding="utf-8-sig"))


def finish(source_path, photo, profile, output, checker, budget, size, cfg):
    output.mkdir(parents=True, exist_ok=True)
    with MemoryGuard(cfg["memory_limit_gb"]) as guard:
        source = trimesh.load(source_path, process=False)
        profile = profile_for(source, profile)
        v, f, high, mesh = refine.refine(source, budget, profile)
        print("Refined", mesh, flush=True)
        skeleton, joints, weights, motion = bind.optimize_weights(v, f, profile, checker, guard)
        print("Validation", motion, flush=True)
        b = bake.bake(v, f, high, source, Image.open(photo), size, guard, profile)
        guard.check()
        b["confidence"].save(output / "projection.png")
        gl = glbio.GLB()
        mat = gl.material("character", gl.image(b["albedo"]), gl.image(b["normal"], "normal"))
        vm = b["vm"]
        node = gl.mesh(
            "character",
            v[vm],
            b["faces"],
            b["normals"],
            uv=b["uv"],
            tangents=b["tangents"],
            material=mat,
            joints=joints[vm],
            weights=weights[vm],
        )
        root = gl.skeleton(skeleton.names, skeleton.parents, skeleton.joints, node)
        gl.animation("mobility", root, rig.sample_tracks(skeleton, bind.mobility, 80 / 24, 24))
        path = output / "character.glb"
        gl.save(path)
        check_export.verify(path, checker, budget)
        review.sheet(path)
        viewer.build(path)
        guard.check()
        report = dict(
            geometry=mesh,
            texture=b["stats"],
            motion=motion,
            profile=profile,
            joints=dict(zip(skeleton.names, skeleton.joints.tolist())),
            peak_gib=guard.peak_gb,
        )
        (output / "validation.json").write_text(json.dumps(report, indent=2))


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--run", required=True, type=Path)
    ap.add_argument("--image", type=Path, help="New run only. Otherwise reuse the saved triplane.")
    ap.add_argument("--profile", type=Path, help="Override automatic profile selection")
    ap.add_argument("--checker", type=Path, required=True)
    ap.add_argument("--dense", type=Path, help="Cached D_refined.ply for this same run")
    ap.add_argument("--budget", type=int, default=54500)
    ap.add_argument(
        "--lod", type=int, action="append", default=[], help="Additional triangle budget, repeatable"
    )
    ap.add_argument("--size", type=int, choices=[2048, 4096], default=2048)
    ap.add_argument("--output", type=Path)
    ap.add_argument("--config")
    args = ap.parse_args()
    if not 1 <= args.budget <= 55000 or any(not 0 < n < args.budget for n in args.lod):
        ap.error("Expected 0 < LOD < budget <= 55000")
    if not args.checker.is_file():
        ap.error("Build contacts.rs first")
    cfg = reconstruct.load_cfg(args.config)
    if args.image:
        if args.dense or args.run.exists():
            ap.error("Use an unused run directory for a new image")
        reconstruct.run(args.image, args.run, cfg, resolutions=[256])
    output = args.output or args.run / "character"
    src = args.dense or output / "D_refined.ply"
    if not args.dense:
        dense.rebuild(args.run, src, cfg)
    finish(
        src,
        args.run / "input_rgb.png",
        args.profile,
        output,
        args.checker.resolve(),
        args.budget,
        args.size,
        cfg,
    )
    for budget in sorted(set(args.lod), reverse=True):
        finish(
            src,
            args.run / "input_rgb.png",
            args.profile,
            output / f"lod_{budget}",
            args.checker.resolve(),
            budget,
            args.size,
            cfg,
        )


if __name__ == "__main__":
    main()
