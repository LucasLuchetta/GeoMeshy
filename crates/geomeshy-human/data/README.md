# human_base.bin

Adult human base mesh, shape deltas, joints and skin weights from the
[MakeHuman](https://static.makehumancommunity.org/) project, released by its authors under
[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) (public domain dedication).
The rest of this crate is MIT.

- Source: `anny/data/mpfb2` in the [anny](https://pypi.org/project/anny/) 0.6.2 wheel, a copy of
  the MPFB2 assets: `3dobjs/base.obj`, `targets/`, `rigs/standard/*.game_engine.json`.
- Changed here: decimeters to meters, average adult woman baked into the base, left and right
  targets merged, deltas rounded to 0.02 mm, four weights per vertex. Helper meshes, child
  shapes and genital shapes are left out.
- Rebuild: `python3 tools/build_human_base.py <mpfb2 data dir>`.
