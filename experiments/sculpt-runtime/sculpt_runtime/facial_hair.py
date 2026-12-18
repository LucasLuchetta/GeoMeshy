"""Object-space beard design shared by the sculpt and UV painter."""
import numpy as np

def smoothstep(a,b,x):
    t=np.clip((x-a)/(b-a),0.,1.)
    return t*t*(3-2*t)

def hair_fields(x,y,z,center=(0,0,0),scale=1.,fullness=1.,softness=0.):
    """Return beard, moustache and directional lock signal in local coordinates."""
    if not np.isfinite(scale) or scale<=0 or not .5<=fullness<=1.5 or not 0<=softness<=1:
        raise ValueError('invalid facial hair scale/fullness')
    x,y,z=[(a-b)/scale for a,b in zip((x,y,z),center)]
    angle=np.arctan2(x,z+.055)
    a=np.abs(angle)
    lock_phase=angle*27+2.8*(y+.32)+.6*np.sin(angle*7)
    locks=.5+.5*np.cos(lock_phase)
    edge=-.325+.22*np.minimum(a/1.30,1.25)**1.65+.032*np.exp(-(x/.065)**2)
    edge=edge+(.009-.006*softness)*np.cos(lock_phase)+.045*(fullness-1.)
    beard=(1-smoothstep(edge-.009-.008*softness,edge+.008+.005*softness,y))*(1-smoothstep(1.18,1.65,a))
    beard=beard*smoothstep(-.035,.085,z)*(1-smoothstep(.34,.46,np.abs(x)))
    ax=np.abs(x); t=np.clip((ax-.012)/.145,0,1)
    cy=-.190-(.065-.025*softness)*t**1.7
    half=(.029-.009*softness)*(1-.73*t)+.007
    moust=(1-smoothstep(.72,1.12,np.abs(y-cy)/half))*smoothstep(.003,.020-.008*softness,ax)*(1-smoothstep(.123,.169,ax))*smoothstep(.23,.34,z)
    return beard,moust,locks

def grow_field(xyz,center=(0,0,0),scale=1.,fullness=1.,strength=.025,softness=0.):
    if not np.isfinite(strength) or strength<0: raise ValueError('invalid hair strength')
    beard,moust,locks=hair_fields(*xyz,center,scale,fullness,softness)
    return (strength*scale*(beard*(.79+.21*locks*(1-.7*softness))+( .65-.22*softness)*moust)).astype(np.float32)

def paint_hair(C,xyz,center=(0,0,0),scale=1.,fullness=1.,softness=0.):
    beard,moust,locks=hair_fields(*xyz,center,scale,fullness,softness)
    x,y,z=[(a-b)/scale for a,b in zip(xyz,center)]
    alpha=np.maximum(beard,moust)
    flow=.30+(.34-.13*softness)*locks+.25*(1-smoothstep(-.46,-.24,y))
    color=np.array([.17,.105,.085])+flow[...,None]*np.array([.20,.15,.12])+softness*np.array([.045,.047,.05])
    return C*(1-alpha[...,None])+color*alpha[...,None]
