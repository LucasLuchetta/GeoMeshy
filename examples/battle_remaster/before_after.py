#!/usr/bin/env python3
"""Before and after, move by move: the original, then the same move of remaster.rhai with shake, speed lines and impact frames.

before_after.py ORIGINAL.mp4 FRAMES_DIR out.mp4 [960x540]
Needs numpy, Pillow and ffmpeg. No text, no sound."""
import math
import subprocess
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

FPS = 24
SHOTS = [.50, .90, 1.15, .70, .40, .80, 1.00, .50, .50, 1.05, .70, .55, 1.00, 1.10]
TILT = [-4, 5, -3, 0, 5, -4, 5, 0, -5, 4, 0, -5, 6, 0]
# Second in the original, seconds, our shots, first and last crop of the original (x, y, width).
MOVES = [(13.25, 1.6, [0, 1, 2, 3], ((130, 155, 919), (230, 290, 672))), (17.45, 1.6, [4, 5, 6, 7], ((40, 155, 919), (150, 290, 672))),
         (23.70, 1.3, [8, 9, 10], ((0, 155, 919), (0, 236, 760))), (25.25, 1.3, [11, 12, 13], ((0, 155, 919), (60, 236, 760)))]
# When it hits (shot, seconds into it), strength, center in the picture from 0 to 1, impact frames.
HITS = [(1, .43, 1.0, (.60, .50), 2), (5, .17, .6, (.5, .5), 0), (6, .35, 1.0, (.5, .5), 2), (8, .40, .7, (.45, .8), 0), (12, .32, 1.1, (.5, .45), 2)]
RUSH = [2]  # Shots with lines of speed all the way.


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


def ours(im, shot, u, i):
    """One of our frames, finished: u seconds into its shot."""
    w, h = im.size
    rng = np.random.default_rng(i)
    turn = TILT[shot] * (1 - .35 * u / SHOTS[shot])
    k, center, blow, flat = 1 + abs(math.radians(turn)) * 1.75, (.5, .5), 0.0, None
    for s, at, power, where, frames in HITS:
        q = u - at
        if shot == s and q >= -1e-6:
            blow, center = power * math.exp(-q * 7), where
            if int(q * FPS + 1e-3) < frames:
                flat = int(q * FPS + 1e-3)
    # Closer on the hit, and a cut lands with a short push.
    k *= 1 + .10 * blow + .14 * math.exp(-u * 13)
    im = zoom(im, center, k, turn, rng.uniform(-1, 1, 2) * w * .015 * blow)
    if blow > .25:
        # Blur away from the hit, strongest on it.
        im = Image.fromarray((sum(np.asarray(zoom(im, center, 1 + .018 * blow * j), np.float32) for j in range(6)) / 6).astype(np.uint8))
    x = grade(np.asarray(im, np.float32) / 255)
    if blow > .15:
        d = int(round(w * .004 * blow))
        x = np.dstack([np.roll(x[..., 0], d, 1), x[..., 1], np.roll(x[..., 2], -d, 1)])
        x = x + (1 - x) * lines(w, h, center, i // 2, 80, .25) * min(1, blow) * .6
    if shot in RUSH:
        x = x + (1 - x) * lines(w, h, (.5, .5), i // 2, 60, .34) * .4
    if flat is not None:
        # Two inks, turned over at each frame, as hand-drawn blows have.
        ink = np.clip((x @ np.array([.3, .59, .11], np.float32) - .34) * 9, 0, 1)[..., None]
        ink = np.maximum(ink, lines(w, h, center, 77 + flat, 150, .15))
        dark, light = [((.03, .02, .08), (1, 1, 1)), ((1, .97, .92), (.55, .05, .02))][flat % 2]
        x = np.array(dark, np.float32) * (1 - ink) + np.array(light, np.float32) * ink
    return Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8))


def before(path, size, u, long, box):
    """The original, closing in on the fighters; box: first and last crop (x, y, width)."""
    k = u / long
    k = k * k * (3 - 2 * k)
    x, y, w = (a + (b - a) * k for a, b in zip(*box))
    return Image.open(path).convert("RGB").resize(size, Image.LANCZOS, (x, y, x + w, y + w * 9 / 16))


def pixels(im, n):
    """Coarse squares, n across."""
    w, h = im.size
    return im.resize((n, n * h // w), Image.BOX).resize((w, h), Image.NEAREST)


def slash(a, b, k):
    """b cuts over a along a tilted line with a hot edge; k from 0 to 1."""
    w, h = a.size
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    d = xx - .45 * (h / 2 - yy) - (-.35 * w + 1.7 * w * k)
    a, b = np.asarray(a, np.float32) / 255, np.asarray(b, np.float32) / 255
    x = np.where((d < 0)[..., None], b, a)
    glow = np.exp(-np.abs(d) / (w * .012))[..., None]
    x = x + (1 - x) * glow * np.array([1, .82, .55], np.float32)
    return Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8))


def plan():
    """One entry for each frame of the cut: (kind, move, second in the original, shot, second in it, number of our frame, blend)."""
    out, start = [], 0
    for m, (at, long, shots, box) in enumerate(MOVES):
        n = round(long * FPS)
        for i in range(n):
            out.append(("old", m, i / FPS, None, 0, 0, i))
        first = True
        for s in shots:
            for i in range(round((start + SHOTS[s]) * FPS) - round(start * FPS)):
                g = round(start * FPS) + i
                out.append(("cut" if first and i < 5 else "new", m, long, s, i / FPS, g, i))
            start += SHOTS[s]
            first = False
        if m < len(MOVES) - 1:
            for j in range(1, 5):
                kind, *rest = out[-j]
                out[-j] = ("out", *rest[:-1], j)
    return out


def frame(job):
    (kind, m, t, shot, u, g, j), i, src, old, size = job
    at, long, _, box = MOVES[m]
    if kind != "new" and kind != "out":
        n = min(round((at + t) * 30), 10 ** 6) + 1
        a = before(old / f"{n:05d}.png", size, t, long, box)
        if kind == "old":
            return (pixels(a, [40, 72, 128][j]) if j < 3 and m else a).tobytes()
    im = ours(Image.open(src / f"{g:05d}.png").convert("RGB").resize(size, Image.LANCZOS), shot, u, i)
    if kind == "cut":
        im = slash(a, im, (j + 1) / 6)
    if kind == "out":
        im = pixels(im, [32, 56, 96, 160][j - 1])
    return im.tobytes()


def main():
    video, src, out = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    size = tuple(int(v) for v in (sys.argv[4] if len(sys.argv) > 4 else "960x540").split("x"))
    with tempfile.TemporaryDirectory() as tmp, ProcessPoolExecutor(4) as pool:
        old = Path(tmp)
        subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-i", video, "-r", "30", str(old / "%05d.png")], check=True)
        jobs = [(p, i, src, old, size) for i, p in enumerate(plan())]
        ff = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{size[0]}x{size[1]}", "-r", str(FPS), "-i", "-", "-an", "-c:v", "libx264", "-crf", "19", "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(out)], stdin=subprocess.PIPE)
        for data in pool.map(frame, jobs, chunksize=4):
            ff.stdin.write(data)
    # Only now: a worker still alive would hold the pipe open.
    ff.stdin.close()
    sys.exit(ff.wait())


if __name__ == "__main__":
    main()
