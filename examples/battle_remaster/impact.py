#!/usr/bin/env python3
"""Finish of trailer.rhai: shake, tilt, speed lines, impact frames, grade and titles.

impact.py FRAMES_DIR out.mp4 [--size 960x540] [--at 1.2,3.4 -> stills beside out.mp4]
Times are seconds of the film. Needs numpy, Pillow and ffmpeg."""
import math
import subprocess
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

FPS = 24
FONT = "/usr/share/fonts/opentype/inter/Inter-BlackItalic.otf"
SHOTS = [1.0, 1.0, .75, .60, 1.05, .85, .38, .38, .70, .65, .85, .45, .60, .95, .60, .60, 1.10, .60, 1.60, 2.20]
TILT = [-4, 4, 0, 5, -5, 4, -7, 7, -6, 5, -6, 6, -3, 5, -5, 5, 0, -6, 0, 0]
CUTS = [sum(SHOTS[:i]) for i in range(len(SHOTS) + 1)]
# When it hits (shot, seconds into it), strength, center in the picture from 0 to 1, impact frames.
HITS = [(3, .28, .7, (.40, .75), 0), (5, .17, 1.0, (.55, .45), 3), (6, .15, .6, (.78, .5), 0), (7, .13, .6, (.55, .5), 0),
        (8, .27, .9, (.50, .5), 2), (10, .09, 1.0, (.42, .45), 3), (11, .20, .6, (.5, .5), 0), (13, .20, 1.0, (.50, .5), 3),
        (16, .06, .8, (.5, .55), 0), (18, .32, 1.6, (.5, .5), 4)]
RUSH = [4, 9]  # Shots with lines of speed all the way.
WORDS = [(0, .15, "FOGO", (255, 120, 30)), (1, .15, "GELO", (90, 215, 255))]


def lines(w, h, center, seed, n, inner, white=True):
    """Wedges that point at the center and leave it clear."""
    rng = np.random.default_rng(seed)
    im = Image.new("L", (w * 2, h * 2), 0)
    d = ImageDraw.Draw(im)
    cx, cy, far = center[0] * w * 2, center[1] * h * 2, w * 2.6
    for a in rng.uniform(0, 2 * math.pi, n):
        r, half = inner * w * 2 * rng.uniform(.8, 1.5), rng.uniform(.002, .011)
        p = lambda ang, q: (cx + math.cos(ang) * q, cy + math.sin(ang) * q)
        d.polygon([p(a, r), p(a - half, far), p(a + half, far)], fill=int(rng.uniform(130, 255)))
    return np.asarray(im.resize((w, h), Image.LANCZOS), np.float32)[..., None] / 255


def zoom(im, center, k, turn=0.0, shift=(0, 0)):
    """Closer by k around the center, turned by degrees."""
    w, h = im.size
    a, cx, cy = math.radians(turn), center[0] * w, center[1] * h
    c, s = math.cos(a) / k, math.sin(a) / k
    x, y = cx + shift[0], cy + shift[1]
    return im.transform((w, h), Image.AFFINE, (c, s, cx - c * x - s * y, -s, c, cy + s * x - c * y), Image.BICUBIC)


def grade(x):
    """Deep violet shadows, warm lights, more color."""
    y = x @ np.array([.3, .59, .11], np.float32)
    x = y[..., None] + (x - y[..., None]) * 1.18
    x = np.clip(x, 0, 1)
    x = x * x * (3 - 2 * x) * .45 + x * .55
    low = (1 - np.clip(y * 2.2, 0, 1))[..., None]
    return np.clip(x + low * np.array([.010, -.004, .040], np.float32), 0, 1)


