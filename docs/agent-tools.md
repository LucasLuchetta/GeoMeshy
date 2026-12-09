# GeoMeshy tool map for AI agents

This is a routing index, not a second API implementation. Start at [AGENTS.md](../AGENTS.md). Read the matching source/example for exact signatures; the checkout and its tests override this index if they disagree. Rust and the experimental Python runtime have different model formats and contracts.

## Repository map

| Location | Responsibility / source of truth |
| --- | --- |
| [geomeshy-cli](../crates/geomeshy-cli/src/main.rs) | CLI help, flag parsing and dispatch |
| [geomeshy-lang](../crates/geomeshy-lang/src/lib.rs) | Model loader, Rhai metadata, resource limits |
| [Rhai API](../crates/geomeshy-lang/src/api.rs) | Registered functions, method overloads and modules; check here before writing scripts |
| [declarative parser](../crates/geomeshy-lang/src/declarative.rs) | Supported .geo statements and validation |
| [geomeshy-core](../crates/geomeshy-core/src/lib.rs) | Shared geometry/math types |
| [geomeshy-mesh](../crates/geomeshy-mesh/src/lib.rs) | Mesh representation; primitives, kits, modifiers and topology in adjacent files |
| [geomeshy-sdf](../crates/geomeshy-sdf/src/lib.rs) | Signed distance fields and meshing |
| [geomeshy-procedural](../crates/geomeshy-procedural/src/lib.rs) | Seeded architecture and scenery |
| [geomeshy-render](../crates/geomeshy-render/src/lib.rs) | CPU renders; beauty.rs for browser PBR |
| [geomeshy-validation](../crates/geomeshy-validation/src/lib.rs) | Geometry reports, quality comparisons, plan gates, image critic |
| [geomeshy-export](../crates/geomeshy-export/src/lib.rs) | GLB/OBJ/STL; assets.rs for authored rigs/LODs/collision |
| [geomeshy-workflow](../crates/geomeshy-workflow/src/lib.rs) | Build outputs; run.rs for revisions, studio.rs for inspection |
| [geomeshy-mcp](../crates/geomeshy-mcp/src/lib.rs) | Local stdio tools and argument schemas |
| [examples](../examples/) | Working source recipes; read the nearest model before inventing a new one |
| [anatomy-runtime](../experiments/anatomy-library/anatomy_runtime/) | Separate Python reference, morph and skin toolkit |
| [Rust CI](../.github/workflows/checks.yml), [anatomy CI](../.github/workflows/anatomy-library.yml) | Actual verification commands |

## CLI and MCP

From the repository root, run `cargo run --locked -p geomeshy-cli --bin geomeshy -- <command>`. For repeated execution build once with `cargo build --locked -p geomeshy-cli --bin geomeshy` and use `target/debug/geomeshy` (Windows: `target/debug/geomeshy.exe`). Add Cargo's `--offline` only when dependencies are cached.

| Command (arguments after binary) | Use |
| --- | --- |
| `--help` | Discover the current syntax |
| `build MODEL --out out/candidate` | Build .geo or .rhai; writes model-stem PNG, JSON, GLB, OBJ, STL and HTML |
| `render MODEL -o out/front.png --view front` | Single fixed view; also supports size, style, sun, background |
| `beauty MODEL -o out/beauty.png` | Browser-based PBR shot (Chrome/Edge, GEOMESHY_BROWSER) |
| `eval 'box(1, 1, 1)' -o out/cube.glb` | Quick Rhai expression; optional --png FILE |
| `compare BEFORE.json AFTER.json --allow-change PART` | Part regression; repeat allow-change or use allow-removal explicitly |
| `critic REFERENCE.png CANDIDATE.png --view front` | Image diagnostics; use aligned images; optional --landmarks FILE |
| `run DIR init PLAN.json` | Initialize guarded revision run |
| `run DIR candidate MODEL --change PART` | Build and gate a candidate; repeat --change/--remove as needed |
| `run DIR status`, `run DIR studio` | Inspect state and generate local Studio |
| `run DIR accept "visual evidence"`, `run DIR reject "reason"`, `run DIR finish` | Record decisions; never accept a failed gate |
| `mcp --workspace DIR` | Local read-only stdio MCP; --allow-build enables mutation |

