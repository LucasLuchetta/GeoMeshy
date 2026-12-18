# GeoMeshy Sculpt Runtime 0.3 — experimental

Portable Python reference implementation of implicit sculpting. It runs independently of the Rust CLI; no GPU, Blender or Work required. Not an artist-approved game asset.

From this directory:

```sh
python -m pip install -r requirements.txt
python -m unittest discover -s tests -v
python -m sculpt_runtime recipes/head_v06.json --out outputs/head_v06
```

The build creates real mesh renders, clay and painted GLBs, OBJ, embedded procedural textures and an audit. The current candidate adds tilted asymmetric eye apertures, orbital support, barycentric cylindrical object-space position baking, and surface-based eyeliner and eyebrow pigment. No external source images.

Local Python prototype tests: 10/10 passed. Candidate v06: 61,860 triangles (51,620 head plus two 5,120-triangle eyes); all three parts watertight with no open/nonmanifold edges or degenerate triangles; GLB UV and texture reload passed. The source code and recipe are saved here as an experimental checkpoint. This branch itself has not been validated by CI. Visual approval, external game engine tests, self-intersection tests, general UV unwrap, retopology, native Rust port and lower-poly benchmark remain open. Eye planar UV also paints hidden back; position bake resolves cylindrical overlap by selecting outer radial shell. No claim of production readiness.

Next: physical eyelid and lip sculpt, facial landmarks and lower-poly error measurement before hair, hands and armor. Keep the main Rust engine unchanged until qualification.

## V0.7: current experiments

V12 is the preserved baseline (24 local tests reported, 58,392 triangles). V13 adds globe-conforming geometric lid displacement before the aperture carve; V14 uses a coarser grid and lower eye subdivision with a hard 20,000-triangle budget. See [EYELIDS_V07.md](EYELIDS_V07.md). These candidates require actual renders, complete test execution and artistic review; the budget is not a verified result yet.
