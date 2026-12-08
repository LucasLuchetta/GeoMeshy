"""Cubic Bézier strokes with tapered, anisotropic Gaussian brushes."""
import numpy as np

def cubic_path(points, steps=24):
    p=np.asarray(points,dtype=float)
    if p.ndim!=2 or p.shape[1]!=3 or len(p)<4 or (len(p)-1)%3 or not np.isfinite(p).all() or not isinstance(steps,int) or not 4<=steps<=128:
        raise ValueError('expected finite 3n+1 control points and 4..128 steps')
    t=np.linspace(0,1,steps+1)[:,None]
    out=[]
    for i in range(0,len(p)-1,3):
        a,b,c,d=p[i:i+4]; s=1-t
        q=s**3*a+3*s*s*t*b+3*s*t*t*c+t**3*d
        out.append(q if i==0 else q[1:])
    return np.concatenate(out)

def stroke_field(xyz, points, radii, taper=(.35,1.,.35), steps=24):
    """Max-composed Gaussian distance to a sampled polyline with continuous taper."""
    p=cubic_path(points,steps); r=np.asarray(radii,float); taper=np.asarray(taper,float)
    if r.shape!=(3,) or taper.shape!=(3,) or not np.isfinite(r).all() or not np.isfinite(taper).all() or min(r)<=0 or min(taper)<=0:
        raise ValueError('invalid radii/taper')
    dist=np.r_[0,np.cumsum(np.linalg.norm(np.diff(p,axis=0),axis=1))]
    if dist[-1]<=1e-9: raise ValueError('zero length stroke')
    widths=np.interp(dist/dist[-1],[0,.5,1],taper)
    shape=np.broadcast_shapes(*(a.shape for a in xyz)); field=np.zeros(shape,np.float32)
    for i,(a,b) in enumerate(zip(p[:-1],p[1:])):
        d=(b-a)/r; denom=np.dot(d,d)
        if denom<1e-20: continue
        v=[(x-y)/scale for x,y,scale in zip(xyz,a,r)]
        t=np.clip(sum(q*k for q,k in zip(v,d))/denom,0,1)
        w=widths[i]+t*(widths[i+1]-widths[i])
        q=np.exp(-.5*sum((q-t*k)**2 for q,k in zip(v,d))/(w*w))
        np.maximum(field,q,out=field)
    return field
