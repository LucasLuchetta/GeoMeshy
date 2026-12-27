# GNM knight

Experiment: one character picture to a full model. The head is [Google GNM v4](https://github.com/google/GNM)
fitted to the painted face; hair, armor, cloth and fur are generated in `knight.rhai`.

This is a requested exception to the "no external base mesh" rule in `AGENTS.md`, limited to the head of this
experiment. The procedural workflow stays the default.

```sh
cargo run --release --locked -p geomeshy-cli --bin geomeshy -- build experiments/gnm-knight/knight.rhai --out out/gnm-knight
```

## Use another face

The build above needs only the files here. To replace the head (CPU only, Python with numpy and Pillow, Node with
Playwright, a checkout of [Photohuman](https://github.com/super3/photohuman), MIT):

```sh
node experiments/gnm-knight/fit_face.cjs photohuman face.png fit.json
python experiments/gnm-knight/head_module.py fit.json photohuman/assets/human.bin face.png experiments/gnm-knight/gnm_head.rhai
```

- `fit_face.cjs` solves identity, expression, pose and lens from 729 face points.
- `square_jaw.py` widens the jaw to the width measured in the picture. Row 800 and 191 px in `head_module.py`
  belong to this picture and its 1000 px wide crop: measure them again for another one.
- `head_module.py` projects the picture onto the vertices as color and writes the Rhai module.
- The hair chunks in `knight.rhai` are placed by hand from the same crop.

## Limits

About 345,000 triangles, no UVs, rig or LODs: a presentation model, not a game budget. The back is invented, since
the picture shows only the front. Use pictures of yourself or of adults who agreed.

`gnm_head.rhai` is derived from GNM v4 (Apache License 2.0, Copyright Google LLC) and was modified: fitted, squared,
colored and reduced to skin and eyes. The license text is at https://www.apache.org/licenses/LICENSE-2.0.
