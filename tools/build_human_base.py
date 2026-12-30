#!/usr/bin/env python3
"""Pack the MakeHuman CC0 base mesh into crates/geomeshy-human/data/human_base.bin.

Usage: python3 tools/build_human_base.py <mpfb2 data dir> <faceunits01 data dir>

The first directory holds 3dobjs/base.obj, targets/ and rigs/standard/; the second one
targets/faceunits/. Both ship in the `anny` wheel on PyPI (anny/data). Only adult shapes are
packed. Standard library only. The binary is little endian; src/data.rs reads it.
"""
import gzip
import json
import struct
import sys
from pathlib import Path

ROOT, FACE = Path(sys.argv[1]), Path(sys.argv[2])
OUT = Path(__file__).resolve().parent.parent / "crates/geomeshy-human/data/human_base.bin"
SCALE = 0.1  # MakeHuman works in decimeters
STEP = 2e-5  # meters per unit of a quantized delta

verts, groups, group = [], {}, None
for line in open(ROOT / "3dobjs/base.obj"):
    p = line.split()
    if not p:
        continue
    if p[0] == "v":
        verts.append([float(x) * SCALE for x in p[1:4]])
    elif p[0] == "g":
        group = p[1]
    elif p[0] == "f":
        groups.setdefault(group, []).append([int(x.split("/")[0]) - 1 for x in p[1:]])


def target(name):
    return read(ROOT / "targets" / f"{name}.target.gz")


def read(path):
    out = {}
    with gzip.open(path, "rt") if path.suffix == ".gz" else open(path) as f:
        for line in f:
            p = line.split()
            if len(p) == 4 and not p[0].startswith("#"):
                out[int(p[0])] = [float(x) * SCALE for x in p[1:]]
    return out


def combine(*terms):
    out = {}
    for name, k in terms:
        for i, d in target(name).items():
            o = out.setdefault(i, [0.0, 0.0, 0.0])
            for a in range(3):
                o[a] += d[a] * k
    return out


M = "macrodetails/"
AVG = "averagemuscle-averageweight"


def macro(sex, body):
    return f"{M}universal-{sex}-young-{body}"


def swap(body):  # from the average woman to another build
    return combine((macro("female", body), 1), (macro("female", AVG), -1))


def both(name, a="incr", b="decr"):
    return combine((f"{name}-{a}", 1)), combine((f"{name}-{b}", 1))


def sides(folder, name, a="incr", b="decr"):
    return tuple(combine((f"{folder}/l-{name}-{s}", 1), (f"{folder}/r-{name}-{s}", 1)) for s in (a, b))


