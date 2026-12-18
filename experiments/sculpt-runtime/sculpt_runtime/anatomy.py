"""Reference-derived anatomy experiment, independent of the native Rust CLI.

The template mode reuses CC0 topology explicitly; it is not mesh generation
from nothing. The section mode constructs a new radial mesh from measurements.
"""
import argparse
import json
from pathlib import Path
import numpy as np
import trimesh

ROOT = Path(__file__).resolve().parents[1] / "reference"
SOURCE_Y = np.array([-.00951, .15, .43, .81, .95, 1.19, 1.43, 1.55, 1.60, 1.81])
TARGET_Y = np.array([0., .12, .35, .59, .70, .88, 1.07, 1.15, 1.24, 2.])
WIDTH = np.array([1.18, 1.18, 1.10, 1.10, 1.05, .98, .85, 1.0, 2.8, 3.2])
DEPTH = np.array([1.20, 1.18, 1.10, 1.08, 1.04, 1.00, .90, 1.0, 2.6, 3.0])


def smoothstep(a, b, x):
    t = np.clip((x-a)/(b-a), 0, 1)
    return t*t*(3-2*t)


def deform(vertices, stylization=1., arm_angle=25.):
    """Continuous proportion field. Zero is identity in source coordinates."""
    if not np.isfinite([stylization, arm_angle]).all() or not 0 <= stylization <= 1 or not 0 <= arm_angle <= 40:
        raise ValueError("invalid stylization or arm angle")
    src = np.asarray(vertices, dtype=float)
    if src.ndim != 2 or src.shape[1] != 3 or not np.isfinite(src).all():
        raise ValueError("expected finite Nx3 vertices")
    x,y,z = src.T
    tx = x*np.interp(y,SOURCE_Y,WIDTH)
    ty = np.interp(y,SOURCE_Y,TARGET_Y)
    tz = z*np.interp(y,SOURCE_Y,DEPTH)
    # Arms in the reference are horizontal. Blend a compact, angled arm
    # transform into the torso, avoiding hard cuts at the shoulder.
    ax = np.abs(x)
    w = smoothstep(.16,.30,ax)*smoothstep(1.22,1.35,y)*(1-smoothstep(1.50,1.58,y))
    dx = (ax-.16)*.55
    dy = (y-1.43)*.80
    angle = np.deg2rad(arm_angle)
    ax2 = .145+dx*np.cos(angle)+dy*np.sin(angle)
    ay2 = 1.07-dx*np.sin(angle)+dy*np.cos(angle)
    target = np.column_stack([(1-w)*tx+w*np.sign(x)*ax2,(1-w)*ty+w*ay2,(1-w)*tz+w*z*.90])
    return src + stylization*(target-src)


def template_scene(data, stylization=1., arm_angle=25.):
    scene = trimesh.Scene()
    for part in data["parts"]:
        v = np.asarray(part["vertices"],dtype=float)*data["source_quantization_m"]
        f = np.asarray(part["faces"],dtype=np.int64).reshape(-1,3)
        mesh = trimesh.Trimesh(vertices=deform(v,stylization,arm_angle),faces=f,process=False)
        mesh.visual = trimesh.visual.ColorVisuals(mesh,vertex_colors=[222,216,202,255])
        scene.add_geometry(mesh,geom_name=part["name"],node_name=part["name"])
    return scene


def section_head(data, stylization=1., angular_samples=64):
    """New closed radial loft from measured sections, not original triangles.

    Outer-shell approximation cannot reconstruct orbital holes or inner lips.
    The bottom is capped at the sampled neck transition, not an anatomical cut.
    """
    if not 0 <= stylization <= 1 or angular_samples < 16 or angular_samples > 256 or angular_samples % 2:
        raise ValueError("invalid section settings")
    rows = np.asarray(data["rows"],dtype=float)*data["unit_m"]
    if rows.ndim != 2 or rows.shape[1] != 35 or np.any(np.diff(rows[:,0])<=0) or np.any(rows[:,2:]<=0):
        raise ValueError("invalid section data")
    theta = np.arange(angular_samples)*2*np.pi/angular_samples
    half = np.minimum(theta,2*np.pi-theta)
    r = np.array([np.interp(half,np.linspace(0,np.pi,33),row[2:]) for row in rows])
    v = np.stack([r*np.sin(theta),np.broadcast_to(rows[:,0,None],r.shape),rows[:,1,None]+r*np.cos(theta)],axis=-1).reshape(-1,3)
    faces = []
    for i in range(len(rows)-1):
        for k in range(angular_samples):
            a=i*angular_samples+k;b=i*angular_samples+(k+1)%angular_samples
            c=b+angular_samples;d=a+angular_samples
            faces.extend([(a,b,c),(a,c,d)])
    bot=len(v);top=bot+1
    v=np.vstack([v,[0,rows[0,0],rows[0,1]],[0,1.8100767,rows[-1,1]]])
    for k in range(angular_samples):
        kn=(k+1)%angular_samples;last=(len(rows)-1)*angular_samples
        faces.extend([(bot,kn,k),(top,last+k,last+kn)])
    mesh=trimesh.Trimesh(vertices=deform(v,stylization,0),faces=faces,process=False)
    mesh.fix_normals()
    return mesh


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--mode",choices=["template","sections"],default="template")
    p.add_argument("--stylization",type=float,default=1.)
    p.add_argument("--arm-angle",type=float,default=25.)
    p.add_argument("--out",type=Path,required=True)
    a=p.parse_args()
    data=json.loads((ROOT/("quaternius_template.json" if a.mode=="template" else "quaternius_head_sections.json")).read_text())
    result=template_scene(data,a.stylization,a.arm_angle) if a.mode=="template" else section_head(data,a.stylization)
    a.out.parent.mkdir(parents=True,exist_ok=True)
    result.export(a.out)
    meshes=list(result.geometry.values()) if isinstance(result,trimesh.Scene) else [result]
    report={"mode":a.mode,"source":data["source"],"source_git_blob":data["source_git_blob"],"triangles":sum(len(m.faces) for m in meshes),"artistic_approval":False,"rig_preserved":False,"parts":[{"vertices":len(m.vertices),"triangles":len(m.faces),"watertight_raw":bool(m.is_watertight),"winding_consistent":bool(m.is_winding_consistent)} for m in meshes]}
    a.out.with_suffix(".audit.json").write_text(json.dumps(report,indent=2))
    print(json.dumps(report,indent=2))

if __name__=="__main__":
    main()
