# GeoMeshy roadmap and delivery status

Goal: reliable geometry-as-code for agents with a compact modeling language and Rust engine.

| Stage | Included in this branch | Remaining verification or expansion |
| --- | --- | --- |
| 0. Rust migration | Rust core, CLI, MCP server, compact `.geo` language, Rhai API, all model families ported, Python implementation removed, CI switched to Cargo | Expand `.geo` coverage for static examples; repeat visual comparisons over more matched tasks |
| 1. Component diagnostics | Versioned reports, scoped comparisons, regression gates | Profile large meshes |
| 2. Incremental modeling | Ordered plans, persistent candidate/accept/reject runs, completion gate | Exact surface contact/collision and imported-source snapshots |
| 3. Reference-aware critic | Registered mask IoU, landmark errors and structured diagnostics | Automated mask extraction, camera registration and independent visual critic |
| 4. Game assets | PBR GLB factors, rigid hierarchy, pivot animations, authored LOD/collision exports, automatic UVs with a quality report, color/AO/normal baking to a textured GLB, native PBR material library on parts, hidden-face removal | Baking of skinned models, roughness/metal/glow maps, automatic LOD and engine validation |
| 5. Studio and agent integration | Static run inspector, local MCP tools, project history with versions, branches, variants and comparison, live event protocol, [GeoMeshy Studio](docs/studio.md) with an offline viewport | Signed installers, tests inside Unity and Unreal and with every client ([plan](docs/studio-architecture.md#plan)) |

See [docs/agent-pipeline.md](docs/agent-pipeline.md) for commands.
A stage's basic implementation is not a claim that the full production
feature set is complete. See [the migration benchmark](benchmarks/migration.md)
for build timings, exact source token counts and the matched Forma model.
Actual LLM request usage and broader renderer-neutral visual measurements
remain open work.
