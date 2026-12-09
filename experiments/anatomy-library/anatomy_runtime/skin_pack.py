"""Portable skin packs, bound to the anatomy UV layout instead of its proportions."""
import argparse
import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image
import trimesh

from .anatomy_library import build
from .skin import apply_texture, body_uv, camera, render


def layout_id(scene):
    mesh=scene.geometry["body"]
    h=hashlib.sha256()
    h.update(np.asarray(mesh.faces,dtype="<i8").tobytes())
    h.update(np.asarray(body_uv(scene),dtype="<f8").tobytes())
    return h.hexdigest()


def create_pack(scene,texture,out):
    out=Path(out)
    out.mkdir(parents=True,exist_ok=True)
    texture=np.asarray(texture)
    if texture.ndim!=3 or texture.shape[2]!=3 or texture.dtype!=np.uint8:
        raise ValueError("texture must be RGB uint8")
    path=out/"basecolor.png"
    Image.fromarray(texture).save(path)
    meta={"schema":1,"layout_sha256":layout_id(scene),
          "basecolor_sha256":hashlib.sha256(path.read_bytes()).hexdigest(),
          "width":texture.shape[1],"height":texture.shape[0],
          "body_only":True}
    (out/"skin.json").write_text(json.dumps(meta,indent=2))
    return meta


def read_pack(scene,path):
    path=Path(path)
    meta=json.loads((path/"skin.json").read_text())
    if meta["schema"]!=1 or meta["layout_sha256"]!=layout_id(scene):
        raise ValueError("incompatible UV layout")
    raw=path/"basecolor.png"
    if hashlib.sha256(raw.read_bytes()).hexdigest()!=meta["basecolor_sha256"]:
        raise ValueError("skin texture hash mismatch")
    with Image.open(raw) as img:
        tex=np.asarray(img.convert("RGB"))
    if tex.shape!=(meta["height"],meta["width"],3):
        raise ValueError("skin dimensions mismatch")
    return tex


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode",choices=["pack","apply"])
    parser.add_argument("--preset",default="neutral")
    parser.add_argument("--overrides",default="{}")
    parser.add_argument("--texture",type=Path)
    parser.add_argument("--pack",type=Path)
    parser.add_argument("--out",type=Path,required=True)
    a=parser.parse_args()
    scene,audit=build(a.preset,json.loads(a.overrides))
    if a.mode=="pack":
        if a.texture is None:
            parser.error("pack requires --texture")
        with Image.open(a.texture) as im:
            create_pack(scene,np.asarray(im.convert("RGB")),a.out)
        return
    if a.pack is None:
        parser.error("apply requires --pack")
    texture=read_pack(scene,a.pack)
    a.out.mkdir(parents=True,exist_ok=True)
    for name in ("front","back","left","right"):
        rgba,_=render(scene,camera(scene,name,512),texture=texture)
        Image.fromarray(rgba).save(a.out/f"{name}.png")
    target=a.out/"character.glb"
    apply_texture(scene,texture).export(target)
    reload=trimesh.load(target,force="scene",process=False)
    body=reload.geometry["body"]
    if body.visual.kind!="texture" or body.visual.material.baseColorTexture is None:
        raise RuntimeError("skin export lost texture")
    audit["skin_layout_sha256"]=layout_id(scene)
    audit["body_texture_roundtrip"]=True
    (a.out/"audit.json").write_text(json.dumps(audit,indent=2))


if __name__=="__main__":
    main()
