"""CPU-only orthographic guides and visibility-aware image-to-UV baking.

Images must be registered to the generated guides (same pixels, pose and camera).
Optional silhouette fitting supports translation and uniform scale, not pose correction.
"""
import argparse
import hashlib
import json
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.ndimage import distance_transform_edt
import trimesh

from .anatomy_library import ROOT, build
from .base_catalog import CATALOG, build_scene
from .registration import register_rgba, safe_alpha, rgb_to_linear, linear_to_rgb

# Camera points toward origin; depth increases toward camera.
# Tuples are screen-right, screen-up, toward-camera axes.
VIEWS = {
    "front": ((1,0,0), (0,1,0), (0,0,1)),
    "back": ((-1,0,0), (0,1,0), (0,0,-1)),
    "left": ((0,0,1), (0,1,0), (-1,0,0)),
    "right": ((0,0,-1), (0,1,0), (1,0,0)),
    "top": ((1,0,0), (0,0,-1), (0,1,0)),
    "bottom": ((1,0,0), (0,0,1), (0,-1,0)),
}


def body_uv(scene):
    if scene.metadata.get("geomeshy_local_base") in CATALOG:
        mesh = scene.geometry["body"]
        uv = np.asarray(mesh.visual.uv, dtype=float).copy()
        if uv.shape != (len(mesh.vertices),2) or not np.isfinite(uv).all() or np.any((uv<0)|(uv>1)):
            raise ValueError("invalid local base UVs")
        uv[:,1] = 1-uv[:,1]
        return uv
    data = json.loads((ROOT / "quaternius_uv.json").read_text())
    part = next(p for p in data["parts"] if p["name"] == "body")
    uv = np.asarray(next(s["uv"] for s in part["uvsets"] if s["key"] == "TEXCOORD_0"), dtype=float)
    mesh = scene.geometry["body"]
    if uv.shape != (len(mesh.vertices), 2) or not np.isfinite(uv).all() or np.any((uv < 0) | (uv > 1)):
        raise ValueError("invalid body UVs")
    return uv  # glTF top-left convention


def pixels(tri, size):
    """Return pixel indices and barycentric weights at pixel centers."""
    a,b,c = np.asarray(tri, dtype=float)
    ab,ac = b-a,c-a
    det = ab[0]*ac[1]-ab[1]*ac[0]
    if abs(det) < 1e-10:
        return
    lo = np.maximum(np.ceil(np.min(tri, axis=0)-.5).astype(int), 0)
    hi = np.minimum(np.floor(np.max(tri, axis=0)-.5).astype(int), size-1)
    if np.any(hi < lo):
        return
    yy,xx = np.mgrid[lo[1]:hi[1]+1, lo[0]:hi[0]+1]
    dx,dy = xx+.5-a[0], yy+.5-a[1]
    v = (dx*ac[1]-dy*ac[0])/det
    w = (ab[0]*dy-ab[1]*dx)/det
    u = 1-v-w
    mask = (u >= -1e-8) & (v >= -1e-8) & (w >= -1e-8)
    if np.any(mask):
        yield yy[mask], xx[mask], np.column_stack((u[mask],v[mask],w[mask]))


def camera(scene, name, size):
    axes = np.asarray(VIEWS[name], dtype=float)
    v = np.concatenate([m.vertices for m in scene.geometry.values()]) @ axes.T
    lo,hi = v.min(0),v.max(0)
    return {"name": name, "size": size, "axes": axes.tolist(),
            "center": ((lo[:2]+hi[:2])*.5).tolist(),
            "pixels_per_meter": float(size*.9/max(hi[:2]-lo[:2]))}


def project(vertices, cam):
    q = np.asarray(vertices) @ np.asarray(cam["axes"]).T
    x,y = (q[:,:2]-cam["center"]).T*cam["pixels_per_meter"]
    return np.column_stack((x+cam["size"]*.5, cam["size"]*.5-y, q[:,2]))


def render(scene, cam, texture=None):
    n = cam["size"]
    depth = np.full((n,n), -np.inf)
    rgb = np.zeros((n,n,4), dtype=np.uint8)
    direction = np.asarray(cam["axes"])[2]
    uv = body_uv(scene) if texture is not None else None
    for name,mesh in scene.geometry.items():
        projected = project(mesh.vertices, cam)
        for i,face in enumerate(mesh.faces):
            tri = projected[face]
            for y,x,w in pixels(tri[:,:2], n):
                z = w@tri[:,2]
                take = z > depth[y,x]
                if not np.any(take):
                    continue
                yy,xx = y[take],x[take]
                depth[yy,xx] = z[take]
                # Neutral clay guide, distinct eyes and eyebrows.
                base = np.array({"body": [222,216,202], "eyes": [210,210,210],
                                 "eyebrows": [95,85,75]}.get(name,[222,216,202]))
                shade = .55+.45*abs(float(mesh.face_normals[i]@direction))
                if texture is not None and name == "body":
                    st = w[take]@uv[face]
                    tx = np.clip((st[:,0]*texture.shape[1]).astype(int),0,texture.shape[1]-1)
                    ty = np.clip((st[:,1]*texture.shape[0]).astype(int),0,texture.shape[0]-1)
                    rgb[yy,xx,:3] = texture[ty,tx]
                else:
                    rgb[yy,xx,:3] = np.clip(base*shade,0,255).astype(np.uint8)
                rgb[yy,xx,3] = 255
    return rgb, depth


