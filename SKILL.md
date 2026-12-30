---
name: geomeshy
description: Build 3D models with GeoMeshy's Rust engine, using compact .geo declarations or Rhai scripts, always procedurally. Use for characters, creatures, props, buildings, terrain, maps and dioramas when the user has not required a different tool.
---

# GeoMeshy modeling checklist

Write static assemblies in the compact `.geo` language and computed models in
`.rhai`; build through the Rust CLI, inspect the fixed-view render and report,
then fix everything the image shows in the next pass. Read `METHOD.md` once for the
reasoning behind the loop.

## Choose a workflow first

For a character or a reference picture read [character from a reference](docs/character-from-reference.md) first and work in its cycle.

Read [AGENTS.md](AGENTS.md) and [task-to-tool routing](docs/tool-discovery.md) before writing geometry. Search `geomeshy tools --query "your task"` or MCP `discover_tools` for existing native engines; read the relevant example and exact API registration. Do not recreate a face from primitive parts when the native facial engine fits, or invent a smoothing algorithm when native refinement covers the task. Start human and stylized characters from the built-in `human` base ([guide](docs/human.md)) and dress them with [sewn patterns](docs/sewing.md); import no other base mesh.

## Game assets with named materials

For props, ships, buildings and rocks that go to an engine, use the
[asset kit](docs/game-assets.md): `object`, `box` with bevel, `lathe`, `tube`,
`plate`, `grid`, `blob`, `finish`. Write the whole model, then `geomeshy look`
(or MCP `preview_model`, which returns the image) and `--focus` for close-ups.

## Mesh, normal map or color?

Before modeling a detail, decide where it belongs:

1. **Mesh** when it changes the silhouette, casts a shadow you notice, moves or is touched.
2. **Normal map** when it only changes how light falls: grooves, seams, rivets, small
   bevels, engraving, grain. Model it in `fn build_high()` and run `geomeshy bake`.
3. **Color** when it is flat: paint, stains, wood tone, emblems.

Judge at the game camera: a bump under about two pixels there is not mesh. If the target
takes no textures, use mesh or vertex color only. Finish with:

```bash
geomeshy bake model.rhai --out out --remove-hidden
geomeshy beauty out/model_baked.glb -o out/beauty.png
```

Then read `<name>_bake.json` (`uv.ok`, `texels_without_detail`, `warnings`) and look at the
textured model. Rules, options and limits: [texture baking](docs/texture-baking.md); example:
[baked shield](examples/game_assets/baked_shield.rhai).

## Compact declarative models

Use `.geo` for named boxes, rounded boxes, spheres, cylinders, cones, capsules
and tori with placement, rotation, color and finish modifiers:

```text
model "Robot arm"
style toon
expect height 0.8..1.2
box base 0.6 0.2 0.5 #b8b8b8 0 0.1 0
box arm 0.2 0.6 0.2 #4d80cc 0 0.5 0
```

Each part line is `<shape> <name> <dimensions> <#RRGGBB> <x> <y> <z>`;
append three Euler angles in degrees for local rotation and any `metal`,
`smooth` or `glow` modifiers. Capsule and torus primitives make rounded
mechanical links and finished joints without SDF meshing. Use `mirror source
new_name x` for symmetric components.
Use `.rhai` when loops, formulas, imported modules or procedural generators
make a model shorter and clearer.

## Setup

```bash
cargo build --locked -p geomeshy-cli --bin geomeshy
cargo run --locked -p geomeshy-cli --bin geomeshy -- build examples/from_reference/lesson.rhai
```

The CLI writes PNG, JSON checks, GLB, OBJ, STL and an HTML viewer under the model's parent directory/out unless --out is supplied. Add --offline to Cargo only after dependencies are cached.

## Model shape

```rhai
const TITLE = "Lantern · 02";
const EXPECT = #{ height: [0.4, 0.6] }; // meters
const STYLE = "studio";
const VIEWS = ["front", "side", "three_quarter"];

fn build() {
    join([
        cylinder(0.12, 0.32, 24, hx(0x64503a)).named("base"),
        sphere(1, 24, 16, hx(0xf1c85a)).scale(0.12, 0.12, 0.12)
            .move(0, 0.32, 0).glowing().named("light")
    ])
}
```

