"""TripoSR split into stages so the network runs ONCE and everything else is reusable.

  encode()         image -> triplane scene codes (the only expensive neural step of the encoder)
  query_density()  triplane -> density grid at any resolution (decoder MLP only)
  query_color()    triplane -> RGB at arbitrary 3D points
Surface extraction (marching cubes etc.) lives in surface.py and needs only the grid.

The upstream repo is imported from the persistent cache (never vendored). Two hard
dependencies of upstream are stubbed: `torchmcubes` (needs compilation; we use
scikit-image) and `rembg` (we do our own flat-background removal).
"""

import sys
import time
import types
from pathlib import Path

import numpy as np

from . import paths


def _stub_modules():
    if "torchmcubes" not in sys.modules:
        m = types.ModuleType("torchmcubes")

        def marching_cubes(*a, **k):
            raise RuntimeError("torchmcubes is stubbed; use neural_lab.surface")

        m.marching_cubes = marching_cubes
        sys.modules["torchmcubes"] = m
    if "rembg" not in sys.modules:
        m = types.ModuleType("rembg")
        m.remove = lambda *a, **k: (_ for _ in ()).throw(RuntimeError("rembg stubbed"))
        m.new_session = lambda *a, **k: None
        sys.modules["rembg"] = m


def load_model(cfg: dict, torch_threads: int = 6):
    import os
    import torch

    os.environ.setdefault("HF_HOME", str(paths.hf_cache()))
    torch.set_num_threads(torch_threads)
    src = paths.triposr_src()
    if not (src / "tsr").is_dir():
        raise FileNotFoundError(f"TripoSR source missing at {src}; run scripts/install.ps1")
    _stub_modules()
    sys.path.insert(0, str(src))
    from tsr.system import TSR  # noqa: E402

    w = paths.triposr_weights()
    t = time.time()
    from omegaconf import OmegaConf

    config = OmegaConf.load(w / "config.yaml")
    OmegaConf.resolve(config)
    model = TSR(config)
    model.load_state_dict(torch.load(w / "model.ckpt", map_location="cpu", weights_only=True))
    model.renderer.set_chunk_size(cfg["triposr"]["chunk_size"])
    model.eval().to("cpu")
    return model, round(time.time() - t, 2)


def load_decoder(cfg: dict, torch_threads: int = 6):
    """Load ONLY the NeRF decoder + renderer (no DINO encoder, no 16-layer transformer).

    This is what makes triplane reuse cheap: re-extraction needs the small MLP, not the
    1.6 GB network. Returns an object exposing .decoder and .renderer like the full model.
    """
    import types
    import torch
    from omegaconf import OmegaConf

    torch.set_num_threads(torch_threads)
    _stub_modules()
    src = str(paths.triposr_src())
    if src not in sys.path:
        sys.path.insert(0, src)
    from tsr.models.nerf_renderer import TriplaneNeRFRenderer
    from tsr.models.network_utils import NeRFMLP

    w = paths.triposr_weights()
    c = OmegaConf.load(w / "config.yaml")
    OmegaConf.resolve(c)
    t = time.time()
    ck = torch.load(w / "model.ckpt", map_location="cpu", mmap=True, weights_only=True)
    dec = NeRFMLP(c.decoder)
    dec.load_state_dict({k[len("decoder.") :]: v for k, v in ck.items() if k.startswith("decoder.")})
    ren = TriplaneNeRFRenderer(c.renderer)
    ren.set_chunk_size(cfg["triposr"]["chunk_size"])
    rs = {k[len("renderer.") :]: v for k, v in ck.items() if k.startswith("renderer.")}
    if rs:
        ren.load_state_dict(rs, strict=False)
    del ck
    return types.SimpleNamespace(decoder=dec.eval(), renderer=ren.eval()), round(time.time() - t, 2)


def encode(model, rgb_image):
    """PIL RGB (512x512, gray background) -> scene codes tensor [1,3,40,64,64]."""
    import torch

    with torch.no_grad():
        return model(rgb_image, device="cpu")


def grid_points(res: int, radius: float):
    ax = np.linspace(-radius, radius, res, dtype=np.float32)
    return ax


def query_density(model, codes, res: int, guard=None, slab: int = 4):
    """Density (density_act) on a res^3 grid; slabs of `slab` x-planes bound memory."""
    import torch

    r = model.renderer.cfg.radius
    ax = grid_points(res, r)
    yy, zz = np.meshgrid(ax, ax, indexing="ij")
    yz = np.stack([yy.ravel(), zz.ravel()], 1)
    out = np.empty((res, res, res), np.float32)
    sc = codes[0]
    with torch.no_grad():
        for i in range(0, res, slab):
            xs = ax[i : i + slab]
            pts = np.concatenate([np.repeat(xs, len(yz))[:, None], np.tile(yz, (len(xs), 1))], 1)
            d = model.renderer.query_triplane(model.decoder, torch.from_numpy(pts), sc)["density_act"]
            out[i : i + len(xs)] = d.numpy().reshape(len(xs), res, res)
            if guard:
                guard.check()
    return out


def query_points_density(model, codes, pts: np.ndarray, batch: int = 65536):
    import torch

    sc = codes[0]
    out = []
    with torch.no_grad():
        for i in range(0, len(pts), batch):
            p = torch.from_numpy(np.ascontiguousarray(pts[i : i + batch], dtype=np.float32))
            out.append(model.renderer.query_triplane(model.decoder, p, sc)["density_act"].numpy())
    return np.concatenate(out)


def query_color(model, codes, pts: np.ndarray, guard=None, batch: int = 65536):
    import torch

    sc = codes[0]
    out = []
    with torch.no_grad():
        for i in range(0, len(pts), batch):
            p = torch.from_numpy(np.ascontiguousarray(pts[i : i + batch], dtype=np.float32))
            out.append(model.renderer.query_triplane(model.decoder, p, sc)["color"].numpy())
            if guard:
                guard.check()
    return np.concatenate(out) if out else np.zeros((0, 3), np.float32)


def save_triplane(path: Path, codes, meta: dict):
    import json

    np.savez_compressed(path, codes=codes.numpy().astype(np.float32), meta=json.dumps(meta))


def load_triplane(path: Path):
    import json
    import torch

    z = np.load(path, allow_pickle=False)
    return torch.from_numpy(z["codes"]), json.loads(str(z["meta"]))
