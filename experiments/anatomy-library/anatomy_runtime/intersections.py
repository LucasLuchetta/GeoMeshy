"""Bounded self-intersection diagnostics for non-adjacent triangle pairs.

Coplanar/tangent cases are reported conservatively. No guarantee of mesh validity
when the candidate budget is exhausted or adjacent faces are excluded.
"""
import numpy as np


def _segment_triangle(p,q,t,eps):
    direction=q-p
    e1,e2=t[1]-t[0],t[2]-t[0]
    h=np.cross(direction,e2)
    det=e1@h
    if abs(det)<=eps:
        return False
    inv=1/det
    s=p-t[0]
    u=inv*(s@h)
    r=np.cross(s,e1)
    v=inv*(direction@r)
    w=inv*(e2@r)
    return -eps<=u<=1+eps and -eps<=v and u+v<=1+eps and -eps<=w<=1+eps


def _coplanar_overlap(a,b,n,eps):
    axis=int(np.argmax(np.abs(n)))
    a,b=np.delete(a,axis,axis=1),np.delete(b,axis,axis=1)
    # Separating axes of both convex polygons, including touching boundaries.
    for poly in (a,b):
        for e in np.roll(poly,-1,axis=0)-poly:
            axis=np.array([-e[1],e[0]])
            pa,pb=a@axis,b@axis
            if pa.max()<pb.min()-eps or pb.max()<pa.min()-eps:
                return False
    return True


def _intersect(a,b,eps):
    na=np.cross(a[1]-a[0],a[2]-a[0])
    nb=np.cross(b[1]-b[0],b[2]-b[0])
    la,lb=np.linalg.norm(na),np.linalg.norm(nb)
    if la<=eps or lb<=eps:
        return False
    na,nb=na/la,nb/lb
    da,db=(b-a[0])@na,(a-b[0])@nb
    if (np.all(da>eps) or np.all(da<-eps) or np.all(db>eps) or np.all(db<-eps)):
        return False
    if np.max(np.abs(da))<=eps and np.max(np.abs(db))<=eps:
        return _coplanar_overlap(a,b,na,eps)
    return any(_segment_triangle(poly[i],poly[(i+1)%3],other,eps)
               for poly,other in ((a,b),(b,a)) for i in range(3))


def self_intersections(vertices,faces,*,max_candidates=100000,max_examples=100,eps=1e-9):
    v,f=np.asarray(vertices,float),np.asarray(faces,np.int64)
    if v.ndim!=2 or v.shape[1]!=3 or not np.isfinite(v).all() or f.ndim!=2 or f.shape[1]!=3 or not len(f) or f.min()<0 or f.max()>=len(v):
        raise ValueError("invalid mesh")
    if type(max_candidates) is not int or max_candidates<1 or type(max_examples) is not int or max_examples<0 or not np.isfinite(eps) or eps<=0:
        raise ValueError("invalid collision limits")
    tri=v[f]
    lower,upper=tri.min(1),tri.max(1)
    order=np.argsort(lower[:,0],kind="stable")
    starts=lower[order,0]
    # Treat UV seam duplicates as adjacent; non-adjacent pairs alone are tested.
    _,inverse=np.unique(v,axis=0,return_inverse=True)
    welded=inverse.reshape(-1)[f]
    checked=hits=0;examples=[];complete=True
    for ix,i in enumerate(order):
        end=np.searchsorted(starts,upper[i,0]+eps,side="right")
        candidates=order[ix+1:end]
        if not len(candidates):
            continue
        overlap=np.all(lower[candidates]<=upper[i]+eps,axis=1)&np.all(upper[candidates]>=lower[i]-eps,axis=1)
        candidates=candidates[overlap]
        shared=np.any(welded[candidates,:,None]==welded[i,None,:],axis=(1,2))
        for j in candidates[~shared]:
            if checked>=max_candidates:
                complete=False
                break
            checked+=1
            if _intersect(tri[i],tri[j],eps):
                hits+=1
                if len(examples)<max_examples:
                    examples.append([int(i),int(j)])
        if not complete:
            break
    return {"complete":complete,"candidate_pairs_checked":checked,"intersecting_or_touching_pairs":hits,
            "examples":examples,"adjacent_pairs_excluded":True,"tangent_contacts_included":True,
            "collision_free_certified":False}
