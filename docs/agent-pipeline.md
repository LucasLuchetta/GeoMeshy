# GeoMeshy agent pipeline

The geometry engine is Rust. Use `.geo` for compact static assemblies and
trusted `.rhai` scripts for computed geometry. Builds render, measure, compare
and export models locally without a GPU or Blender.

## Local build and review

```bash
cargo build --offline -p geomeshy-cli
cargo run --offline -p geomeshy-cli -- build examples/robot_arm/robot.geo
```

Open the generated PNG, inspect the JSON report and review the GLB in a glTF
viewer or game engine. A passing geometry gate is not a substitute for visual
critique.

## Guarded revisions

```bash
cargo run --offline -p geomeshy-cli -- run runs/robot init examples/robot_arm/plan.json
cargo run --offline -p geomeshy-cli -- run runs/robot candidate examples/robot_arm/robot.geo
cargo run --offline -p geomeshy-cli -- run runs/robot status
cargo run --offline -p geomeshy-cli -- run runs/robot studio
```

Inspect `runs/robot/studio.html`. Accept only after the model meets the visual
goal:

```bash
cargo run --offline -p geomeshy-cli -- run runs/robot accept "Front and side proportions checked"
cargo run --offline -p geomeshy-cli -- run runs/robot finish
```

For incremental edits, pass `--change PART` for every intentionally changed
part and `--remove PART` for each intentional deletion. Keep baselines and
candidates in separate directories. The run records artifacts, source
snapshots, decisions and evidence; imported modules are not snapshotted.

## Reference diagnostics

```bash
cargo run --offline -p geomeshy-cli -- critic reference.png candidate.png --view front
```

Optional landmark JSON reports normalized point distances. Inputs must already
be aligned. Segmentation and artistic review remain the caller's responsibility.

## Game assets

The Rust exporter supports named parts, material factors, parent-child pivots,
rigid rotation tracks, authored LODs and collision meshes. LODs are authored,
not automatically simplified. UVs and textures come from
`geomeshy bake` ([texture baking](texture-baking.md)), not from `build`. The current
pipeline does not run physics simulation; skeletal export is the separate `skin` command.

## MCP

Launch the local stdio server with:

```bash
cargo run --offline -p geomeshy-cli -- mcp --workspace /absolute/path/to/workspace
```

By default it exposes read-only run status and inspection. Add `--allow-build`
only for trusted local model scripts. This is not a sandbox; Rhai scripts run
with the process's local permissions. Do not expose the server as a public
service.

## Verification

```bash
cargo test --offline --workspace
cargo run --offline -p geomeshy-cli -- build examples/robot_arm/robot.geo
```

Check the GLB in a target engine before claiming engine compatibility. The
static Studio reads saved files; the orbit viewer requires its Three.js CDN.
