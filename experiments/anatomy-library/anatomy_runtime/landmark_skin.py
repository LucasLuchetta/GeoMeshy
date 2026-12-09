"""Landmark-guided texture projection. Manual correspondences, CPU only."""
import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.interpolate import RBFInterpolator
from scipy.ndimage import distance_transform_edt, map_coordinates
import trimesh

from .anatomy_library import build
from .skin import VIEWS, body_uv, pixels, project, render, signature
from .registration import rgb_to_linear, linear_to_rgb


def head_camera(name, size, center=(0,1.685,-.005), span=.30):
    axes = np.asarray(VIEWS[name], dtype=float)
    return {"name":name, "size":size, "axes":axes.tolist(),
            "center":(np.asarray(center)@axes.T)[:2].tolist(),
            "pixels_per_meter":size/span}


def warp_art(image, points, size, mask=None, smoothing=.1):
    """Inverse thin-plate spline: guide pixel -> source image pixel."""
    image = np.asarray(image,dtype=np.uint8)
    p = np.asarray(points,dtype=float)
    if image.ndim != 3 or image.shape[2] != 3 or p.ndim != 3 or p.shape[1:] != (2,2) or len(p)<4 or not np.isfinite(p).all():
        raise ValueError("expected RGB and at least four finite landmark pairs")
    if not isinstance(size,int) or not 16<=size<=2048 or not np.isfinite(smoothing) or smoothing<0:
        raise ValueError("invalid warp settings")
    target,source = p[:,0],p[:,1]
    if len(np.unique(target,axis=0)) != len(target) or np.linalg.matrix_rank(target-target.mean(0))<2:
        raise ValueError("duplicate or collinear guide landmarks")
    if np.any(target<0) or np.any(target>=size) or np.any(source<0) or np.any(source>=np.array(image.shape[1::-1])):
        raise ValueError("landmark outside image")
    warp = RBFInterpolator(target,source,kernel="thin_plate_spline",smoothing=smoothing)
    yy,xx = np.mgrid[:size,:size]
    q = warp(np.column_stack((xx.ravel(),yy.ravel()))).reshape(size,size,2)
    if not np.isfinite(q).all():
        raise ValueError("nonfinite warp")
    if mask is not None:
        mask=np.asarray(mask,dtype=bool)
        if mask.shape != image.shape[:2] or not mask.any():
            raise ValueError("invalid foreground mask")
        # Reproduce the approved experiment: nearest foreground pixel, no
        # accidental sampling of the adjacent portrait or background.
        _,idx=distance_transform_edt(~mask,return_indices=True)
        x=np.clip(np.rint(q[:,:,0]).astype(int),0,image.shape[1]-1)
        y=np.clip(np.rint(q[:,:,1]).astype(int),0,image.shape[0]-1)
        result=image[idx[0,y,x],idx[1,y,x]]
    else:
        result=np.stack([map_coordinates(image[:,:,k].astype(float),[q[:,:,1],q[:,:,0]],order=1,mode="nearest") for k in range(3)],axis=-1)
        result=np.rint(np.clip(result,0,255)).astype(np.uint8)
    residual=np.linalg.norm(warp(target)-source,axis=1)
    return result,{"landmarks":len(p),"mean_residual_px":float(residual.mean()),
                   "max_residual_px":float(residual.max()),"manual_registration":True}


