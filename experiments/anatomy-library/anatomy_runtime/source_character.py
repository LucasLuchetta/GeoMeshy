"""Independent MakeHuman source anatomy; pinned assets, ordered OBJ indices and UV seams."""
import argparse
import hashlib
import json
from pathlib import Path
from urllib.request import urlopen

import numpy as np
import trimesh

from .anatomy_library import ROOT, degenerates
from .source_targets import git_blob_sha1
from .target_assets import parse_makehuman_target
from .morph_glb import export_glb

CATALOG = ROOT / "source_targets/makehuman_catalog_v2.json"
REV = "a8bc2d54ff0ac92e78ff71431b1023eda42bf482"
SOURCE = "https://raw.githubusercontent.com/makehumancommunity/makehuman/"+REV+"/"
UNIT_SCALE = .1  # MakeHuman source decimeters -> meters


def catalog():
    data = json.loads(CATALOG.read_text())
    if data["revision"] != REV or data["license"] != "CC0-1.0":
        raise ValueError("unrecognized source catalog")
    return data


def checked_file(root, entry, download=False):
    root = Path(root).resolve()
    path = (root/entry["path"]).resolve()
    if not path.is_relative_to(root):
        raise ValueError("invalid asset path")
    if not path.exists() and download:
        with urlopen(SOURCE+entry["path"], timeout=30) as response:
            raw = response.read(8_000_001)
        if len(raw) > 8_000_000 or git_blob_sha1(raw) != entry["sha"]:
            raise ValueError("source hash or size mismatch")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
    raw = path.read_bytes()
    if git_blob_sha1(raw) != entry["sha"]:
        raise ValueError("source hash mismatch: "+entry["path"])
    return raw


def install(root, controls=(), all_controls=False):
    data = catalog()
    checked_file(root, data["base"], True)
    names = set(controls)
    index = {c["id"]:c for c in data["controls"]}
    if names-set(index):
        raise ValueError("unknown controls: "+str(names-set(index)))
    for name in sorted(index if all_controls else names):
        for side in ("positive","negative"):
            entry = index[name][side]
            if entry:
                checked_file(root, entry, True)


def parse_visible_obj(raw):
    """Retain ordered source vertices for targets; split render vertices by UV index.

    Only body group faces are displayed. Helper and joint geometry stays in
    source coordinates for fitting/landmark research, never in the GLB.
    """
    vertices, texcoords, faces, mapping, uv, joint_ids = [], [], [], [], [], {}
    group = ""
    remap = {}
    for line in raw.decode("utf-8").splitlines():
        words = line.split("#",1)[0].split()
        if not words:
            continue
        tag, *args = words
        if tag == "v":
            vertices.append([float(x) for x in args[:3]])
        elif tag == "vt":
            texcoords.append([float(x) for x in args[:2]])
        elif tag == "g":
            group = args[0] if args else ""
        elif tag == "f" and group.startswith("joint-"):
            joint_ids.setdefault(group,set()).update(int(x.split("/")[0])-1 for x in args)
        elif tag == "f" and group == "body":
            polygon = []
            for token in args:
                fields = token.split("/")
                i,j = int(fields[0])-1,int(fields[1])-1
                if not 0 <= i < len(vertices) or not 0 <= j < len(texcoords):
                    raise ValueError("invalid OBJ body indices")
                key = i,j
                if key not in remap:
                    remap[key] = len(mapping)
                    mapping.append(i)
                    uv.append(texcoords[j])
                polygon.append(remap[key])
            faces.extend([[polygon[0],polygon[k],polygon[k+1]] for k in range(1,len(polygon)-1)])
    v = np.asarray(vertices,float)*UNIT_SCALE
    f = np.asarray(faces,np.int64)
    indices = np.asarray(mapping,np.int64)
    uv = np.asarray(uv,float)
    if v.ndim != 2 or v.shape[1] != 3 or not len(f) or not np.isfinite(v).all() or not np.isfinite(uv).all():
        raise ValueError("invalid source anatomy")
    if any(min(i)<0 or max(i)>=len(v) for i in joint_ids.values()):
        raise ValueError("invalid joint helper indices")
    return v,f,indices,uv,{k:np.array(sorted(i),np.int64) for k,i in joint_ids.items()}


