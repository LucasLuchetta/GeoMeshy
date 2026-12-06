# Agents (Geoforge)

Read `SKILL.md` (working checklist) and `METHOD.md` (why it works).

- Python >= 3.10, dependencies: numpy, pillow. No GPU, no Blender needed.
- Library code is in `meshcraft/`; every example is a standalone model file.
- Model files: one per iteration, `iter_NN_<what>.py`, importing the previous one.
- Generated files (`out/`, `*.log`) are not committed; `docs/img/` is, via `python tools/make_docs.py`.
- Before committing library changes, rebuild at least one character iteration and one scenery example and look at the images.
