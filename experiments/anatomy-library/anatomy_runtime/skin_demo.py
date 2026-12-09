"""Five deterministic skin fixtures on one anatomy; not AI-generated concept art."""
import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image
import trimesh

from .anatomy_library import build
from .skin import VIEWS, camera, render, signature, bake, apply_texture

STYLES = {
    "ember": ([208,154,114], [114,35,30], [250,168,54]),
    "frost": ([180,207,220], [32,72,121], [175,230,246]),
    "forest": ([177,153,113], [38,90,56], [212,190,108]),
    "shadow": ([159,151,164], [44,40,60], [152,104,200]),
    "stone": ([128,139,144], [78,87,91], [219,209,170]),
}


def fixture(cam, rgba, depth, bounds, palette):
    """Use world coordinates, not view-dependent stripes, for consistent fixtures."""
    n = cam["size"]
    yy,xx = np.mgrid[:n,:n]
    axes = np.asarray(cam["axes"])
    p = np.stack(((xx+.5-n*.5)/cam["pixels_per_meter"]+cam["center"][0],
                  (n*.5-yy-.5)/cam["pixels_per_meter"]+cam["center"][1],
                  np.where(np.isfinite(depth),depth,0)),axis=-1) @ axes
    lo,hi = bounds
    h = (p[:,:,1]-lo[1])/(hi[1]-lo[1])
    skin,cloth,accent = (np.asarray(c,dtype=np.uint8) for c in palette)
    color = np.broadcast_to(skin,(n,n,3)).copy()
    garment = (h>.08)&(h<.84)
    color[garment] = cloth
    stripe = ((h>.49)&(h<.54))|((h>.70)&(h<.73))|((h>.12)&(h<.15))
    color[stripe] = accent
    emblem = (h>.64)&(h<.70)&(np.abs(p[:,:,0])<.05)&(p[:,:,2]>0)
    color[emblem] = accent
    out = rgba.copy()
    out[:,:,:3] = color
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out",type=Path,required=True)
    parser.add_argument("--preset",default="neutral")
    parser.add_argument("--size",type=int,default=512)
    parser.add_argument("--texture-size",type=int,default=512)
    args = parser.parse_args()
    if not 128<=args.size<=2048 or not 128<=args.texture_size<=2048:
        parser.error("sizes must be between 128 and 2048")
    scene, base = build(args.preset)
    cams = {name:camera(scene,name,args.size) for name in VIEWS}
    meta = {"schema":1,"mesh_sha256":signature(scene),"cameras":cams}
    bounds = scene.bounds
    refs = {name:render(scene,cam) for name,cam in cams.items()}
    args.out.mkdir(parents=True,exist_ok=True)
    (args.out/"cameras.json").write_text(json.dumps(meta,indent=2))
    reports = {}
    for name,palette in STYLES.items():
        out = args.out/name
        out.mkdir(exist_ok=True)
        images = {}
        for view,cam in cams.items():
            path = out/f"{view}.png"
            Image.fromarray(fixture(cam,*refs[view],bounds,palette)).save(path)
            images[view] = path
        tex,known,audit = bake(scene,meta,images,args.texture_size)
        Image.fromarray(tex).save(out/"skin.png")
        Image.fromarray(known.astype(np.uint8)*255).save(out/"confidence.png")
        target = out/"character.glb"
        apply_texture(scene.copy(),tex).export(target)
        reloaded = trimesh.load(target,force="scene",process=False)
        if reloaded.geometry["body"].visual.kind != "texture":
            raise RuntimeError("missing texture after export")
        if sum(len(m.faces) for m in reloaded.geometry.values()) != base["triangles"]:
            raise RuntimeError("triangle count changed")
        previews = out/"previews"
        previews.mkdir(exist_ok=True)
        for view in ("front","back","left","right"):
            rgba,_ = render(scene,cams[view],texture=tex)
            Image.fromarray(rgba).save(previews/f"{view}.png")
        reports[name] = audit
    (args.out/"audit.json").write_text(json.dumps({"base":base,"fixtures":reports},indent=2))


if __name__=="__main__":
    main()
