# GeoForge roadmap and delivery status

Goal: reliable geometry-as-code for agents with a lightweight Python engine.

| Stage | Included in this branch | Remaining verification or expansion |
| --- | --- | --- |
| 1. Component diagnostics | Versioned reports, scoped comparisons, regression gates | Profile large meshes |
| 2. Incremental modeling | Ordered plans, persistent candidate/accept/reject runs, completion gate | Exact surface contact/collision and imported-source snapshots |
| 3. Reference-aware critic | Registered mask IoU, landmark errors and structured diagnostics | Automated mask extraction, camera registration and independent visual critic |
| 4. Game assets | PBR GLB factors, rigid hierarchy, pivot animations, authored LOD/collision exports | UV generation, skeletal deformation, automatic LOD and engine validation |
| 5. Studio and agent integration | Static run inspector, optional local MCP tools | Interactive parameter editor, native-client smoke tests and full offline viewer |

See [docs/agent-pipeline.md](docs/agent-pipeline.md) for commands.
A stage's basic implementation is not a claim that the full production
feature set is complete. Measure real quality and performance on fixed
inputs and seeds before publishing comparative claims.