def title(w, h, word, color, u, size, y):
    """A word that slams in: big, then in place."""
    k = 1 + 1.6 * math.exp(-u * 16)
    font = ImageFont.truetype(FONT, int(size * h * k))
    layer = Image.new("RGBA", (w, h))
    ImageDraw.Draw(layer).text((w / 2, y * h), word, font=font, anchor="mm", fill=(255, 255, 255, 255), stroke_width=max(2, h // 130), stroke_fill=(*color, 255))
    halo = layer.filter(ImageFilter.GaussianBlur(h / 34))
    return Image.alpha_composite(halo, layer)


def frame(i, src, size):
    t, (w, h) = i / FPS, size
    shot = max(n for n in range(len(SHOTS)) if CUTS[n] <= t + 1e-6)
    im = Image.open(src).convert("RGB").resize(size, Image.LANCZOS)
    u, long = t - CUTS[shot], SHOTS[shot]
    rng = np.random.default_rng(i)
    # A tilted picture has to cover the corners.
    turn = TILT[shot] * (1 - .35 * u / long)
    k, center, shift, blow, flat = 1 + abs(math.radians(turn)) * 1.75, (.5, .5), np.zeros(2), 0.0, None
    snap = math.exp(-u * 13)
    for s, at, power, where, frames in HITS:
        q = t - CUTS[s] - at
        if shot == s and q >= -1e-6:
            blow = power * math.exp(-q * 6.5)
            n = int(q * FPS + 1e-3)
            if n < frames:
                flat = (n, where)
            center = where
    shift = rng.uniform(-1, 1, 2) * w * .017 * blow
    k *= 1 + .10 * blow + .16 * snap * (shot > 0)
    im = zoom(im, center, k, turn, shift)
    if blow > .25:
        # Blur away from the hit, strongest on it.
        x = sum(np.asarray(zoom(im, center, 1 + .018 * blow * j), np.float32) for j in range(6)) / 6
        im = Image.fromarray(x.astype(np.uint8))
    x = grade(np.asarray(im, np.float32) / 255)
    if blow > .15:
        d = int(round(w * .005 * blow))
        x = np.dstack([np.roll(x[..., 0], d, 1), x[..., 1], np.roll(x[..., 2], -d, 1)])
        x = x + (1 - x) * lines(w, h, center, i // 2, 90, .23) * min(1, blow) * .75
    if shot in RUSH:
        x = x + (1 - x) * lines(w, h, (.5, .5), i // 2, 70, .32) * .5
    if flat:
        # Drawn by hand in anime: two inks, turned over at each frame.
        n, where = flat
        y = x @ np.array([.3, .59, .11], np.float32)
        ink = np.clip((y - .40) * 9, 0, 1)[..., None]
        rays = lines(w, h, where, 77 + n, 150, .15)
        ink = np.maximum(ink, rays)
        dark, light = [((.03, .02, .08), (1, 1, 1)), ((1, .97, .92), (.55, .05, .02)), ((.02, .02, .07), (.62, .93, 1)), ((1, 1, 1), (.05, .03, .10))][n % 4]
        x = np.array(dark, np.float32) * (1 - ink) + np.array(light, np.float32) * ink
    elif shot > 0 and u < 1.5 / FPS:
        x = x + (1 - x) * .35
    im = Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8)).convert("RGBA")
    for s, at, word, color in WORDS:
        if shot == s and u >= at:
            im = Image.alpha_composite(im, title(w, h, word, color, u - at, .24, .80))
    if shot == len(SHOTS) - 1 and u > .25:
        im = Image.alpha_composite(im, title(w, h, "FOGO × GELO", (190, 40, 60), u - .25, .19, .33))
    im = im.convert("RGB")
    left = CUTS[-1] - t
    return Image.blend(Image.new("RGB", size), im, min(1.0, left / .35, .3 + t / .2))


def main():
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    opts = dict(zip(sys.argv[3::2], sys.argv[4::2]))
    size = tuple(int(v) for v in opts.get("--size", "960x540").split("x"))
    if "--at" in opts:
        for t in opts["--at"].split(","):
            i = round(float(t) * FPS)
            frame(i, src / f"{i:05d}.png", size).save(out.with_name(f"{out.stem}_{i:05d}.png"))
        return
    files = sorted(src.glob("[0-9]*.png"))
    want = round(CUTS[-1] * FPS)
    if abs(len(files) - want) > 2:
        sys.exit(f"{len(files)} frames in {src}, {want} expected")
    from concurrent.futures import ProcessPoolExecutor
    ff = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{size[0]}x{size[1]}", "-r", str(FPS), "-i", "-", "-an", "-c:v", "libx264", "-crf", "19", "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(out)], stdin=subprocess.PIPE)
    with ProcessPoolExecutor(4) as pool:
        for im in pool.map(frame, range(len(files)), files, [size] * len(files), chunksize=4):
            ff.stdin.write(im.tobytes())
    ff.stdin.close()
    sys.exit(ff.wait())


if __name__ == "__main__":
    main()