def signature(scene):
    h = hashlib.sha256()
    for name,m in sorted(scene.geometry.items()):
        h.update(name.encode())
        h.update(np.asarray(m.vertices,dtype="<f8").tobytes())
        h.update(np.asarray(m.faces,dtype="<i8").tobytes())
    if scene.metadata.get("geomeshy_local_base") in CATALOG:
        h.update(scene.metadata["geomeshy_local_base"].encode())
        h.update(np.asarray(body_uv(scene),dtype="<f8").tobytes())
    return h.hexdigest()


def guides(scene, out, size=768):
    out = Path(out)
    out.mkdir(parents=True,exist_ok=True)
    cams = {name: camera(scene,name,size) for name in VIEWS}
    for name,cam in cams.items():
        rgba,_ = render(scene,cam)
        Image.fromarray(rgba).save(out/f"{name}.png")
    meta = {"schema":1,"mesh_sha256":signature(scene),"cameras":cams}
    (out/"cameras.json").write_text(json.dumps(meta,indent=2))
    return meta


def bake(scene, meta, images, size=1024, padding=8, *, alignment="strict", min_iou=.75, edge_radius=0):
    if meta["mesh_sha256"] != signature(scene):
        raise ValueError("guides do not match this shape")
    if not images or set(images)-set(VIEWS):
        raise ValueError("provide at least one known view")
    mesh = scene.geometry["body"]
    uv = body_uv(scene)
    views = []
    registration = {}
    for name,path in sorted(images.items()):
        cam = meta["cameras"][name]
        expected = camera(scene,name,cam["size"])
        if cam != expected:
            raise ValueError("camera metadata mismatch")
        image = np.asarray(Image.open(path).convert("RGBA"))
        _,depth = render(scene,cam)
        image,registration[name] = register_rgba(image,np.isfinite(depth),alignment,min_iou)
        image = safe_alpha(image,edge_radius)
        views.append((cam,image,depth,rgb_to_linear(image[:,:,:3])))
    texture = np.full((size,size,3),[222,216,202],dtype=np.uint8)
    coverage = np.zeros((size,size),dtype=bool)
    known = np.zeros_like(coverage)
    overlap = 0
    disagreement = np.zeros((size,size),dtype=float)
    contributors = np.zeros((size,size),dtype=np.uint8)
    for i,face in enumerate(mesh.faces):
        for yy,xx,w in pixels(uv[face]*size,size):
            overlap += int(np.count_nonzero(coverage[yy,xx]))
            coverage[yy,xx] = True
            pts = w@mesh.vertices[face]
            normal = mesh.face_normals[i]
            colors = np.zeros((len(pts),3))
            weights = np.zeros(len(pts))
            squared = np.zeros_like(colors)
            samples = np.zeros(len(pts),dtype=np.uint8)
            for cam,image,depth,linear in views:
                facing = max(0.,float(normal@np.asarray(cam["axes"])[2]))
                if facing <= .05:
                    continue
                q = project(pts,cam)
                n = cam["size"]
                x,y = np.floor(q[:,:2]).astype(int).T
                inside = (x>=0)&(x<n)&(y>=0)&(y<n)
                x,y = np.clip(x,0,n-1),np.clip(y,0,n-1)
                # Nearest-pixel depth agreement with a bounded world tolerance.
                z = depth[y,x]
                visible = inside & np.isfinite(z) & (np.abs(z-q[:,2]) <= 2/cam["pixels_per_meter"])
                weight = visible*facing**2*(image[y,x,3]/255.)
                color = linear[y,x]
                colors += color*weight[:,None]
                squared += color**2*weight[:,None]
                weights += weight
                samples += (weight>0).astype(np.uint8)
            take = weights > 0
            if np.any(take):
                mean = colors[take]/weights[take,None]
                texture[yy[take],xx[take]] = linear_to_rgb(mean)
                var = np.maximum(squared[take]/weights[take,None]-mean**2,0)
                disagreement[yy[take],xx[take]] = np.sqrt(var.mean(axis=1))
                contributors[yy[take],xx[take]] = samples[take]
                known[yy[take],xx[take]] = True
    # Keep unobserved surface texels neutral and explicit in the confidence map.
    # Dilation only extends the completed surface outside its UV islands.
    if np.any(coverage) and padding:
        dist,idx = distance_transform_edt(~coverage,return_indices=True)
        pad = (~coverage)&(dist<=padding)
        texture[pad] = texture[idx[0][pad],idx[1][pad]]
    count = int(coverage.sum())
    if not count:
        raise ValueError("UV atlas has no rasterized surface")
    multiview = known & (contributors>=2)
    audit = {"registration":registration,"multiview_texels":int(multiview.sum()),
             "multiview_mean_color_disagreement_linear":float(disagreement[multiview].mean()) if multiview.any() else None,
             "multiview_p95_color_disagreement_linear":float(np.percentile(disagreement[multiview],95)) if multiview.any() else None,
             "views": sorted(images),"uv_texels":count,"observed_texels":int(known.sum()),
             "observed_fraction":float(known.sum()/count),"uv_raster_overlap_including_edges":overlap,
             "unobserved_policy":"neutral clay; no invented back texture",
             "padding_px":padding,"body_only":True,"automatic_alignment":alignment=="fit",
             "artistic_approval":False}
    return texture,known,audit


