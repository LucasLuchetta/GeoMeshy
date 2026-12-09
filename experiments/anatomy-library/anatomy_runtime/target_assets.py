"""Topology-bound sparse morph assets; no third-party code or geometry bundled."""
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import re

import numpy as np
from scipy.spatial import cKDTree


def topology_id(vertices, faces):
    v = np.asarray(vertices, dtype="<f8")
    f = np.asarray(faces)
    if v.ndim != 2 or v.shape[1] != 3 or not len(v) or not np.isfinite(v).all():
        raise ValueError("invalid vertices")
    if f.ndim != 2 or f.shape[1] != 3 or f.dtype.kind not in "iu" or not len(f):
        raise ValueError("invalid faces")
    if f.min() < 0 or f.max() >= len(v):
        raise ValueError("face index outside topology")
    h = hashlib.sha256(b"geomeshy-topology-v1")
    for a in (v, np.asarray(f, dtype="<i8")):
        h.update(np.asarray(a.shape, dtype="<i8").tobytes())
        h.update(np.ascontiguousarray(a).tobytes())
    return h.hexdigest()


def sparse_delta(rows, count):
    result = np.zeros((count, 3), dtype=np.float64)
    seen = set()
    for row in rows:
        if not isinstance(row, (tuple, list)) or len(row) != 4:
            raise ValueError("expected index and xyz displacement")
        i, *d = row
        if type(i) is not int or not 0 <= i < count or i in seen:
            raise ValueError("invalid or duplicate vertex index")
        if any(type(x) not in (int, float) for x in d) or not np.isfinite(d).all():
            raise ValueError("nonfinite or invalid displacement")
        seen.add(i)
        result[i] = d
    return result


def parse_makehuman_target(text, count, scale=1.0):
    """Parse indexed text displacement data only; caller establishes source mesh and units."""
    if not np.isfinite(scale) or scale <= 0:
        raise ValueError("invalid scale")
    rows = []
    for line in text.splitlines():
        fields = line.split("#", 1)[0].split()
        if not fields:
            continue
        if len(fields) != 4:
            raise ValueError("invalid target line")
        rows.append([int(fields[0]), *(float(x)*scale for x in fields[1:])])
    return sparse_delta(rows, count)


def encode_delta(delta):
    d = np.asarray(delta, dtype=float)
    if d.ndim != 2 or d.shape[1] != 3 or not np.isfinite(d).all():
        raise ValueError("invalid delta")
    return [[int(i), *d[i].tolist()] for i in np.flatnonzero(np.any(d != 0, axis=1))]


def masked(delta, mask):
    d, m = np.asarray(delta, float), np.asarray(mask, float)
    if d.ndim != 2 or d.shape[1] != 3 or m.shape != (len(d),) or not np.isfinite(d).all() or not np.isfinite(m).all() or np.any((m < 0) | (m > 1)):
        raise ValueError("invalid anatomical mask")
    return d*m[:, None]


def mirror(vertices, delta, tolerance=1e-5):
    v, d = np.asarray(vertices, float), np.asarray(delta, float)
    if v.shape != d.shape or v.ndim != 2 or v.shape[1] != 3 or not np.isfinite(v).all() or not np.isfinite(d).all() or not np.isfinite(tolerance) or tolerance <= 0:
        raise ValueError("invalid mirror input")
    # Collapse coincident vertices only if their displacements agree.
    unique, first, inv = np.unique(v, axis=0, return_index=True, return_inverse=True)
    inv = inv.reshape(-1)
    if not np.allclose(d, d[first[inv]], atol=1e-9, rtol=0):
        raise ValueError("inconsistent seam displacements")
    reflection = np.array([-1., 1., 1.])
    distance, index = cKDTree(unique).query(v*reflection)
    if np.any(distance > tolerance):
        raise ValueError("mesh is not symmetric within tolerance")
    return d[first[index]]*reflection


