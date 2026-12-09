"""Reference-bound, additive signed morph targets. Experimental, not sculpted anatomy."""
import argparse
import hashlib
import json
from pathlib import Path

import numpy as np
import trimesh

from .anatomy_library import ROOT, load_library, degenerates

CATALOG = Path(__file__).resolve().parents[1] / "reference" / "morph_catalog_v1.json"
FLOOR = -.00951


def load_catalog():
    data = json.loads(CATALOG.read_text())
    if data["schema"] != 1:
        raise ValueError("unsupported catalog schema")
    return data


def smooth(t):
    t = np.clip(t, 0., 1.)
    return t*t*(3.-2.*t)


def field(vertices, spec):
    """Evaluate on reference coordinates, never an already deformed mesh.

    Ellipsoidal compact support gives smooth C1 falloff. Bilateral fields
    use absolute X and restore its sign; coincident seams share the field.
    """
    v = np.asarray(vertices, dtype=np.float64)
    x, y, z = v.T
    delta = np.zeros_like(v)
    kind = spec["kind"]
    a = np.asarray(spec["amount"])
    if kind == "height":
        delta[:, 1] = (y-FLOOR)*a[1]
    elif kind == "legs":
        delta[:, 1] = np.clip(y-FLOOR, 0., .95-FLOOR)*a[1]
    elif kind == "arms":
        delta[:, 0] = np.sign(x)*np.maximum(abs(x)-.22, 0.)*a[0]*smooth((y-1.22)/.12)*smooth((1.60-y)/.10)
    elif kind in ("local", "push", "outward"):
        c = np.asarray(spec["center"])
        r = np.asarray(spec["radius"])
        q = v.copy()
        q[:, 0] = abs(x) if c[0] else x
        q -= c
        dist = np.linalg.norm(q/r, axis=1)
        weight = smooth(1.-dist)
        if kind == "local":
            delta = q*a*weight[:, None]
        else:
            delta = np.broadcast_to(a, v.shape).copy()*weight[:, None]
        if c[0]:
            # The midline must remain fixed along X, even for paired fields
            # whose support crosses it.
            delta[:, 0] *= np.sign(x)*smooth(abs(x)/.02)
        # Foot sole cannot drift; all local vertical fields fade near ground.
        delta[:, 1] *= smooth((y-FLOOR)/.045)
    else:
        raise ValueError("unknown primitive field: "+kind)
    return delta


