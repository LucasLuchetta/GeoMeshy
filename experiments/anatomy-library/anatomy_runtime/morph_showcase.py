"""Generate an auditable clay showcase of six actual anatomies."""
import argparse
import json
from pathlib import Path
from PIL import Image, ImageDraw
from .morph_engine import MorphEngine
from .morph_glb import export_glb
from .skin import camera, render

PRESETS=("athlete","titan","slender","stocky","elf","dwarf")

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--out",type=Path,required=True)
    args=p.parse_args()
    args.out.mkdir(parents=True,exist_ok=True)
    e=MorphEngine()
    report={}
    for name in PRESETS:
        w=e.weights(name)
        blob,_=export_glb(e,w)
        (args.out/(name+".glb")).write_bytes(blob)
        scene,audit=e.scene(w)
        report[name]=audit
        # skin.guides is the canonical calibrated renderer; retain metadata.
        from .skin import guides
        guides(scene,args.out/name,size=512)
    (args.out/"audit.json").write_text(json.dumps(report,indent=2))

if __name__=="__main__":
    main()
