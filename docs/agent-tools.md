# GeoMeshy tool map for AI agents

This is a routing index, not a second API implementation. Start at [AGENTS.md](../AGENTS.md). Read the matching source/example for exact signatures; the checkout and its tests override this index if they disagree.

## Discover by intent first

Use the [task-to-tool index](tool-discovery.md) for advanced engines and runnable studies. `geomeshy tools --query "your task"` or read-only MCP `discover_tools` exposes source-derived Rhai registrations, categories and examples. Results carry exact signatures; `geomeshy api TEXT` prints only those. The curated table below is secondary to the checked-out registration source.

## Optional local image reconstruction

For an explicit request to reconstruct a reference mesh from an RGBA image on CPU, see the [isolated SF3D experiment](../experiments/sf3d-cpu/README.md). It has its own Python environment and does not change the procedural Rust workflow.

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
| [geomeshy-materials](../crates/geomeshy-materials/src/lib.rs) | Native PBR material library: catalog, generated maps, search, `TEXTURES` |
| [geomeshy-bake](../crates/geomeshy-bake/src/lib.rs) | Color, occlusion, normal, roughness and light maps, textured GLB; the UV atlas is in geomeshy-mesh `uv.rs` |
| [geomeshy-workflow](../crates/geomeshy-workflow/src/lib.rs) | Build outputs; run.rs for revisions, studio.rs for inspection |
| [geomeshy-project](../crates/geomeshy-project/src/lib.rs) | Tracked projects: versions, operations, events. No geometry |
| [geomeshy-service](../crates/geomeshy-service/src/lib.rs) | Requests, permissions and workers behind the [Studio](studio.md) in `studio/` |
| [geomeshy-mcp](../crates/geomeshy-mcp/src/lib.rs) | Local stdio tools and argument schemas |
| [examples](../examples/) | Working source recipes; read the nearest model before inventing a new one |
| [Rust CI](../.github/workflows/checks.yml) | Actual verification commands |

## CLI and MCP

From the repository root, run `cargo run --locked -p geomeshy-cli --bin geomeshy -- <command>`. For repeated execution build once with `cargo build --locked -p geomeshy-cli --bin geomeshy` and use `target/debug/geomeshy` (Windows: `target/debug/geomeshy.exe`). Add Cargo's `--offline` only when dependencies are cached.

