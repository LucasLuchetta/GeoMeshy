"""Import a local, static single-node anatomy GLB without rewriting its binary payload."""
import argparse
import hashlib
import json
import struct
from pathlib import Path

import numpy as np
import trimesh


def import_base(source, destination, height=1.75, triangle_budget=20000, front='+Z'):
    source, destination = Path(source), Path(destination)
    if source.resolve() == destination.resolve():
        raise ValueError('source and destination must differ')
    if not np.isfinite(height) or height <= 0 or type(triangle_budget) is not int or triangle_budget <= 0 or front not in ('+Z', '-Z'):
        raise ValueError('invalid height, budget or front')
    raw = source.read_bytes()
    if len(raw) < 28 or struct.unpack_from('<4sII', raw) != (b'glTF', 2, len(raw)):
        raise ValueError('expected GLB 2.0')
    n, kind = struct.unpack_from('<II', raw, 12)
    if kind != 0x4e4f534a or n + 28 > len(raw):
        raise ValueError('invalid JSON chunk')
    doc = json.loads(raw[20:20+n])
    length, kind = struct.unpack_from('<II', raw, 20+n)
    if kind != 0x004e4942 or 28+n+length != len(raw):
        raise ValueError('expected a single BIN chunk')
    if len(doc.get('nodes', [])) != 1 or len(doc.get('meshes', [])) != 1 or len(doc.get('buffers', [])) != 1 or doc.get('skins') or doc.get('animations'):
        raise ValueError('expected a static single-node embedded mesh')
    node = doc['nodes'][0]
    prims = doc['meshes'][0]['primitives']
    if node.get('mesh') != 0 or node.get('children') or 'skin' in node or len(prims) != 1:
        raise ValueError('unsupported hierarchy or primitive count')
    prim = prims[0]
    if prim.get('mode', 4) != 4 or prim.get('targets') or prim.get('extensions') or 'indices' not in prim or not {'POSITION','NORMAL','TEXCOORD_0'} <= set(prim['attributes']):
        raise ValueError('expected indexed, uncompressed, UV-mapped triangles with normals')
    if doc['buffers'][0].get('uri') or any('bufferView' not in i for i in doc.get('images', [])):
        raise ValueError('external resources unsupported')
    scene = trimesh.load(source, force='scene', process=False)
    if len(scene.graph.nodes_geometry) != 1:
        raise ValueError('expected one geometry instance')
    transform, name = scene.graph[scene.graph.nodes_geometry[0]]
    mesh = scene.geometry[name]
    v = trimesh.transform_points(mesh.vertices, transform)
    f = np.asarray(mesh.faces)
    if not len(f) or not np.isfinite(v).all() or len(f) > triangle_budget or np.linalg.det(transform[:3,:3]) <= 0:
        raise ValueError('invalid geometry, reflected transform or triangle budget exceeded')
    lo, hi = v.min(0), v.max(0)
    if hi[1] <= lo[1]:
        raise ValueError('zero height')
    origin = np.array([(lo[0]+hi[0])/2, lo[1], (lo[2]+hi[2])/2])
    factor = float(height/(hi[1]-lo[1]))
    normalizer = np.eye(4)
    normalizer[:3,:3] = np.diag([1,1,1] if front == '+Z' else [-1,1,-1])*factor
    normalizer[:3,3] = -normalizer[:3,:3]@origin
    matrix = normalizer@transform
    for key in ('translation','rotation','scale','matrix'):
        node.pop(key,None)
    node['matrix'] = matrix.T.ravel().tolist()
    payload = raw[28+n:]
    js = json.dumps(doc,separators=(',',':')).encode()
    js += b' '*((-len(js))%4)
    output = struct.pack('<4sIIII',b'glTF',2,28+len(js)+len(payload),len(js),0x4e4f534a)+js+struct.pack('<II',len(payload),0x004e4942)+payload
    destination.parent.mkdir(parents=True,exist_ok=True)
    destination.write_bytes(output)
    check = trimesh.load(destination,force='scene',process=False)
    t2, name2 = check.graph[check.graph.nodes_geometry[0]]
    m2 = check.geometry[name2]
    if not np.array_equal(m2.faces,f) or not np.allclose(trimesh.transform_points(m2.vertices,t2),trimesh.transform_points(v,normalizer),atol=1e-7,rtol=0):
        raise RuntimeError('geometry roundtrip mismatch')
    welded = trimesh.Trimesh(vertices=v,faces=f,process=False)
    welded.merge_vertices(merge_tex=True,merge_norm=True,digits_vertex=8)
    audit = {'schema':'geomeshy.local-anatomy.v1','source_sha256':hashlib.sha256(raw).hexdigest(),'output_sha256':hashlib.sha256(output).hexdigest(),'triangles':len(f),'triangle_budget':triangle_budget,'height':height,'source_front':front,'front':'+Z','up':'+Y','welded_vertices':len(welded.vertices),'watertight_welded':bool(welded.is_watertight),'winding_consistent':bool(welded.is_winding_consistent),'binary_payload_preserved':True,'source_license':'unverified','distribution':'local_only','rigged':False,'self_intersection_checked':False,'semantic_landmarks_validated':False}
    destination.with_suffix('.manifest.json').write_text(json.dumps(audit,indent=2)+'\n')
    return audit


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source',type=Path)
    parser.add_argument('destination',type=Path)
    parser.add_argument('--height',type=float,default=1.75)
    parser.add_argument('--triangle-budget',type=int,default=20000)
    parser.add_argument('--front',choices=['+Z','-Z'],default='+Z')
    a = parser.parse_args()
    print(json.dumps(import_base(a.source,a.destination,a.height,a.triangle_budget,a.front),indent=2))


if __name__ == '__main__':
    main()