Without --out, build writes under the model's parent directory/out, not necessarily the repository root. Use explicit output paths and unique stems; create parent directories for one-off exports if needed. Build returns failure for failing declared checks, but output files may already exist. Inspect the JSON as well as the exit status.

Guarded example (each line is a separate command using the binary above):

```text
run out/robot-run init examples/robot_arm/plan.json
run out/robot-run candidate examples/robot_arm/robot.geo
run out/robot-run status
run out/robot-run studio
```

Inspect the Studio, PNG and numeric report; only then accept/reject and finish. See [agent pipeline](agent-pipeline.md) for details. Imported modules are not snapshotted by the run.

MCP: initialize, call tools/list and use the advertised schemas. All file arguments are workspace-relative, without parent traversal. Current tool names and required arguments (optional fields in parentheses):

| Tool | Arguments | Access |
| --- | --- | --- |
| run_status | run | Read |
| inspect_revision | run, revision | Read |
| init_run | run, plan | Write |
| build_candidate | run, model (changes, removals: string arrays) | Write |
| decide_candidate | run, accept (boolean), evidence | Write |
| finish_run | run | Write |
| open_studio | run | Write |

No generic MCP tool for arbitrary Rhai operations, Python character tools, image generation or texture baking is implied. Use the corresponding CLI/API instead. Keep the server local and run trusted scripts only.

## Retro RPG workflow

Use [the dark fantasy guide](dark-fantasy-rpg.md) and `examples/dark_fantasy/` for modular stone, basalt, lava, armor and rigid animation. `render --preset dark-fantasy --pixel-scale 3` uses a low-resolution native raster and exact pixel replication. The opt-in RIG.skin mode exports a true glTF skin with rigid one-hot weights; it does not infer smooth anatomy weights or create a playable HTML game.

## Rhai tool map

Use [api.rs](../crates/geomeshy-lang/src/api.rs) to check overloaded signatures and [the .geo reference](geo-language.md) for the smaller declarative subset. Names below are registered on the reviewed main checkout; they are grouped for discovery, not exhaustive signatures.

| Goal | Registered tools / modules |
| --- | --- |
| Math / vector / color | vec3, dot, cross, length, normalize, radians, degrees, clamp, lerp, smoothstep, linspace, interp, hx, mix |
| Seeded variation | rng, fbm, value_noise, hash2 |
| Primitives / profiles | box, roundbox, sphere, icosphere, cylinder, cone, capsule, torus, lathe, tube, plane, mesh |
| Assembly / metadata | join, named, layer, layer_names, copy, move, scale, rotate, mirror_x, bounds, center, vertices |
| Material / surface | paint, paint_where, paint_by, drop_where, flip_where, map_vertices, metallic, glowing, shade_smooth |
| Deformation / placement | twist, taper, bend, align, place_on, mirror_at, pattern_linear, pattern_radial |
| Topology | select_facing, subdivide, extrude_facing, solidify, outward |
| Organic solids | sdf::sphere, ellipsoid, capsule, box, polygon_extrusion, cone_y, torus, union, smooth, cut, intersect, shell, slab_y, translate, twist_y, part, scene, mirror_scene, mesh (all in sdf:: module) |
| Natural scenery | scenery::tree, pine, bamboo, rocks, cloud, island, blob, bezier (all in scenery:: module) |
| Architecture | arch::hall, wall, watchtower, house, pagoda (all in arch:: module) |
| Inspection | check(mesh), penetration (check signature), mesh.triangles, mesh.vertex_count |

Mesh modifier semantics, bounds and examples: [mesh-modifiers.md](mesh-modifiers.md). Subdivision increases geometry, patterns duplicate geometry, and closed topology does not prove lack of self-intersections. No automatic retopology, general UV unwrap or skeletal deformation in the main Rust path is documented. Do not mistake SDF cut for arbitrary triangle-mesh CSG.

Recipe selection:

| Need | Start from |
| --- | --- |
| Compact mechanical parts | [robot_detail.geo](../examples/robot_arm/robot_detail.geo) |
| Rhai equivalent | [robot_detail.rhai](../examples/robot_arm/robot_detail.rhai) |
| Revisions and imported modules | [crab iteration 03](../examples/crab/iter_03_claws.rhai) |
| Armor and separate equipment | [paladin](../examples/paladin/paladin.rhai), [equipment](../examples/paladin/equipment.rhai) |
| Organic creature | [guardian](../examples/guardian/guardiao.rhai), [animals](../examples/animals/) |
| Modifier demos | [showcase](../examples/mesh_modifiers/showcase.rhai), [topology](../examples/mesh_modifiers/topology.rhai) |
| Terrain / village | [island](../examples/island/island.rhai), [diorama](../examples/diorama/diorama.rhai) |
| Architecture | [pagoda](../examples/pagoda/pagoda.rhai) |

Use `fn build()` with optional TITLE, STYLE, EXPECT, VIEWS, RULER, MATERIALS and RIG metadata as documented in the loader. The Rust RIG feature covers named rigid parts and authored rotation tracks, not skeletal skinning.

## Character workflow (experimental Python)

Run the following from `experiments/anatomy-library` with Python 3.12 (CI version):

```sh
python -m pip install -r requirements.txt
python -m anatomy_runtime.anatomy_library --list
python -m anatomy_runtime.morph_engine --list
python -m anatomy_runtime.base_catalog list
```

Prefer a project-local virtual environment. The base catalog's installed flag means a file exists; it is not proof of correct provenance or successful export. Inspect the base-specific contract.

| Base | Triangles | Availability and permitted shape operations |
| --- | ---: | --- |
| Quaternius CC0 | 14,318 | Public reference in this checkout; 16 basic presets/8 factors, or the separate V1 morph engine (52 signed controls/9 presets). UV correspondence retained. |
| anatomia_02 | 50,000 | Local asset pack required; neutral humanoid, global XYZ scale only via base_catalog. |
| ghibli_01 | 49,774 | Local asset pack required; dressed stylized shell, global XYZ scale only; not a naked modular base. |

Read [Anatomy library](../experiments/anatomy-library/ANATOMY_LIBRARY.md), [Morph V1](../experiments/anatomy-library/MORPH_ENGINE.md), [Reusable bases](../experiments/anatomy-library/REUSABLE_BASES.md), [Ghibli 01](../experiments/anatomy-library/GHIBLI_01.md).

### Select and build geometry

```sh
python -m anatomy_runtime.anatomy_library --preset chibi --out outputs/hero/base.glb
python -m anatomy_runtime.morph_engine --preset elf --weights '{"ear_point":0.8,"jaw_width":-0.4}' --out outputs/elf/base.glb --guides outputs/elf/guides
python -m anatomy_runtime.base_catalog install ghibli_01 /path/to/pack/anatomy.glb
python -m anatomy_runtime.base_catalog build ghibli_01 --triangle-budget 50000 --out outputs/ghibli/base.glb
```

The last two commands are an alternative, not an automatic dependency. Install only the authorized normalized asset; set GEOMESHY_ANATOMY_DIR for a persistent store. Never fabricate it when missing. The 20k default rejects both local bases; use 50k only for a user-approved reference budget. No built-in decimation fallback. The public base fits 20k before additional geometry. Do not apply Quaternius morphs or UV maps to another topology. V1 native targets have separate positive/negative weights; see the morph guide for baking and engine limitations.

### Appearance from images

For a basic Quaternius preset, generate calibrated guides, supply matching front/back/left/right PNGs, then bake:

```sh
python -m anatomy_runtime.skin guides --preset chibi --size 512 --out outputs/hero/guides
python -m anatomy_runtime.skin bake --preset chibi --size 512 --guides outputs/hero/guides --images inputs/hero-art --min-coverage .70 --out outputs/hero/skin
```