| Command (arguments after binary) | Use |
| --- | --- |
| `--help` | Discover the current syntax |
| `tools [--query TEXT]` | Search native Rhai registrations, docs and examples |
| `build MODEL --out out/candidate` | Build .geo or .rhai; writes model-stem PNG, JSON, GLB, OBJ, STL and HTML |
| `render MODEL -o out/front.png --view front` | Single fixed view; also supports size, style, sun, background |
| `beauty MODEL -o out/beauty.png` | Browser-based PBR shot (Chrome/Edge, GEOMESHY_BROWSER); draws the full scene when the model declares `SCENE` ([scenes](scene.md)) |
| `materials --query "mossy stone" --out sheet.png` | Ids and a picture of [native materials](materials.md) |
| `uv MODEL -o out/layout.png` | Automatic UV layout and quality report ([texture baking](texture-baking.md)) |
| `bake MODEL --out out --remove-hidden` | Textured GLB, color/AO/normal PNGs and report; the normal map needs `fn build_high()` or `TEXTURES`; `const LIGHT` adds a light map |
| `beauty MODEL.glb -o out/beauty.png` | PBR shot of a finished GLB with its own materials and textures |
| `eval 'box(1, 1, 1)' -o out/cube.glb` | Quick Rhai expression; optional --png FILE |
| `compare BEFORE.json AFTER.json --allow-change PART` | Part regression; repeat allow-change or use allow-removal explicitly |
| `critic REFERENCE.png CANDIDATE.png --view front` | Image diagnostics; use aligned images; optional --landmarks FILE |
| `run DIR init PLAN.json` | Initialize guarded revision run |
| `run DIR candidate MODEL --change PART` | Build and gate a candidate; repeat --change/--remove as needed |
| `run DIR status`, `run DIR studio` | Inspect state and generate local Studio |
| `run DIR accept "visual evidence"`, `run DIR reject "reason"`, `run DIR finish` | Record decisions; never accept a failed gate |
| `check FILE.glb` | Read any GLB as an engine would; JSON, exit code 1 on errors |
| `studio [DIR]` | [GeoMeshy Studio](studio.md) in the browser |
| `project init [DIR]`, `project status [DIR]` | Track a folder: every build becomes a version |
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
| discover_tools | (query: string) | Read |
| read_guide | (name: string): `character` before any character, `quick` before anything else; also likeness, human, sewing, stage | Read |
| api_reference | (query: string): exact signatures and options; empty lists categories, `*` everything | Read |
| compare_reference | model against the pictures of its `const REFERENCE`: [likeness](likeness.md) | `--allow-build` |
| preview_model | inline source or path; returns a PNG and the report, exports nothing | `--allow-build` |
| build_model | path; writes GLB, OBJ, STL, HTML, PNG, JSON | `--allow-build` |
| bake_model | model (out, size, light_size, remove_hidden, ao_in_color); writes the textured GLB, maps and report, returns the UV layout | `--allow-build` |
| quality_report | model; optional version: errors, warnings and what does not apply in the stored GLB, LODs and collision | Read |
| export_model | model, profile (glb, gltf, obj, stl, godot, unity, unreal); optional version, folder, overwrite | Write |
| next_request, finish_request | What the user asked for in the Studio, with parts, a spot and a picture; then the answer | Write |
| project_status | (asset: id or model path): what the [Studio](studio.md) shows, version history | Read |
| compare_versions | a, b (version ids): both sheets and the parts that differ | Read |
| duplicate_model | model, (version), (name): independent copy in a new file | `--allow-build` |
| init_project | (name): track this workspace | `--allow-build` |
| run_status | run | Read |
| inspect_revision | run, revision | Read |
| init_run | run, plan | Write |
| build_candidate | run, model (changes, removals: string arrays) | Write |
| decide_candidate | run, accept (boolean), evidence | Write |
| finish_run | run | Write |
| open_studio | run | Write |

Discovery is read-only and does not invoke the returned Rhai functions. No generic MCP tool for arbitrary Rhai operations, or image generation is implied. Use the corresponding CLI/API instead. Keep the server local and run trusted scripts only.

## Retro RPG workflow

Use [the dark fantasy guide](dark-fantasy-rpg.md) and `examples/dark_fantasy/` for modular stone, basalt, lava, armor and rigid animation. `render --preset dark-fantasy --pixel-scale 3` uses a low-resolution native raster and exact pixel replication. This is not weighted skeletal skinning or a playable HTML game exporter.

## Rhai tool map

Use [api.rs](../crates/geomeshy-lang/src/api.rs) to check overloaded signatures and [the .geo reference](geo-language.md) for the smaller declarative subset. Names below are registered on the reviewed main checkout; they are grouped for discovery, not exhaustive signatures.

