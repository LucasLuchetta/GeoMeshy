"""CPU preview with interpolated normals and texture samples. Not native GeoMeshy."""
import numpy as np
from PIL import Image,ImageDraw
from numba import njit
from .paint import sample
@njit(cache=True)
def raster(v,f,n,c,uv,tex,part,w,h):
 z=np.full((h,w),-1e6);norm=np.zeros((h,w,3));col=np.zeros((h,w,3))
 for a,b,d in f:
  ax,ay,az=v[a];bx,by,bz=v[b];cx,cy,cz=v[d];den=(by-cy)*(ax-cx)+(cx-bx)*(ay-cy)
  if abs(den)<1e-10:continue
  for j in range(max(0,int(min(ay,by,cy))),min(h,int(max(ay,by,cy))+1)):
   for i in range(max(0,int(min(ax,bx,cx))),min(w,int(max(ax,bx,cx))+1)):
    u=((by-cy)*(i+.5-cx)+(cx-bx)*(j+.5-cy))/den;t=((cy-ay)*(i+.5-cx)+(ax-cx)*(j+.5-cy))/den;s=1-u-t
    if min(u,t,s)<-1e-7:continue
    zz=u*az+t*bz+s*cz
    if zz>z[j,i]:
     z[j,i]=zz;norm[j,i]=u*n[a]+t*n[b]+s*n[d]
     k=part[a]
     if k>=0:
      pu=(u*uv[a,0]+t*uv[b,0]+s*uv[d,0])%1.;pv=min(1.,max(0.,u*uv[a,1]+t*uv[b,1]+s*uv[d,1]));htex=tex.shape[1];wtex=tex.shape[2]
      col[j,i]=tex[k,min(htex-1,int((1-pv)*htex)),min(wtex-1,int(pu*wtex))]
     else: col[j,i]=u*c[a]+t*c[b]+s*c[d]
 return z,norm,col

def render(meshes,yaw,painted=True,size=480):
 a=np.deg2rad(yaw);R=np.array([[np.cos(a),0,-np.sin(a)],[0,1,0],[np.sin(a),0,np.cos(a)]]);V=[];N=[];C=[];F=[];UV=[];P=[];T=[];off=0
 for m in meshes:
  V.append(m.vertices@R.T);N.append(m.vertex_normals@R.T);F.append(m.faces+off);off+=len(m.vertices)
  C.append(np.tile([.81,.80,.77],(len(m.vertices),1)))
  if painted and m.visual.kind=='texture':
   UV.append(m.visual.uv);P.append(np.full(len(m.vertices),len(T),dtype=np.int64));T.append(np.asarray(m.visual.material.baseColorTexture.convert('RGB').resize((1024,1024)))/255.)
  else: UV.append(np.zeros((len(m.vertices),2)));P.append(np.full(len(m.vertices),-1,dtype=np.int64))
 v,n,c,f=map(np.concatenate,(V,N,C,F));v*=size*.73;v[:,0]+=size/2;v[:,1]=size/2-v[:,1]+size*.03
 z,n,c=raster(v,f,n,c,np.concatenate(UV),np.array(T) if T else np.zeros((1,1,1,3)),np.concatenate(P),size,size);mask=z>-1e5;n/=np.maximum(np.linalg.norm(n,axis=2,keepdims=True),1e-8)
 key=np.array([-.43,.63,.65]);key/=np.linalg.norm(key);lam=np.clip(n@key,0,1);lum=.46+.49*lam+.09*np.clip(n@np.array([.8,.1,.55]),0,1)
 occ=np.zeros_like(z)
 for rad in (3,7,15):
  for dy,dx in ((rad,0),(-rad,0),(0,rad),(0,-rad)):
   zz=np.roll(z,(dy,dx),(0,1));occ+=np.clip((zz-z-rad*.45)/(rad*3),0,1)*(zz>-1e5)
 lum*=1-.28*occ/12
 out=np.empty((size,size,3));out[:]=[.19,.22,.26];out[mask]=np.clip(c[mask]*lum[mask,None],0,1)
 return Image.fromarray(np.uint8(out*255))

def sheet(meshes,path,painted=True):
 size=480;im=Image.new('RGB',(size*3,size+32),(48,56,66));d=ImageDraw.Draw(im)
 for i,(yaw,label) in enumerate([(0,'FRONT'),(35,'THREE QUARTER'),(90,'PROFILE')]):
  im.paste(render(meshes,yaw,painted,size),(i*size,0));d.text((i*size+14,size+10),label,fill=(230,232,237))
 im.save(path)