def apply_texture(scene, texture):
    mesh = scene.geometry["body"]
    uv = body_uv(scene).copy()
    uv[:,1] = 1-uv[:,1]  # trimesh convention; glTF exporter flips back
    mesh.visual = trimesh.visual.texture.TextureVisuals(
        uv=uv, material=trimesh.visual.material.PBRMaterial(
            baseColorTexture=Image.fromarray(texture), metallicFactor=0., roughnessFactor=.85))
    return scene


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode",choices=["guides","bake","checker"])
    parser.add_argument("--preset",default="neutral")
    parser.add_argument("--base",choices=["quaternius",*CATALOG],default="quaternius")
    parser.add_argument("--asset-dir",type=Path)
    parser.add_argument("--triangle-budget",type=int,default=20000)
    for axis in ("width","height","depth"):
        parser.add_argument("--"+axis,type=float,default=1.)
    parser.add_argument("--overrides",default="{}")
    parser.add_argument("--size",type=int,default=768)
    parser.add_argument("--texture-size",type=int,default=1024)
    parser.add_argument("--out",type=Path,required=True)
    parser.add_argument("--guides",type=Path)
    parser.add_argument("--images",type=Path)
    parser.add_argument("--alignment",choices=["strict","fit"],default="strict")
    parser.add_argument("--min-iou",type=float,default=.75)
    parser.add_argument("--edge-radius",type=int,default=0)
    parser.add_argument("--min-coverage",type=float,default=0.)
    a = parser.parse_args()
    if not 0<=a.min_coverage<=1:
        parser.error("min coverage must be in [0,1]")
    if not 128 <= a.size <= 2048 or not 128 <= a.texture_size <= 2048:
        parser.error("sizes must be between 128 and 2048")
    if a.base == "quaternius":
        if (a.width,a.height,a.depth)!=(1.,1.,1.):
            parser.error("use --overrides for Quaternius morphs")
        scene,report = build(a.preset,json.loads(a.overrides),triangle_budget=a.triangle_budget)
    else:
        if a.preset != "neutral" or json.loads(a.overrides):
            parser.error("local bases use global scale, not Quaternius presets")
        scene,report = build_scene(a.base,a.asset_dir,a.triangle_budget,a.width,a.height,a.depth)
    a.out.mkdir(parents=True,exist_ok=True)
    if a.mode == "guides":
        guides(scene,a.out,a.size)
        return
    if a.mode == "checker":
        yy,xx = np.mgrid[:a.texture_size,:a.texture_size]
        mask = (xx//max(1,a.texture_size//16)+yy//max(1,a.texture_size//16))%2
        tex = np.where(mask[:,:,None],np.array([245,245,245]),np.array([45,90,150])).astype(np.uint8)
    else:
        if not a.guides or not a.images:
            parser.error("bake requires --guides and --images")
        meta = json.loads((a.guides/"cameras.json").read_text())
        images = {name:a.images/f"{name}.png" for name in VIEWS if (a.images/f"{name}.png").is_file()}
        tex,known,audit = bake(scene,meta,images,a.texture_size,alignment=a.alignment,min_iou=a.min_iou,edge_radius=a.edge_radius)
        report["skin"] = audit
        Image.fromarray(known.astype(np.uint8)*255).save(a.out/"confidence.png")
    Image.fromarray(tex).save(a.out/"skin.png")
    if a.mode == "bake" and audit["observed_fraction"] < a.min_coverage:
        (a.out/"audit.json").write_text(json.dumps(report,indent=2))
        raise RuntimeError("skin coverage below required threshold")
    previews = a.out/"previews"
    previews.mkdir(exist_ok=True)
    for name in ("front","back","left","right"):
        rgba,_ = render(scene,camera(scene,name,min(a.size,512)),texture=tex)
        Image.fromarray(rgba).save(previews/f"{name}.png")
    apply_texture(scene,tex).export(a.out/"character.glb")
    check = trimesh.load(a.out/"character.glb",force="scene",process=False)
    body = check.geometry.get("body")
    if body is None or body.visual.kind != "texture" or body.visual.uv is None or body.visual.material.baseColorTexture is None:
        raise RuntimeError("GLB texture roundtrip failed")
    report["body_texture_roundtrip"] = True
    (a.out/"audit.json").write_text(json.dumps(report,indent=2))


if __name__ == "__main__":
    main()