Use one file per iteration (`iter_NN_<change>.rhai` for Rhai). Import the preceding
iteration and change only the parts called out by the critique. Keep units in
meters, Y up and the model's front facing +Z. Give independently editable
parts unique `.named("...")` names.

## Review loop

1. Read the previous PNG and JSON report.
2. Write the worst visible or measured issue in the next file's opening comment.
3. Build the candidate into its own directory.
4. Compare the fixed views at the same scale and check the JSON results.
5. Keep iterating until remaining changes are cosmetic.

```bash
cargo run --locked -p geomeshy-cli --bin geomeshy -- build examples/crab/iter_03_claws.rhai --out out/candidate
cargo run --locked -p geomeshy-cli --bin geomeshy -- compare out/baseline/model.json out/candidate/model.json --allow-change claw
```

A passing geometry check does not establish visual quality. Inspect proportions,
silhouette, material separation, attachments and the intended game camera.

## Pick geometry by form

| need | API |
| --- | --- |
| hard surface | `box`, `roundbox`, `cylinder`, `cone`, `lathe`, `tube` |
| human body, hands, pose, fitted clothes | `human`, `garment` ([guide](docs/human.md)) |
| human anatomy and hands | `skeleton_graph`, `skin_wrap`, `skin_field` |
| face and facial features | `facial_surface`, `facial_landmarks`, `eyelid_surface`, `nasal_surface` |
| smooth rough or pointed mesh | `refine_surface`, `remove_spikes`, `normal_polish`, `preserve_volume` |
| mesh repair | `repair_audit`, `sanitize_mesh`, `fill_small_holes` |
| hair and clothing | `hair_bundle`, `strand_guides`, `cloth_state`, `cloth_simulate` |
| organic volumes | `sdf::ellipsoid`, `sdf::capsule`, `sdf::smooth`, `sdf::mesh` |
| repeatable scenery | `scenery::tree`, `scenery::pine`, `scenery::rocks`, `scenery::island` |
| small relief without triangles | `fn build_high()` + `geomeshy bake` ([guide](docs/texture-baking.md)) |
| texture atlas quality | `geomeshy uv`, `uv_report` |
| buried faces of assembled parts | `remove_hidden`, `hidden_faces` |
| surface markings | `paint_where`, projected mesh patches |
| presentation | `render` for sheets, `beauty` for a PBR shot |

Native mesh modifiers include `twist`, `taper`, `bend`, `mirror_at`, `align`,
`place_on`, patterns, `select_facing`, `subdivide`, `extrude_facing` and
`solidify`. See [mesh modifiers](docs/mesh-modifiers.md) for contracts and examples.

Use meshes and SDFs for structural forms. Keep trims, emblems and small color
areas on the surface when they do not change the silhouette.

## Full scenes without Blender

To recreate a scene from a picture, declare `const SCENE` in the `.rhai` file and
render it with `geomeshy beauty scene.rhai -o out/scene.png --device gpu`. It covers
the camera, a painted ground, plants, materials, lights and grading. Recover the
camera with `camera_fit` and place props with `on_ground` instead of guessing.
Start from [`examples/castle/castle.rhai`](examples/castle/castle.rhai); the fields
are in [`docs/scene.md`](docs/scene.md). `build` and `render` ignore `SCENE`.

## Known Rhai module caveat

Do not define a top-level function with the same name and argument count as a
function from an imported module: Rhai can then break closures inside that
module. Use distinct helper names, as in `iter_03_claws.rhai`. This is
documented here; the current loader does not detect the collision.

## Structured runs and MCP

For guarded revisions, use the `geomeshy run` commands and inspect the generated
Studio before accepting a candidate. See
[`docs/agent-pipeline.md`](docs/agent-pipeline.md). The MCP server is local and
can be launched with `geomeshy mcp --workspace <dir>`.

## Rules

- Build or reuse actual geometry through GeoMeshy. External concept images may guide visual design; do not substitute an image or an unrelated generated mesh for a GeoMeshy build. Use licensed reference geometry and verify its availability.
- Never rewrite a prior iteration to conceal its history.
- A failing check must be fixed or its range corrected with an explanation.
- Treat model scripts as executable code and only run trusted files.
