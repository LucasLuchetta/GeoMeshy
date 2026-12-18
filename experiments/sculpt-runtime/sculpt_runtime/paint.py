"""Analytic UV maps and deterministic texture generation, no external images."""
import numpy as np
from PIL import Image
import trimesh

def gaussian(u,v,x,y,sx,sy): return np.exp(-.5*(((u-x)/sx)**2+((v-y)/sy)**2))
def mix(c,target,a): return c*(1-a[...,None])+np.array(target)*a[...,None]
def uv_mesh(mesh,uv,texture,name,roughness=.7,metallic=0,wrap=False):
    # Split only seam-crossing corners. Keep ordinary vertex indexing everywhere else.
    uv=np.asarray(uv,dtype=float);faces=mesh.faces.copy();v=mesh.vertices.copy();n=mesh.vertex_normals.copy()
    if wrap:
        seam=np.ptp(uv[faces,0],axis=1)>.5
        ids=np.unique(faces[seam][uv[faces[seam],0]<.5]);lut={int(old):len(v)+i for i,old in enumerate(ids)}
        for i in np.where(seam)[0]:
            for j in range(3):
                if int(faces[i,j]) in lut: faces[i,j]=lut[int(faces[i,j])]
        u2=uv[ids].copy();u2[:,0]+=1;uv=np.vstack([uv,u2]);v=np.vstack([v,v[ids]]);n=np.vstack([n,n[ids]])
    mat=trimesh.visual.material.PBRMaterial(name=name,baseColorTexture=texture,roughnessFactor=roughness,metallicFactor=metallic)
    return trimesh.Trimesh(vertices=v,faces=faces,vertex_normals=n,visual=trimesh.visual.TextureVisuals(uv=uv,material=mat),process=False)

from numba import njit
from scipy.ndimage import distance_transform_edt

@njit(cache=True)
def _raster_positions(v,f,uv,size):
    p=np.zeros((size,size,3));depth=np.full((size,size),-1.)
    for tri in f:
        t=uv[tri].copy();xyz=v[tri]
        if max(t[:,0])-min(t[:,0])>.5:
            for k in range(3):
                if t[k,0]<.5:t[k,0]+=1
        t[:,0]*=size;t[:,1]=(1-t[:,1])*size
        ax,ay=t[0];bx,by=t[1];cx,cy=t[2];den=(by-cy)*(ax-cx)+(cx-bx)*(ay-cy)
        if abs(den)<1e-12:continue
        for j in range(max(0,int(min(ay,by,cy))),min(size,int(max(ay,by,cy))+1)):
            for i in range(int(min(ax,bx,cx)),int(max(ax,bx,cx))+1):
                a=((by-cy)*(i+.5-cx)+(cx-bx)*(j+.5-cy))/den;b=((cy-ay)*(i+.5-cx)+(ax-cx)*(j+.5-cy))/den;c=1-a-b
                if min(a,b,c)<-1e-7:continue
                x=a*xyz[0]+b*xyz[1]+c*xyz[2];r=x[0]*x[0]+x[2]*x[2];k=i%size
                if r>depth[j,k]:depth[j,k]=r;p[j,k]=x
    return p,depth>=0

def bake_cylindrical_positions(mesh,uv,size):
    """Barycentric object-space position bake, selecting the outermost radial shell.
    Not a general UV unwrap: overlaps are resolved by maximum radial distance.
    """
    p,valid=_raster_positions(mesh.vertices,mesh.faces,np.asarray(uv),size)
    if not valid.any():raise ValueError('empty UV bake')
    indices=distance_transform_edt(~valid,return_distances=False,return_indices=True)
    return p[tuple(indices)]