class SourceCharacter:
    """Morph in full source index space, export only visible seam-split body."""
    def __init__(self, root):
        self.root = Path(root)
        self.catalog = catalog()
        self.manifest_sha256 = hashlib.sha256(json.dumps(self.catalog,sort_keys=True,separators=(",",":")).encode()).hexdigest()
        raw = checked_file(root,self.catalog["base"])
        self.reference_digest = hashlib.sha256(raw).hexdigest()
        self.source, f, self.mapping, uv, self.joints = parse_visible_obj(raw)
        # glTF UV origin differs from OBJ.
        uv[:,1] = 1-uv[:,1]
        self.uv_digest = hashlib.sha256(uv.astype("<f8").tobytes()).hexdigest()
        self.parts = {"body":(self.source[self.mapping],f,{"TEXCOORD_0":uv})}
        self.specs = {c["id"]:c for c in self.catalog["controls"]}
        self.cache = {}
        self.correctives = []

    def available(self, name):
        return all(entry is None or (self.root/entry["path"]).is_file()
                   for entry in (self.specs[name]["positive"],self.specs[name]["negative"]))

    def discover(self):
        return {"anatomy":"makehuman_cc0", "reference_sha256":self.reference_digest,
                "source_revision":REV,"manifest_sha256":self.manifest_sha256,"triangles":len(self.parts["body"][1]),
                "controls":[{"id":k,"category":v["category"],"signed":v["negative"] is not None,
                             "installed":self.available(k),"positive_source":v["positive"]["path"],
                             "negative_source":v["negative"]["path"] if v["negative"] else None}
                            for k,v in self.specs.items()]}

    def weights(self, overrides=None):
        w = dict.fromkeys(self.specs,0.)
        for k,a in (overrides or {}).items():
            if k not in self.specs or type(a) not in (int,float) or not np.isfinite(a) or abs(a)>1:
                raise ValueError("invalid control or value: "+k)
            if a<0 and self.specs[k]["negative"] is None:
                raise ValueError("one-sided control: "+k)
            if a and not self.available(k):
                raise ValueError("control not installed: "+k)
            w[k] = float(a)
        return w

    def full_target(self, name, sign):
        if name not in self.specs or sign not in (-1,1):
            raise ValueError("unknown target")
        key = name,sign
        if key not in self.cache:
            entry = self.specs[name]["positive" if sign==1 else "negative"]
            d = (np.zeros_like(self.source) if entry is None else
                 parse_makehuman_target(checked_file(self.root,entry).decode(),len(self.source),UNIT_SCALE))
            d.setflags(write=False)
            self.cache[key] = d
        return self.cache[key]

    def signed_target(self,name,part,sign):
        if part != "body":
            raise ValueError("unknown part")
        return self.full_target(name,sign)[self.mapping]

    def full_vertices(self,weights):
        v = self.source.copy()
        for k,a in self.weights(weights).items():
            if a:
                v += abs(a)*self.full_target(k,1 if a>0 else -1)
        return v

    def vertices(self,weights,part):
        if part != "body":
            raise ValueError("unknown part")
        return self.full_vertices(weights)[self.mapping]

    def landmarks(self,weights):
        v = self.full_vertices(weights)
        return {k:v[i].mean(axis=0).tolist() for k,i in self.joints.items()}

    def audit(self,weights,triangle_budget=20000):
        v,f,_ = self.parts["body"]
        p = self.vertices(weights,"body")
        if type(triangle_budget) is not int or triangle_budget < len(f):
            raise ValueError(f"source body requires {len(f)} triangles; set an explicit budget")
        before,after = degenerates(v,f),degenerates(p,f)
        if not np.isfinite(p).all() or after > before:
            raise ValueError("invalid deformed body")
        from .geometry_quality import surface_metrics, enforce_surface
        return {"anatomy":"makehuman_cc0","reference_sha256":self.reference_digest,
                "source_revision":REV,"triangles":len(f),"triangle_budget":triangle_budget,
                "degenerate_before":before,"degenerate_after":after,
                "surface":enforce_surface(surface_metrics(v,p,f)),"uv_preserved":True,
                "rig_preserved":False,"artistic_approval":False,"self_intersection_checked":False}

    def scene(self,weights,triangle_budget=20000):
        audit = self.audit(weights,triangle_budget)
        _,f,uv = self.parts["body"]
        m = trimesh.Trimesh(vertices=self.vertices(weights,"body"),faces=f,process=False)
        t = uv["TEXCOORD_0"].copy()
        t[:,1] = 1-t[:,1]
        m.visual = trimesh.visual.TextureVisuals(uv=t)
        return trimesh.Scene({"body":m}),audit

    def export(self,weights,*,triangle_budget=20000,native=False,targets=None):
        if native and (targets is None or any(not self.available(k) for k in targets)):
            raise ValueError("choose installed native targets explicitly")
        return export_glb(self,weights,triangle_budget=triangle_budget,native=native,targets=targets)


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--root",type=Path,required=True)
    p.add_argument("--install",nargs="*",metavar="CONTROL")
    p.add_argument("--install-all",action="store_true")
    p.add_argument("--discover",action="store_true")
    p.add_argument("--weights",default="{}")
    p.add_argument("--triangle-budget",type=int,default=20000)
    p.add_argument("--out",type=Path)
    a=p.parse_args()
    if a.install is not None or a.install_all:
        install(a.root,a.install or [],a.install_all)
    if a.discover:
        print(json.dumps(SourceCharacter(a.root).discover(),indent=2))
    if a.out:
        e=SourceCharacter(a.root)
        w=json.loads(a.weights)
        blob,_=e.export(w,triangle_budget=a.triangle_budget)
        a.out.parent.mkdir(parents=True,exist_ok=True)
        a.out.write_bytes(blob)
        a.out.with_suffix(".audit.json").write_text(json.dumps(e.audit(w,a.triangle_budget),indent=2))


if __name__=="__main__":
    main()
