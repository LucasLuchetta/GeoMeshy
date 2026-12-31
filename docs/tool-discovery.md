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
| Is the shape or the color wrong? Clay render / argila, forma ou cor | CLI `photo --pass both`, `likeness` (`_clay.png`) | [clay](cli.md#shape-apart-from-color) |
| Light a photo with an HDRI map / iluminar com HDRI | CLI `photo --hdri` | [HDRI](cli.md#light-from-a-photographed-place) |
| Show that a result can be repeated byte for byte / prova, verificar | CLI `prove`, `verify` | [proof](cli.md#prove-a-result) |
| Compare model and picture at the same scale: overlay, silhouette, close-ups / comparar com a referência | CLI `geomeshy likeness`, MCP `compare_reference`, `const REFERENCE` | [likeness](likeness.md) |
| Layers of clothes that press each other or poke through / camadas de roupa que atravessam | `drape_layers`, `layer_crossings` | [layered clothes](../examples/layered_clothes/layered_clothes.rhai), [layers](sewing.md#layers-that-push-each-other) |
| Human character, pose, hands, clothes fitted to the body, belts / personagem, roupa | `human`, `grip`, `garment`, `section`, `rest_leg`, `skin_point`, `skin_cast`, `posed_cast`, `human_skin` | [ember mage](../examples/ember_mage/ember_mage.rhai), [body study](../examples/ember_mage/body_study.rhai), [human base](human.md) |
| Facial expression, blink, gaze, other faces and origins / expressão, piscar, olhar | `human` `face`, `human_expressions`, `human_shapes`, `eye`, `puppet` `shapes`, `perform` `face` | [faces](../examples/human_faces/human_faces.rhai), [guide](human.md#face) |
| Research on bodies and heads made by formula. **Not a start for a character**: use `human` | `topographic_human_body_v3`, `topographic_body_continuity`, `body_continuity_mask`, `landmark_distance_mask`, `constrained_joint_fairing`, `topographic_human_body_v2`, `topographic_body_landmarks`, `topographic_human_body`, `primary_face_cage`, `facial_surface`, `cranial_surface`, `facial_landmarks`, `eyelid_surface`, `nasal_surface`, `lip_surface`, `ear_surface`, `calibrate_facial_camera`, `render_facial_silhouette`, `compare_facial_silhouette`, `fit_facial_contours`, `project_facial_landmarks`, `triangulate_facial_point`, `fit_facial_multiview`, `anatomical_face_v5`, `anatomical_face_v5_field`, `anatomical_face_v5_landmarks`, `facial_preset_v5`, `fit_facial_landmarks_v5`, `anatomical_face_v4`, `anatomical_face_v4_field`, `implicit_surface_polish`, `anatomical_face_v3`, `anatomical_face_field`, `anatomical_face_v3_landmarks`, `facial_surface(#{mathematical:true,...})`, `facial_proportions` | [contracts](mesh-modifiers.md#parametric-craniofacial-geometry); annotators for [silhouettes](../tools/facial-silhouette-annotator.html) and [landmarks](../tools/facial-reference-annotator.html) |
| Branching organic shapes: roots, coral, antlers, simple creatures | `skeleton_graph`, `skin_wrap` (configurable `max_cells` / `sampling_budget`), `skin_field`, `decimate_qem`, `sdf::muscle_volume` | [contracts](skeleton-graph.md) |
| Fit or change face, expression, morph | `landmark_fit`, `facial_edge_loops`, `surface_fairing`, `facial_symmetry`, `morph_target`, `apply_morph`, `blend_morphs` | [facial editing](mesh-modifiers.md#facial-editing); start with the facial study above |
| Smooth rough or pointy geometry / suavizar pontas | `refine_surface`, `remove_spikes`, `bilateral_smooth`, `taubin_smooth`, `preserve_volume`, `normal_polish` | [refinement study](../examples/mesh_modifiers/surface_refinement_study.rhai), [refinement docs](mesh-modifiers.md#surface-refinement-engine) |
| Local surface repair, polish, masks | `spatial_mask`, `geodesic_mask`, `refine_masked`, `adaptive_polish`, `multiscale_polish`, `repair_patch`, `refinement_report` | [adaptive study](../examples/mesh_modifiers/adaptive_refinement_study.rhai), [multiscale study](../examples/mesh_modifiers/multiscale_refinement_study.rhai) |
| Level-zero base mesh, low-poly shape preservation, principal curvatures | `build_base_mesh`, `curvature_report`, `curvature_mask`, `curvature_relax` | [contracts](mesh-modifiers.md#level-zero-base-mesh-and-curvature) |
| Artistic finish, jaw planes, grooves, local resolution, hard color edges | `sculpt_flatten`, `sculpt_scrape`, `sculpt_clay`, `sculpt_pinch`, `sculpt_sharpen`, `sculpt_grooves`, `sculpt_layer`, `subdivide_detail`, `material_boundary_mask`, `paint_masked_hard` | [artistic study](../examples/mesh_modifiers/artistic_refinement_study.rhai), [contracts](mesh-modifiers.md#advanced-artistic-refinement) |
| Holes, invalid faces, overlap | `repair_audit`, `sanitize_mesh`, `repair_winding`, `self_intersections`, `fill_small_holes`, `excise_faces` | [repair study](../examples/mesh_modifiers/mesh_repair_study.rhai), [repair docs](mesh-modifiers.md#mesh-repair-engine) |
| Brick, stone, wood, metal, fabric, lava… on a part / materiais prontos | `const TEXTURES`; find ids with CLI `materials --query` or MCP `search_materials`; design a new one with MCP `create_material` | [cottage](../examples/materials/cottage.rhai), [native materials](materials.md) |
| Texture, UV atlas, bake normal map / AO / color, textured GLB / textura | CLI `uv`, `bake`; `uv_report`, `fn build_high()` | [baked shield](../examples/game_assets/baked_shield.rhai), [texture baking](texture-baking.md) |
| Bake light: sun, lamps, sky, bounces, lightmap / assar luz | `const LIGHT`, CLI `bake` | [lit room](../examples/game_assets/lit_room.rhai), [light](texture-baking.md#light) |
| Letters, signs, numbers / texto, letreiro, placa | `text` | [lit room](../examples/game_assets/lit_room.rhai) |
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
