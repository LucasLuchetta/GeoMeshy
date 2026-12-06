"""Mascotes em MeshCraft. Execute este arquivo com numpy, Pillow e meshcraft."""
from pathlib import Path
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from meshcraft import Mesh, prims as P
from meshcraft.render import render

cream=(1,.865,.68)
ink=(.14,.085,.085)
orange=(.98,.47,.15)
rust=(.65,.255,.12)
green=(.63,.76,.22)
gold=(1,.69,.14)
parts=[]

def add(name,mesh):
    parts.append(mesh.named(f'{name}_{len(parts):02}').shade_smooth())

def oval(name,p,r,col,tilt=0):
    add(name,P.sphere(1,24,16,col).scale(*r).rotate('z',tilt).move(*p))

def loft(name,rows,col,n=24,paint=None):
    # Sections give center x/y/z and elliptical half-width and depth.
    verts=[]; faces=[]; colors=[]
    for j,(x,y,z,w,d) in enumerate(rows):
        for i in range(n):
            a=i*2*np.pi/n
            verts.append((x+w*np.sin(a),y,z+d*np.cos(a)))
            if j:
                k=(j-1)*n+i; l=(j-1)*n+(i+1)%n
                faces.extend([(k,l,k+n),(l,l+n,k+n)])
                colors.extend([paint(j,a) if paint else col]*2)
    for i in range(1,n-1):
        o=len(verts)-n
        faces.extend([(0,i+1,i),(o,o+i,o+i+1)])
        colors.extend([col,col])
    add(name,Mesh(verts,faces,colors).outward())

def eye(x,y,z,w,h):
    oval('olho',(x,y,z),(w,h,w*.66),ink)
    oval('brilho',(x-w*.20,y+h*.36,z+w*.57),(w*.22,h*.16,w*.13),(1,.97,.88))



def patch(name,center,radii,az,el,width,height,col,shape=1):
    """Curved marking laid directly on its host ellipsoid."""
    def pt(u,v):
        a=az+u*width; b=el+v*height
        return np.array(center)+np.array(radii)*1.005*[np.sin(a)*np.cos(b),np.sin(b),np.cos(a)*np.cos(b)]
    verts=[pt(0,0)]; faces=[]; n=48
    for j in range(1,10):
        for i in range(n):
            a=i*2*np.pi/n
            v=np.sin(a); u=np.cos(a)*(1+shape*.14*v)
            verts.append(pt(j*u/9,j*v/9))
            k=1+(j-1)*n+i; l=1+(j-1)*n+(i+1)%n
            if j==1: faces.append((0,k,l))
            else: faces.extend([(k-n,k,l),(k-n,l,l-n)])
    add(name,Mesh(verts,faces,col))

