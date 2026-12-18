"""Deterministic CPU implicit surface editor. Coordinates: +Y up, +Z front."""
import numpy as np
from scipy.ndimage import gaussian_filter
from skimage.measure import marching_cubes
import trimesh
from .curves import stroke_field

def blend_min(a,b,k):
    if k<=0: return np.minimum(a,b)
    h=np.clip(.5+.5*(b-a)/k,0,1)
    return b*(1-h)+a*h-k*h*(1-h)

class Sculpt:
    def __init__(self,lo=(-.8,-.8,-.8),hi=(.8,.8,.85),resolution=96):
        self.lo=np.asarray(lo,dtype=float); self.hi=np.asarray(hi,dtype=float)
        if not 24<=resolution<=192 or np.any(self.hi<=self.lo): raise ValueError('invalid grid')
        self.step=(self.hi-self.lo)/(resolution-1)
        self.xyz=np.ogrid[tuple(slice(a,b,complex(0,resolution)) for a,b in zip(lo,hi))]
        self.field=None
    def ellipsoid(self,c,r):
        r=np.asarray(r,dtype=float)
        if np.any(r<=0): raise ValueError('radii must be positive')
        p=[a-b for a,b in zip(self.xyz,c)]
        q=np.sqrt(sum((a/b)**2 for a,b in zip(p,r)))
        # Stable approximate signed distance; center remains strictly interior.
        return ((q-1)*min(r)).astype(np.float32)
    def clay(self,c,r,blend=.06):
        d=self.ellipsoid(c,r); self.field=d if self.field is None else blend_min(self.field,d,blend);return self
    def carve(self,c,r,blend=.025):
        if self.field is None: raise ValueError('clay required before carve')
        self.field=-blend_min(-self.field,self.ellipsoid(c,r),blend);return self
    def aperture(self,c,width,upper,lower,depth,tilt=0.,blend=.012,corner_power=None):
        """Carve a tilted asymmetric elliptical opening into an existing sculpt.

        c is the center in model space; depth is [back, front] relative to c.z.
        The asymmetric upper/lower arcs meet at the two canthi.
        """
        if self.field is None or min(width,upper,lower)<=0 or len(depth)!=2 or depth[0]>=depth[1]:
            raise ValueError('invalid aperture')
        x,y,z=[a-b for a,b in zip(self.xyz,c)]
        yy=y-tilt*x
        r=np.where(yy>=0,upper,lower)
        d=(np.sqrt((x/width)**2+(yy/r)**2)-1)*min(width,upper,lower)
        if corner_power is not None:
            from .orbit import aperture_distance
            d=aperture_distance(x,y,width,upper,lower,tilt,corner_power)
        d=np.maximum(d,np.maximum(depth[0]-z,z-depth[1])).astype(np.float32)
        self.field=-blend_min(-self.field,d,blend);return self

    def eyelid(self, **params):
        if self.field is None: raise ValueError('clay required before eyelid')
        from .eyelids import lid_ridge_field
        self.field-=lid_ridge_field(self.xyz,**params);return self

    def brush(self,c,r,strength):
        if self.field is None or min(r)<=0: raise ValueError('invalid brush')
        w=np.exp(-.5*sum(((a-b)/d)**2 for a,b,d in zip(self.xyz,c,r)))
        self.field-=strength*w.astype(np.float32);return self
    def stroke(self,points,radii,strength,taper=(.35,1.,.35),steps=24):
        if self.field is None or not np.isfinite(strength): raise ValueError("invalid stroke")
        self.field-=strength*stroke_field(self.xyz,points,radii,taper,steps);return self
    def facial_hair(self,center=(0,0,0),scale=1.,fullness=1.,strength=.025,softness=0.):
        if self.field is None: raise ValueError("clay required before facial hair")
        from .facial_hair import grow_field
        self.field-=grow_field(self.xyz,center,scale,fullness,strength,softness);return self
    def smooth(self,sigma=.7):
        if self.field is None or not 0<=sigma<=5: raise ValueError('invalid smoothing')
        self.field=gaussian_filter(self.field,sigma);return self
    def remesh(self):
        if self.field is None: raise ValueError('empty sculpt')
        f=self.field
        if min(f[0].min(),f[-1].min(),f[:,0].min(),f[:,-1].min(),f[:,:,0].min(),f[:,:,-1].min())<=0: raise ValueError('surface touches grid boundary; enlarge bounds')
        # Slight deterministic level offset prevents iso-surface passing exactly through grid points.
        for level in (0, 0.00011, -0.00017, .00031):
            v,t,_,_=marching_cubes(f,level=level,spacing=self.step,allow_degenerate=False)
            m=trimesh.Trimesh(vertices=v+self.lo,faces=t,process=True);m.fix_normals()
            a=audit(m)
            if a['open_edges']==a['nonmanifold_edges']==a['degenerate_triangles']==0: return m
        raise ValueError(f'no valid extraction: {a}')

def audit(m):
    c=np.bincount(m.edges_unique_inverse,minlength=len(m.edges_unique));return dict(triangles=len(m.faces),vertices=len(m.vertices),components=len(m.split(only_watertight=False)),open_edges=int(np.sum(c==1)),nonmanifold_edges=int(np.sum(c>2)),degenerate_triangles=int(np.sum(m.area_faces<1e-12)),watertight=bool(m.is_watertight),winding_consistent=bool(m.is_winding_consistent),volume=float(m.volume))

def execute(recipe):
    s=Sculpt(**recipe.get('grid',{}))
    allowed={'clay','carve','brush','smooth','aperture','stroke','facial_hair','eyelid'}
    for op in recipe['operations']:
        name=op['op']; params={k:v for k,v in op.items() if k!='op'}
        if name not in allowed: raise ValueError('unknown operation: '+name)
        getattr(s,name)(**params)
    return s.remesh()

def ellipsoid(center,radii,subdivisions=3):
    m=trimesh.creation.icosphere(subdivisions=subdivisions);m.vertices*=radii;m.vertices+=center;return m
