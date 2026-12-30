# human_base.bin: origin and license

Adult human base mesh, shapes, expressions, joints and skin weights from the
[MakeHuman](https://static.makehumancommunity.org/) community, released by their authors under
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) (public domain dedication). CC0 asks for
no credit; this record exists so that anyone can check it.

| File here | From | License |
| --- | --- | --- |
| `human_base.bin`: mesh, joints, weights, shapes | MakeHuman assets, as shipped in [MPFB2](https://github.com/makehumancommunity/mpfb2) | CC0 1.0 |
| `human_base.bin`: the 51 `face:` entries | [Face Units asset pack](https://static.makehumancommunity.org/assets/assetpacks/index.html#functional-asset-packs) by Mika Suominen | CC0 1.0 |
| `tools/build_human_base.py`, `src/` | Written for GeoMeshy | MIT |

**No code from MakeHuman (AGPL), MPFB2 (GPL) or Anny (Apache 2.0) is here**, in source or translated. The
script reads only the data files below. They were taken from the
[anny](https://pypi.org/project/anny/) 0.6.2 wheel, which ships unchanged copies under `anny/data` and
states both CC0 licenses in its metadata.

| Source file | SHA-256 |
| --- | --- |
| `mpfb2/3dobjs/base.obj` | `8e761e6624b8f54536409135d1636da63b32486a90d4897f84e121d144f6fb4c` |
| `mpfb2/rigs/standard/rig.game_engine.json` | `a7785470d1c71316cf8c07d0f184ead52628f727dee9703e60a75a9a9f98e992` |
| `mpfb2/rigs/standard/weights.game_engine.json` | `9f4a773e74ce5ba08415b4f30070338e9f75bae5971b5075b10cd6b9caa58473` |
| `mpfb2/LICENSE.md` (the CC0 text) | `f6089cba01cb570a24712b41ab8a586ccd3cc5ef53dc266ca50b95c288956d2c` |
| `mpfb2/targets/`, all files | `58d939acac33f1b368bd838197d23bbeba3ea733e08ccb887c594693f7715494` |
| `faceunits01/targets/`, all files | `c6b834eee2d10e95cd022dda882af42efdaa1d72b55c9f9047144ca0a6281a3d` |

The last two are the hash of `find <dir> -type f | LC_ALL=C sort | xargs sha256sum`, run from `anny/data`.

- Changed here: decimeters to meters, average adult woman baked into the base, left and right shape
  targets merged, deltas rounded to 0.02 mm, four weights per vertex. Helper meshes, child shapes and
  genital shapes are left out. Eye expressions no longer move the inside of the mouth.
- Rebuild: `python3 tools/build_human_base.py <mpfb2 data dir> <faceunits01 data dir>`.
- [docs/human.md](../../../docs/human.md#what-the-file-holds) lists every shape with its size, and what was
  left out.