def fox():
    oval('quadril',(0,.59,-.08),(.45,.60,.47),orange)
    loft('tronco',[(0,.20,-.02,.36,.35),(0,.40,-.02,.45,.39),(0,.72,-.01,.405,.355),(0,1.10,.05,.305,.29),(0,1.24,.10,.255,.245)],orange)
    loft('juba',[(0,.35,.354,.009,.02),(0,.60,.325,.158,.097),(0,.91,.28,.263,.142),(0,1.145,.215,.317,.188),(0,1.255,.18,.22,.14)],cream)
    for s in [-1,1]:
        oval('anca',(s*.34,.315,-.12),(.263,.318,.30),(.95,.40,.10),-s*14)
        oval('pata',(s*.405,.11,.07),(.163,.11,.201),(.33,.158,.105))
        loft('braco',[(s*.175,.022,.364,.130,.155),(s*.182,.085,.377,.143,.161),(s*.205,.32,.322,.123,.123),(s*.23,.46,.29,.132,.13),(s*.244,.76,.17,.137,.14),(s*.215,.86,.14,.11,.12)],orange,22,lambda j,a:(.29,.13,.105) if j<=2 else orange)
    # The front of the cheek ring sweeps forward into the bridge of the nose.
    rows=[(1.026,.20,.23,.11),(1.095,.40,.336,.13),(1.205,.573,.420,.16),(1.34,.747,.53,.15),(1.495,.637,.475,.105),(1.665,.564,.422,.075),(1.80,.436,.339,.04),(1.894,.267,.216,.035),(1.925,.095,.102,.03)]
    v=[]; f=[]; c=[]; n=44
    for j,(y,w,d,z) in enumerate(rows):
        for i in range(n):
            a=2*np.pi*i/n; front=max(0,np.cos(a))
            snout=front**5*np.exp(-((y-1.34)/.135)**2)
            v.append((w*np.sin(a),y+.042*front*snout+(.075*np.sin(a)**2-.032*np.cos(a*2))*(1 if j==3 else 0),z+d*np.cos(a)+.153*snout))
            if j:
                k=(j-1)*n+i;l=(j-1)*n+(i+1)%n
                f.extend([(k,l,k+n),(l,l+n,k+n)])
                c.extend([cream if j<=3 and np.cos(a)>-.34 else orange]*2)
    for i in range(1,n-1):
        t=len(v)-n;f.extend([(0,i+1,i),(t,t+i,t+i+1)]);c.extend([cream,orange])
    add('rosto',Mesh(v,f,c).outward())
    loft('trufa',[(0,1.328,.801,.019,.024),(0,1.399,.806,.094,.056),(0,1.433,.792,.100,.045),(0,1.446,.78,.060,.026)],ink,18)
    for s in [-1,1]:
        eye(s*.238,1.554,.525,.071,.099)
        loft('orelha',[(s*.365,1.606,-.035,.255,.162),(s*.416,1.802,-.049,.242,.156),(s*.478,2.03,-.063,.174,.103),(s*.555,2.242,-.081,.082,.062),(s*.607,2.353,-.08,.01,.015)],(.52,.222,.156))
        loft('forro',[(s*.405,1.78,.089,.160,.05),(s*.458,1.946,.068,.147,.052),(s*.512,2.105,.03,.087,.039),(s*.565,2.235,-.01,.013,.014)],cream)
    loft('cauda',[(.19,.17,-.24,.144,.16),(.42,.232,-.35,.228,.25),(.624,.358,-.48,.306,.337),(.78,.543,-.59,.34,.34),(.897,.772,-.66,.29,.298),(.973,.973,-.687,.25,.245),(1.01,1.131,-.68,.184,.180),(1.07,1.30,-.65,.115,.108),(1.126,1.432,-.612,.008,.01)],orange,32,lambda j,a:cream if j>=7 or (j==6 and np.cos(a*3+.35)>.06) else orange)

def owl():
    center=(0,.846,0); radii=(.626,.807,.495)
    oval('plumagem',center,radii,(.66,.349,.235))
    patch('babador',center,radii,0,-.48,1.17,.75,(.94,.744,.554))
    for s in [-1,1]:
        loft('asa',[(s*.692,.232,.015,.011,.019),(s*.682,.354,.044,.079,.139),(s*.651,.537,.091,.142,.232),(s*.606,.74,.112,.172,.262),(s*.579,.891,.108,.168,.228),(s*.557,1.023,.082,.114,.152),(s*.545,1.079,.068,.032,.051)],(.575,.28,.18))
        loft('penacho',[(s*.299,1.385,.055,.217,.164),(s*.378,1.492,.056,.207,.177),(s*.449,1.577,.055,.17,.137),(s*.519,1.655,.047,.108,.088),(s*.585,1.765,.03,.022,.024)],(.637,.316,.205))
        oval('disco_facial',(s*.249,1.219,.376),(.293,.313,.103),cream,s*15)
        eye(s*.233,1.244,.471,.125,.152)
        for dx in [-.059,.059]:
            oval('dedo',(s*.223+dx,.082,.231),(.087,.081,.132),gold)
    loft('bico',[(0,.966,.495,.012,.022),(0,1.058,.517,.083,.079),(0,1.145,.509,.103,.091),(0,1.213,.475,.058,.048),(0,1.236,.456,.016,.022)],gold,16)