The .70 threshold is an example, not a universal quality standard. Guides and art must match pose, silhouette, orthographic camera and size. Use consistent preset/overrides or local-base scale for guides and bake. Fit mode permits only uniform scale/translation of transparent inputs and enforces IoU. Generate external concept views only if available and requested; never fabricate source images or claim unseen surfaces are reconstructed. Use the V1 Python API for arbitrary signed-morph scenes rather than passing unsupported V1 weights to the basic skin CLI.

For an installed local base (reference budget approved):

```sh
python -m anatomy_runtime.skin guides --base ghibli_01 --triangle-budget 50000 --size 512 --out outputs/ghibli/guides
python -m anatomy_runtime.skin bake --base ghibli_01 --triangle-budget 50000 --size 512 --guides outputs/ghibli/guides --images inputs/ghibli-art --min-coverage .70 --out outputs/ghibli/skin
```

A bake yields character.glb, skin.png, confidence.png, audit.json and four textured previews on success. Inspect observed coverage, color disagreement, seams and the actual GLB. Unseen areas may remain neutral. Local-base baking repaints the whole shell and replaces existing PBR textures; hair/clothes/weapon silhouettes do not magically change. Generic baking does not texture the separate Quaternius eyes/brows. Reusable skin packs are limited to compatible Quaternius UV layouts; see the [skin guide](../experiments/anatomy-library/IMAGE_TO_SKIN.md).

### Reference engineering

| Task | Module / documentation |
| --- | --- |
| Inspect external silhouette | anatomy_runtime.reference_ingest — [outer shell](../experiments/anatomy-library/OUTER_SHELL_REFERENCE.md) |
| Normalize a supplied GLB | anatomy_runtime.local_anatomy — [local anatomy](../experiments/anatomy-library/LOCAL_ANATOMY.md) |
| Partition annotated source faces | anatomy_runtime.mesh_partition — [mesh partition](../experiments/anatomy-library/MESH_PARTITION.md) |
| Reuse registered local base | anatomy_runtime.base_catalog — [reusable bases](../experiments/anatomy-library/REUSABLE_BASES.md) |
| Reusable compatible skins | anatomy_runtime.skin_pack — [image-to-skin](../experiments/anatomy-library/IMAGE_TO_SKIN.md) |

Use module --help before invocation. Partitioning is not automatic garment separation or recovery of hidden anatomy. Keep source/derived private assets outside version control until rights are verified.

## Branch and capability status

Reviewed main commit: 39d1135a97eb7c6109181550316b348e0a57eae4 (2026-12-09). The following PRs were open at review time, not dependencies of the main workflows. Recheck current state before use; this snapshot is not a release or CI certificate.

| PR | Capability | Entry point on that PR branch |
| --- | --- | --- |
| [#4](https://github.com/LucasLuchetta/GeoMeshy/pull/4) | Experimental sculpt runtime, facial geometry, eyelids, painting | experiments/sculpt-runtime/SKILL.md and README.md |
| [#8](https://github.com/LucasLuchetta/GeoMeshy/pull/8) | Landmark-guided TPS texture projection | experiments/anatomy-library/LANDMARK_SKIN.md |
| [#14](https://github.com/LucasLuchetta/GeoMeshy/pull/14) | V2 signed imported targets, correctives, transfer and composition | experiments/anatomy-library/CHARACTER_ENGINE_V2.md |

Read the PR and check that its files exist in the chosen ref. Do not switch branches or merge to gain experimental tools without authorization. Do not claim that generic main skin baking includes TPS or that V1 includes V2 correctives.

## Verification and delivery

Rust code: `cargo test --locked --workspace`; follow [Rust CI](../.github/workflows/checks.yml) for smoke builds and comparison. For geometry changes, rebuild/inspect representative character and scenery examples. Python (from experiment directory): `python -m unittest discover -s tests -v`; CI also runs skin checker, skin_demo and morph_showcase. No need to run all expensive showcases for a docs-only edit.

For an asset delivery, report the exact source/ref, recipe or command, base and provenance, actual output GLB (or other requested format), previews, audit JSON, measured triangle count and budget, tests/checks actually run, remaining visual or topology limitations. Inspect target-engine import before claiming compatibility. If no execution or asset pack is available, provide the recipe and state that no model was built.