def bake_region(scene, views, texture_size=1536, min_y=1.52, fallback=None):
    """Bake head/neck into original body UVs; distinguish observed and inferred."""
    mesh=scene.geometry["body"]
    uv=body_uv(scene)
    n=texture_size
    tex=np.full((n,n,3),[176,113,76],np.uint8)
    cover=np.zeros((n,n),bool)
    region=np.zeros_like(cover)
    known=np.zeros_like(cover)
    inferred=np.zeros_like(cover)
    prepared=[]
    for name,(cam,img) in views.items():
        if img.shape!=(cam["size"],cam["size"],3):
            raise ValueError("registered image does not match camera")
        _,depth=render(scene,cam)
        prepared.append((name,cam,depth,rgb_to_linear(img)))
    if not prepared:
        raise ValueError("no registered views")
    for face in mesh.faces:
        for yy,xx,w in pixels(uv[face]*n,n):
            cover[yy,xx]=True
            pts=w@mesh.vertices[face]
            use=pts[:,1]>=min_y
            if not use.any():
                continue
            yy,xx,pts,w=yy[use],xx[use],pts[use],w[use]
            region[yy,xx]=True
            normal=w@mesh.vertex_normals[face]
            normal/=np.maximum(np.linalg.norm(normal,axis=1)[:,None],1e-12)
            colors=np.zeros((len(pts),3))
            weights=np.zeros(len(pts))
            for name,cam,depth,linear in prepared:
                size=cam["size"]
                q=project(pts,cam)
                x,y=np.floor(q[:,:2]).astype(int).T
                inside=(x>=0)&(x<size)&(y>=0)&(y<size)
                x,y=np.clip(x,0,size-1),np.clip(y,0,size-1)
                d=depth[y,x]
                visible=inside&np.isfinite(d)&(np.abs(d-q[:,2])<=2.4/cam["pixels_per_meter"])
                facing=np.maximum(0,normal@np.asarray(cam["axes"])[2])
                weight=visible*facing**(2 if name=="front" else 3)*(1.6 if name=="front" else 1)
                colors+=linear[y,x]*weight[:,None]
                weights+=weight
            ok=weights>1e-9
            if ok.any():
                tex[yy[ok],xx[ok]]=linear_to_rgb(colors[ok]/weights[ok,None])
                known[yy[ok],xx[ok]]=True
                inferred[yy[ok],xx[ok]]=False
            missing=(~ok)&(~known[yy,xx])
            if fallback is not None and missing.any():
                cam,img=views[fallback]
                q=project(pts[missing],cam)
                x,y=np.floor(q[:,:2]).astype(int).T
                x,y=np.clip(x,0,cam["size"]-1),np.clip(y,0,cam["size"]-1)
                tex[yy[missing],xx[missing]]=img[y,x]
                inferred[yy[missing],xx[missing]]=True
    if not region.any():
        raise ValueError("empty anatomical region")
    dist,idx=distance_transform_edt(~cover,return_indices=True)
    pad=(~cover)&(dist<=8)
    tex[pad]=tex[idx[0][pad],idx[1][pad]]
    audit={"head_texels":int(region.sum()),"observed_texels":int(known.sum()),
           "observed_fraction":float(known.sum()/region.sum()),
           "inferred_texels":int(inferred.sum()),"fallback":fallback,
           "texture_size":n,"artistic_approval":False}
    return tex,known,inferred,audit


def apply_face_textures(scene, tex, front_cam, front_art):
    """Preserve body layout and project separate eye/brow primitives."""
    uv=body_uv(scene).copy()
    uv[:,1]=1-uv[:,1]
    for name,m in scene.geometry.items():
        if name=="body":
            coords,art=uv,tex
        elif name in ("eyes","eyebrows"):
            coords=project(m.vertices,front_cam)[:,:2]/front_cam["size"]
            coords[:,1]=1-coords[:,1]
            art=front_art
        else:
            continue
        m.visual=trimesh.visual.texture.TextureVisuals(
            uv=coords,material=trimesh.visual.material.PBRMaterial(
                baseColorTexture=Image.fromarray(art),metallicFactor=0.,roughnessFactor=.88))
    return scene