def turtle():
    for s in [-1,1]:
        for z in [-.45,.38]:
            loft('perna',[(s*.468,.014,z+.018,.163,.17),(s*.469,.082,z+.016,.178,.18),(s*.448,.229,z,.17,.155),(s*.399,.385,z-.012,.118,.124)],green,22)
    oval('ventre',(0,.377,-.085),(.638,.238,.825),(.716,.445,.21))
    base=.428
    def surface(p,lift):
        r=np.linalg.norm(p); a=np.arctan2(p[1],p[0]); t=min(1,r)*np.pi/2
        return np.array([(.695+lift)*np.sin(t)*np.cos(a),base+(.645+lift)*np.cos(t),-.105+(.843+lift)*np.sin(t)*np.sin(a)])
    loft('casca',[(0,base+.645*np.cos(t),-.105,.695*np.sin(t),.843*np.sin(t)) for t in np.linspace(np.pi/2,.002,23)],(.485,.241,.154),64)
    # Clip the shell disk into irregular polygonal scutes and bevel each rim.
    seeds=[(0,-.40),(.012,0),(-.015,.40)]
    for s in [-1,1]:
        seeds += [(s*.43,-.65),(s*.60,-.20),(s*.56,.30),(s*.34,.75)]
    seeds += [(0,-.91),(0,.94)]
    for idx,seed in enumerate(np.array(seeds)):
        poly=[np.array([np.cos(t),np.sin(t)]) for t in np.arange(96)*2*np.pi/96]
        for other in np.array(seeds):
            normal=other-seed
            if np.linalg.norm(normal)<1e-8: continue
            mid=(other+seed)/2; clipped=[]
            for a,b in zip(poly,poly[1:]+poly[:1]):
                av=(a-mid)@normal; bv=(b-mid)@normal
                if av<=0: clipped.append(a)
                if (av<0)!=(bv<0): clipped.append(a+(b-a)*av/(av-bv))
            poly=clipped
        contour=[]
        for a,b in zip(poly,poly[1:]+poly[:1]):
            for t in np.linspace(0,1,max(1,int(np.ceil(np.linalg.norm(b-a)/.078))),endpoint=False): contour.append(a+t*(b-a))
        center=np.mean(poly,axis=0); verts=[surface(center,.027)]; faces=[]; n=len(contour)
        for j,(factor,lift) in enumerate([(.37,.026),(.72,.023),(.90,.019),(.962,.009),(.976,.001)]):
            for i,p in enumerate(contour):
                verts.append(surface(center+(p-center)*factor,lift))
                k=1+j*n+i;l=1+j*n+(i+1)%n
                if j==0: faces.append((0,l,k))
                else: faces.extend([(k-n,l,k),(k-n,l-n,l)])
        add('placa',Mesh(verts,faces,np.array([.73,.38,.226])*(.97+.045*np.cos(idx))))
    add('orla',P.torus(1,.09,64,12,(.815,.474,.267)).scale(.673,.78,.823).move(0,base,-.105))
    oval('pescoco',(0,.438,.62),(.248,.224,.345),green)
    oval('cabeca',(0,.587,.857),(.336,.319,.33),(.68,.79,.24))
    for s in [-1,1]: eye(s*.207,.642,1.101,.051,.084)

def frog():
    center=(0,.589,0); radii=(.657,.567,.509)
    oval('corpo',center,radii,(.645,.762,.188))
    patch('garganta',center,radii,0,-.385,1.20,.81,(.968,.798,.407))
    for s in [-1,1]:
        oval('coxa',(s*.537,.325,-.145),(.237,.308,.281),(.536,.684,.166),-s*19)
        oval('canela',(s*.520,.147,-.055),(.179,.129,.259),(.48,.64,.135))
        oval('braco',(s*.417,.249,.26),(.125,.222,.135),(.59,.72,.165),s*27)
        for k in [-1,0,1]:
            oval('dedo',(s*.484+k*.072,.069,.363+.042*(k==0)),(.083,.067,.108),green)
        oval('orbita',(s*.308,1.071,.076),(.235,.232,.209),(.61,.74,.175))
        oval('iris',(s*.318,1.089,.173),(.196,.194,.149),(.99,.894,.643))
        eye(s*.312,1.104,.282,.115,.133)



