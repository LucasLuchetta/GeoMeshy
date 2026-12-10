"""Shared anatomical aperture profile for sculpting and paint."""
import numpy as np

def lid_arc(q,power=.5):
    if not np.isfinite(power) or not .35<=power<=1.2: raise ValueError('invalid corner power')
    return np.maximum(0.,1-np.asarray(q)**2)**power

def aperture_distance(x,y,width,upper,lower,tilt=0.,power=.5):
    if min(width,upper,lower)<=0: raise ValueError('invalid dimensions')
    arc=lid_arc(x/width,power); yy=y-tilt*x
    return np.maximum(np.abs(x)-width,np.maximum(yy-upper*arc,-yy-lower*arc))
