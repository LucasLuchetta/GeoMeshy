"""Experimental humanoid rig using deformed joint landmarks and normalized LBS."""

from dataclasses import dataclass

import numpy as np

# Parent-before-child order; each transform controls its outgoing segment.
HUMANOID = (
    ("pelvis", None),
    ("spine-1", "pelvis"),
    ("spine-2", "spine-1"),
    ("spine-3", "spine-2"),
    ("spine-4", "spine-3"),
    ("head", "spine-4"),
    ("l-clavicle", "spine-4"),
    ("l-shoulder", "l-clavicle"),
    ("l-elbow", "l-shoulder"),
    ("l-hand", "l-elbow"),
    ("r-clavicle", "spine-4"),
    ("r-shoulder", "r-clavicle"),
    ("r-elbow", "r-shoulder"),
    ("r-hand", "r-elbow"),
    ("l-upper-leg", "pelvis"),
    ("l-knee", "l-upper-leg"),
    ("l-ankle", "l-knee"),
    ("l-foot-1", "l-ankle"),
    ("r-upper-leg", "pelvis"),
    ("r-knee", "r-upper-leg"),
    ("r-ankle", "r-knee"),
    ("r-foot-1", "r-ankle"),
)


@dataclass(frozen=True)
class Rig:
    names: tuple
    parents: np.ndarray
    joints: np.ndarray

    @classmethod
    def from_landmarks(cls, landmarks, definition=HUMANOID):
        names = tuple(k for k, _ in definition)
        parents = np.array([-1 if p is None else names.index(p) for _, p in definition], np.int64)
        if (
            len(set(names)) != len(names)
            or np.count_nonzero(parents == -1) != 1
            or any(p >= i for i, p in enumerate(parents))
        ):
            raise ValueError("invalid hierarchy")
        pos = np.array([landmarks["joint-" + k] for k in names], float)
        if pos.shape != (len(names), 3) or not np.isfinite(pos).all():
            raise ValueError("invalid joint landmarks")
        return cls(names, parents, pos)

    def bind_matrices(self):
        m = np.repeat(np.eye(4)[None], len(self.names), axis=0)
        m[:, :3, 3] = self.joints
        return m

    def posed_matrices(self, rotations):
        unknown = set(rotations) - set(self.names)
        if unknown:
            raise ValueError("unknown pose joints: " + str(unknown))
        result = []
        for i, p in enumerate(self.parents):
            m = np.eye(4)
            m[:3, 3] = self.joints[i] if p < 0 else self.joints[i] - self.joints[p]
            if self.names[i] in rotations:
                r = np.asarray(rotations[self.names[i]], float)
                if (
                    r.shape != (3, 3)
                    or not np.isfinite(r).all()
                    or not np.allclose(r.T @ r, np.eye(3), atol=1e-6)
                    or not np.isclose(np.linalg.det(r), 1, atol=1e-6)
                ):
                    raise ValueError("pose must be a proper rotation")
                m[:3, :3] = r
            result.append(m if p < 0 else result[p] @ m)
        return np.array(result)

    def deform(self, vertices, indices, weights, rotations):
        v = np.asarray(vertices, float)
        indices, weights = np.asarray(indices), np.asarray(weights, float)
        if (
            indices.shape != weights.shape
            or indices.shape != (len(v), 4)
            or indices.dtype.kind not in "iu"
            or indices.min() < 0
            or indices.max() >= len(self.names)
            or not np.isfinite(weights).all()
            or np.any(weights < 0)
            or not np.allclose(weights.sum(1), 1, atol=1e-6)
        ):
            raise ValueError("invalid skin weights")
        matrices = self.posed_matrices(rotations) @ np.linalg.inv(self.bind_matrices())
        homo = np.column_stack((v, np.ones(len(v))))
        transformed = np.einsum("nkij,nj->nki", matrices[indices], homo)
        return np.einsum("nk,nki->ni", weights, transformed)[:, :3]


def rotation(axis, radians):
    axis = np.asarray(axis, float)
    if (
        axis.shape != (3,)
        or not np.isfinite(axis).all()
        or np.linalg.norm(axis) < 1e-12
        or not np.isfinite(radians)
    ):
        raise ValueError("invalid rotation")
    x, y, z = axis / np.linalg.norm(axis)
    k = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    return np.eye(3) + np.sin(radians) * k + (1 - np.cos(radians)) * (k @ k)


def quat(R):
    """3x3 rotation -> xyzw."""
    t = np.trace(R)
    if t > 0:
        s = np.sqrt(t + 1) * 2
        return np.array([(R[2, 1] - R[1, 2]) / s, (R[0, 2] - R[2, 0]) / s, (R[1, 0] - R[0, 1]) / s, s / 4])
    i = int(np.argmax(np.diag(R)))
    j, k = (i + 1) % 3, (i + 2) % 3
    s = np.sqrt(1 + R[i, i] - R[j, j] - R[k, k]) * 2
    q = np.zeros(4)
    q[i] = s / 4
    q[3] = (R[k, j] - R[j, k]) / s
    q[j] = (R[j, i] + R[i, j]) / s
    q[k] = (R[k, i] + R[i, k]) / s
    return q


X, Y, Z = np.array([1.0, 0, 0]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0])


def sample_tracks(rig, fn, duration, fps=30):
    n = int(round(duration * fps))
    t = np.arange(n + 1) / fps
    names = {nm: i for i, nm in enumerate(rig.names)}
    q = {i: np.zeros((n + 1, 4)) for i in range(len(rig.names))}
    for i in q:
        q[i][:] = [0, 0, 0, 1]
    for k in range(n + 1):
        rot = fn((k % n) / n if n else 0.0)
        for nm, R in rot.items():
            qq = quat(R)
            if k > 0 and (q[names[nm]][k - 1] @ qq) < 0:
                qq = -qq
            q[names[nm]][k] = qq
    return {i: (t, q[i]) for i in q if np.abs(q[i][:, :3]).max() > 1e-9}
