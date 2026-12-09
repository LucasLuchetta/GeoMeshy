"""Silhouette registration and quality gates for external character art."""
import numpy as np
from PIL import Image
from scipy.ndimage import binary_erosion


def bbox(mask):
    y,x = np.nonzero(mask)
    if not len(x):
        raise ValueError("empty foreground silhouette")
    return np.array([x.min(),y.min(),x.max()+1,y.max()+1],dtype=float)


def mask_metrics(source,target):
    source,target = np.asarray(source,bool),np.asarray(target,bool)
    if source.shape != target.shape or not source.any() or not target.any():
        raise ValueError("invalid or empty silhouette")
    intersection = int((source & target).sum())
    return {"iou": intersection/int((source | target).sum()),
            "target_coverage": intersection/int(target.sum()),
            "source_precision": intersection/int(source.sum())}


def register_rgba(image,target,mode="strict",min_iou=.75):
    """Uniform scale and translation only; no pose, perspective or shape warp.

    Requires meaningful alpha for foreground detection. In strict mode an
    opaque image may be pre-aligned, but silhouette quality is unverified.
    """
    image=np.asarray(image,dtype=np.uint8)
    target=np.asarray(target,bool)
    if image.ndim!=3 or image.shape[2]!=4 or target.ndim!=2:
        raise ValueError("expected RGBA image and 2D guide mask")
    if not 0 < min_iou <= 1 or mode not in ("strict","fit"):
        raise ValueError("invalid registration options")
    source=image[:,:,3]>=128
    if not source.any() or not target.any():
        raise ValueError("empty source or guide silhouette")
    opaque=bool(source.all())
    if mode=="fit" and opaque:
        raise ValueError("fit requires transparent background (foreground alpha)")
    if mode=="strict":
        if image.shape[:2]!=target.shape:
            raise ValueError("strict mode requires exact guide dimensions")
        result=image.copy()
        scale=1.
        shift=[0.,0.]
    else:
        sb,tb=bbox(source),bbox(target)
        scale=float(min((tb[2]-tb[0])/(sb[2]-sb[0]),(tb[3]-tb[1])/(sb[3]-sb[1])))
        shift=(tb[:2]+tb[2:])/2-scale*(sb[:2]+sb[2:])/2
        # Pillow maps output coordinates back into the original image.
        result=np.asarray(Image.fromarray(image).transform(
            (target.shape[1],target.shape[0]),Image.Transform.AFFINE,
            (1/scale,0,-shift[0]/scale,0,1/scale,-shift[1]/scale),
            resample=Image.Resampling.BILINEAR,fillcolor=(0,0,0,0))).copy()
        shift=shift.tolist()
    metrics=None if opaque else mask_metrics(result[:,:,3]>=128,target)
    if metrics is not None and metrics["iou"]<min_iou:
        raise ValueError(f"silhouette IoU {metrics['iou']:.3f} below {min_iou:.3f}; regenerate matching pose")
    # Prevent outside-guide background from contaminating the baker.
    result[~target,3]=0
    return result,{"mode":mode,"scale":scale,"translation_px":shift,
                   "silhouette_verified":metrics is not None,"metrics":metrics}


def safe_alpha(image, radius=1):
    """Reduce unreliable colors at the transparent silhouette boundary."""
    if radius<0 or radius>4:
        raise ValueError("invalid edge radius")
    if radius==0:
        return image
    result=image.copy()
    interior=binary_erosion(image[:,:,3]>=128,iterations=radius,border_value=0)
    result[~interior,3]=0
    return result


def rgb_to_linear(rgb):
    c=np.asarray(rgb,dtype=float)/255.
    return np.where(c<=.04045,c/12.92,((c+.055)/1.055)**2.4)


def linear_to_rgb(c):
    c=np.clip(c,0,1)
    return np.rint(255*np.where(c<=.0031308,12.92*c,1.055*c**(1/2.4)-.055)).astype(np.uint8)