def landmark_alignment(source, destination):
    """Least-squares proper similarity transform (source -> destination)."""
    x, y = np.asarray(source, float), np.asarray(destination, float)
    if x.shape != y.shape or x.ndim != 2 or x.shape[1] != 3 or len(x) < 4 or not np.isfinite(x).all() or not np.isfinite(y).all():
        raise ValueError("invalid landmarks")
    xc, yc = x-x.mean(0), y-y.mean(0)
    if np.linalg.matrix_rank(xc) < 3 or np.linalg.matrix_rank(yc) < 3:
        raise ValueError("landmarks must span 3D")
    u, s, vt = np.linalg.svd(xc.T @ yc)
    sign = np.ones(3)
    if np.linalg.det(u @ vt) < 0:
        sign[-1] = -1
    rotation = (u*sign) @ vt
    scale = float((s*sign).sum() / np.sum(xc*xc))
    if scale <= 0:
        raise ValueError("invalid landmark scale")
    matrix = scale*rotation
    translation = y.mean(0)-x.mean(0) @ matrix
    residual = float(np.sqrt(np.mean(np.sum((x @ matrix+translation-y)**2, axis=1))))
    return matrix, translation, residual


def transfer_nearest(source_vertices, source_delta, destination_vertices, *, max_distance, alignment=None):
    """Baseline cross-topology transfer. Reject unmatched vertices; not surface fitting."""
    s, d, t = map(lambda a: np.asarray(a, float), (source_vertices, source_delta, destination_vertices))
    if s.shape != d.shape or any(a.ndim != 2 or a.shape[1] != 3 or not len(a) or not np.isfinite(a).all() for a in (s,d,t)):
        raise ValueError("invalid transfer arrays")
    if not np.isfinite(max_distance) or max_distance <= 0:
        raise ValueError("invalid distance threshold")
    if alignment is not None:
        matrix, translation, _ = alignment
        s, d = s @ matrix+translation, d @ matrix
    unique, first, inv = np.unique(s, axis=0, return_index=True, return_inverse=True)
    if not np.allclose(d, d[first[inv.reshape(-1)]], atol=1e-9, rtol=0):
        raise ValueError("inconsistent source seams")
    distance, index = cKDTree(unique).query(t)
    if np.any(distance > max_distance):
        raise ValueError("unmatched destination vertices")
    return d[first[index]], {"max_distance": float(distance.max()), "rms_distance": float(np.sqrt(np.mean(distance**2))), "method": "nearest_vertex"}


@dataclass(frozen=True)
class TargetAsset:
    name: str
    topology: str
    source: str
    license: str
    category: str
    positive: np.ndarray
    negative: np.ndarray

    @classmethod
    def load(cls, path, vertices, faces):
        data = json.loads(Path(path).read_text(encoding="utf-8"))
        if data.get("schema") != 1 or data.get("topology") != topology_id(vertices, faces):
            raise ValueError("asset topology mismatch")
        for key in ("name", "source", "license", "category"):
            if not isinstance(data.get(key), str) or not data[key].strip():
                raise ValueError("missing asset metadata: "+key)
        if not re.fullmatch(r"[a-z][a-z0-9_]*", data["name"]):
            raise ValueError("invalid target name")
        pos = sparse_delta(data["positive"], len(vertices))
        neg = sparse_delta(data["negative"], len(vertices))
        for d in (pos, neg):
            d.setflags(write=False)
        return cls(data["name"], data["topology"], data["source"], data["license"], data["category"], pos, neg)

    def write(self, path):
        data = {"schema": 1, "name": self.name, "topology": self.topology,
                "source": self.source, "license": self.license, "category": self.category,
                "positive": encode_delta(self.positive), "negative": encode_delta(self.negative)}
        Path(path).write_text(json.dumps(data, separators=(",", ":"), allow_nan=False)+"\n", encoding="utf-8")
