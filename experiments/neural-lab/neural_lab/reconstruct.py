"""Stage 2: image -> triplane (once) -> raw meshes at several resolutions.

    python -m neural_lab.reconstruct --image inputs/x.png --run outputs/x

Outputs (raw/ is never modified by later stages):
    run/triplane.npz            the neural representation, reusable
    run/prep.png                the exact 512x512 image fed to the network
    run/raw/mc_<res>.ply        un-processed marching-cubes meshes with vertex colors
    run/density_<res>.npz   density grids (compressed) for re-extraction
    run/reconstruct.json        timings, peak RSS, per-resolution status
"""

import argparse
import json
import time
from pathlib import Path

import numpy as np
import trimesh
from PIL import Image

from . import hardware, imageprep, logs, surface, triposr
from .memwatch import MemoryGuard, MemoryLimitExceeded


def load_cfg(path=None):
    p = Path(path) if path else Path(__file__).resolve().parents[1] / "configs" / "default.json"
    return json.loads(p.read_text())


def save_ply(path, v, f, colors=None):
    m = trimesh.Trimesh(v, f, process=False)
    if colors is not None:
        c = (np.clip(colors, 0, 1) * 255).astype(np.uint8)
        m.visual.vertex_colors = np.concatenate([c, np.full((len(c), 1), 255, np.uint8)], 1)
    m.export(path)


def run(image, run_dir, cfg, resolutions=None, log=None):
    run_dir = Path(run_dir)
    (run_dir / "raw").mkdir(parents=True, exist_ok=True)
    log = log or logs.setup(run_dir / "run.log")
    resolutions = resolutions or cfg["resolutions"]
    rep = {"hardware": hardware.diagnose(), "config": cfg, "image": str(image), "stages": {}, "meshes": {}}
    radius_limit = cfg["memory_limit_gb"]

    Image.open(image).convert("RGB").save(run_dir / "input_rgb.png")  # original, for photo projection
    rgb, rgba, info = imageprep.prepare_for_triposr(Image.open(image), cfg["triposr"]["foreground_ratio"])
    rgb.save(run_dir / "prep.png")
    rgba.save(run_dir / "prep_rgba.png")
    rep["stages"]["prep"] = info

    with MemoryGuard(radius_limit) as g:
        model, t_load = triposr.load_model(cfg, cfg["torch_threads"])
        log.info("model loaded in %.1fs, RSS peak %.2f GB", t_load, g.peak_gb)
        tp = run_dir / "triplane.npz"
        import torch

        torch.manual_seed(cfg["seed"])
        t = time.time()
        codes = triposr.encode(model, rgb)
        t_enc = time.time() - t
        triposr.save_triplane(
            tp,
            codes,
            {"shape": list(codes.shape), "seed": cfg["seed"], "src_commit": cfg["triposr"]["src_commit"]},
        )
        rep["stages"]["encode"] = {
            "load_s": t_load,
            "inference_s": round(t_enc, 2),
            "peak_rss_gb": g.peak_gb,
            "triplane_bytes": tp.stat().st_size,
            "triplane_shape": list(codes.shape),
        }
        log.info("encode %.1fs peak %.2f GB triplane %s", t_enc, g.peak_gb, list(codes.shape))

    radius = float(model.renderer.cfg.radius)
    rep["radius"] = radius
    for res in resolutions:
        name = f"mc_{res}"
        out = {"resolution": res}
        try:
            with MemoryGuard(radius_limit) as g:
                t = time.time()
                dens = triposr.query_density(model, codes, res, g)
                t_d = time.time() - t
                np.savez_compressed(run_dir / f"density_{res}.npz", d=dens.astype(np.float16))
                t = time.time()
                v, f = surface.mc_uniform(dens, radius, cfg["threshold"])
                t_mc = time.time() - t
                t = time.time()
                col = triposr.query_color(model, codes, v, g)
                t_c = time.time() - t
                save_ply(run_dir / "raw" / f"{name}.ply", v, f, col)
                out.update(
                    status="ok",
                    density_s=round(t_d, 2),
                    mc_s=round(t_mc, 2),
                    color_s=round(t_c, 2),
                    peak_rss_gb=g.peak_gb,
                    vertices=len(v),
                    triangles=len(f),
                )
            log.info(
                "%s ok: density %.1fs mc %.1fs color %.1fs, %d tris, peak %.2f GB",
                name,
                t_d,
                t_mc,
                t_c,
                len(f),
                g.peak_gb,
            )
            del dens
        except MemoryLimitExceeded as e:
            out.update(status="aborted_memory", error=str(e))
            log.error("%s aborted: %s", name, e)
            rep["meshes"][name] = out
            break  # higher resolutions would only need more memory
        rep["meshes"][name] = out
        (run_dir / "reconstruct.json").write_text(json.dumps(rep, indent=2))
    (run_dir / "reconstruct.json").write_text(json.dumps(rep, indent=2))
    return rep


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--image", required=True)
    ap.add_argument("--run", required=True)
    ap.add_argument("--config")
    ap.add_argument("--resolutions", type=int, nargs="*")
    a = ap.parse_args()
    run(a.image, a.run, load_cfg(a.config), a.resolutions)
