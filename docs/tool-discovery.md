# Discover GeoMeshy tools before modeling

**Start here for any modeling task.** GeoMeshy has native facial, anatomy,
refinement, repair, topology, CSG, rigging, hair and cloth engines. Do not
default to primitive assemblies just because they are easier to remember.

For illustrated characters, cel shading, cartoon outlines and ink, use the CPU
renderer `render --style toon-advanced` and `--style anime` (see [Toon Advanced](toon-advanced.md)).
This is a presentation pass, not a geometry operator or a shader export.

**A character, or anything from a reference picture / um personagem a partir de uma referência:** read
[character from a reference](character-from-reference.md) first. The tools below are for its single parts.

## Search by intent

CLI (from the repository root):

```sh
cargo run --locked -p geomeshy-cli --bin geomeshy -- tools
cargo run --locked -p geomeshy-cli --bin geomeshy -- tools --query "refinar rosto"
cargo run --locked -p geomeshy-cli --bin geomeshy -- tools --query "remove_spikes"
```

With the compiled CLI, run `geomeshy tools --query "hair"`. The same read-only
index is exposed by MCP as `discover_tools` with optional string `query`.
No build permissions or model execution are needed. Empty query lists
categories; a query returns ranked categories, function names, source lines,
and links to existing examples. Narrow the query when results are truncated.

The index reads literal registrations embedded from the same Rhai API source
at compile time, including `reg!`, `register_fn`, and the existing static
modules. It is not runtime reflection: dynamic registrations, properties,
built-in Rhai functions, and Rust-only operations are not enumerated. Each
result carries its `signatures`; read the linked example for constraints.
`geomeshy api TEXT` and MCP `api_reference` print signatures alone.

## Task-to-tool routing (works without a binary or MCP)

