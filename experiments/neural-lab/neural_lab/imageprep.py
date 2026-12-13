"""Reference image preparation without rembg: flood-fill background removal.

Only valid for flat/near-white (or any uniform-border) backgrounds. For
cluttered photos, install rembg separately; this is deliberately not a default.
"""

import numpy as np
from PIL import Image
from scipy import ndimage


def remove_flat_background(img: Image.Image, tol: float = 18.0, fill_holes=True) -> Image.Image:
    rgb = np.asarray(img.convert("RGB"), dtype=np.float32)
    border = np.concatenate([rgb[0], rgb[-1], rgb[:, 0], rgb[:, -1]])
    bg = np.median(border, axis=0)
    close = np.linalg.norm(rgb - bg, axis=2) < tol
    lab, _ = ndimage.label(close)
    edge_labels = set(np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]]))) - {0}
    bgmask = np.isin(lab, list(edge_labels))
    fg = ~bgmask
    fg = ndimage.binary_opening(fg, iterations=1)
    if fill_holes:
        fg = ndimage.binary_fill_holes(fg)
    else:
        fg &= ~close
    alpha = ndimage.gaussian_filter(fg.astype(np.float32), 0.8)
    out = np.dstack([rgb, alpha * 255.0]).clip(0, 255).astype(np.uint8)
    return Image.fromarray(out, "RGBA")


def prepare_for_triposr(img: Image.Image, foreground_ratio: float = 0.85, size: int = 512):
    """RGBA -> square, subject scaled to `foreground_ratio`, composited on gray 0.5.

    Returns (rgb_image, rgba_cropped, info). Matches TripoSR's training convention.
    """
    if img.mode == "RGBA" and np.asarray(img)[..., 3].min() < 250:
        rgba = img  # already has a real cut-out
    else:  # RGB, or RGBA with a fully opaque alpha channel (no cut-out at all)
        rgba = remove_flat_background(img.convert("RGB"))
    a = np.asarray(rgba)[..., 3]
    ys, xs = np.nonzero(a > 127)
    if not len(ys):
        raise ValueError("empty foreground")
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    crop = rgba.crop((x0, y0, x1, y1))
    side = int(max(crop.size) / foreground_ratio)
    canvas = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    canvas.paste(crop, ((side - crop.width) // 2, (side - crop.height) // 2), crop)
    canvas = canvas.resize((size, size), Image.LANCZOS)
    arr = np.asarray(canvas, dtype=np.float32) / 255.0
    rgb = arr[..., :3] * arr[..., 3:] + (1 - arr[..., 3:]) * 0.5
    out = Image.fromarray((rgb * 255).astype(np.uint8))
    return (
        out,
        canvas,
        {
            "bbox_xyxy": [int(x0), int(y0), int(x1), int(y1)],
            "fg_ratio": foreground_ratio,
            "fg_fraction": float((a > 127).mean()),
        },
    )