def stroke(name,pts,radii,color):
    add(name,P.tube(pts,radii,9,color))

def finishing(label):
    if label=='Raposa':
        # The cheek fur fans out from the muzzle and folds into the neck ruff.
        for side in [-1,1]:
            loft('bochecha',[(side*.27,1.112,.331,.102,.074),(side*.36,1.167,.341,.179,.106),(side*.416,1.23,.321,.214,.133),(side*.48,1.285,.272,.183,.108),(side*.518,1.323,.249,.106,.066)],cream,28)
        for x,y in [(-.079,.76),(.073,.70),(0,.617)]:
            loft('mecha',[(x,y,.39,.008,.014),(x,y+.085,.39,.042,.040),(x,y+.15,.375,.060,.059)],(.995,.841,.628),18)
        for side in [-1,1]:
            for k in range(3):
                ballx=side*(.126+k*.030)
                oval('sarda',(ballx,1.339+.012*(k%2),.774-.018*k),(.008,.007,.007),(.52,.29,.18))
    elif label=='Coruja':
        for side in [-1,1]:
            # Sweep flight feathers down and backwards in the folded wing.
            for k in range(3):
                z=.189-.097*k
                loft('pena_primaria',[(side*(.682+.014*k),.337+.043*k,z-.11,.008,.013),(side*(.692+.013*k),.463+.045*k,z-.070,.047,.061),(side*(.677+.016*k),.658+.042*k,z,.077,.088),(side*(.65+.01*k),.783+.035*k,z+.016,.064,.084),(side*.619,.858+.027*k,z+.001,.024,.043)],(.562+.018*k,.282+.014*k,.181+.012*k),24)
            # Short scallops follow the curvature of the pale breast.
            for x,y in [(.12,.838),(.24,.757),(.093,.685)]:
                pts=[]
                for dx,dy in [(-.040,.015),(-.020,-.009),(0,-.018),(.022,-.008),(.042,.017)]:
                    px=side*(x+dx); py=y+dy
                    pz=.495*np.sqrt(max(.01,1-(px/.626)**2-((py-.846)/.807)**2))+.008
                    pts.append((px,py,pz))
                stroke('marca_de_pena',pts,[.002,.005,.006,.005,.001],(.823,.593,.414))
    elif label=='Tartaruga':
        for side in [-1,1]:
            x=side*.071;y=.600
            z=.857+.33*np.sqrt(1-(x/.336)**2-((y-.587)/.319)**2)
            oval('narina',(x,y,z),(.011,.008,.005),(.35,.445,.12))
        pts=[]
        for x in np.linspace(-.226,.226,17):
            y=.508+.043*(abs(x)/.226)**1.8
            z=.857+.33*np.sqrt(1-(x/.336)**2-((y-.587)/.319)**2)+.002
            pts.append((x,y,z))
        stroke('linha_do_bico',pts,.006*(.12+np.sin(np.linspace(0,np.pi,17))**.5),(.444,.524,.14))
        for side in [-1,1]:
            for z in [-.45,.38]:
                for k in [-1,0,1]:
                    oval('unha',(side*.463+k*.065,.043,z+.173-.015*abs(k)),(.029,.017,.023),(.69,.738,.327))
    else:
        # Mouth follows the actual curvature, with tapered ends on the cheeks.
        pts=[]
        for x in np.linspace(-.474,.474,29):
            y=.674+.076*(abs(x)/.474)**2
            z=.509*np.sqrt(1-(x/.657)**2-((y-.589)/.567)**2)+.003
            pts.append((x,y,z))
        stroke('sorriso',pts,.008*(.18+np.sin(np.linspace(0,np.pi,29))**.62),(.386,.489,.108))
        for side in [-1,1]:
            for az,el,sz in [(.87,.536,.049),(1.05,.45,.035),(1.18,.58,.030)]:
                patch('pinta',(0,.589,0),(.657,.567,.509),side*az,el,sz*1.2,sz,(.541,.682,.155))

