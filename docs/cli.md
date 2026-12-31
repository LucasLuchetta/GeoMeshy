# Command line

`geomeshy --help` prints the full syntax of the installed version. [CLI and MCP](agent-tools.md#cli-and-mcp)
explains when an agent should use each command.

Install it with [stable Rust](https://rustup.rs):

```bash
cargo install --locked --git https://github.com/LucasLuchetta/GeoMeshy geomeshy-cli --bin geomeshy
```

Or let [`install.sh`](../install.sh) (Linux, macOS) or [`install.ps1`](../install.ps1) (Windows) download the ready
file of the latest release; they compile it when there is none. `GEOMESHY_BIN` chooses the folder.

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
geomeshy turntable <model> -o <file.gif> [--frames N] [--seconds S]
geomeshy film <model.rhai> -o <file.mp4|DIR> [--size WxH] [--from S] [--to S] [--at S,S,...]
geomeshy vary <model> -o <sheet.png> --set NAME=A,B,C|LOW..HIGH [--count N]
geomeshy uv <model> -o <layout.png> [--size N]
geomeshy bake <model> [--out DIR] [--size N] [--maps color,ao,normal,orm,light] [--remove-hidden]
geomeshy api [TEXT]
geomeshy tools [--query TEXT]
geomeshy mcp --workspace <dir> [--allow-build]
geomeshy check <file.glb>
geomeshy materials [--query TEXT] [--category NAME] [--finish NAME] [--out SHEET.png]
geomeshy studio [dir] [--port N] [--no-open]
geomeshy project init|status [dir]
```

Use `.geo` for compact static assemblies and `.rhai` for formulas, repetition, imports or procedural
generation. Both build through the same pipeline.

Imported Rhai modules have one known naming restriction: a local function with
the same name and arity as an imported function can interfere with closures in
that module. Give local helpers distinct names; see the example workaround in
[`examples/crab/iter_03_claws.rhai`](../examples/crab/iter_03_claws.rhai).
