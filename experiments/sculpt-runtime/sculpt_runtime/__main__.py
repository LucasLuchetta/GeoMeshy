import argparse,json,time,hashlib
from pathlib import Path
import trimesh
from .core import execute,ellipsoid,audit
from .paint import skin,eye
from .preview import sheet
from .budget import mesh_limits, check_triangle_budget

def build(recipe_path,out):
 t=time.monotonic();recipe=json.loads(Path(recipe_path).read_text());out=Path(out);out.mkdir(parents=True,exist_ok=True)
 subdivisions,budget=mesh_limits(recipe)
 head=execute(recipe);eyes=[ellipsoid(x['center'],x['radii'],subdivisions) for x in recipe.get('eyes',[])];parts=[head,*eyes];total=check_triangle_budget(parts,budget);scene=trimesh.Scene()
 for i,m in enumerate(parts):scene.add_geometry(m,node_name='head' if i==0 else f'eye_{i}',geom_name='head' if i==0 else f'eye_{i}')
 scene.export(out/'clay.glb');head.export(out/'surface.obj');sheet(parts,out/'clay.png',False)
 if recipe.get('eyes'):
  painted,tex=skin(head,eyes=recipe['eyes'] if recipe.get('paint_eyelids') else None,apertures=[o for o in recipe['operations'] if o['op']=='aperture'],mouth_curve=recipe.get('mouth_curve'),facial_hair=recipe.get('facial_hair'));tex.save(out/'skin.png');finished=[painted]
  for i,(m,info) in enumerate(zip(eyes,recipe['eyes'])):
   p,tex=eye(m,info['center'],info['radii'],style=recipe.get('eye_style','classic'));finished.append(p);tex.save(out/f'eye_{i}.png')
  scene=trimesh.Scene()
  for i,m in enumerate(finished):scene.add_geometry(m,node_name=f'part_{i}',geom_name=f'part_{i}')
  scene.export(out/'painted.glb');sheet(finished,out/'painted.png',True)
  reload=trimesh.load(out/'painted.glb',force='scene',process=False)
  portability=all(g.visual.kind=='texture' and g.visual.uv is not None and g.visual.material.baseColorTexture is not None for g in reload.geometry.values())
  if not portability:raise RuntimeError('UV or texture absent after GLB reload')
 else:portability=None
 report={'recipe':recipe['name'],'source_sha256':hashlib.sha256(Path(recipe_path).read_bytes()).hexdigest(),'parts':[audit(m) for m in parts],'total_triangles':total,'triangle_budget':budget,'eye_subdivisions':subdivisions,'uv_textures_roundtrip':portability,'seconds':round(time.monotonic()-t,3),'native_rust_tested':False,'artistic_approval':False}
 (out/'audit.json').write_text(json.dumps(report,indent=2));print(json.dumps(report,indent=2))

def main():
 p=argparse.ArgumentParser();p.add_argument('recipe');p.add_argument('--out',default='outputs/build');a=p.parse_args();build(a.recipe,a.out)
if __name__=='__main__':main()
