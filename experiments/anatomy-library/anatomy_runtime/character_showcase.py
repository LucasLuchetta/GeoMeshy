"""Generate 12 actual clay GLBs, orthographic renders and reproducible recipes.

All twelve are Quaternius variants, not twelve independent anatomical families.
"""
import argparse
import hashlib
import json
from pathlib import Path
import time
import tracemalloc

from PIL import Image,ImageDraw
import trimesh

from .character import Character
from .skin import camera,render

VARIANTS = {
    "muscular_warrior":("athlete",{"biceps":.45,"pectorals":.35}),
    "giant_barbarian":("titan",{}),
    "slender_assassin":("slender",{}),
    "elder_mage_approx":("slender",{"height":-.15,"face_fullness":-.45,"neck_width":-.35}),
    "robust_knight":("stocky",{}),
    "dwarf":("dwarf",{}),
    "elf":("elf",{}),
    "orc":("orc",{}),
    "goblin_approx":("neutral",{"height":-.55,"leg_length":-.45,"head_size":.45,"ear_point":.8,"ear_size":.55,"jaw_width":-.35}),
    "young_adventurer":("adventurer",{}),
    "cartoon_warrior":("athlete",{"head_size":.55,"hand_size":.45,"leg_length":-.3}),
    "feminine_proportions_approx":("neutral",{"shoulder_width":-.45,"hip_width":.45,"waist_width":-.35,"jaw_width":-.4,"muscle":-.35}),
}


def generate(out,size=256):
    if not 128<=size<=1024:
        raise ValueError("invalid image size")
    out=Path(out);out.mkdir(parents=True,exist_ok=True)
    c=Character();combined=trimesh.Scene();scenes={};reports={}
    tracemalloc.start()
    for name,(preset,overrides) in VARIANTS.items():
        start=time.perf_counter()
        c.apply_preset(preset).morph(**overrides)
        report=c.export(out/(name+".glb"))
        scene,_=c.engine.scene(c.recipe()["weights"])
        scenes[name]=scene
        for part,m in scene.geometry.items():
            combined.add_geometry(m.copy(),geom_name=name+"_"+part)
        report.update({"seconds":time.perf_counter()-start,"glb_sha256":hashlib.sha256((out/(name+".glb")).read_bytes()).hexdigest(),
                       "python_peak_bytes_so_far":tracemalloc.get_traced_memory()[1],"same_topology_variant":True})
        reports[name]=report
    tracemalloc.stop()
    if len({r["glb_sha256"] for r in reports.values()})!=len(VARIANTS):
        raise ValueError("duplicate GLBs")
    cams={v:camera(combined,v,size) for v in ("front","right")}
    sheet=Image.new("RGB",(size*6,(size+24)*4),"#28303a")
    draw=ImageDraw.Draw(sheet)
    for n,(name,scene) in enumerate(scenes.items()):
        for k,(view,cam) in enumerate(cams.items()):
            rgba,_=render(scene,cam);img=Image.fromarray(rgba)
            img.save(out/(name+"_"+view+".png"))
            x,y=(n%6)*size,(n//6*2+k)*(size+24)
            sheet.paste(img,(x,y),img)
            draw.text((x+4,y+size+4),name+" / "+view,fill="white")
    sheet.save(out/"comparison.png")
    (out/"showcase.json").write_text(json.dumps(reports,indent=2))
    (out/"cameras.json").write_text(json.dumps(cams,indent=2))
    return reports


if __name__=="__main__":
    p=argparse.ArgumentParser();p.add_argument("--out",type=Path,required=True);p.add_argument("--size",type=int,default=256)
    a=p.parse_args();generate(a.out,a.size)
