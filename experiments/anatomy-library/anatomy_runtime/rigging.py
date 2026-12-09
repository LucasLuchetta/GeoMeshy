"""Experimental humanoid rig using deformed joint landmarks and normalized LBS."""
from dataclasses import dataclass
import json
import struct

import numpy as np

# Parent-before-child order; names correspond to source OBJ joint groups.
HUMANOID = (
    ("pelvis",None),("spine-1","pelvis"),("spine-2","spine-1"),
    ("spine-3","spine-2"),("spine-4","spine-3"),("head","spine-4"),
    ("l-clavicle","spine-4"),("l-shoulder","l-clavicle"),("l-elbow","l-shoulder"),("l-hand","l-elbow"),
    ("r-clavicle","spine-4"),("r-shoulder","r-clavicle"),("r-elbow","r-shoulder"),("r-hand","r-elbow"),
    ("l-upper-leg","pelvis"),("l-knee","l-upper-leg"),("l-ankle","l-knee"),("l-foot-1","l-ankle"),
    ("r-upper-leg","pelvis"),("r-knee","r-upper-leg"),("r-ankle","r-knee"),("r-foot-1","r-ankle"),
)


@dataclass(frozen=True)
class Rig:
    names: tuple
    parents: np.ndarray
    joints: np.ndarray

    @classmethod
    def from_landmarks(cls,landmarks,definition=HUMANOID):
        names=tuple(k for k,_ in definition)
        parents=np.array([-1 if p is None else names.index(p) for _,p in definition],np.int64)
        if len(set(names))!=len(names) or np.count_nonzero(parents==-1)!=1 or any(p>=i for i,p in enumerate(parents)):
            raise ValueError("invalid hierarchy")
        pos=np.array([landmarks["joint-"+k] for k in names],float)
        if pos.shape!=(len(names),3) or not np.isfinite(pos).all():
            raise ValueError("invalid joint landmarks")
        return cls(names,parents,pos)

    def influences(self,vertices):
        """Initial proximity weights. Not artist-painted weights or automatic anatomy segmentation."""
        v=np.asarray(vertices,float)
        if v.ndim!=2 or v.shape[1]!=3 or not np.isfinite(v).all():
            raise ValueError("invalid vertices")
        distances=[]
        for i,p in enumerate(self.parents):
            # A bone controls its outgoing segment; terminal joint uses a point.
            children=np.flatnonzero(self.parents==i)
            a=self.joints[i]
            if not len(children):
                distances.append(np.linalg.norm(v-a,axis=1))
                continue
            options=[]
            for child in children:
                d=self.joints[child]-a
                t=np.clip((v-a)@d/max(d@d,1e-12),0,1)
                options.append(np.linalg.norm(v-a-t[:,None]*d,axis=1))
            distances.append(np.min(options,axis=0))
        dist=np.column_stack(distances)
        k=min(4,len(self.names))
        idx=np.argsort(dist,axis=1,kind="stable")[:,:k]
        near=np.take_along_axis(dist,idx,axis=1)
        w=1/np.maximum(near,.015)**4
        w/=w.sum(axis=1,keepdims=True)
        if k<4:
            idx=np.pad(idx,((0,0),(0,4-k)))
            w=np.pad(w,((0,0),(0,4-k)))
        return idx.astype(np.uint16),w.astype(np.float32)

    def bind_matrices(self):
        m=np.repeat(np.eye(4)[None],len(self.names),axis=0)
        m[:,:3,3]=self.joints
        return m

    def posed_matrices(self,rotations):
        unknown=set(rotations)-set(self.names)
        if unknown:
            raise ValueError("unknown pose joints: "+str(unknown))
        result=[]
        for i,p in enumerate(self.parents):
            m=np.eye(4)
            m[:3,3]=self.joints[i] if p<0 else self.joints[i]-self.joints[p]
            if self.names[i] in rotations:
                r=np.asarray(rotations[self.names[i]],float)
                if r.shape!=(3,3) or not np.isfinite(r).all() or not np.allclose(r.T@r,np.eye(3),atol=1e-6) or not np.isclose(np.linalg.det(r),1,atol=1e-6):
                    raise ValueError("pose must be a proper rotation")
                m[:3,:3]=r
            result.append(m if p<0 else result[p]@m)
        return np.array(result)

    def deform(self,vertices,indices,weights,rotations):
        v=np.asarray(vertices,float)
        indices,weights=np.asarray(indices),np.asarray(weights,float)
        if indices.shape!=weights.shape or indices.shape!=(len(v),4) or indices.dtype.kind not in "iu" or indices.min()<0 or indices.max()>=len(self.names) or not np.isfinite(weights).all() or np.any(weights<0) or not np.allclose(weights.sum(1),1,atol=1e-6):
            raise ValueError("invalid skin weights")
        matrices=self.posed_matrices(rotations)@np.linalg.inv(self.bind_matrices())
        homo=np.column_stack((v,np.ones(len(v))))
        transformed=np.einsum("nkij,nj->nki",matrices[indices],homo)
        return np.einsum("nk,nki->ni",weights,transformed)[:,:3]


