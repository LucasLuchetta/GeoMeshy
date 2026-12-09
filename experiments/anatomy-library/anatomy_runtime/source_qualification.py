"""Opt-in qualification of each pinned source control on the original anatomy."""
import argparse
import json
from pathlib import Path
import time

import numpy as np

from .source_character import SourceCharacter,install


def qualify(engine,budget=30000,weight=.25):
    if not 0<weight<=1:
        raise ValueError("weight must be in (0,1]")
    results={}
    for key,spec in engine.specs.items():
        if not engine.available(key):
            results[key]={"status":"not_installed"}
            continue
        sides={}
        for sign in (1,-1) if spec["negative"] else (1,):
            try:
                d=engine.signed_target(key,"body",sign)
                nonzero=int(np.count_nonzero(np.linalg.norm(d,axis=1)>1e-8))
                audit=engine.audit({key:sign*weight},budget)
                sides[str(sign)]={"status":"geometry_pass" if nonzero else "no_visible_effect",
                                  "nonzero_visible_vertices":nonzero,"surface":audit["surface"]}
            except (ValueError,OSError,KeyError) as exc:
                sides[str(sign)]={"status":"failed","error":str(exc)}
        results[key]={"status":"geometry_pass" if all(x["status"]=="geometry_pass" for x in sides.values()) else "needs_review","sides":sides}
    return {"source_revision":engine.catalog["revision"],"weight":weight,"triangles":len(engine.parts["body"][1]),
            "indexed":len(results),"geometry_pass":sum(r["status"]=="geometry_pass" for r in results.values()),
            "artistic_approval":False,"results":results}


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--root",type=Path,required=True)
    p.add_argument("--out",type=Path,required=True)
    p.add_argument("--install-all",action="store_true")
    p.add_argument("--triangle-budget",type=int,default=30000)
    a=p.parse_args()
    start=time.perf_counter()
    if a.install_all:
        install(a.root,all_controls=True)
    report=qualify(SourceCharacter(a.root),a.triangle_budget)
    report["seconds"]=time.perf_counter()-start
    a.out.parent.mkdir(parents=True,exist_ok=True)
    a.out.write_text(json.dumps(report,indent=2))
    print(json.dumps({k:v for k,v in report.items() if k!="results"},indent=2))