class MorphEngine:
    def __init__(self):
        self.atlas, self.source, self.reference_digest = load_library()
        self.catalog = load_catalog()
        self.specs = {s["id"]: s for s in self.catalog["controls"]}
        if len(self.specs) != len(self.catalog["controls"]):
            raise ValueError("duplicate control")
        self.parts = {}
        uv_raw = (ROOT / "quaternius_uv.json").read_bytes()
        self.uv_digest = hashlib.sha256(uv_raw).hexdigest()
        uv_data = {p["name"]: p["uvsets"] for p in json.loads(uv_raw)["parts"]}
        for p in self.source["parts"]:
            name = p["name"]
            v = np.asarray(p["vertices"], dtype=float)*self.source["source_quantization_m"]
            f = np.asarray(p["faces"], dtype=np.int64).reshape(-1, 3)
            if not np.isfinite(v).all() or f.min() < 0 or f.max() >= len(v):
                raise ValueError("invalid reference geometry")
            uv = {u["key"]: np.asarray(u["uv"], dtype=float) for u in uv_data[name]}
            if any(a.shape != (len(v), 2) or not np.isfinite(a).all() for a in uv.values()):
                raise ValueError("UV/reference mismatch")
            self.parts[name] = (v, f, uv)
        self.cache = {}

    def weights(self, preset="neutral", overrides=None):
        if preset not in self.catalog["presets"]:
            raise ValueError("unknown preset")
        result = dict.fromkeys(self.specs, 0.)
        result.update(self.catalog["presets"][preset])
        if overrides is not None:
            if not isinstance(overrides, dict):
                raise ValueError("weights must be an object")
            result.update(overrides)
        for k, w in result.items():
            if k not in self.specs or isinstance(w, bool) or not isinstance(w, (int, float)) or not np.isfinite(w) or abs(w)>1:
                raise ValueError("unknown control or weight outside [-1,1]: "+k)
        return {k: float(result[k]) for k in self.specs}

    def target(self, name, part):
        if name not in self.specs or part not in self.parts:
            raise ValueError("unknown target or part")
        key = (name, part)
        if key not in self.cache:
            spec = self.specs[name]
            v = self.parts[part][0]
            if spec["kind"] == "macro":
                d = sum((self.target(k, part)*w for k,w in self.catalog["macros"][name].items()), np.zeros_like(v))
            else:
                d = field(v, spec)
            d.setflags(write=False)
            self.cache[key] = d
        return self.cache[key]

    def vertices(self, weights, part):
        w = self.weights(overrides=weights)
        base = self.parts[part][0]
        return base + sum((self.target(k, part)*a for k,a in w.items() if a), np.zeros_like(base))

    def audit(self, weights, triangle_budget=20000):
        w = self.weights(overrides=weights)
        if isinstance(triangle_budget, bool) or not isinstance(triangle_budget, int) or triangle_budget <= 0:
            raise ValueError("invalid triangle budget")
        total = sum(len(f) for _, f, _ in self.parts.values())
        if total > triangle_budget:
            raise ValueError("triangle budget exceeded")
        parts = []
        for name,(v,f,uv) in self.parts.items():
            p = self.vertices(w, name)
            before = degenerates(v,f)
            after = degenerates(p,f)
            if not np.isfinite(p).all() or after > before:
                raise ValueError("deformation introduced invalid/degenerate geometry: "+name)
            edges = f[:,[0,1,1,2,2,0]].reshape(-1,2)
            original = np.linalg.norm(v[edges[:,0]]-v[edges[:,1]],axis=1)
            final = np.linalg.norm(p[edges[:,0]]-p[edges[:,1]],axis=1)
            valid = original > 1e-5
            ratio = final[valid]/original[valid]
            if len(ratio) and (ratio.min() < .10 or ratio.max() > 4.):
                raise ValueError("extreme edge distortion: "+name)
            parts.append({"name":name,"vertices":len(v),"triangles":len(f),
                          "degenerate_before":before,"degenerate_after":after,
                          "edge_ratio_min":float(ratio.min()) if len(ratio) else None,
                          "edge_ratio_max":float(ratio.max()) if len(ratio) else None,
                          "max_displacement_m":float(np.linalg.norm(p-v,axis=1).max()),
                          "uv_sets":list(uv)})
        return {"schema":1,"weights":w,"reference_sha256":self.reference_digest,
                "uv_sha256":self.uv_digest,"catalog_sha256":hashlib.sha256(CATALOG.read_bytes()).hexdigest(),
                "triangles":total,"triangle_budget":triangle_budget,"parts":parts,
                "topology_preserved":True,"uv_preserved":True,"rig_preserved":False,
                "self_intersection_checked":False,"artistic_approval":False}

    def scene(self, weights, triangle_budget=20000):
        """Use with skin.guides / skin.bake; existing skin API expects source order."""
        report = self.audit(weights, triangle_budget)
        scene = trimesh.Scene()
        for name,(_,f,uv) in self.parts.items():
            mesh = trimesh.Trimesh(vertices=self.vertices(weights,name),faces=f,process=False)
            tex = uv["TEXCOORD_0"].copy()
            tex[:,1] = 1.-tex[:,1]  # trimesh convention, not raw glTF
            mesh.visual = trimesh.visual.TextureVisuals(uv=tex)
            scene.add_geometry(mesh,geom_name=name,node_name=name)
        return scene,report


def main():
    from .morph_glb import export_glb
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--list",action="store_true")
    p.add_argument("--preset",default="neutral")
    p.add_argument("--weights",default="{}")
    p.add_argument("--triangle-budget",type=int,default=20000)
    p.add_argument("--native",action="store_true",help="export positive/negative glTF targets")
    p.add_argument("--targets",help="comma-separated controls for native export; default all")
    p.add_argument("--guides",type=Path,help="render registered guides for deformed anatomy")
    p.add_argument("--out",type=Path)
    args = p.parse_args()
    e = MorphEngine()
    if args.list:
        print(json.dumps(e.catalog,indent=2))
        return
    if not args.out or args.out.suffix.lower() != ".glb":
        p.error("--out must be a GLB path")
    if args.targets and not args.native:
        p.error("--targets requires --native")
    w = e.weights(args.preset,json.loads(args.weights))
    report = e.audit(w,args.triangle_budget)
    names = args.targets.split(",") if args.targets else None
    blob, export = export_glb(e,w,native=args.native,targets=names,triangle_budget=args.triangle_budget)
    report["export"] = export
    report["preset"] = args.preset
    args.out.parent.mkdir(parents=True,exist_ok=True)
    args.out.write_bytes(blob)
    args.out.with_suffix(".audit.json").write_text(json.dumps(report,indent=2))
    if args.guides:
        from .skin import guides
        scene,_ = e.scene(w,args.triangle_budget)
        guides(scene,args.guides)
    print(json.dumps(report,indent=2))


if __name__ == "__main__":
    main()
