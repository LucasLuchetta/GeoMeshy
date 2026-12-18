"""Eye-conforming upper and lower eyelid displacement, in model space."""
import numpy as np
from .orbit import lid_arc


def lid_ridge_field(xyz, c, width, upper, lower, eye_center, eye_radii,
                    tilt=0., corner_power=.5, thickness=.018, depth_radius=.045,
                    upper_strength=.028, lower_strength=.018):
    """Return positive skin displacement just outside the aperture contour.

    Each ridge follows the globe's front hemisphere. Apply before carving the
    matching aperture. This displaces existing skin; it is not a separate mesh.
    """
    c, ec, er = (np.asarray(v, dtype=float) for v in (c, eye_center, eye_radii))
    params = np.asarray([width, upper, lower, tilt, corner_power, thickness,
                         depth_radius, upper_strength, lower_strength], dtype=float)
    if (any(v.shape != (3,) or not np.isfinite(v).all() for v in (c, ec, er))
            or not np.isfinite(params).all() or np.any(er <= 0)
            or min(width, upper, lower, thickness, depth_radius) <= 0
            or min(upper_strength, lower_strength) < 0):
        raise ValueError('invalid eyelid parameters')
    x, y, z = xyz
    q = (x-c[0])/width
    qc = np.clip(q, -1., 1.)
    arc = lid_arc(qc, corner_power)
    # Taper at the canthi, where upper and lower ridges meet.
    taper = np.clip((1-np.abs(q))*5, 0., 1.)
    field = 0.
    for sign, height, strength in ((1, upper, upper_strength), (-1, lower, lower_strength)):
        target_y = c[1]+tilt*(qc*width)+sign*(height*arc+.5*thickness)
        radial = ((c[0]+qc*width-ec[0])/er[0])**2+((target_y-ec[1])/er[1])**2
        target_z = ec[2]+er[2]*np.sqrt(np.maximum(0., 1-radial))
        supported = radial < 1.
        weight = np.exp(-.5*((y-target_y)/thickness)**2-.5*((z-target_z)/depth_radius)**2)
        field = np.maximum(field, strength*weight*taper*supported)
    return field.astype(np.float32)