def preview(scene,cam):
    size=cam["size"]
    depth=np.full((size,size),-np.inf)
    image=np.zeros((size,size,4),np.uint8)
    for m in scene.geometry.values():
        p=project(m.vertices,cam)
        uv=m.visual.uv.copy()
        uv[:,1]=1-uv[:,1]
        tex=np.asarray(m.visual.material.baseColorTexture.convert("RGB"))
        for face in m.faces:
            for y,x,w in pixels(p[face,:2],size):
                z=w@p[face,2]
                ok=z>depth[y,x]
                if not ok.any():
                    continue
                y,x,w=y[ok],x[ok],w[ok]
                depth[y,x]=z[ok]
                st=w@uv[face]
                u=np.clip((st[:,0]*tex.shape[1]).astype(int),0,tex.shape[1]-1)
                v=np.clip((st[:,1]*tex.shape[0]).astype(int),0,tex.shape[0]-1)
                image[y,x,:3]=tex[v,u]
                image[y,x,3]=255
    return image


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode",choices=["guides","bake"])
    parser.add_argument("--recipe",type=Path,required=True)
    parser.add_argument("--art",type=Path)
    parser.add_argument("--out",type=Path,required=True)
    args=parser.parse_args()
    recipe=json.loads(args.recipe.read_text())
    scene,base=build(recipe.get("preset","neutral"))
    size=recipe.get("guide_size",512)
    texture_size=recipe.get("texture_size",1536)
    if not 128<=size<=2048 or not 128<=texture_size<=2048:
        parser.error("invalid guide or texture size")
    cams={name:head_camera(name,size,recipe.get("center",[0,1.685,-.005]),recipe.get("span",.30)) for name in ("front","left","right","back")}
    args.out.mkdir(parents=True,exist_ok=True)
    if args.mode=="guides":
        for name,cam in cams.items():
            rgba,_=render(scene,cam)
            Image.fromarray(rgba).save(args.out/f"{name}.png")
        (args.out/"cameras.json").write_text(json.dumps({"mesh_sha256":signature(scene),"cameras":cams},indent=2))
        return
    if args.art is None:
        parser.error("bake requires --art")
    with Image.open(args.art) as original:
        image=np.asarray(original.convert("RGB").resize(tuple(recipe["art_size"]),Image.Resampling.LANCZOS))
    views={}
    registration={}
    for name,config in recipe["views"].items():
        if name not in cams:
            raise ValueError("unknown view")
        x0,y0,x1,y1=config["bounds"]
        if not (0<=x0<x1<=image.shape[1] and 0<=y0<y1<=image.shape[0]):
            raise ValueError("invalid portrait bounds")
        mask=np.zeros(image.shape[:2],bool)
        mask[y0:y1,x0:x1]=True
        # This explicit opt-in heuristic is specific to the reference art.
        if config.get("foreground")=="saturated":
            mask&=(image.max(2).astype(int)-image.min(2).astype(int)>12)&(image.max(2)>45)
        art,registration[name]=warp_art(image,config["landmarks"],size,mask)
        views[name]=(cams[name],art)
        Image.fromarray(art).save(args.out/f"warped_{name}.png")
    if recipe.get("mirror_left") and "right" not in views:
        views["right"]=(cams["right"],views["left"][1][:,::-1].copy())
    if "front" not in views:
        raise ValueError("front view required")
    tex,known,inferred,audit=bake_region(scene,views,texture_size,recipe.get("min_y",1.52),recipe.get("fallback"))
    audit.update({"registration":registration,"mirrored_right":bool(recipe.get("mirror_left") and "right" not in recipe["views"]),
                  "source_views":list(recipe["views"]),"mesh_sha256":signature(scene)})
    Image.fromarray(tex).save(args.out/"skin.png")
    Image.fromarray(known.astype(np.uint8)*255).save(args.out/"confidence.png")
    Image.fromarray(inferred.astype(np.uint8)*255).save(args.out/"inferred.png")
    apply_face_textures(scene,tex,*views["front"])
    for name,cam in cams.items():
        Image.fromarray(preview(scene,cam)).save(args.out/f"{name}.png")
    target=args.out/"character.glb"
    scene.export(target)
    re=trimesh.load(target,force="scene",process=False)
    triangles=sum(len(m.faces) for m in re.geometry.values())
    if triangles!=base["triangles"] or any(m.visual.kind!="texture" or m.visual.material.baseColorTexture is None for m in re.geometry.values()):
        raise RuntimeError("GLB roundtrip failed")
    audit["triangles"]=triangles
    audit["glb_texture_roundtrip"]=True
    (args.out/"audit.json").write_text(json.dumps(audit,indent=2))


if __name__=="__main__":
    main()
