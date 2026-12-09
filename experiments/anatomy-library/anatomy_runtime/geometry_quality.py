"""Geometry diagnostics and barycentric surface correspondence.

Metrics are conservative local checks, not a proof of intersection freedom.
"""
import numpy as np
import trimesh


def surface_metrics(base, final, faces):
    a,b = np.asarray(base,float),np.asarray(final,float)
    f = np.asarray(faces,np.int64)
    if a.shape != b.shape or not np.isfinite(a).all() or not np.isfinite(b).all():
        raise ValueError("invalid geometry")
    ta,tb = a[f],b[f]
    na = np.cross(ta[:,1]-ta[:,0],ta[:,2]-ta[:,0])
    nb = np.cross(tb[:,1]-tb[:,0],tb[:,2]-tb[:,0])
    aa,ab = np.linalg.norm(na,axis=1),np.linalg.norm(nb,axis=1)
    ok = aa>1e-12
    ratios = ab[ok]/aa[ok]
    # Large normal changes are warnings, not proof of inverted topology.
    cos = (na[ok]*nb[ok]).sum(1)/np.maximum(aa[ok]*ab[ok],1e-20)
    edges = f[:,[0,1,1,2,2,0]].reshape(-1,2)
    ea = np.linalg.norm(a[edges[:,0]]-a[edges[:,1]],axis=1)
    eb = np.linalg.norm(b[edges[:,0]]-b[edges[:,1]],axis=1)
    valid = ea>1e-8
    er = eb[valid]/ea[valid]
    _, first, inverse = np.unique(a,axis=0,return_index=True,return_inverse=True)
    gap = np.linalg.norm(b-b[first[inverse.reshape(-1)]],axis=1)
    return {"area_ratio_min":float(ratios.min()) if len(ratios) else None,
            "area_ratio_max":float(ratios.max()) if len(ratios) else None,
            "edge_ratio_min":float(er.min()) if len(er) else None,
            "edge_ratio_max":float(er.max()) if len(er) else None,
            "normal_flip_warnings":int((cos<0).sum()),
            "near_collapsed_faces":int((ratios<.05).sum()),
            "max_seam_gap_m":float(gap.max()) if len(gap) else 0.,
            "self_intersection_checked":False}


def enforce_surface(metrics, *, min_edge=.1, max_edge=4., max_seam=1e-7):
    if metrics["edge_ratio_min"] is None or metrics["edge_ratio_min"]<min_edge or metrics["edge_ratio_max"]>max_edge:
        raise ValueError("extreme edge distortion")
    if metrics["max_seam_gap_m"]>max_seam:
        raise ValueError("deformation opened UV seam")
    return metrics


def bind_surface(vertices, faces, points, *, max_distance, allowed_faces=None, chunk=32):
    """Closest triangle with barycentric coordinates, optionally restricted to a region.

    Uses bounded batches of the exact naive closest-point routine (no rtree dependency).
    """
    v,p = np.asarray(vertices,float),np.asarray(points,float)
    f = np.asarray(faces,np.int64)
    if any(x.ndim!=2 or x.shape[1]!=3 or not len(x) or not np.isfinite(x).all() for x in (v,p)):
        raise ValueError("invalid points")
    if f.ndim!=2 or f.shape[1]!=3 or not len(f) or f.min()<0 or f.max()>=len(v):
        raise ValueError("invalid faces")
    if not np.isfinite(max_distance) or max_distance<=0 or type(chunk) is not int or not 1<=chunk<=256:
        raise ValueError("invalid binding parameters")
    ids = np.arange(len(f)) if allowed_faces is None else np.asarray(allowed_faces,np.int64)
    if ids.ndim!=1 or not len(ids) or ids.min()<0 or ids.max()>=len(f):
        raise ValueError("invalid region")
    tri=v[f[ids]]
    good=np.linalg.norm(np.cross(tri[:,1]-tri[:,0],tri[:,2]-tri[:,0]),axis=1)>1e-12
    ids=ids[good]
    if not len(ids):
        raise ValueError("region has no nondegenerate faces")
    mesh=trimesh.Trimesh(vertices=v,faces=f[ids],process=False)
    closest, distances, matched = [],[],[]
    # Cap triangle-point product to limit memory.
    step=max(1,min(chunk,200000//len(ids)))
    for start in range(0,len(p),step):
        q,d,i=trimesh.proximity.closest_point_naive(mesh,p[start:start+step])
        closest.append(q); distances.append(d); matched.append(ids[i])
    q,d,i=np.concatenate(closest),np.concatenate(distances),np.concatenate(matched)
    if not np.isfinite(d).all() or np.any(d>max_distance):
        raise ValueError("points outside registered surface tolerance")
    bary=trimesh.triangles.points_to_barycentric(v[f[i]],q)
    if not np.isfinite(bary).all() or np.any(bary < -1e-6) or np.any(bary>1+1e-6):
        raise ValueError("invalid barycentric coordinates")
    return {"faces":i,"barycentric":bary,"offset":p-q,"distance":d}


def interpolate_field(faces, field, binding):
    f=np.asarray(faces,np.int64)
    values=np.asarray(field,float)
    return np.einsum("ni,nij->nj",binding["barycentric"],values[f[binding["faces"]]])


def transfer_surface(source_vertices, source_faces, source_delta, target_vertices, *, max_distance, allowed_faces=None):
    binding=bind_surface(source_vertices,source_faces,target_vertices,max_distance=max_distance,allowed_faces=allowed_faces)
    d=interpolate_field(source_faces,source_delta,binding)
    distances=binding["distance"]
    return d,{"method":"closest_triangle_barycentric","max_distance":float(distances.max()),"rms_distance":float(np.sqrt(np.mean(distances**2)))}
