"""Run the native triangle test on indexed geometry before UV seam duplication."""

from contextlib import contextmanager
import struct
import subprocess

import numpy as np


@contextmanager
def checker(exe, v, f):
    with subprocess.Popen([str(exe)], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as proc:
        proc.stdin.write(struct.pack("<II", len(v), len(f)))
        proc.stdin.write(np.asarray(f, "<u4").tobytes())

        def check(vertices):
            if vertices.shape != v.shape or not np.isfinite(vertices).all():
                raise ValueError("Bad frame")
            proc.stdin.write(np.asarray(vertices, "<f4").tobytes())
            proc.stdin.flush()
            count, a, b = map(int, proc.stdout.readline().split())
            return count, a, b

        try:
            yield check
        finally:
            proc.stdin.close()
            if proc.wait():
                raise RuntimeError("Contact check failed")
