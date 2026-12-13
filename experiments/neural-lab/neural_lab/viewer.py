"""Bundle the repository's vendored Three.js into an offline inspection page."""

from base64 import b64encode
import json
from pathlib import Path


def build(path):
    vendor = Path(__file__).resolve().parents[3] / "crates/geomeshy-render/web/vendor/three"

    def module(name):
        code = (vendor / name).read_bytes().replace(b"../utils/BufferGeometryUtils.js", b"geometry-utils")
        return "data:text/javascript;base64," + b64encode(code).decode()

    imports = {
        "three": module("three.module.js"),
        "geometry-utils": module("addons/utils/BufferGeometryUtils.js"),
        "loader": module("addons/loaders/GLTFLoader.js"),
    }
    html = Path(__file__).with_name("viewer.html").read_text(encoding="utf-8-sig")
    html = html.replace("@IMPORTS@", json.dumps(imports))
    html = html.replace("@LICENSE@", (vendor / "LICENSE.txt").read_text(encoding="utf8"))
    html = html.replace("@GLB@", b64encode(path.read_bytes()).decode())
    path.with_suffix(".html").write_text(html, encoding="utf8")
