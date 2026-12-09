"""Topology-bound clothing attachment and first-pass skinning.

Not collision-free garment simulation; use explicit region restrictions.
"""
from dataclasses import dataclass
import numpy as np

from .geometry_quality import bind_surface, interpolate_field
from .target_assets import topology_id


def triangle_frames(tri):
    x=tri[:,1]-tri[:,0]
    z=np.cross(x,tri[:,2]-tri[:,0])
    nx,nz=np.linalg.norm(x,axis=1),np.linalg.norm(z,axis=1)
    if np.any(nx<1e-10) or np.any(nz<1e-12):
        raise ValueError("collapsed attachment triangle")
    x=x/nx[:,None]
    z=z/nz[:,None]
    y=np.cross(z,x)
    return np.stack((x,y,z),axis=2)


@dataclass(frozen=True)
class SurfaceAttachment:
    topology: str
    triangles: np.ndarray
    barycentric: np.ndarray
    local_offsets: np.ndarray

    @classmethod
    def bind(cls, body_vertices, body_faces, garment_vertices, *, max_distance=.12, allowed_faces=None):
        v,f=np.asarray(body_vertices,float),np.asarray(body_faces,np.int64)
        binding=bind_surface(v,f,garment_vertices,max_distance=max_distance,allowed_faces=allowed_faces)
        frame=triangle_frames(v[f[binding["faces"]]])
        offsets=np.einsum("nji,nj->ni",frame,binding["offset"])
        return cls(topology_id(v,f),binding["faces"],binding["barycentric"],offsets)

    def fit(self, base_vertices, body_faces, deformed_vertices, *, clearance=0.):
        v,f,d=np.asarray(base_vertices,float),np.asarray(body_faces,np.int64),np.asarray(deformed_vertices,float)
        if topology_id(v,f)!=self.topology or v.shape!=d.shape or not np.isfinite(d).all():
            raise ValueError("attachment topology mismatch")
        if not np.isfinite(clearance) or clearance<0:
            raise ValueError("invalid clearance")
        tris=d[f[self.triangles]]
        frame=triangle_frames(tris)
        center=np.einsum("ni,nij->nj",self.barycentric,tris)
        offset=self.local_offsets.copy()
        offset[:,2]=np.maximum(offset[:,2],clearance) if clearance else offset[:,2]
        return center+np.einsum("nij,nj->ni",frame,offset)

    def transfer_weights(self, body_faces, joint_weights):
        dense=interpolate_field(body_faces,joint_weights,{"faces":self.triangles,"barycentric":self.barycentric})
        dense=np.maximum(dense,0.)
        if np.any(dense.sum(1)<=0):
            raise ValueError("unweighted garment vertices")
        return dense/dense.sum(1)[:,None]

    def covered_faces(self, body_faces, *, rings=0):
        """Candidate hide mask only; artist must approve before removing triangles."""
        if type(rings) is not int or not 0<=rings<=5:
            raise ValueError("invalid ring count")
        f=np.asarray(body_faces,np.int64)
        selected=np.unique(self.triangles)
        for _ in range(rings):
            selected=np.flatnonzero(np.isin(f,f[selected].ravel()).any(1))
        return selected


def clearance_report(body_vertices,body_faces,garment_vertices,*,max_distance=.25,allowed_faces=None):
    """Signed local normal offset, not an inside/outside or intersection test."""
    v,f=np.asarray(body_vertices,float),np.asarray(body_faces,np.int64)
    b=bind_surface(v,f,garment_vertices,max_distance=max_distance,allowed_faces=allowed_faces)
    normal=triangle_frames(v[f[b["faces"]]])[:,:,2]
    signed=np.einsum("ni,ni->n",normal,b["offset"])
    return {"min_signed_clearance_m":float(signed.min()),
            "negative_clearance_vertices":int((signed<0).sum()),
            "self_intersection_checked":False,"collision_free":False}