base = combine((M + "caucasian-female-young", 1), (macro("female", AVG), 1))
cup = f"breast/female-young-{AVG}-"
shapes = {
    "male": (combine((M + "caucasian-male-young", 1), (macro("male", AVG), 1),
                     (M + "caucasian-female-young", -1), (macro("female", AVG), -1)), {}),
    "muscle": (swap("maxmuscle-averageweight"), swap("minmuscle-averageweight")),
    "weight": (swap("averagemuscle-maxweight"), swap("averagemuscle-minweight")),
    "ideal": (combine((f"{M}proportions/female-young-{AVG}-idealproportions", 1)),
              combine((f"{M}proportions/female-young-{AVG}-uncommonproportions", 1))),
    "bust": (combine((cup + "maxcup-averagefirmness", 1)), combine((cup + "mincup-averagefirmness", 1))),
    "waist": both("torso/measure-waist-circ") if (ROOT / "targets/torso/measure-waist-circ-incr.target.gz").exists() else None,
    "buttocks": both("buttocks/buttocks-volume"),
    "stomach_tone": both("stomach/stomach-tone"),
    "upper_arms": both("arms/measure-upperarm-circ"),
    "upper_arm_length": both("arms/measure-upperarm-length"),
    "forearm_length": both("arms/measure-lowerarm-length"),
    "wrists": both("hands/measure-wrist-circ"),
    "hands": sides("hands", "hand-scale"),
    "fingers_length": sides("hands", "hand-fingers-length"),
    "fingers_width": sides("hands", "hand-fingers-diameter"),
    "feet": sides("feet", "foot-scale"),
    "ankles": both("feet/measure-ankle-circ"),
    "neck": both("neck/measure-neck-circ"),
    "neck_length": both("neck/measure-neck-height"),
    "eyes": sides("eyes", "eye-scale"),
    "eyes_height": sides("eyes", "eye-height2"),
    "chin_width": both("chin/chin-width"),
    "chin_height": both("chin/chin-height"),
    "nose_width": both("nose/nose-scale-horiz"),
    "nose_height": both("nose/nose-scale-vert"),
    "nose_depth": both("nose/nose-scale-depth"),
    "mouth_width": both("mouth/mouth-scale-horiz"),
    "head_fat": both("head/head-fat"),
    # Origins and age, from the average young woman.
    "african": (combine((M + "african-female-young", 1), (M + "caucasian-female-young", -1)), {}),
    "asian": (combine((M + "asian-female-young", 1), (M + "caucasian-female-young", -1)), {}),
    "age": (combine((M + "caucasian-female-old", 1), (macro("female", AVG).replace("young", "old"), 1),
                    (M + "caucasian-female-young", -1), (macro("female", AVG), -1)), {}),
    "head_age": both("head/head-age"),
    # Outlines of the face, one way.
    **{f"face_{a}": (combine((f"head/head-{b}", 1)), {}) for a, b in {
        "round": "round", "oval": "oval", "square": "square", "rectangular": "rectangular",
        "diamond": "diamond", "triangular": "invertedtriangular"}.items()},
    "cheekbones": sides("cheek", "cheek-bones"),
    "cheeks": sides("cheek", "cheek-volume"),
    "jaw": both("chin/chin-bones"),
    "chin_forward": both("chin/chin-prominent"),
    "forehead": both("forehead/forehead-scale-vert"),
    "brow_height": both("eyebrows/eyebrows-trans", "up", "down"),
    "brow_angle": both("eyebrows/eyebrows-angle", "up", "down"),
    "eyes_outer": sides("eyes", "eye-corner2", "up", "down"),
    "eyes_inner": sides("eyes", "eye-corner1", "up", "down"),
    "eyes_apart": sides("eyes", "eye-trans", "out", "in"),
    "eyes_deep": sides("eyes", "eye-push2", "in", "out"),
    "eyelid_fold": sides("eyes", "eye-epicanthus", "out", "in"),
    "eye_bags": sides("eyes", "eye-bag"),
    "nose_tip": both("nose/nose-point", "up", "down"),
    "nose_hump": both("nose/nose-hump"),
    "nostrils": both("nose/nose-nostrils-width"),
    "upper_lip": both("mouth/mouth-upperlip-volume"),
    "lower_lip": both("mouth/mouth-lowerlip-volume"),
    "mouth_corners": both("mouth/mouth-angles", "up", "down"),
    "mouth_height": both("mouth/mouth-trans", "up", "down"),
    "ears": sides("ears", "ear-scale"),
    "ears_out": sides("ears", "ear-wing"),
    "ears_long": sides("ears", "ear-scale-vert"),
    "ears_pointed": (combine(("ears/l-ear-shape-pointed", 1), ("ears/r-ear-shape-pointed", 1)), {}),
    "chest_muscle": both("torso/torso-muscle-pectoral"),
    "back_muscle": both("torso/torso-muscle-dorsi"),
    "chest_depth": both("torso/torso-scale-depth"),
    "belly": both("stomach/stomach-pregnant"),
    "knock_knees": sides("legs", "leg-valgus"),
}
# Measured shapes live in different folders from one release to the next: find them by name.
for key, stem in {"waist": "measure-waist-circ", "hips": "measure-hips-circ", "thighs": "measure-thigh-circ",
                  "calves": "measure-calf-circ", "knees": "measure-knee-circ", "shoulders": "measure-shoulder-dist",
                  "underbust": "measure-underbust-circ"}.items():
    found = sorted((ROOT / "targets").rglob(f"{stem}-incr.target.gz"))
    if found:
        shapes[key] = both(str(found[0].relative_to(ROOT / "targets"))[: -len("-incr.target.gz")])
    else:
        shapes.pop(key, None)
        print("not in this release:", stem)

