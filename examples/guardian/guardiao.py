"""Guardião da lanterna. Unidade de construção: um sétimo da altura da figura."""
from pathlib import Path
import numpy as np
from meshcraft import Mesh, prims as P
from meshcraft.render import render
from PIL import Image

TITLE = "Guardião da lanterna"
EXPECT = {"height": (6.7, 7.2)}
wood=(.29,.145,.25)
bark=(.38,.225,.29)
root=(.31,.21,.16)
leaf=(.56,.59,.135)
moss=(.38,.44,.105)
lime=(.68,.66,.18)
bronze=(.34,.205,.22)
gold=(.95,.62,.12)
light=(1,.80,.22)
parts=[]

def add(name,mesh):
    parts.append(mesh.named(f"{name}_{len(parts):03}"))

def oval(name,center,scale,color):
    add(name,P.sphere(1,24,16,color).scale(*scale).move(*center).shade_smooth())

def curve(name,points,radii,color,n=12):
    add(name,P.tube(points,radii,n,color).shade_smooth())

def blade(name,a,b,c,width,color,axis=(1,0,0),ridge=True):
    # Quadratic midrib, tapered lamina and a convex upper surface.
    a,b,c=map(np.array,(a,b,c))
    verts=[]; faces=[]; ribs=[]
    for i,t in enumerate(np.linspace(0,1,13)):
        p=(1-t)**2*a+2*t*(1-t)*b+t*t*c
        tangent=(1-t)*(b-a)+t*(c-b)
        tangent=tangent/np.linalg.norm(tangent)
        side=np.array(axis)-tangent*np.dot(axis,tangent)
        side/=np.linalg.norm(side)
        normal=np.cross(tangent,side)
        if normal[2]<0: normal=-normal
        w=width*(.018+np.sin(np.pi*t)**.85*(1.25-.55*t))
        ribs.append(p+normal*w*.43)
        for angle in np.arange(12)*np.pi/6:
            verts.append(p+w*(np.cos(angle)*side+.43*np.sin(angle)*normal))
        if i:
            for j in range(12):
                u=(i-1)*12+j; v=(i-1)*12+(j+1)%12
                faces.extend([(u,v,u+12),(v,v+12,u+12)])
    for j in range(1,11): faces.extend([(0,j+1,j),(144,144+j,145+j)])
    add(name,Mesh(verts,faces,color).outward().shade_smooth())
    if ridge: curve("nervura",ribs[1:-1],np.sin(np.linspace(.12,3,11))*width*.06,tuple(min(1,x*1.15) for x in color),6)

