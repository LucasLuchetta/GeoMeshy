"""MeshCraft: build 3D models with code, not image generators."""
from . import check, prims, sdf
from .mesh import Mesh
from .render import render, sheet, strip
from .viewer import html

__version__ = "0.1.0"
__all__ = ["Mesh", "prims", "sdf", "check", "render", "sheet", "strip", "html"]