| User intent / search terms | Prefer existing native tools | Start from |
| --- | --- | --- |
| Recreate a picture as a full scene: camera, ground, lights | `camera_fit`, `on_ground`, `const SCENE` | [castle](../examples/castle/castle.rhai), [scenes](scene.md) |
| Game asset objects, bevel, named materials, Blender-style scripts, Godot/Unity/Unreal | `object`, `box`, `lathe`, `tube`, `sweep`, `strap`, `rings`, `sheet`, `plate`, `grid`, `blob`, `facing`, `finish` | [supply airship](../examples/game_assets/supply_airship.rhai), [game assets](game-assets.md) |
| Finished anime picture, night scene, reflection, aurora, eclipse / cena, cenário | `const STAGE`, `geomeshy stage` | [cinder ring](../examples/ember_mage/cinder_ring.rhai), [stage](stage.md) |
| Trailer, walk, acting, hair and cloth that swing / vídeo, movimentação, trailer | `puppet`, `perform`, `const FILM`, `geomeshy film` | [cinder ring](../examples/ember_mage/cinder_ring.rhai), [film](stage.md#film) |
| Clothes from flat patterns, scarf, cape, corset, sleeves / costura, molde, roupa | `sewing`, `panel`, `piece`, `sew`, `pin`, `drape`, `cloth` | [ember mage](../examples/ember_mage/ember_mage.rhai), [sewing](sewing.md) |
| Any whole character: person, warrior, mage, robot suit, chibi / personagem, avatar, ficha de conceito | `human`, `sewing`, `rings`, `sweep`, `strap`, `const REFERENCE`, `geomeshy likeness` | [the guide](character-from-reference.md), [lesson](../examples/from_reference/lesson.rhai) |
| Read positions from a picture in pixels / medir a referência | `drawing`, `size`, `human` `levels`, `trunk`, `leg` | [character from a reference](character-from-reference.md) |
| Compare model and picture at the same scale: overlay, silhouette, close-ups / comparar com a referência | CLI `geomeshy likeness`, MCP `compare_reference`, `const REFERENCE` | [likeness](likeness.md) |
| Human character, pose, hands, clothes fitted to the body, belts / personagem, roupa | `human`, `grip`, `garment`, `section`, `rest_leg`, `skin_point`, `skin_cast`, `posed_cast`, `human_skin` | [ember mage](../examples/ember_mage/ember_mage.rhai), [body study](../examples/ember_mage/body_study.rhai), [human base](human.md) |
| Facial expression, blink, gaze, other faces and origins / expressão, piscar, olhar | `human` `face`, `human_expressions`, `human_shapes`, `eye`, `puppet` `shapes`, `perform` `face` | [faces](../examples/human_faces/human_faces.rhai), [guide](human.md#face) |
| Anatomical junction continuity, local fairing and contact diagnostics | `topographic_human_body_v3`, `topographic_body_continuity`, `body_continuity_mask`, `landmark_distance_mask`, `constrained_joint_fairing` | [V3 comparison](../examples/skeleton/topographic_human_body_v3_comparison.rhai), [contracts](mesh-modifiers.md#anatomical-junction-continuity) |
| Full body V2, skeletal landmarks, directional muscle envelopes and primary anatomy | `topographic_human_body_v2`, `topographic_body_landmarks` | [V2 study](../examples/skeleton/topographic_human_body_v2.rhai), [V2 contracts](mesh-modifiers.md#topographic-human-body-v2) |
| Direct full-body level-zero topographic A-pose, planar anatomy | `topographic_human_body` | [planar body](../examples/skeleton/topographic_human_body.rhai), [smooth body](../examples/skeleton/topographic_human_body_smooth.rhai), [contracts](mesh-modifiers.md#topographic-human-body-study) |
| Human body, continuous anatomy, hand, low-poly | `skeleton_graph`, `skin_wrap` (configurable `max_cells` / `sampling_budget`), `skin_field`, `decimate_qem`, `sdf::muscle_volume` | [HQ body](../examples/skeleton/organic_humanoid_hq.rhai), [organic body](../examples/skeleton/organic_humanoid.rhai), [2000 triangle study](../examples/skeleton/organic_humanoid_lowpoly.rhai), [arm and hand](../examples/skeleton/arm_and_hand.rhai) |
| Direct level-zero head, primary planes, symmetric low-poly cage | `primary_face_cage` | [primary cage study](../examples/mesh_modifiers/primary_face_cage.rhai), [contracts](mesh-modifiers.md#direct-primary-face-cage) |
| Face, head, eyes, nose, lips, ears / rosto, cabeça | `facial_surface`, `cranial_surface`, `facial_landmarks`, `eyelid_surface`, `nasal_surface`, `lip_surface`, `ear_surface` | [facial study](../examples/mesh_modifiers/facial_surface_study.rhai), [resolution study](../examples/mesh_modifiers/facial_resolution_study.rhai), [facial docs](mesh-modifiers.md#parametric-craniofacial-geometry) |
| Match full head silhouettes, calibrate image scale and roll | `calibrate_facial_camera`, `render_facial_silhouette`, `compare_facial_silhouette`, `fit_facial_contours` | [silhouette annotator](../tools/facial-silhouette-annotator.html), [contour study](../examples/mesh_modifiers/facial_contour_fit_study.rhai), [contracts](mesh-modifiers.md#facial-contour-fitting-and-orthographic-calibration) |
| Fit facial geometry to front/profile/three-quarter references | `project_facial_landmarks`, `triangulate_facial_point`, `fit_facial_multiview` | [manual annotator](../tools/facial-reference-annotator.html), [synthetic study](../examples/mesh_modifiers/facial_multiview_study.rhai), [camera contracts](mesh-modifiers.md#calibrated-multi-view-facial-fitting) |
| Nasal pockets, lip shaping, jaw planes, face presets and landmark optimization | `anatomical_face_v5`, `anatomical_face_v5_field`, `anatomical_face_v5_landmarks`, `facial_preset_v5`, `fit_facial_landmarks_v5` | [V5 angular](../examples/mesh_modifiers/anatomical_face_v5.rhai), [fitting study](../examples/mesh_modifiers/facial_fit_v5_study.rhai), [contracts](mesh-modifiers.md#anatomical-facial-v5--nasallabial-refinement-and-landmark-fitting) |
| Real spherical eyeballs, continuous orbital openings, implicit surface projection | `anatomical_face_v4`, `anatomical_face_v4_field`, `implicit_surface_polish` | [V4 clay study](../examples/mesh_modifiers/anatomical_face_v4.rhai), [contracts](mesh-modifiers.md#anatomical-facial-v4--orbital-anatomy-and-implicit-surface-polish) |
| Continuous anatomical head, gray clay sculpt, avoid rectangular facial patches | `anatomical_face_v3`, `anatomical_face_field`, `anatomical_face_v3_landmarks` | [V3 sculpt example](../examples/mesh_modifiers/anatomical_face_v3.rhai), [V3 contracts](mesh-modifiers.md#anatomical-facial-engine-v3-experimental) |
| Mathematical face proportions, angular jaw, eye spacing | `facial_surface(#{mathematical:true,...})`, `facial_proportions`, `facial_landmarks` | [V2 face preset](../examples/mesh_modifiers/mathematical_face_v2.rhai), [mathematical face](mesh-modifiers.md#mathematical-craniofacial-v2) |
| Fit or change face, expression, morph | `landmark_fit`, `facial_edge_loops`, `surface_fairing`, `facial_symmetry`, `morph_target`, `apply_morph`, `blend_morphs` | [facial editing](mesh-modifiers.md#facial-editing); start with the facial study above |
| Smooth rough or pointy geometry / suavizar pontas | `refine_surface`, `remove_spikes`, `bilateral_smooth`, `taubin_smooth`, `preserve_volume`, `normal_polish` | [refinement study](../examples/mesh_modifiers/surface_refinement_study.rhai), [refinement docs](mesh-modifiers.md#surface-refinement-engine) |
| Local surface repair, polish, masks | `spatial_mask`, `geodesic_mask`, `refine_masked`, `adaptive_polish`, `multiscale_polish`, `repair_patch`, `refinement_report` | [adaptive study](../examples/mesh_modifiers/adaptive_refinement_study.rhai), [multiscale study](../examples/mesh_modifiers/multiscale_refinement_study.rhai) |
| Level-zero base mesh, low-poly shape preservation, principal curvatures | `build_base_mesh`, `curvature_report`, `curvature_mask`, `curvature_relax` | [level-zero face](../examples/mesh_modifiers/level_zero_face.rhai), [shape study](../examples/mesh_modifiers/level_zero_shape_study.rhai), [contracts](mesh-modifiers.md#level-zero-base-mesh-and-curvature) |
| Artistic finish, jaw planes, grooves, local resolution, hard color edges | `sculpt_flatten`, `sculpt_scrape`, `sculpt_clay`, `sculpt_pinch`, `sculpt_sharpen`, `sculpt_grooves`, `sculpt_layer`, `subdivide_detail`, `material_boundary_mask`, `paint_masked_hard` | [artistic study](../examples/mesh_modifiers/artistic_refinement_study.rhai), [contracts](mesh-modifiers.md#advanced-artistic-refinement) |
| Holes, invalid faces, overlap | `repair_audit`, `sanitize_mesh`, `repair_winding`, `self_intersections`, `fill_small_holes`, `excise_faces` | [repair study](../examples/mesh_modifiers/mesh_repair_study.rhai), [repair docs](mesh-modifiers.md#mesh-repair-engine) |
| Brick, stone, wood, metal, fabric, lava… on a part / materiais prontos | `const TEXTURES`; find ids with CLI `materials --query` or MCP `search_materials`; design a new one with MCP `create_material` | [cottage](../examples/materials/cottage.rhai), [native materials](materials.md) |
| Texture, UV atlas, bake normal map / AO / color, textured GLB / textura | CLI `uv`, `bake`; `uv_report`, `fn build_high()` | [baked shield](../examples/game_assets/baked_shield.rhai), [texture baking](texture-baking.md) |
| Remove hidden or buried faces, save triangles / faces escondidas | `remove_hidden`, `hidden_faces` | [baked shield](../examples/game_assets/baked_shield.rhai), [hidden faces](texture-baking.md#hidden-faces) |
| Boolean union, cut, remesh | `mesh_union`, `mesh_difference`, `mesh_intersection`, `voxel_remesh`, `mesh_shell` | [volumetric operators](../examples/mesh_modifiers/volumetric_operators.rhai) |
| Topology, fewer triangles, bridge loops | `decimate_qem`, `recover_quads`, `isotropic_remesh`, `bridge_adaptive`, `weld_vertices` | [topology](../examples/mesh_modifiers/topology.rhai), [remeshing](../examples/mesh_modifiers/isotropic_remesh.rhai) |
| Hair, beard, strands / cabelo | `hair_lock`, `hair_ribbon`, `hair_bundle`, `strand_guides` | [strand geometry](../examples/mesh_modifiers/procedural_strands.rhai) |
| Clothes, cloth, cape / tecido | `cloth_state`, `pin_rest`, `cloth_simulate`, `cloth_mesh` | [cloth drape](../examples/mesh_modifiers/cloth_drape.rhai) |
| Bones, weights, skeletal animation | `rig`, `bind_geodesic`, `skin_pose_dual`, `animation_clip`, `ik_fabrik`; CLI `skin` | [skin](../examples/mesh_modifiers/two_bone_skin.rhai), [animation](../examples/mesh_modifiers/procedural_animation.rhai) |
| Sculpt, reshape, project | `sculpt_grab`, `sculpt_crease`, `lattice_deform`, `shrinkwrap`, `surface_correspondence` | [deformation](../examples/mesh_modifiers/deformation_fields.rhai), [projection](../examples/mesh_modifiers/surface_projection.rhai) |
| Image to mesh on CPU (explicit request) | Separate experimental Python workflow, not a Rhai primitive | [neural lab](../experiments/neural-lab/README.md), [SF3D CPU](../experiments/sf3d-cpu/README.md) |

These are starting points, not quality guarantees or a claim of complete
automatic retopology or morph-target GLB export. The body and
facial studies are engineering examples, not finished artistic character
libraries. Mesh CSG is sampled; respect its documented limits.

## Agent workflow

1. Check the checkout/ref. Use this table, CLI search, or MCP discovery.
2. Read the closest example and exact registration in
   [api.rs](../crates/geomeshy-lang/src/api.rs), then the relevant
   [contracts](mesh-modifiers.md). Use native operators before implementing
   duplicate geometry algorithms or switching engines.
3. Build a small candidate, inspect fixed views and JSON, then refine the
   actual defect (proportions, silhouette, topology, contacts, roughness).
4. Report the native capabilities used, measured triangles, output artifacts
   and actual verification. If a capability is absent, distinguish missing
   registration from missing docs or unavailable execution.

## Maintenance

When adding a native tool, register it in the Rhai API (if intended for Rhai),
add or update a runnable example, document options/limits and add tests.
Update the semantic route in discovery.rs when the new tool introduces a new
intent or category. Add a row here when agents need a new workflow.
Never hand-edit the dynamically extracted inventory. Verify with
`cargo test --locked -p geomeshy-lang -p geomeshy-mcp`.
