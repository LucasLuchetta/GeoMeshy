"""Agent-facing character API with explicit anatomy and validation contracts."""
import json
from pathlib import Path
import numpy as np

from .character_engine import CharacterEngine
from .source_character import SourceCharacter
from .geometry_quality import surface_metrics, enforce_surface
from .equipment import SurfaceAttachment, clearance_report
from .rigging import Rig, append_skin, rotation


class Character:
    def __init__(self, anatomy="quaternius", *, source_root=None, manifest=None, triangle_budget=20000):
        if type(triangle_budget) is not int or triangle_budget<=0:
            raise ValueError("invalid budget")
        self.anatomy,self.triangle_budget=anatomy,triangle_budget
        if anatomy=="quaternius":
            self.engine=CharacterEngine(manifest)
        elif anatomy=="makehuman_cc0" and source_root is not None and manifest is None:
            self.engine=SourceCharacter(source_root)
        else:
            raise ValueError("unknown anatomy or missing source root")
        self._weights={}
        self._attachments={}
        self._rig=False

    def discover(self):
        d=self.engine.discover()
        d.update({"anatomy":self.anatomy,"triangle_budget":self.triangle_budget,
                  "triangles":sum(len(f) for _,f,_ in self.engine.parts.values()),
                  "rig_supported":self.anatomy=="makehuman_cc0",
                  "presets":list(self.engine.catalog["presets"]) if self.anatomy=="quaternius" else ["neutral"]})
        return d

    def apply_preset(self,name):
        if self.anatomy=="quaternius":
            self._weights={k:v for k,v in self.engine.weights(name).items() if v}
        elif name=="neutral":
            self._weights={}
        else:
            raise ValueError("no qualified source preset: "+name)
        return self

    def morph(self, **weights):
        candidate={**self._weights,**weights}
        self._weights={k:v for k,v in self.engine.weights(overrides=candidate).items() if v}
        return self

    def recipe(self):
        return {"schema":1,"anatomy":self.anatomy,"reference_sha256":self.engine.reference_digest,
                "manifest_sha256":getattr(self.engine,"manifest_sha256",None),
                "asset_sha256":getattr(self.engine,"asset_sha256",{}),
                "source_revision":getattr(self.engine,"catalog",{}).get("revision"),
                "triangle_budget":self.triangle_budget,"weights":dict(self._weights),"rig":self._rig}

    def load_recipe(self,recipe):
        current=self.recipe()
        for k in ("schema","anatomy","reference_sha256","manifest_sha256","asset_sha256","source_revision","triangle_budget"):
            if recipe.get(k)!=current[k]:
                raise ValueError("recipe identity mismatch: "+k)
        w=self.engine.weights(overrides=recipe.get("weights",{}))
        rig=recipe.get("rig",False)
        if type(rig) is not bool or (rig and self.anatomy!="makehuman_cc0"):
            raise ValueError("invalid rig recipe")
        self._weights={k:v for k,v in w.items() if v}
        self._rig=rig
        return self

    def enable_rig(self):
        if self.anatomy!="makehuman_cc0":
            raise ValueError("rig requires source joint landmarks")
        self._rig=True
        return self

    def bind_equipment(self,name,vertices,faces,*,max_distance=.12,allowed_faces=None):
        if not name or name in self._attachments:
            raise ValueError("duplicate or empty equipment name")
        v,f,_=self.engine.parts["body"]
        gv,gf=np.asarray(vertices,float),np.asarray(faces)
        if gf.ndim!=2 or gf.shape[1]!=3 or gf.dtype.kind not in "iu" or not len(gf) or gf.min()<0 or gf.max()>=len(gv):
            raise ValueError("invalid equipment indices")
        binding=SurfaceAttachment.bind(v,f,gv,max_distance=max_distance,allowed_faces=allowed_faces)
        self._attachments[name]=(binding,gf.astype(np.int64).copy())
        return self

    def fitted_equipment(self,clearance=0.):
        v,f,_=self.engine.parts["body"]
        p=self.engine.vertices(self._weights,"body")
        return {k:(binding.fit(v,f,p,clearance=clearance),faces.copy()) for k,(binding,faces) in self._attachments.items()}

    def validate(self, *, check_intersections=False, max_candidates=100000):
        report=self.engine.audit(self._weights,self.triangle_budget)
        report["surface_quality"]={k:enforce_surface(surface_metrics(v,self.engine.vertices(self._weights,k),f)) for k,(v,f,_) in self.engine.parts.items()}
        if check_intersections:
            from .intersections import self_intersections
            report["intersection_diagnostics"]={k:self_intersections(self.engine.vertices(self._weights,k),f,max_candidates=max_candidates) for k,(_,f,_) in self.engine.parts.items()}
            report["self_intersection_checked"]=all(m["complete"] for m in report["intersection_diagnostics"].values())
        v,f,_=self.engine.parts["body"]
        p=self.engine.vertices(self._weights,"body")
        report["equipment"]={k:clearance_report(p,f,gv) for k,(gv,_) in self.fitted_equipment().items()}
        if self._rig:
            rig=Rig.from_landmarks(self.engine.landmarks(self._weights))
            idx,w=rig.influences(p)
            poses={"elbows":{"l-elbow":rotation([0,0,1],.8),"r-elbow":rotation([0,0,1],-.8)},
                   "knees":{"l-knee":rotation([1,0,0],.6),"r-knee":rotation([1,0,0],.6)},
                   "shoulders":{"l-shoulder":rotation([0,0,1],-.4),"r-shoulder":rotation([0,0,1],.4)},
                   "hips_head":{"l-upper-leg":rotation([1,0,0],.3),"head":rotation([0,1,0],.3)}}
            report["rig"]={"joints":len(rig.names),"pose_quality":{k:surface_metrics(p,rig.deform(p,idx,w,pose),f) for k,pose in poses.items()},
                           "weights":"proximity_experimental","artistic_approval":False}
        return report

    def export_bytes(self):
        report=self.validate()
        # Equipment is a separate fitted mesh output in this phase; do not silently omit it.
        if self._attachments:
            raise ValueError("use export_equipment for fitted meshes; combined character export not qualified")
        from .morph_glb import export_glb
        blob,meta=export_glb(self.engine,self._weights,triangle_budget=self.triangle_budget)
        if self._rig:
            rig=Rig.from_landmarks(self.engine.landmarks(self._weights))
            blob=append_skin(blob,rig,{k:self.engine.vertices(self._weights,k) for k in self.engine.parts})
        report["export"]={**meta,"bytes":len(blob),"rigged":self._rig}
        return blob,report

    def export_equipment(self,directory):
        import trimesh
        directory=Path(directory)
        directory.mkdir(parents=True,exist_ok=True)
        for i,(name,(v,f)) in enumerate(self.fitted_equipment().items()):
            # Stable index avoids arbitrary file paths from equipment IDs.
            mesh=trimesh.Trimesh(vertices=v,faces=f,process=False)
            mesh.export(directory/f"equipment_{i}.glb")
        (directory/"equipment.json").write_text(json.dumps(list(self._attachments),indent=2))

    def export(self,path):
        path=Path(path)
        if path.suffix.lower()!=".glb":
            raise ValueError("expected GLB path")
        blob,report=self.export_bytes()
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_bytes(blob)
        path.with_suffix(".recipe.json").write_text(json.dumps(self.recipe(),indent=2))
        path.with_suffix(".audit.json").write_text(json.dumps(report,indent=2))
        return report
