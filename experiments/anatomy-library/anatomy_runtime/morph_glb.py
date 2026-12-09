"""Minimal GLB 2.0 writer preserving source indices and all original UV sets."""
import json
import struct
import numpy as np
import trimesh


def normals(v,f):
    # Area-weighted normals shared across coincident UV seam vertices.
    tri = v[f]
    n = np.cross(tri[:,1]-tri[:,0],tri[:,2]-tri[:,0])
    _, inv = np.unique(np.round(v,8),axis=0,return_inverse=True)
    inv = inv.reshape(-1)
    accum = np.zeros((inv.max()+1,3))
    for i in range(3):
        np.add.at(accum,inv[f[:,i]],n)
    result = accum[inv]
    length = np.linalg.norm(result,axis=1)
    result /= np.maximum(length[:,None],1e-20)
    result[length < 1e-20] = [0,1,0]
    return result


def export_glb(engine, weights, *, native=False, targets=None, triangle_budget=20000):
    if native and getattr(engine, "correctives", None):
        raise ValueError("nonlinear corrective targets require baked export")
    weights = engine.weights(overrides=weights)
    engine.audit(weights,triangle_budget)
    if targets is not None and not native:
        raise ValueError("targets require native export")
    names = list(engine.specs) if native and targets is None else list(targets or [])
    if len(set(names)) != len(names) or any(k not in engine.specs for k in names):
        raise ValueError("unknown or duplicate native targets")
    # Omitted active controls become the frozen base. Selected controls stay
    # editable. POSITION deltas are always evaluated on original coordinates.
    frozen = {k:w for k,w in weights.items() if k not in names}
    target_names = [k+suffix for k in names for suffix in ("_positive","_negative")]
    native_weights = [a for k in names for a in (max(weights[k],0.),max(-weights[k],0.))]
    doc = {"asset":{"version":"2.0","generator":"GeoMeshy Morph Engine"},
           "scene":0,"scenes":[{"nodes":[]}],"nodes":[],"meshes":[],
           "buffers":[],"bufferViews":[],"accessors":[],
           "materials":[{"name":"neutral_clay","pbrMetallicRoughness":
                         {"baseColorFactor":[.67,.63,.56,1.],"metallicFactor":0.,"roughnessFactor":.85}}],
           "extras":{"reference_sha256":engine.reference_digest,"uv_sha256":engine.uv_digest,
                     "weights":weights,"frozen_weights":frozen}}
    binary = bytearray()

    def accessor(array, kind, component=5126, target=None, bounds=False):
        dtype = "<f4" if component == 5126 else "<u4"
        a = np.ascontiguousarray(array,dtype=dtype)
        while len(binary)%4:
            binary.append(0)
        view = {"buffer":0,"byteOffset":len(binary),"byteLength":a.nbytes}
        if target is not None:
            view["target"] = target
        binary.extend(a.tobytes())
        vi = len(doc["bufferViews"])
        doc["bufferViews"].append(view)
        acc = {"bufferView":vi,"componentType":component,"count":len(a),"type":kind}
        if bounds:
            acc["min"] = np.atleast_1d(a.min(axis=0)).tolist()
            acc["max"] = np.atleast_1d(a.max(axis=0)).tolist()
        ai = len(doc["accessors"])
        doc["accessors"].append(acc)
        return ai

    for name,(_,f,uv) in engine.parts.items():
        v = engine.vertices(frozen if native else weights,name)
        normal = normals(v,f)
        attrs = {"POSITION":accessor(v,"VEC3",target=34962,bounds=True),
                 "NORMAL":accessor(normal,"VEC3",target=34962)}
        for key,values in sorted(uv.items()):
            attrs[key] = accessor(values,"VEC2",target=34962)
        primitive = {"attributes":attrs,"indices":accessor(f.ravel(),"SCALAR",5125,34963),
                     "material":0,"mode":4}
        mesh = {"name":name,"primitives":[primitive]}
        if names:
            primitive["targets"] = []
            for k in names:
                for sign in (1,-1):
                    delta = (engine.signed_target(k,name,sign) if hasattr(engine,"signed_target")
                             else engine.target(k,name)*sign)
                    dn = normals(v+delta,f)-normal
                    primitive["targets"].append({"POSITION":accessor(delta,"VEC3",target=34962,bounds=True),
                                                 "NORMAL":accessor(dn,"VEC3",target=34962)})
            mesh["weights"] = native_weights
            mesh["extras"] = {"targetNames":target_names}
        idx = len(doc["meshes"])
        doc["meshes"].append(mesh)
        doc["nodes"].append({"name":name,"mesh":idx})
        doc["scenes"][0]["nodes"].append(idx)
    while len(binary)%4:
        binary.append(0)
    doc["buffers"] = [{"byteLength":len(binary)}]
    payload = json.dumps(doc,separators=(",",":"),allow_nan=False).encode()
    payload += b" "*((-len(payload))%4)
    blob = (struct.pack("<4sII",b"glTF",2,12+8+len(payload)+8+len(binary))
            +struct.pack("<I4s",len(payload),b"JSON")+payload
            +struct.pack("<I4s",len(binary),b"BIN\x00")+binary)
    return blob,{"native":native,"target_names":target_names,"target_count":len(target_names),
                 "bytes":len(blob),"normal_blend_approximation":bool(names)}
