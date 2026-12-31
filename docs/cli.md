# Command line

`geomeshy --help` prints the full syntax of the installed version. [CLI and MCP](agent-tools.md#cli-and-mcp)
explains when an agent should use each command.

Install it with [stable Rust](https://rustup.rs):

```bash
cargo install --locked --git https://github.com/LucasLuchetta/GeoMeshy geomeshy-cli --bin geomeshy
```

From a clone of the repository, build a model, then render a still and a turntable:

```bash
geomeshy build examples/game_assets/supply_airship.rhai --out out
geomeshy photo examples/crab/iter_05_forge_crab.rhai -o crab.png --yaw -26 --pitch -20
geomeshy turntable examples/crab/iter_05_forge_crab.rhai -o crab.gif --pitch -20
```

Open the HTML file in `out/` to orbit the model, or drop the GLB into your engine.

## All commands

```text
geomeshy build <model.geo|model.rhai>... [--out DIR]
geomeshy render <model.geo|model.rhai> -o <file.png> [--view NAME|YAW,PITCH] [--focus PART]
geomeshy showcase <actor.geo|rhai> <scene.geo|rhai> -o <file.png>
geomeshy beauty <model.geo|model.rhai|model.glb> -o <file.png>
geomeshy eval <expression> -o <file.glb|obj|stl>
geomeshy run <dir> init|candidate|accept|reject|finish|studio ...
geomeshy compare <before.json> <after.json> [--allow-change PART]
geomeshy likeness <model.rhai> -o <DIR> [--view NAME]
geomeshy guide [NAME]
geomeshy critic <reference.png> <candidate.png> [--view NAME]
geomeshy look <model> -o <file.png> [--views A,B] [--focus PART] [--angle YAW,PITCH]
geomeshy photo <model> -o <file.png> [--yaw D] [--pitch D] [--size WxH] [--samples N] [--light day|studio] [--lens K]
               [--pass beauty|clay|both] [--hdri FILE.hdr] [--hdri-turn D] [--hdri-power K] [--hdri-shown]
geomeshy turntable <model> -o <file.gif> [--frames N] [--seconds S]
geomeshy film <model.rhai> -o <file.mp4|DIR> [--size WxH] [--from S] [--to S] [--at S,S,...] [--shutter 0..360] [--moments N]
geomeshy vary <model> -o <sheet.png> --set NAME=A,B,C|LOW..HIGH [--count N]
geomeshy uv <model> -o <layout.png> [--size N]
geomeshy bake <model> [--out DIR] [--size N] [--maps color,ao,normal,orm,light] [--remove-hidden]
geomeshy api [TEXT]
geomeshy tools [--query TEXT]
geomeshy mcp --workspace <dir> [--allow-build]
geomeshy check <file.glb>
geomeshy prove <proof.json> <command> <model> -o <file|DIR> [its options]
geomeshy verify <proof.json>
geomeshy materials [--query TEXT] [--category NAME] [--finish NAME] [--out SHEET.png]
geomeshy studio [dir] [--port N] [--no-open]
geomeshy project init|status [dir]
```

## Shape apart from color

`photo --pass both` also saves `<file>_clay.png`: the same camera rays on one gray material. If something looks wrong and
the clay is right, the material is to blame; if the clay is wrong too, fix the shape. `turntable` and `vary` take `--pass clay`.

## Light from a photographed place

`photo --hdri sky.hdr` lights the model with a Radiance `.hdr` picture of a whole surrounding, twice as wide as high. The sun in it
casts shadows. The brightness is evened out, so a dark and a bright file light the floor alike; change it with `--hdri-power`.
`--hdri-turn 90` turns the light, and in a turntable it stays still while the model spins. `--hdri-shown` puts the picture
behind the model, without floor or shadow. OpenEXR is not read, and no picture is included.

## Prove a result

```bash
geomeshy prove out/airship.json photo examples/game_assets/supply_airship.rhai -o out/airship.png
geomeshy verify out/airship.json
```

`prove` runs the command and records its options, the SHA-256 of the script, its imports and every file it wrote. `verify` runs it
again in a folder of its own and compares every byte; it exits with 1 if a source changed or a file differs.

- Run both from the same folder, one that holds the model. Paths in the proof are relative to it.
- `verify` runs the script of the proof with your permissions, so read it first if it comes from someone else.
- Build times in JSON reports are left out of the comparison. `beauty` and MP4 depend on other programs and have no proof.
- A proof is not signed: it shows that a result can be repeated, not who made it. On another kind of processor or system the
  last bits may differ, and `notes` says so.
- Imports are found by their name in quotes. A name put together by the script is not listed, but a change in it still shows as a different result.

Use `.geo` for compact static assemblies and `.rhai` for formulas, repetition, imports or procedural
generation. Both build through the same pipeline.

Imported Rhai modules have one known naming restriction: a local function with
the same name and arity as an imported function can interfere with closures in
that module. Give local helpers distinct names; see the example workaround in
[`examples/crab/iter_03_claws.rhai`](../examples/crab/iter_03_claws.rhai).