def build():
    parts.clear()
    oval("cerne",(0,3.58,0),(.72,1.08,.46),wood)
    oval("rosto",(0,5.12,.11),(.62,.72,.52),(.16,.09,.16))
    for s in [-1,1]:
        def path(seq): return [(s*x,y,z) for x,y,z in seq]
        def limb(name,seq,r,col): curve(name,path(seq),r,col)
        def plate(name,seq,w,col,axis=(1,0,0)): blade(name,*path(seq),w,col,axis)
        oval("olho",(s*.228,5.19,.585),(.105,.196,.058),light)
        limb("coxa",[(.45,2.99,0),(.55,2.47,-.05),(.64,1.72,.08)],[.32,.27,.18],wood)
        oval("joelho",(s*.64,1.72,.09),(.255,.28,.24),moss)
        limb("tronco_da_perna",[(.64,1.69,.02),(.65,1.33,-.09),(.72,.89,-.14),(.80,.40,.02),(.82,.20,.07)],[.18,.235,.29,.385,.32],root)
        for dx,dz in [(-.42,.47),(.02,.66),(.48,.41),(.29,-.43)]:
            limb("raiz",[(.66,1.42,0),(.73+dx*.18,.85,dz*.12),(.81+dx*.45,.42,dz*.55),(.83+dx*.86,.21,dz*.85),(.84+dx,.10,dz)],[.09,.13,.185,.158,.065],root if dx<0 else (.38,.275,.155))
        limb("braco",[(.71,4.55,0),(1.02,4.32,-.02),(1.35,3.80,.01),(1.46,3.64,.05)],[.27,.23,.15,.16],wood)
        limb("antebraco",[(1.46,3.67,.05),(1.54,3.42,.09),(1.66,3.14,.16),(1.74,2.92,.21)],[.15,.23,.245,.185],bark)
        plate("bracadeira",[(1.46,3.78,.08),(1.78,3.53,.26),(1.98,3.08,.18)],.19,leaf)
        limb("fibra_do_braco",[(.84,4.58,.15),(1.10,4.22,.16),(1.37,3.84,.12)],[.072,.080,.029],bark)
        limb("fibra_da_coxa",[(.44,2.91,.22),(.54,2.54,.23),(.61,1.92,.16)],[.095,.084,.034],bark)
        plate("folha_do_joelho",[(.64,1.94,.19),(.67,1.84,.39),(.63,1.51,.24)],.17,leaf)
        plate("caneleira",[(.66,1.53,.13),(.78,1.09,.23),(.94,.58,.24)],.115,moss)
        oval("punho",(s*1.74,2.88,.20),(.21,.14,.21),moss)
        oval("palma",(s*1.75,2.69,.22),(.27,.26,.21),wood)
        for k in [-1,1]:
            seq=[(1.75+k*.13,2.73,.23),(1.76+k*.27,2.53,.25),(1.76+k*.32,2.29,.29),(1.76+k*.27,2.07,.32),(1.75+k*.13,1.88+.10*(k<0),.36)]
            limb("garra",seq,[.135,.15,.115,.074,.009],wood)
            if k==1: limb("ambar_da_garra",[(x+.075,y+.035,z+.075) for x,y,z in seq[:3]],[.095,.092,.013],gold)
        plate("ombreira",[(.48,4.66,-.04),(.93,4.97,.09),(1.46,4.67,.04)],.37,leaf,(0,0,1))
        plate("folha_do_ombro",[(.53,4.72,.1),(.85,4.67,.36),(1.33,4.40,.25)],.25,lime)
        plate("gola",[(.18,4.73,.30),(.57,4.59,.52),(.85,3.99,.36)],.245,leaf)
        plate("saia_lateral",[(.36,3.32,.04),(.75,2.99,.19),(.95,2.43,.12)],.27,leaf)
        plate("saia_traseira",[(.30,3.28,-.15),(.57,2.91,-.46),(.66,2.36,-.29)],.27,moss)
    blade("saia_central",(0,3.37,.19),(0,2.96,.66),(0,2.19,.29),.42,leaf)
    blade("peitoral",(0,4.67,.30),(0,4.23,.75),(0,3.43,.48),.55,leaf)
    for size,z,col in [(.24,.865,gold),(.112,.892,moss)]:
        add("losango",P.box(size*1.42,size*1.42,.036,col).rotate("z",45).move(0,4.12,z))
    # Overlapping hood lobes sweep outwards, then turn up at the brim.
    oval("capuz",(0,5.44,0),(.72,.60,.59),moss)
    for j in range(10):
        a=j*2*np.pi/10
        x,z=np.sin(a),np.cos(a)
        front=max(z,0)
        blade("sepala",(x*.056,6.02,z*.05),(x*.64,5.90,z*.54),(x*(1.13-.30*front),5.18+.32*front+.28*abs(x),z*.68),.32,leaf if j%2 else lime,(np.cos(a),0,-np.sin(a)),False)
    curve("haste",[(0,5.94,0),(-.11,6.22,-.04),(-.29,6.46,-.02),(-.53,6.59,.03),(-.78,6.56,.08),(-.91,6.38,.13)],[.14,.13,.11,.088,.07,.067],wood)
    oval("calice",(-.91,6.37,.13),(.14,.12,.14),moss)
    blade("broto",(-.91,6.39,.13),(-1.05,6.17,.21),(-1.10,5.92,.25),.18,gold)
    # Lantern with amber panes, corner pillars, metal bands and carrying handle.
    for y,r,h,col in [(4.42,.50,1.21,gold),(3.78,.53,.17,bronze),(5.05,.53,.17,bronze),(3.65,.38,.13,wood),(5.17,.38,.13,wood)]:
        add("lanterna",P.cylinder(r,h,12,col).move(0,y-h/2,-.68))
    for a in np.arange(6)*np.pi/3:
        x,z=.48*np.sin(a),-.68+.48*np.cos(a)
        curve("montante",[(x,3.79,z),(x,5.05,z)],[.051,.051],bronze)
        for y in [3.81,5.04]: oval("rebite",(x*1.075,y,-.68+(z+.68)*1.075),(.057,.054,.057),gold)
    curve("alca",[(-.27,5.15,-.68),(-.24,5.42,-.68),(-.14,5.49,-.68),(.18,5.49,-.68),(.27,5.40,-.68),(.27,5.15,-.68)],.065,wood)
    mesh = Mesh.join(parts).scale(1,1.035,1)
    return mesh.move(0,-mesh.bounds()[0][1],0)

if __name__=="__main__":
    out=Path(__file__).parent
    m=build()
    m.export(out/"guardiao.glb")
    render(m,(-23,9),size=840,style="studio").save(out/"guardiao.png")
    views=[render(m,v,size=340,style="studio") for v in ("front","side","back")]
    sheet=Image.new("RGB",(1020,340))
    for i,v in enumerate(views): sheet.paste(v,(340*i,0))
    sheet.save(out/"vistas.png")
    print(m.bounds(),len(m.f))