def skin(mesh,size=1024,eyes=None,apertures=None,mouth_curve=None,facial_hair=None):
    x,y,z=mesh.vertices.T;lo,hi=mesh.bounds[:,1];u=np.arctan2(x,z)/(2*np.pi)+.5;v=(y-lo)/(hi-lo)
    U,V=np.meshgrid((np.arange(size)+.5)/size,1-(np.arange(size)+.5)/size);C=np.broadcast_to([.92,.68,.53],(size,size,3)).copy()
    C=mix(C,[1,.83,.67],.27*gaussian(U,V,.5,.72,.20,.35))
    for a in (.385,.615):
        C=mix(C,[.93,.36,.35],.40*gaussian(U,V,a,.43,.050,.075))
        C=mix(C,[.53,.29,.30],.17*gaussian(U,V,a,.60,.035,.060))
    C=mix(C,[.95,.38,.34],.33*gaussian(U,V,.5,.43,.031,.05))
    C=mix(C,[.77,.43,.39],.20*gaussian(U,V,.5,.30,.05,.025))
    # Curved subtle lip seam in UV space; physical lips remain part of the mesh.
    mx=(U-.5)/.05;my=.227+.021*mx**2
    lip=np.exp(-.5*((V-my)/.0055)**2)*np.clip((1-np.abs(mx))*7,0,1)
    if mouth_curve is None: C=mix(C,[.43,.20,.18],.80*lip)
    if eyes or mouth_curve is not None or facial_hair is not None:
        # This head-specific UV is cylindrical: estimate front surface x from
        # angular coordinate using the sculpt's actual outer radial samples.
        X,Y,Z=bake_cylindrical_positions(mesh,np.c_[u,v],size).transpose(2,0,1)
        front=np.clip((Z-.12)/.10,0,1)
        if mouth_curve is not None:
            from .curves import stroke_field
            lip=stroke_field((X,Y,Z),mouth_curve,[.010,.0065,.035],(.35,1,.35),48)*front
            C=mix(C,[.36,.15,.14],.88*lip)
            tint=stroke_field((X,Y+.012,Z),mouth_curve,[.018,.018,.04],(.4,1,.4),32)*front
            C=mix(C,[.78,.40,.37],.23*tint)
        for e in eyes or []:
            cx,cy,cz=e['center']; sign=np.sign(cx)
            a=min(apertures or [],key=lambda a:abs(a['c'][0]-cx),default={})
            width=a.get('width',.125); upper=a.get('upper',.095); tilt=a.get('tilt',sign*.06)
            q=(X-cx)/width
            yy=Y-cy-tilt*(X-cx)
            from .orbit import lid_arc
            arc=lid_arc(q,a.get("corner_power",.5))
            top=upper*arc
            end=np.clip((1-np.abs(q))*12,0,1)
            liner=np.exp(-.5*((yy-top)/.0075)**2)*end*front*np.clip((yy+.005)/.022,0,1)
            C=mix(C,[.25,.115,.083],.83*liner)
            q2=(X-cx)/(width*1.05)
            brow_y=cy+.145+.030*np.clip(1-q2*q2,0,1)+sign*.04*(X-cx)
            taper=np.clip(1-q2*q2,0,1)**.8
            brow=np.exp(-.5*((Y-brow_y)/(.005+.014*taper))**2)*taper*front
            C=mix(C,[.22,.102,.064],(.30 if facial_hair is not None else .90)*brow)
        if facial_hair is not None:
            from .facial_hair import paint_hair, smoothstep
            C=paint_hair(C,(X,Y,Z),**facial_hair)
            for e in eyes or []:
                cx,cy,_=e['center']; q=(X-cx)*np.sign(cx)/.133
                mid=cy+.143+.028*(1-np.clip(q,-1,1)**2)-.017*q
                half=.019*np.sqrt(np.clip(1-q*q,0,1))+.004
                mask=(1-smoothstep(.65,1.1,np.abs(Y-mid)/half))*(1-smoothstep(.92,1.03,np.abs(q)))*front
                C=mix(C,[.235,.13,.09],.96*mask)
    im=Image.fromarray(np.uint8(np.clip(C,0,1)*255));return uv_mesh(mesh,np.c_[u,v],im,'painted_skin',.79,wrap=True),im

def eye(mesh,center,radii,size=512,style="classic"):
    p=(mesh.vertices-np.array(center))/np.array(radii);uv=p[:,:2]*.5+.5
    U,V=np.meshgrid((np.arange(size)+.5)/size,1-(np.arange(size)+.5)/size);x=(U-.5)*2;y=(V-.5)*2
    # The iris is painted on the globe (not a stack of nested spheres).
    if style not in ("classic","illustrative"): raise ValueError("unknown eye style")
    rx,ry=(.57,.72) if style=="illustrative" else (.67,.80)
    r=np.sqrt((x/rx)**2+((y-.02)/ry)**2);ang=np.arctan2(y,x)
    C=np.broadcast_to([.96,.90,.83],(size,size,3)).copy();C=mix(C,[.66,.49,.45],.22*np.clip(y,0,1))
    a=np.clip((1-r)*45,0,1);iris=np.empty_like(C);t=np.clip((.8-y)/1.5,0,1);stri=.012*np.sin(ang*25+4*r)+.007*np.cos(ang*47-3*r)
    for k,(dark,light) in enumerate(zip([.24,.105,.055],[.77,.43,.17])):iris[:,:,k]=dark+(light-dark)*t+stri
    iris=mix(iris,[.15,.065,.035],np.clip((r-.82)*5,0,1)*.8);C=C*(1-a[...,None])+iris*a[...,None];C=mix(C,[.085,.045,.035],np.clip((.46-r)*55,0,1));
    C=mix(C,[1,.99,.95],.98*np.clip((.14-np.sqrt((x+.20)**2+(y-.32)**2))*75,0,1));C=mix(C,[1,.93,.80],.82*np.clip((.065-np.sqrt((x-.22)**2+(y+.25)**2))*90,0,1))
    if style=="illustrative":
        C=mix(C,[.065,.035,.025],np.clip((.53-r)*65,0,1))
        C=mix(C,[1.,.99,.96],.99*np.clip((.17-np.sqrt((x+.16)**2+(y-.26)**2))*65,0,1))
        C=mix(C,[1.,.96,.84],.90*np.clip((.072-np.sqrt((x-.19)**2+(y+.24)**2))*90,0,1))
    im=Image.fromarray(np.uint8(np.clip(C,0,1)*255));return uv_mesh(mesh,uv,im,'painted_eye',.42),im

def sample(mesh):
    im=np.asarray(mesh.visual.material.baseColorTexture.convert('RGB'))/255.;uv=mesh.visual.uv;u=uv[:,0]%1;v=np.clip(uv[:,1],0,1)
    return im[np.clip(((1-v)*im.shape[0]).astype(int),0,im.shape[0]-1),np.clip((u*im.shape[1]).astype(int),0,im.shape[1]-1)]
