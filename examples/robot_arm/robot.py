"""A tiny rigid robot arm, with independent materials and a rotating claw."""
from meshcraft import prims as P, Mesh

TITLE = "Robot arm"
STYLE = "toon"
EXPECT = {"height": (0.8, 1.2)}
MATERIALS = {"base": {"metallic": 0.7, "roughness": 0.3},
             "arm": {"metallic": 0.4, "roughness": 0.45},
             "claw": {"metallic": 0.8, "roughness": 0.2}}
RIG = {"joints": {"arm": {"parent": "base", "pivot": [0, 0.2, 0]},
                  "claw": {"parent": "arm", "pivot": [0, 0.8, 0]}},
       "animations": [{"name": "wave", "tracks": [
           {"part": "claw", "axis": [0, 0, 1], "keys": [[0, 0], [0.5, 40], [1, 0]]}]}]}


def build():
    return Mesh.join([P.box(0.6, 0.2, 0.5).move(y=0.1).named("base"),
                      P.box(0.2, 0.6, 0.2, (0.3, 0.5, 0.8)).move(y=0.5).named("arm"),
                      P.box(0.35, 0.2, 0.2, (0.8, 0.65, 0.2)).move(y=0.9).named("claw")])


def build_lods():
    return {"1": Mesh.join([P.box(0.6, 0.2, 0.5).move(y=0.1).named("base"),
                            P.box(0.25, 0.8, 0.2).move(y=0.6).named("arm")])}


def build_collision():
    return P.box(0.6, 1, 0.5).move(y=0.5).named("collision")
