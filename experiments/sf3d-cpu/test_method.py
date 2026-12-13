"""Small offline checks. No SF3D weights or network required."""

import numpy as np
import pytest
import trimesh
from export import export
from PIL import Image
from reconstruct import prepare


def test_centered_cutout(tmp_path):
    path = tmp_path / "source.png"
    im = Image.new("RGBA", (80, 120))
    im.paste("white", (10, 10, 50, 110))
    im.save(path)
    square = prepare(path)
    assert square.size == (116, 116)
    assert square.getchannel("A").getbbox() == (38, 8, 78, 108)


@pytest.mark.parametrize(
    "mode,color", [("RGB", "black"), ("RGBA", "white"), ("RGBA", (0, 0, 0, 0))]
)
def test_invalid_input(tmp_path, mode, color):
    path = tmp_path / "invalid.png"
    Image.new(mode, (32, 32), color).save(path)
    with pytest.raises(ValueError):
        prepare(path)


def test_budget_and_round_trip(tmp_path):
    sphere = trimesh.creation.icosphere(subdivisions=2)
    sphere.visual.vertex_colors = [140, 60, 55, 255]
    sphere.export(tmp_path / "raw.ply")
    Image.new("RGBA", (64, 64), "green").save(tmp_path / "input.png")
    report = export(tmp_path, 160, 1.75)
    folder = tmp_path / "budget-160"
    model = trimesh.load(folder / "model.glb", force="mesh", process=False)
    assert 0 < len(model.faces) == report["triangles"] <= 160
    assert np.isclose(model.extents[1], 1.75)
    assert model.visual.material.baseColorTexture.size == (512, 512)
    assert Image.open(folder / "review.png").size == (2048, 512)
    with pytest.raises(ValueError):
        export(tmp_path, 0, 1.75)
