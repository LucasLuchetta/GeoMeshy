"""Offline CPU reconstruction using the core modules of Stable Fast 3D."""

import argparse
import os
import shutil
import sys
import tempfile
import threading
import time
from pathlib import Path
from unittest.mock import patch

import numpy as np
import psutil
import torch
import trimesh
from omegaconf import OmegaConf
from PIL import Image
from safetensors import safe_open
from skimage.measure import marching_cubes

REVISION = "ff21fc491b4dc5314bf6734c7c0dabd86b5f5bb2"


def watch_rss():
    proc = psutil.Process()
    while True:
        if proc.memory_info().rss > 12_000_000_000:
            print("Process RSS exceeded 12 GB", file=sys.stderr, flush=True)
            os._exit(2)
        time.sleep(0.2)


def prepare(path):
    with Image.open(path) as image:
        if image.mode != "RGBA":
            raise ValueError("Expected an RGBA cutout")
        alpha = image.getchannel("A")
        box = alpha.getbbox()
        if not box or alpha.getextrema()[0] != 0:
            raise ValueError("Need both a foreground and a transparent background")
        crop = image.crop(box)
    side = round(max(crop.size) / 0.86)
    result = Image.new("RGBA", (side, side))
    result.paste(crop, ((side - crop.width) // 2, (side - crop.height) // 2))
    return result


def load_model(src, weights, tmp):
    # The official utils module imports background removal tools eagerly.
    # The input is already masked. Keep the upstream checkout untouched.
    pkg = Path(tmp) / "sf3d"
    shutil.copytree(src / "sf3d", pkg, ignore=shutil.ignore_patterns("__pycache__"))
    utils = pkg / "utils.py"
    lines = utils.read_text(encoding="utf8").splitlines()
    for unused in (
        "import rembg",
        "import torchvision.transforms.functional as torchvision_F",
    ):
        lines.remove(unused)
    utils.write_text("\n".join(lines) + "\n", encoding="utf8")
    sys.path.insert(0, tmp)
    from sf3d.models.camera import LinearCameraEmbedder
    from sf3d.models.network import MaterialMLP, PixelShuffleUpsampleNetwork
    from sf3d.models.tokenizers.image import Dinov2Model, DINOV2SingleImageTokenizer
    from sf3d.models.tokenizers.triplane import TriplaneLearnablePositionalEmbedding
    from sf3d.models.transformers.backbone import TwoStreamInterleaveTransformer

    cfg = OmegaConf.load(weights / "config.yaml")
    if cfg.cond_image_size != 512 or cfg.radius != 0.87:
        raise ValueError(f"Expected the SF3D configuration for {REVISION}")
    layers = {
        "image_tokenizer": DINOV2SingleImageTokenizer,
        "tokenizer": TriplaneLearnablePositionalEmbedding,
        "camera_embedder": LinearCameraEmbedder,
        "backbone": TwoStreamInterleaveTransformer,
        "post_processor": PixelShuffleUpsampleNetwork,
        "decoder": MaterialMLP,
    }
    # DINOv2-large weights are already in the SF3D checkpoint.
    config = Dinov2Model.config_class(
        hidden_size=1024,
        num_hidden_layers=24,
        num_attention_heads=16,
        image_size=518,
        patch_size=14,
    )
    with patch.object(
        Dinov2Model, "from_pretrained", lambda *args, **kwargs: Dinov2Model(config)
    ):
        model = torch.nn.ModuleDict(
            {name: cls(cfg[name]) for name, cls in layers.items()}
        )
    with safe_open(
        str(weights / "model.safetensors"), framework="pt", device="cpu"
    ) as f:
        state = {k: f.get_tensor(k) for k in f.keys() if k.split(".")[0] in layers}
    # SafeTensors stores shared modulation parameters once.
    params = list(model.named_parameters(remove_duplicate=False))
    shared = {id(p): k for k, p in params if k in state}
    for k, p in params:
        if k not in state and id(p) in shared:
            state[k] = state[shared[id(p)]]
    model.load_state_dict(state, strict=True, assign=True)
    return model.eval(), cfg.radius


def encode(model, image):
    from sf3d.utils import create_intrinsic_from_fov_deg, default_cond_c2w

    intrinsic, norm = create_intrinsic_from_fov_deg(40, 512, 512)
    camera = model.camera_embedder(
        c2w_cond=default_cond_c2w(1.6)[None, None],
        intrinsic_cond=intrinsic[None, None],
        intrinsic_normed_cond=norm[None, None],
    )
    rgba = torch.from_numpy(np.asarray(image.resize((512, 512)), np.float32) / 255)
    rgb = torch.lerp(torch.tensor(0.5), rgba[:, :, :3], rgba[:, :, 3:])
    tokens = model.image_tokenizer(
        rgb.permute(2, 0, 1)[None, None], modulation_cond=camera
    )
    latent = model.backbone(
        model.tokenizer(1),
        encoder_hidden_states=tokens[0].transpose(1, 2),
        modulation_cond=None,
    )
    return model.post_processor(model.tokenizer.detokenize(latent))[0]


def extract(model, plane, radius):
    def decode(points, key):
        xyz = points / radius
        grid = torch.stack([xyz[:, [0, 1]], xyz[:, [0, 2]], xyz[:, [1, 2]]])[:, None]
        features = torch.nn.functional.grid_sample(plane, grid, align_corners=True)
        values = features.reshape(1, -1, len(points)).transpose(1, 2)
        return model.decoder(values, include=[key])[key][0]

    n = 192
    axis = torch.linspace(-radius, radius, n)
    grid = torch.stack(torch.meshgrid(axis, axis, axis, indexing="ij"), -1)
    chunks = grid.reshape(-1, 3).split(32768)
    field = torch.cat([decode(p, "density") for p in chunks]).reshape(n, n, n)
    v, f, _, _ = marching_cubes(field.numpy(), 10)
    mesh = trimesh.Trimesh(v * 2 * radius / (n - 1) - radius, f)
    mesh.fix_normals()
    colors = decode(torch.tensor(mesh.vertices, dtype=torch.float32), "features")
    mesh.visual.vertex_colors = (colors.numpy() * 255).astype("uint8")
    return mesh


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", type=Path)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--weights", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    image = prepare(args.image)
    os.environ.update(SF3D_USE_CPU="1", HF_HUB_OFFLINE="1", TRANSFORMERS_OFFLINE="1")
    threading.Thread(target=watch_rss, daemon=True).start()
    torch.manual_seed(0)
    torch.set_num_threads(6)
    start = time.monotonic()
    with tempfile.TemporaryDirectory() as tmp, torch.no_grad():
        model, radius = load_model(args.source, args.weights, tmp)
        print("Loaded on CPU", flush=True)
        plane = encode(model, image)
        print("Encoded", tuple(plane.shape), flush=True)
        mesh = extract(model, plane, radius)
        args.out.mkdir(parents=True, exist_ok=False)
        image.save(args.out / "input.png")
        mesh.export(args.out / "raw.ply")
    print(f"{len(mesh.faces)} triangles in {time.monotonic()-start:.1f}s")


if __name__ == "__main__":
    main()
