# GeoMeshy — agent entry point

GeoMeshy is a local, code-driven toolkit for AI agents to generate 3D faster and procedurally. The Rust workspace is the geometry engine, and every model, characters included, is generated procedurally from code. Choose the smallest suitable workflow, not a new engine.

## Asked for a character, or for anything from a reference picture?

Read [docs/character-from-reference.md](docs/character-from-reference.md) (`geomeshy guide character`, MCP `read_guide`) **before writing the first line**. It says what to measure, which technique to choose for each part and why, and how to check it. Then work in its [cycle](docs/character-from-reference.md#the-cycle): build one part, render, `geomeshy likeness`, name the three largest differences, correct, repeat. A first draft is never the answer.

## Discover existing geometry engines first

Before authoring any geometry, read the [task-to-tool routing index](docs/tool-discovery.md). Prefer native engines over recreating them from primitives. Use `geomeshy tools --query "your task"` (or MCP `discover_tools`) to locate current registrations, examples and documentation. If execution is unavailable, use the linked static table and API source directly. Results include the exact signatures (`geomeshy api TEXT` prints only those); discovery does not execute a model.

## Start here (progressive disclosure)

1. Check the current checkout/ref and working tree; do not assume an open PR is merged.
2. Use the table below to select a workflow. Read only the relevant linked section of [the tool map](docs/agent-tools.md), then the matching example or API source. Do not load every crate, binary asset or reference JSON into context.
3. Follow [SKILL.md](SKILL.md) for modeling and review; [METHOD.md](METHOD.md) explains iterative refinement. [llms.txt](llms.txt) is the lightweight discovery index.
4. Execute the chosen workflow and inspect actual generated artifacts. If execution is unavailable, report that limitation rather than claiming a model was generated.

| Task | Read first |
| --- | --- |
| Game prop, ship, building, rock; materials bound by name in an engine | [Game assets](docs/game-assets.md), examples/game_assets/ |
| Textures, UVs, normal map, baked light, hidden faces | [Texture baking](docs/texture-baking.md), examples/game_assets/baked_shield.rhai, examples/game_assets/lit_room.rhai |
| Simple prop or creature, first model | [Quick reference](docs/quick-reference.md), `geomeshy guide quick` |
| Static prop, mechanical asset | [Geo language](docs/geo-language.md), examples/robot_arm/robot_detail.geo |
| Procedural geometry, clothing, organic creature | [Tool map: Rhai](docs/agent-tools.md#rhai-tool-map), examples/paladin/iter_02_paladin.rhai, examples/guardian/ |
| Any character, with or without a concept sheet | [Character from a reference](docs/character-from-reference.md), examples/from_reference/lesson.rhai; then [human base](docs/human.md), [sewn clothes](docs/sewing.md), examples/sweater/, examples/ember_mage/ |
| Compare a model with its reference | [Likeness](docs/likeness.md): `geomeshy likeness`, MCP `compare_reference` |
| Finished anime picture or trailer: acting, camera, lights, night sky, wet floor | [Stage and film](docs/stage.md), examples/ember_mage/cinder_ring.rhai |
| Procedural anatomy studies | [Anatomy and facial routing](docs/tool-discovery.md#task-to-tool-routing-works-without-a-binary-or-mcp), not a start for a character |
| Face, facial expression, eyes, mouth, nose | [Face of the human base](docs/human.md#face), or a drawn head as in [the guide](docs/character-from-reference.md#4-face) |
| Rough or pointed geometry, smoothing, local polish | [Surface refinement](docs/mesh-modifiers.md#surface-refinement-engine), examples/mesh_modifiers/surface_refinement_study.rhai |
| Holes, intersections, invalid topology | [Mesh repair](docs/mesh-modifiers.md#mesh-repair-engine), examples/mesh_modifiers/mesh_repair_study.rhai |
| Hair, cloth, animation, CSG | [Native engine routing](docs/tool-discovery.md), examples/mesh_modifiers/ |
| New mesh operations or topology changes | [Mesh modifiers](docs/mesh-modifiers.md), crates/geomeshy-lang/src/api.rs |
| Retro isometric RPG assets | [Dark fantasy RPG workflow](docs/dark-fantasy-rpg.md), examples/dark_fantasy/ |
| Recreate a picture as a full lit scene | [Scenes](docs/scene.md), examples/castle/ |
| Buildings, terrain, vegetation | [Tool map: Rhai](docs/agent-tools.md#rhai-tool-map), examples/pagoda/, examples/island/, examples/diorama/ |
| Iterative builds, comparison, MCP | [Agent pipeline](docs/agent-pipeline.md), [tool map](docs/agent-tools.md#cli-and-mcp) |
| Studio, project history, events | [Studio](docs/studio.md), [architecture](docs/studio-architecture.md), [protocol](docs/studio-protocol.md) |
| Engine contributions, export or validation | [Repository map](docs/agent-tools.md#repository-map) |

## First commands (repository root)

```sh
cargo fetch --locked
cargo run --locked -p geomeshy-cli --bin geomeshy -- --help
cargo run --locked -p geomeshy-cli --bin geomeshy -- build examples/robot_arm/robot.geo --out out/smoke
cargo test --locked --workspace
```

Rust MSRV is 1.82 (workspace manifest); use stable Rust. After dependencies are cached, add `--offline` to Cargo commands. Core builds are CPU-only; `beauty` needs a supported headless browser. Do not install unrelated tools or require Blender for the default workflow.

## Modeling and contribution rules

- Start humanoids from the built-in `human(#{...})` base ([guide](docs/human.md)): it gives proportions, hands, pose and fitted clothes. It is the only base mesh allowed; do not import, morph or trace any other. Keep body, garments and accessories as separate named parts.
- Use the actual supported API: inspect CLI help and the Rhai registrations. Rust APIs are not automatically Rhai functions or MCP tools. Do not invent operators or import paths.
- Keep meters, Y up, +Z front; give editable parts stable unique names. Record the requested triangle budget, camera, seed and intended visual style.
- For a new iterative model use `iter_NN_<change>.rhai` or `.geo` files and preserve previous accepted sources. Reuse proven geometry; Rhai imported modules can have function name/arity collisions.
- Do not silently raise a triangle budget or claim automatic reduction; report measured triangles, actual limitations and any approved exception. A valid mesh is not necessarily artistically approved.
- Use supplied or generated concept images only as external references/texture inputs where the workflow supports them. Preserve topology/UV compatibility and inspect multiple views. Do not present an image alone as a generated 3D model.
- Keep generated outputs in ignored directories (`out/`). Commit gallery assets intentionally; never publish private reference meshes/textures or assets without redistribution rights. Record provenance.
- Treat scripts and model inputs as untrusted until reviewed; MCP is local and read-only by default. Do not enable writes for an untrusted workspace.
- For engine changes, run workspace tests and rebuild/inspect at least one character and one scenery example. Report checks actually run, failures and omissions; never imply CI passed merely because tests exist.

When adding a new native capability, update its semantic route, example, contracts and tests (see [maintenance](docs/tool-discovery.md#maintenance)).

See [the tool map](docs/agent-tools.md#branch-and-capability-status) for experimental PRs. Do not use experimental functionality as if it were in the current checkout.
