"""Generate six actual anatomies and a common-scale clay comparison."""
import argparse
import json
from pathlib import Path

import trimesh
from PIL import Image, ImageDraw

from .morph_engine import MorphEngine
from .morph_glb import export_glb
from .skin import camera, render, guides

PRESETS = ("athlete", "titan", "slender", "stocky", "elf", "dwarf")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--size", type=int, default=256)
    args = p.parse_args()
    if not 128 <= args.size <= 1024:
        p.error("size must be in [128,1024]")
    args.out.mkdir(parents=True, exist_ok=True)
    e = MorphEngine()
    report, scenes = {}, {}
    combined = trimesh.Scene()
    for name in PRESETS:
        w = e.weights(name)
        blob, _ = export_glb(e, w)
        (args.out / (name + ".glb")).write_bytes(blob)
        scene, audit = e.scene(w)
        report[name] = audit
        scenes[name] = scene
        for part, mesh in scene.geometry.items():
            combined.add_geometry(mesh.copy(), geom_name=name+"_"+part)
        guides(scene, args.out / name, size=args.size)
    cams = {view: camera(combined, view, args.size) for view in ("front", "right")}
    tile = args.size
    sheet = Image.new("RGB", (tile*len(PRESETS), (tile+24)*2), "#28303a")
    draw = ImageDraw.Draw(sheet)
    for col, name in enumerate(PRESETS):
        for row, (view, cam) in enumerate(cams.items()):
            rgba, _ = render(scenes[name], cam)
            img = Image.fromarray(rgba)
            origin = (col*tile, row*(tile+24))
            sheet.paste(img, origin, img)
            draw.text((origin[0]+8, origin[1]+tile+4), name+" / "+view, fill="white")
    sheet.save(args.out / "comparison.png")
    (args.out / "comparison_cameras.json").write_text(json.dumps(cams, indent=2))
    (args.out / "audit.json").write_text(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