# Expressions keep the names that face capture uses, so clips and apps can drive them.
# "eyeBlinkLeft" is stored as a one way shape called "face:eyeBlinkLeft".
expressions = {}
for f in sorted((FACE / "targets/faceunits").glob("*.target*")):
    name = f.name.split(".")[0]
    moves = read(f)
    if name.startswith("eye"):
        # The lids of the pack also pull the roof of the mouth, up to 16 mm. Leave it still.
        moves = {i: d for i, d in moves.items() if not (verts[i][1] < 0.71 and verts[i][2] < 0.115)}
    expressions[name] = moves

parts = [("skin", ["body"]), ("eyes", ["helper-l-eye", "helper-r-eye"])]
used, faces, ranges = {}, [], []
for name, gs in parts:
    start = len(faces)
    for g in gs:
        for q in groups[g]:
            q = [used.setdefault(i, len(used)) for i in q]
            faces += [[q[0], q[k], q[k + 1]] for k in range(1, len(q) - 1)]
    ranges.append((name, start, len(faces)))
order = sorted(used, key=used.get)
nv = len(order)

rig = json.load(open(ROOT / "rigs/standard/rig.game_engine.json"))
rig = rig.get("bones", rig)
rig.pop("Root", None)
bones = []


def visit(name):
    parent = rig[name]["parent"]
    if parent in rig and parent not in bones:
        visit(parent)
    if name not in bones:
        bones.append(name)


for name in rig:
    visit(name)
cubes = []
for b in bones:
    for end in ("head", "tail"):
        cubes.append(sorted({i for q in groups[rig[b][end]["cube_name"]] for i in q}))


def mean(values):
    return [sum(v[a] for v in values) / len(values) for a in range(3)]


def moved(i):
    d = base.get(i, [0, 0, 0])
    return [verts[i][a] + d[a] for a in range(3)]


points = [moved(i) for i in order] + [mean([moved(i) for i in c]) for c in cubes]

weights = json.load(open(ROOT / "rigs/standard/weights.game_engine.json"))["weights"]
influence = [[] for _ in order]
for b, items in weights.items():
    if b in bones:
        for i, w in items:
            if i in used and w > 0:
                influence[used[i]].append((w, bones.index(b)))
head = bones.index("head")


def text(s):
    return struct.pack("<B", len(s)) + s.encode()


packed = []
for key, t in [(k + sign, t) for k, pair in shapes.items() for sign, t in zip("+-", pair)] + [("face:" + k, t) for k, t in expressions.items()]:
    rows = [(k, t[i]) for k, i in enumerate(order) if i in t]
    rows += [(nv + k, mean([t.get(i, [0, 0, 0]) for i in c])) for k, c in enumerate(cubes)]
    rows = [(k, [round(x / STEP) for x in d]) for k, d in rows]
    rows = [(k, d) for k, d in rows if any(d)]
    assert all(abs(x) < 32768 for _, d in rows for x in d), key
    # The tongue is a separate mesh that is not packed, so its shape comes out empty.
    if rows:
        packed.append((key, rows))

out = bytearray(b"GMHUMAN1")
out += struct.pack("<IIIII", nv, len(faces), len(ranges), len(bones), len(packed))
for p in points:
    out += struct.pack("<3f", *p)
for f in faces:
    out += struct.pack("<3H", *f)
for name, a, b in ranges:
    out += text(name) + struct.pack("<II", a, b)
for b in bones:
    parent = rig[b]["parent"]
    out += text(b) + struct.pack("<h", bones.index(parent) if parent in bones else -1)
for w in influence:
    w = sorted(w, reverse=True)[:4] or [(1.0, head)]
    total = sum(x for x, _ in w)
    w += [(0.0, 0)] * (4 - len(w))
    out += struct.pack("<4B4H", *[j for _, j in w], *[round(x / total * 65535) for x, _ in w])
for key, rows in packed:
    out += text(key) + struct.pack("<I", len(rows))
    for k, d in rows:
        out += struct.pack("<H3h", k, *d)
OUT.write_bytes(out)
print(f"{OUT}: {len(out)} bytes, {nv} vertices, {len(faces)} triangles, {len(bones)} bones, {len(shapes)} shapes, {sum(k.startswith("face:") for k, _ in packed)} expressions")