def rotation(axis,radians):
    axis=np.asarray(axis,float)
    if axis.shape!=(3,) or not np.isfinite(axis).all() or np.linalg.norm(axis)<1e-12 or not np.isfinite(radians):
        raise ValueError("invalid rotation")
    x,y,z=axis/np.linalg.norm(axis)
    k=np.array([[0,-z,y],[z,0,-x],[-y,x,0]])
    return np.eye(3)+np.sin(radians)*k+(1-np.cos(radians))*(k@k)


def append_skin(blob,rig,parts):
    """Add a glTF skin to a baked GeoMeshy GLB. parts maps mesh name to positions."""
    magic,version,length=struct.unpack_from("<4sII",blob)
    if (magic,version,length)!=(b"glTF",2,len(blob)):
        raise ValueError("invalid GLB")
    n,kind=struct.unpack_from("<I4s",blob,12)
    if kind!=b"JSON":
        raise ValueError("missing JSON")
    doc=json.loads(blob[20:20+n])
    m,kind=struct.unpack_from("<I4s",blob,20+n)
    if kind!=b"BIN\x00" or m!=len(blob)-28-n or "skins" in doc:
        raise ValueError("invalid baked GLB")
    binary=bytearray(blob[28+n:])
    if any("targets" in p for mesh in doc["meshes"] for p in mesh["primitives"]):
        raise ValueError("skin export currently supports baked geometry only")

    def acc(data,dtype,component,kind,target=None):
        a=np.ascontiguousarray(data,dtype=dtype)
        binary.extend(b"\x00"*((-len(binary))%4))
        view={"buffer":0,"byteOffset":len(binary),"byteLength":a.nbytes}
        if target:
            view["target"]=target
        binary.extend(a.tobytes())
        vi=len(doc["bufferViews"]);doc["bufferViews"].append(view)
        i=len(doc["accessors"])
        doc["accessors"].append({"bufferView":vi,"componentType":component,"count":len(a),"type":kind})
        return i

    offset=len(doc["nodes"])
    for i,p in enumerate(rig.parents):
        children=np.flatnonzero(rig.parents==i)
        node={"name":rig.names[i],"translation":(rig.joints[i] if p<0 else rig.joints[i]-rig.joints[p]).tolist()}
        if len(children):
            node["children"]=[offset+int(c) for c in children]
        doc["nodes"].append(node)
    root=offset+int(np.flatnonzero(rig.parents<0)[0])
    doc["scenes"][doc["scene"]]["nodes"].append(root)
    ibm=np.linalg.inv(rig.bind_matrices()).transpose(0,2,1).reshape(-1,16)
    doc["skins"]=[{"name":"humanoid_lbs","joints":list(range(offset,offset+len(rig.names))),"skeleton":root,
                  "inverseBindMatrices":acc(ibm,"<f4",5126,"MAT4")}]
    for node in doc["nodes"][:offset]:
        if "mesh" not in node:
            continue
        mesh=doc["meshes"][node["mesh"]]
        v=parts[mesh["name"]]
        joints,weights=rig.influences(v)
        for p in mesh["primitives"]:
            if doc["accessors"][p["attributes"]["POSITION"]]["count"]!=len(v):
                raise ValueError("skin/position count mismatch")
            p["attributes"]["JOINTS_0"]=acc(joints,"<u2",5123,"VEC4",34962)
            p["attributes"]["WEIGHTS_0"]=acc(weights,"<f4",5126,"VEC4",34962)
        node["skin"]=0
    binary.extend(b"\x00"*((-len(binary))%4))
    doc["buffers"][0]["byteLength"]=len(binary)
    raw=json.dumps(doc,separators=(",",":"),allow_nan=False).encode()
    raw+=b" "*((-len(raw))%4)
    return struct.pack("<4sII",b"glTF",2,28+len(raw)+len(binary))+struct.pack("<I4s",len(raw),b"JSON")+raw+struct.pack("<I4s",len(binary),b"BIN\x00")+binary
