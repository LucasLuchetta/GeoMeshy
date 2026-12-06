"""Scenery example: a seeded xianxia island for an RTS map.

    python -m meshcraft build examples/island/island.py        (seed 1)
    MESHCRAFT_SEED=7 python -m meshcraft build examples/island/island.py

Layout first (villages, plaza, roads, ponds), terrain second (it flattens
itself under buildings and dips into ponds), dressing last (trees and rocks
scattered where nothing else is).
"""
import os

import numpy as np

from meshcraft import Mesh
from meshcraft import arch as A
from meshcraft import scenery as Sc
from meshcraft.noise import Rng, fbm

SEED = int(os.environ.get("MESHCRAFT_SEED", "1"))
TITLE = f"Island · seed {SEED}"
EXPECT = {"width": (90, 160)}
NOTES = ["Layout -> terrain -> dressing. Same seed, same island.",
         "Palette and shapes ported from the RTS 'Ascensão das Seitas'"]


def put(isl, m: Mesh, x, z, rot=0.0, s=1.0, sink=0.05):
    y = float(isl.height(np.array(x), np.array(z))) - sink
    return m.scale(s).rotate("y", rot).move(x, y, z)


def layout(seed):
    isl = Sc.Island(seed, radius=60)
    r = Rng(seed + 100)
    a0 = r.f() * 2 * np.pi
    villages = []
    for k in range(3):
        a = a0 + k * 2 * np.pi / 3 + r.range(-0.3, 0.3)
        d = isl.border(a) * r.range(0.45, 0.58)
        villages.append(np.array([np.cos(a) * d, np.sin(a) * d]))
    plaza = np.array([r.range(-5, 5), r.range(-5, 5)])
    isl.flat.append((plaza, 11.0))
    for v in villages:
        isl.flat.append((v, 11.0))
        mid = (v + plaza) / 2 + np.array([r.range(-8, 8), r.range(-8, 8)])
        isl.add_path([plaza, mid, v])
    # a ring road between villages, bending outward
    for i in range(3):
        a, b = villages[i], villages[(i + 1) % 3]
        mid = (a + b) / 2
        mid = mid / np.linalg.norm(mid) * (np.linalg.norm(mid) + 12)
        isl.add_path([a, mid, b])
    for k in range(2):
        a = a0 + np.pi / 3 + k * 2 * np.pi / 3 + r.range(-0.2, 0.2)
        d = isl.border(a) * 0.32
        isl.ponds.append((np.array([np.cos(a) * d, np.sin(a) * d]), r.range(4.0, 5.5)))
    return isl, plaza, villages


def build() -> Mesh:
    isl, plaza, villages = layout(SEED)
    r = Rng(SEED + 200)
    parts = [isl.ground(), isl.cliffs(), isl.water()]

    # the sect hall faces the first village; landmarks per village
    face0 = np.degrees(np.arctan2(villages[0][0] - plaza[0], villages[0][1] - plaza[1]))
    parts.append(put(isl, A.hall(SEED), plaza[0], plaza[1], rot=face0, sink=0.1))
    for vi, v in enumerate(villages):
        face = np.degrees(np.arctan2(plaza[0] - v[0], plaza[1] - v[1]))  # houses face the plaza
        for k in range(5):
            a = k / 5 * 2 * np.pi + r.f() * 0.4 + 0.6
            x, z = v + np.array([np.cos(a), np.sin(a)]) * r.range(7.0, 8.5)
            parts.append(put(isl, A.house(SEED * 31 + vi * 7 + k), x, z, rot=face + r.range(-15, 15), sink=0.1))
        landmark = [A.pagoda(5), A.watchtower(14), A.watchtower(12)][vi]
        parts.append(put(isl, landmark, v[0], v[1], rot=face, sink=0.1))
    # stone rims around ponds
    for c, rad in isl.ponds:
        for k in range(int(rad * 5)):
            a = k / int(rad * 5) * 2 * np.pi
            x, z = c + np.array([np.cos(a), np.sin(a)]) * (rad + 0.45)
            rr = Rng(SEED * 13 + k)
            parts.append(put(isl, Sc.blob((0, 0.12, 0), (0.42, 0.22, 0.32), [Sc.hx(0x8c8a80), Sc.hx(0xb3b0a4), Sc.hx(0xd4d0c4)], rr),
                             x, z, rot=-np.degrees(a), sink=0.05))

    # scatter vegetation where nothing else is; noise decides the biome
    placed = 0
    tries = 0
    while placed < 320 and tries < 6000:
        tries += 1
        a, d = r.f() * 2 * np.pi, np.sqrt(r.f()) * isl.R
        x, z = np.cos(a) * d, np.sin(a) * d
        if not isl.inside(x, z, 3.0) or isl.occupied(x, z, 2.5):
            continue
        b = fbm(x * 0.03, z * 0.03, SEED + 50)
        seed = SEED * 1000 + placed
        if b > 0.62:
            m = Sc.bamboo(seed)
        elif b > 0.5:
            m = Sc.tree(seed, cherry=True)
        elif b < 0.33:
            m = Sc.pine(seed)
        else:
            m = Sc.tree(seed)
        parts.append(put(isl, m, x, z, rot=r.range(0, 360), s=r.range(0.8, 1.15)))
        placed += 1
    for k in range(30):
        a, d = r.f() * 2 * np.pi, np.sqrt(r.f()) * isl.R * 0.95
        x, z = np.cos(a) * d, np.sin(a) * d
        if isl.inside(x, z, 2) and not isl.occupied(x, z, 1.0):
            parts.append(put(isl, Sc.rocks(SEED * 7 + k, standing=k % 6 == 0), x, z, rot=r.range(0, 360)))
    for k in range(5):
        a = r.f() * 2 * np.pi
        d = isl.R * r.range(1.2, 1.45)
        parts.append(Sc.cloud(SEED + k).move(np.cos(a) * d, r.range(14, 18), np.sin(a) * d))
    return Mesh.join(parts)
