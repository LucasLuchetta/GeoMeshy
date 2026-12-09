"""Real upstream anatomy smoke and rig export; requires installed pinned assets."""
import argparse
import json
from pathlib import Path
import time

from .character import Character
from .skin import camera,render
from PIL import Image


def main():
    p=argparse.ArgumentParser()
    p.add_argument("--root",type=Path,required=True)
    p.add_argument("--out",type=Path,required=True)
    a=p.parse_args()
    c=Character("makehuman_cc0",source_root=a.root,triangle_budget=30000)
    a.out.mkdir(parents=True,exist_ok=True)
    start=time.perf_counter()
    c.morph(nose_nose_scale_horiz=.2,torso_torso_muscle_pectoral=.2)
    report=c.enable_rig().export(a.out/"rigged.glb")
    scene,_=c.engine.scene(c.recipe()["weights"],30000)
    for view in ("front","right"):
        rgba,_=render(scene,camera(scene,view,256))
        Image.fromarray(rgba).save(a.out/(view+".png"))
    report["seconds"]=time.perf_counter()-start
    (a.out/"report.json").write_text(json.dumps(report,indent=2))


if __name__=="__main__":
    main()
