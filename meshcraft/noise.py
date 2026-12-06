"""Seeded value noise and fBm, vectorized. Deterministic: same seed, same world."""
from __future__ import annotations

import numpy as np


def _hash(ix, iy, seed):
    h = (ix * 374761393 + iy * 668265263 + seed * 2147483647) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFFFF) / float(0xFFFFFF)


def value(x, y, seed=0):
    x, y = np.asarray(x, float), np.asarray(y, float)
    ix, iy = np.floor(x).astype(np.int64), np.floor(y).astype(np.int64)
    fx, fy = x - ix, y - iy
    ux, uy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    a, b = _hash(ix, iy, seed), _hash(ix + 1, iy, seed)
    c, d = _hash(ix, iy + 1, seed), _hash(ix + 1, iy + 1, seed)
    return a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy


def fbm(x, y, seed=0, octaves=5, lacunarity=2.0, gain=0.5):
    """Fractal noise in [0, 1)."""
    x, y = np.asarray(x, float), np.asarray(y, float)
    tot, amp, norm = 0.0, 0.5, 0.0
    for o in range(octaves):
        tot = tot + amp * value(x, y, seed + o * 101)
        norm += amp
        x, y, amp = x * lacunarity + 17.3, y * lacunarity + 9.1, amp * gain
    return tot / norm


class Rng:
    """Small seeded RNG with the helpers procedural code needs."""

    def __init__(self, seed):
        self.r = np.random.default_rng(seed)

    def f(self):
        return float(self.r.random())

    def range(self, a, b):
        return a + (b - a) * self.f()

    def pick(self, seq):
        return seq[int(self.r.integers(len(seq)))]
