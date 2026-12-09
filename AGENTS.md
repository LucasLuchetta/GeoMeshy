# GeoMeshy — agent entry point

GeoMeshy is a local, code-driven 3D asset toolkit. The Rust workspace is the main geometry engine; the Python anatomy library is an isolated experimental runtime for reusable character meshes, morphs and texture projection. Choose the smallest suitable workflow, not a new engine.

## Start here (progressive disclosure)

1. Check the current checkout/ref and working tree; do not assume an open PR is merged.
2. Use the table below to select a workflow. Read only the relevant linked section of [the tool map](docs/agent-tools.md), then the matching example or API source. Do not load every crate, binary asset or reference JSON into context.
3. Follow [SKILL.md](SKILL.md) for modeling and review; [METHOD.md](METHOD.md) explains iterative refinement. [llms.txt](llms.txt) is the lightweight discovery index.
4. Execute the chosen workflow and inspect actual generated artifacts. If execution is unavailable, report that limitation rather than claiming a model was generated.

| Task | Read first |
| --- | --- |
| Static prop, mechanical asset | [Geo language](docs/geo-language.md), examples/robot_arm/robot_detail.geo |
| Procedural geometry, clothing, organic creature | [Tool map: Rhai](docs/agent-tools.md#rhai-tool-map), examples/paladin/, examples/guardian/ |
| Human or stylized character from existing anatomy | [Tool map: character workflow](docs/agent-tools.md#character-workflow-experimental-python) |
| Repaint an existing base from images | [Image-to-skin](experiments/anatomy-library/IMAGE_TO_SKIN.md), then base-specific docs |
| New mesh operations or topology changes | [Mesh modifiers](docs/mesh-modifiers.md), crates/geomeshy-lang/src/api.rs |
| Retro isometric RPG assets | [Dark fantasy RPG workflow](docs/dark-fantasy-rpg.md), examples/dark_fantasy/ |
| Buildings, terrain, vegetation | [Tool map: Rhai](docs/agent-tools.md#rhai-tool-map), examples/pagoda/, examples/island/, examples/diorama/ |
| Iterative builds, comparison, MCP | [Agent pipeline](docs/agent-pipeline.md), [tool map](docs/agent-tools.md#cli-and-mcp) |
| Engine contributions, export or validation | [Repository map](docs/agent-tools.md#repository-map) |

## First commands (repository root)

```sh
cargo fetch --locked
cargo run --locked -p geomeshy-cli --bin geomeshy -- --help
cargo run --locked -p geomeshy-cli --bin geomeshy -- build examples/robot_arm/robot.geo --out out/smoke
cargo test --locked --workspace
```

Rust MSRV is 1.80 (workspace manifest); use stable Rust. After dependencies are cached, add `--offline` to Cargo commands. Core builds are CPU-only; `beauty` needs a supported headless browser. Python setup and commands are in the tool map. Do not install unrelated tools or require Blender for the default workflow.

## Modeling and contribution rules

- For humanoids, inspect the existing anatomy catalog before generating geometry. Keep body, appearance and silhouette-changing garments/accessories separate when the source supports it. A dressed shell is not a naked body.
- Use the actual supported API: inspect CLI help, Rhai registrations or Python module help. Rust APIs are not automatically Rhai functions or MCP tools. Do not invent operators or import paths.
- Keep meters, Y up, +Z front; give editable parts stable unique names. Record the requested triangle budget, camera, seed and intended visual style.
- For a new iterative model use `iter_NN_<change>.rhai` or `.geo` files and preserve previous accepted sources. Reuse proven geometry; Rhai imported modules can have function name/arity collisions.
- Do not silently raise a triangle budget or claim automatic reduction; report measured triangles, actual limitations and any approved exception. A valid mesh is not necessarily artistically approved.
- Use supplied or generated concept images only as external references/texture inputs where the workflow supports them. Preserve topology/UV compatibility and inspect multiple views. Do not present an image alone as a generated 3D model.
- Keep generated outputs in ignored directories (Rust `out/`, Python experiment `outputs/`). Commit gallery assets intentionally; never publish private reference meshes/textures or assets without redistribution rights. Record provenance.
- Treat scripts and model inputs as untrusted until reviewed; MCP is local and read-only by default. Do not enable writes for an untrusted workspace.
- For engine changes, run workspace tests and rebuild/inspect at least one character and one scenery example. For anatomy changes, run the Python tests and relevant showcase/bake checks; see the matching CI workflow. For docs-only changes check paths, commands and status claims. Report checks actually run, failures and omissions; never imply CI passed merely because tests exist.

See [the tool map](docs/agent-tools.md#branch-and-capability-status) for experimental PRs. Do not use experimental functionality as if it were in the current checkout.