| Goal | Registered tools / modules |
| --- | --- |
| Math / vector / color | vec3, dot, cross, length, normalize, radians, degrees, clamp, lerp, smoothstep, linspace, interp, hx, mix |
| Seeded variation | rng, fbm, value_noise, hash2 |
| Primitives / profiles | box, roundbox, sphere, icosphere, cylinder, cone, capsule, torus, lathe, tube, plane, text, mesh |
| Assembly / metadata | join, named, layer, layer_names, copy, move, scale, rotate, mirror_x, bounds, center, vertices |
| Material / surface | paint, paint_where, paint_by, drop_where, flip_where, map_vertices, metallic, glowing, shade_smooth |
| Deformation / placement | twist, taper, bend, align, place_on, mirror_at, pattern_linear, pattern_radial |
| Topology | select_facing, subdivide, extrude_facing, solidify, outward, boundary_loops, bridge_boundaries, bridge_adaptive, fill_boundary, weld_vertices, validate_vertex_links, recover_quads, decimate_qem, split_long_edges, collapse_short_edges, flip_edges, tangential_relax, isotropic_remesh, mesh_quality, geodesic_distance, curvature_estimate |
| Curves / profiles / skeleton | bezier_curve, catmull_rom, bspline, resample_curve, curve_length, ellipse_profile, superellipse_profile, rect_profile, profile, sweep_profile, sweep_profile_open, loft, skeleton_graph (node, edge, chain, profile, mirror_x, build, skin_wrap, skin_field) — see [skeleton-graph.md](skeleton-graph.md) |
| Volumetric mesh operations | mesh_to_sdf, mesh_to_udf, mesh_union, mesh_difference, mesh_intersection, mesh_smooth_union, mesh_union_many, voxel_remesh, mesh_offset, mesh_shell, mesh_thicken, sdf::volume_grid, grid_extract |
| Spatial queries | bvh, nearest_surface, raycast, shrinkwrap, project_along, surface_correspondence, transfer_face_colors — see [mesh modifiers](mesh-modifiers.md#spatial-queries-bvh) |
| Library materials on parts | `const TEXTURES = #{ wall: "red-brick" }` — see [native materials](materials.md) |
| Hidden faces / UV quality | remove_hidden, hidden_faces, uv_report — see [texture baking](texture-baking.md) |
| Surface detail (no UVs) | displace, displace_noise, noise3, fbm3, grain, occlusion |
| Guide-based strands | blend_guides, curl_guide, project_guide_root, strand_guides, hair_lock, hair_ribbon, hair_bundle |
| Cloth simulation | cloth_state, pin_rest, pin_vertex, unpin_vertex, cloth_simulate, cloth_mesh, cloth_position, cloth_metrics |
| Animation / IK | animation_clip, keyframe, sample_animation, pose_additive, tip_position, look_at_constraint, ik_two_bone, ik_ccd, ik_fabrik, limit_hinge; CLI `skin` exports optional `build_animations()` clips |
| Rigging / skinning | rig, bone, bind_pose, rotate_bone, translate_bone, joint_position, bind_distance, skin_weights, set_weights, smooth_weights, transfer_weights, skin_pose, rest_mesh, bind_geodesic, pose_blend, skin_pose_dual; CLI `skin` for GLB joint/weight export |
| Deformation fields | lattice, set_offset, lattice_deform, rbf_field, rbf_deform, geodesic_grab, laplacian_deform, spine_field, spine_deform |
| Sculpt / parametric surface | sculpt_inflate, sculpt_grab, sculpt_crease, sculpt_smooth, gaussian_deform, bezier_patch, sdf::muscle_volume, sdf::gaussian_offset — see [mesh modifiers](mesh-modifiers.md#procedural-sculpting-and-bézier-surfaces) |
| Organic solids | sdf::sphere, ellipsoid, capsule, box, polygon_extrusion, cone_y, torus, union, smooth, cut, intersect, shell, slab_y, translate, twist_y, part, scene, mirror_scene, mesh (all in sdf:: module) |
| Natural scenery | scenery::tree, pine, bamboo, rocks, cloud, island, blob, bezier (all in scenery:: module) |
| Architecture | arch::hall, wall, watchtower, house, pagoda (all in arch:: module) |
| Inspection | check(mesh), penetration (check signature), mesh.triangles, mesh.vertex_count |

Mesh modifier semantics, bounds and examples: [mesh-modifiers.md](mesh-modifiers.md). Subdivision increases geometry, patterns duplicate geometry, and closed topology does not prove lack of self-intersections. No automatic quad retopology is documented. UVs are automatic and exist only in [baked output](texture-baking.md). Skeletal deformation is available through the explicit Skin API. The new volumetric mesh CSG is sampled, not exact triangle-mesh CSG.

Recipe selection:

| Need | Start from |
| --- | --- |
| Compact mechanical parts | [robot_detail.geo](../examples/robot_arm/robot_detail.geo) |
| Rhai equivalent | [robot_detail.rhai](../examples/robot_arm/robot_detail.rhai) |
| Revisions and imported modules | [crab iteration 03](../examples/crab/iter_03_claws.rhai) |
| Armor and separate equipment | [paladin](../examples/paladin/iter_02_paladin.rhai) |
| Organic creature | [guardian](../examples/guardian/guardiao.rhai), [animals](../examples/animals/) |
| Baked textures from a detailed version | [baked shield](../examples/game_assets/baked_shield.rhai) |
| Library materials and light baked into one atlas, letters | [lit room](../examples/game_assets/lit_room.rhai) |
| Modifier demos | [showcase](../examples/mesh_modifiers/showcase.rhai), [topology](../examples/mesh_modifiers/topology.rhai) |
| Terrain / village | [island](../examples/island/island.rhai), [diorama](../examples/diorama/diorama.rhai) |
| Architecture | [pagoda](../examples/pagoda/pagoda.rhai) |

Characters and humanoids start from the built-in [human base](human.md); heads, hair, armor and gear are modeled on top with the usual tools. Do not import or morph any other base mesh.

Use `fn build()` with optional TITLE, STYLE, EXPECT, VIEWS, RULER, MATERIALS and RIG metadata as documented in the loader. The Rust RIG feature covers named rigid parts and authored rotation tracks, not skeletal skinning.

## Branch and capability status

Reviewed main commit: 39d1135a97eb7c6109181550316b348e0a57eae4 (2026-12-09). The following PRs were open at review time, not dependencies of the main workflows. Recheck current state before use; this snapshot is not a release or CI certificate.

| PR | Capability | Entry point on that PR branch |
| --- | --- | --- |
| [#4](https://github.com/LucasLuchetta/GeoMeshy/pull/4) | Experimental sculpt runtime, facial geometry, eyelids, painting | experiments/sculpt-runtime/SKILL.md and README.md |

Read the PR and check that its files exist in the chosen ref. Do not switch branches or merge to gain experimental tools without authorization.

## Verification and delivery

Rust code: `cargo test --locked --workspace`; follow [Rust CI](../.github/workflows/checks.yml) for smoke builds and comparison. For geometry changes, rebuild/inspect representative character and scenery examples. No need to run all expensive showcases for a docs-only edit.

For an asset delivery, report the exact source/ref, recipe or command, seed, actual output GLB (or other requested format), previews, audit JSON, measured triangle count and budget, tests/checks actually run, remaining visual or topology limitations. Inspect target-engine import before claiming compatibility. If execution is not available, provide the recipe and state that no model was built.


Facial surface foundation: `coons_patch`, `patch_network`, `add_patch`, `connect_patch`, `surface_continuity`, `build_patches`.

Parametric facial tools: `cranial_surface`, `facial_skin`, `facial_surface`, `facial_landmarks`, `eyelid_surface`, `orbital_surface`, `lip_surface`, `nasal_surface`, `ear_surface`.

Facial editing: `landmark_fit`, `facial_edge_loops`, `adaptive_subdivision`, `surface_fairing`, `facial_symmetry`, `morph_target`, `apply_morph`, `blend_morphs`, `facial_quality`.

Surface refinement: `refine_surface`, `brush_stroke`, `bilateral_smooth`, `taubin_smooth`, `remove_spikes`, `smooth_colors`, `preserve_volume`. See mesh modifiers.

Adaptive refinement: `spatial_mask`, `geodesic_mask`, `roughness_mask`, `mask_feather`, `mask_combine`, `mask_rebind`, `refine_masked`, `geodesic_polish`, `adaptive_polish`, `inflate_masked`.
Filtered normal reconstruction: `normal_polish`, `mask_preview`.
Multiscale refinement and repair: `multiscale_polish`, `detail_energy`, `repair_patch`, `restore_patch`, `refine_mask`.
Refinement diagnostics: `refinement_report`, `surface_deviation`.
Mesh repair: `repair_audit`, `sanitize_mesh`, `repair_winding`, `remove_small_components`.
Contact and guarded caps: `self_intersections`, `intersection_preview`, `boundary_info`, `fill_small_holes`.
Explicit repair selection: `face_indices_facing`, `excise_faces`.
