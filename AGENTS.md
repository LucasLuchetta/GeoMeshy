# Agents (Geoforge)

Read `SKILL.md` (working checklist) and `METHOD.md` (why it works).

- Rust stable (workspace MSRV: 1.80); no GPU or Blender required.
- Geometry libraries are in `crates/`; models are Rhai scripts under `examples/`.
- Model files: one per iteration, `iter_NN_<what>.rhai`, importing the previous one.
- Generated files (`out/`, `target/`, `*.log`) are not committed. Gallery images in `docs/img/` are committed when updated.
- Run `cargo test --offline --workspace` for Rust validation.
- Before committing library changes, rebuild and inspect at least one character and one scenery example.
- Before committing library changes, rebuild at least one character iteration and one scenery example and look at the images.