def portrait(mesh, angle, size=(480,410)):
    # Interpolate the vertex normals just as a smooth-shaded GLB viewer does.
    from meshcraft.mesh import _rot
    from meshcraft.render import _raster
    r=_rot('x',-angle[1])@_rot('y',-angle[0])
    v=mesh.v@r.T
    w,h=np.array(size)*2
    mid=(v.max(0)+v.min(0))/2
    scale=min(w/np.ptp(v[:,0]),h/np.ptp(v[:,1]))*.89
    xy=(v[:,:2]-mid[:2])*[scale,-scale]+[w/2,h/2]
    tri=mesh.f
    raw=np.cross(v[tri[:,1]]-v[tri[:,0]],v[tri[:,2]]-v[tri[:,0]])
    normals=np.zeros_like(v)
    for i in range(3): np.add.at(normals,tri[:,i],raw)
    normals/=np.maximum(1e-10,np.linalg.norm(normals,axis=1,keepdims=True))
    depth,ids=_raster(xy[:,0],xy[:,1],v[:,2],tri,w,h,raw[:,2]>0)
    yy,xx=np.where(ids>=0); faces=tri[ids[yy,xx]]
    a,b,c=xy[faces].transpose(1,0,2)
    def cross(u,v):return u[:,0]*v[:,1]-u[:,1]*v[:,0]
    delta=np.column_stack([xx+.5,yy+.5])-a
    denom=cross(b-a,c-a)
    u=cross(delta,c-a)/denom; t=cross(b-a,delta)/denom
    n=normals[faces[:,0]]*(1-u-t)[:,None]+normals[faces[:,1]]*u[:,None]+normals[faces[:,2]]*t[:,None]
    n/=np.maximum(1e-8,np.linalg.norm(n,axis=1,keepdims=True))
    light=np.clip(n@[-.46,.70,.54],0,1)
    fill=np.clip(n@[.72,.22,.65],0,1)
    rgb=mesh.c[ids[yy,xx]]*(.65+.34*light+.10*fill)[:,None]
    rgb+=.030*light[:,None]*[1,.76,.56]
    canvas=np.full((h,w,3),[51,39,34],dtype=np.uint8)
    # A soft pool of shadow grounds the sitting pose.
    gy,gx=np.ogrid[:h,:w]
    shade=np.exp(-((gx-w*.50)/(w*.34))**2*2-((gy-h*.937)/(h*.032))**2*2)
    canvas[:]=(canvas*(1-.49*shade[:,:,None])).astype(np.uint8)
    canvas[yy,xx]=np.clip(rgb*255,0,255).astype(np.uint8)
    return Image.fromarray(canvas).resize(size,Image.Resampling.LANCZOS)

if __name__=='__main__':
    out=Path(__file__).parent
    board=Image.new('RGB',(1000,940),(51,39,34))
    draw=ImageDraw.Draw(board)
    try: font=ImageFont.truetype('segoeuib.ttf',25)
    except OSError: font=ImageFont.load_default()
    for j,(label,fn,angle) in enumerate([('Raposa',fox,(26,-8)),('Coruja',owl,(-16,-5)),('Tartaruga',turtle,(37,-13)),('Sapo',frog,(-23,-6))]):
        parts.clear(); fn(); finishing(label)
        mesh=Mesh.join(parts)
        mesh=mesh.move(0,-mesh.bounds()[0][1],0)
        mesh.export(out/(label.lower()+'.glb'))
        img=portrait(mesh,angle)
        x=j%2*500;y=j//2*470
        board.paste(img,(10+x,y+5))
        draw.text((x+250,y+432),label,anchor='mm',font=font,fill=(250,222,184))
    board.save(out/'mascotes.png')
