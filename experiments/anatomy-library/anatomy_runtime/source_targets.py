"""Verified upstream morph pack loader; original source mesh is required."""
import hashlib
import json
from pathlib import Path

import numpy as np

from .target_assets import parse_makehuman_target, topology_id, TargetAsset


def git_blob_sha1(data):
    return hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()


def read_obj_ordered(raw):
    vertices, faces = [], []
    for line in raw.decode("utf-8").splitlines():
        fields = line.split("#",1)[0].split()
        if not fields:
            continue
        if fields[0] == "v":
            if len(fields) != 4:
                raise ValueError("expected xyz OBJ vertex")
            vertices.append([float(x) for x in fields[1:]])
        elif fields[0] == "f":
            ids = [int(x.split("/")[0]) for x in fields[1:]]
            if len(ids) < 3 or any(i <= 0 or i > len(vertices) for i in ids):
                raise ValueError("unsupported OBJ face indices")
            faces.extend([[ids[0]-1,ids[i]-1,ids[i+1]-1] for i in range(1,len(ids)-1)])
    v, f = np.asarray(vertices,float), np.asarray(faces,dtype=np.int64)
    topology_id(v,f)
    return v,f


def load_source_pair(pack_path, base_obj, control_id, *, unit_scale):
    """Bind original sculpt deltas to verified source OBJ; never to Quaternius.

    unit_scale is explicit because topology equality alone does not establish units.
    """
    if not np.isfinite(unit_scale) or unit_scale <= 0:
        raise ValueError("invalid unit scale")
    pack = json.loads(Path(pack_path).read_text(encoding="utf-8"))
    if pack.get("schema") != 1 or pack.get("license") != "CC0-1.0":
        raise ValueError("unsupported source pack")
    raw = Path(base_obj).read_bytes()
    if git_blob_sha1(raw) != pack["base"]["git_blob_sha1"]:
        raise ValueError("upstream OBJ blob hash mismatch")
    v,f = read_obj_ordered(raw)
    v *= unit_scale
    matches = [c for c in pack["controls"] if c["id"] == control_id]
    if len(matches) != 1:
        raise ValueError("unknown or duplicate source control")
    item = matches[0]
    deltas = []
    for sign in ("positive","negative"):
        entry = item[sign]
        payload = entry["text"].encode("utf-8")
        if git_blob_sha1(payload) != entry["git_blob_sha1"]:
            raise ValueError("upstream target blob hash mismatch")
        deltas.append(parse_makehuman_target(entry["text"],len(v),unit_scale))
    origin = "https://github.com/"+pack["source"]+"/tree/"+pack["revision"]
    asset = TargetAsset(control_id,topology_id(v,f),origin,pack["license"],item["category"],*deltas)
    return v,f,asset
