from pathlib import Path
import shutil
import subprocess

import numpy as np
from PIL import Image
import pytest
import trimesh

from neural_lab import bake, bind, frames, glbio, refine, review, rig, validation
from neural_lab.finish import profile_for
from neural_lab.memwatch import MemoryGuard, MemoryLimitExceeded


def test_scale_and_frame():
    v = np.array([[0.2, -0.3, 0.5], [-0.2, 0.3, -0.5]])
    p, info = frames.to_geo(v)
    np.testing.assert_allclose(frames.from_geo(p, info), v, atol=1e-6)
    assert p[0, 2] > 0 and p[0, 1] == 1.75


def test_compact_controls():
    points = np.array([[0.0, 0.9, 0.1], [0.0, 0.2, 0.2]])
    row = dict(source=points[0], target=[0.0, 0.905, 0.15], radius=0.1)
    result = refine.deform(points, [row])
    np.testing.assert_allclose(result[0], row["target"])
    np.testing.assert_equal(result[1], points[1])
    with pytest.raises(ValueError):
        refine.deform(points, [dict(row, radius=0)])


def test_budget_and_open_mesh():
    m = trimesh.creation.icosphere(subdivisions=2)
    for f, n in [(m.faces, 100), (m.faces[:-1], 320)]:
        with pytest.raises(ValueError):
            refine.check_mesh(m.vertices, f, n)
    assert refine.check_mesh(m.vertices, m.faces, 320)["watertight"]


def test_top_four():
    j, w = bind.pack(np.array([[0.1, 0.01, 0.03, 0.5, 0.25, 0.11]]))
    assert j.tolist() == [[3, 4, 5, 0]]
    np.testing.assert_allclose(w.sum(1), 1.0)
    with pytest.raises(ValueError):
        bind.pack(np.zeros((1, 6)))


def test_projection_rejects_occluded_points_and_enclosed_background():
    data = np.full((96, 96, 3), 255, np.uint8)
    data[8:88, 8:88] = [130, 70, 50]
    data[41:57, 41:57] = 255
    ref = bake.reference(Image.fromarray(data), np.array([[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]]))
    pts = np.array([[0.0, 0.5, 0.1], [0.3, 0.5, 0.1], [0.3, 0.5, -0.1]])
    _, weight, _ = bake.project(ref, pts, np.tile([0, 0, 1], (3, 1)), np.array([1, 1, 0]))
    np.testing.assert_allclose(weight, [0.0, 1.0, 0.0])


def test_memory_ceiling():
    with MemoryGuard(0) as guard, pytest.raises(MemoryLimitExceeded):
        guard.check()


def test_atlas_and_replay(tmp_path):
    m = trimesh.creation.icosphere(subdivisions=1)
    m.visual.vertex_colors = np.tile([150, 70, 30, 255], (len(m.vertices), 1))
    v, f = m.vertices, m.faces
    image = Image.new("RGB", (64, 64), "white")
    image.paste("brown", (6, 6, 58, 58))
    with MemoryGuard(1) as guard:
        b = bake.bake(v, f, v, m, image, 128, guard, {})
    gl = glbio.GLB()
    mat = gl.material("test", gl.image(b["albedo"]), gl.image(b["normal"]))
    vm = b["vm"]
    node = gl.mesh(
        "test",
        v[vm],
        b["faces"],
        b["normals"],
        uv=b["uv"],
        material=mat,
        joints=np.zeros((len(vm), 4), np.uint16),
        weights=np.tile([1.0, 0, 0, 0], (len(vm), 1)),
    )
    r = rig.Rig(("head",), np.array([-1]), np.zeros((1, 3)))
    base = gl.skeleton(r.names, r.parents, r.joints, node)
    gl.animation(
        "turn",
        base,
        rig.sample_tracks(r, lambda x: {"head": rig.rotation(rig.Y, np.sin(x * 2 * np.pi))}, 80 / 24, 24),
    )
    path = tmp_path / "turn.glb"
    gl.save(path)
    doc, a, _, _, acc = review.read(path)
    posed = list(review.frames(doc, a, acc))
    assert len(posed) == 81 and len(vm) > len(v)
    np.testing.assert_allclose(posed[-1], v[vm], atol=1e-6)
    assert np.linalg.norm(posed[20] - posed[0]) > 1


def test_both_profiles():
    for width, expected in [(0.11, 0.107), (0.28, 0.22)]:
        m = trimesh.Trimesh([[0, 0, 0], [width, 0.45, 0], [-width, 0.45, 0], [0, 1, 0]], process=False)
        assert profile_for(m)["shoulder"] == expected


def test_contact_protocol(tmp_path):
    if not shutil.which("rustc"):
        pytest.skip("rustc unavailable")
    exe = tmp_path / "contacts.exe"
    subprocess.run(
        ["rustc", "--edition=2021", str(Path(__file__).resolve().parents[1] / "contacts.rs"), "-o", str(exe)],
        check=True,
    )
    v = np.array([[0.0, 0, 0], [1, 0, 0], [0, 1, 0], [0.1, 0.1, -1], [0.1, 0.1, 1], [0.2, 0.2, 1]])
    with validation.checker(exe, v, [[0, 1, 2], [3, 4, 5]]) as check:
        assert check(v)[0] == 1
        v[3:, 0] += 2
        assert check(v)[0] == 0


def test_separated_arms_follow_surface_paths():
    from skimage.measure import marching_cubes

    # A connected dummy with narrow air gaps between the hands and hips.
    x, y, z = np.mgrid[-0.42:0.42:0.01, -0.03:1.04:0.01, -0.2:0.21:0.01]
    torso = (abs(x) < 0.18) & (y > 0.26) & (y < 0.81) & (abs(z) < 0.12)
    shoulders = (abs(x) < 0.31) & (y > 0.65) & (y < 0.76) & (abs(z) < 0.08)
    arms = (abs(abs(x) - 0.27) < 0.06) & (y > 0.35) & (y < 0.7) & (abs(z) < 0.056)
    legs = (abs(abs(x) - 0.1) < 0.07) & (y > 0) & (y < 0.36) & (abs(z) < 0.095)
    head = x * x + (y - 0.86) ** 2 + z * z < 0.135**2
    v, f, _, _ = marching_cubes((torso | shoulders | arms | legs | head).astype(float), 0.5)
    v = v * 0.01 - [0.42, 0.03, 0.2]
    m = trimesh.Trimesh(v, f, process=False)
    skeleton, raw = bind.fit(v, f, profile_for(m))
    j, w = bind.pack(raw)
    posed = skeleton.deform(v, j, w, {"l-elbow": rig.rotation(rig.X, -0.8)})
    left = (v[:, 0] > 0.21) & (v[:, 1] < 0.4)
    trunk = (abs(v[:, 0]) < 0.18) & (v[:, 1] < 0.5)
    assert len(skeleton.names) == 22
    assert np.linalg.norm(posed[left] - v[left], axis=1).mean() > 0.09
    np.testing.assert_allclose(posed[trunk], v[trunk], atol=1e-6)
