# GeoMeshy

**3D models as code for AI agents.** Write a short script, get a finished GLB in seconds.
No Blender, GPU or image-generation service.

![The same airship built and rendered by Blender 5.2 and by GeoMeshy](docs/img/blender-vs-geomeshy.png)

One airship, written twice: as a Blender Python script and as a GeoMeshy script, with the
same shapes, materials, camera and sun.

| | Blender 5.2 | GeoMeshy |
| --- | --- | --- |
| script to GLB | 6.8 s | **1.1 s** |
| path-traced still, 960×720, 48 samples, CPU | 51.8 s | **17.4 s** |
| triangles in the hull | 18,536 | 18,536 |

<details>
<summary>How it was measured</summary>

Ryzen 5 5500U laptop, CPU only, median of three runs for each model and five for the GeoMeshy
still, one run for the Cycles still. Times are for the whole command. Most of Blender's model time
is startup and export: the modeling script alone took 1.3 s, against 0.3 s for a complete GeoMeshy
build. Cycles was timed as a full command too and follows more light bounces than `geomeshy
photo`, which uses two, so read the images as equivalent for previews and not as the same
renderer. Blender does far more than GeoMeshy; this compares one job, turning a script into a game
asset. The airship comes from a private game, so its source is not in this repository. A public
one to try is [`supply_airship.rhai`](examples/game_assets/supply_airship.rhai).

</details>

## Gallery

Everything below is one `.rhai` script per model, built and rendered on the CPU by GeoMeshy.

| | |
| :---: | :---: |
| ![Forge crab turning](docs/img/crab.gif) | ![Harbor village turning](docs/img/island.gif) |
| **[Forge crab](examples/crab/iter_05_forge_crab.rhai)** · 28,542 triangles | **[Harbor village](examples/island/iter_02_harbor_village.rhai)** · 59,220 triangles |
| ![Ash Knight turning](docs/img/ash-knight.gif) | ![Paladin turning](docs/img/paladin.gif) |
| **[Ash Knight](examples/dark_fantasy/iter_02_ash_knight.rhai)** · 24,413 triangles | **[Paladin](examples/paladin/iter_02_paladin.rhai)** · 44,922 triangles |
| ![Ember Scout turning](docs/img/ember-scout.gif) | ![Four seasons turning](docs/img/seasons.gif) |
| **[Ember Scout](examples/ember_scout/iter_02_ember_scout.rhai)** · 36,724 triangles | **[Four seasons](examples/diorama/iter_02_seasons.rhai)** · 96,754 triangles |

Make the same images yourself:

```sh
geomeshy build examples/crab/iter_05_forge_crab.rhai
geomeshy photo examples/crab/iter_05_forge_crab.rhai -o crab.png --yaw -26 --pitch -20
geomeshy turntable examples/crab/iter_05_forge_crab.rhai -o crab.gif --pitch -20
```

### Harbor village

![Harbor village](docs/img/island.jpg)

Three cliff terraces, a lighthouse, nine houses, a stream with two waterfalls, piers and boats.

### Castle at dusk

![Castle at dusk](docs/img/castle.jpg)

A whole scene in one `.rhai` file: camera recovered from a screenshot, 3,600 parts,
painted ground, grass, torches and dusk light. Rendered by `geomeshy beauty`, without
Blender. See [docs/scene.md](docs/scene.md).

### Four seasons

![Spring, autumn, winter and desert blocks](docs/img/seasons.jpg)

Four blocks share one layout with a hill, a river, a bridge and soil strata. Each one is a
separate object, so a single block can be rendered or exported on its own.

### Forge crab

![Forge crab](docs/img/crab.jpg)

A mechanical crab with an oversized claw. The [earlier iterations](examples/crab/) are kept to
show how a model grows from blockout to detail.

### Characters

| Ash Knight | Ember Scout | Paladin |
| :---: | :---: | :---: |
| ![Ash Knight](docs/img/ash-knight.jpg) | ![Ember Scout](docs/img/ember-scout.jpg) | ![Paladin](docs/img/paladin.jpg) |

Faces, hands, hair, armor and cloth are all built from code. The original versions remain in
[`examples/`](examples/), including the [retro isometric RPG workflow](docs/dark-fantasy-rpg.md).

For image-based characters, see the experimental [local CPU reconstruction workflow](experiments/neural-lab/README.md).

## Discover native modeling tools

**For AI agents:** read [AGENTS.md](AGENTS.md) and the [task-to-tool index](docs/tool-discovery.md) before creating geometry. Facial anatomy, surface polish, mesh repair, volumetric CSG, hair, cloth and skeletal animation already have native operators and example scripts.

```sh
cargo run --locked -p geomeshy-cli --bin geomeshy -- tools --query "face"
```

Use MCP `discover_tools` for the same read-only index, or read the linked table without compiling anything.

## Why GeoMeshy

- **Reviewable:** each model is a readable `.geo` declaration or `.rhai` script with named parts.
- **Repeatable:** a fixed seed produces the same mesh and measurements.
- **Visual feedback:** front, side, back and three-quarter renders ship with
  dimensions and topology reports.
- **Portable:** the workspace builds with stable Rust and runs on CPU.
- **Interoperable:** every build writes GLB, OBJ, STL and an HTML orbit viewer.

## Agent navigation

Start with [AGENTS.md](AGENTS.md) and the [tool map](docs/agent-tools.md) to choose a workflow, discover exact tool names and locate examples. Every model, characters included, is generated procedurally from code.

## Quick start

Install Rust stable, then build a model from the repository root:

```bash
cargo run --locked -p geomeshy-cli --bin geomeshy -- build examples/game_assets/supply_airship.rhai
```

The CLI writes a PNG preview, JSON checks, GLB, OBJ, STL and HTML viewer under the model's parent directory/out by default; use --out DIR to choose a different location.

Start from an example close to the requested asset:

| request | example |
| --- | --- |
| game asset with named materials | [`examples/game_assets/`](examples/game_assets/) |
| terrain and islands | [`examples/island/`](examples/island/) |
| full scene from a picture, with ground and lights | [`examples/castle/castle.rhai`](examples/castle/castle.rhai) |
| four biome diorama | [`examples/diorama/`](examples/diorama/) |
| dark fantasy isometric RPG | [`examples/dark_fantasy/`](examples/dark_fantasy/) |
| stylized character with face and hair | [`examples/ember_scout/`](examples/ember_scout/) |
| stylized hero and swappable gear | [`examples/paladin/`](examples/paladin/) |
| building | [`examples/pagoda/pagoda.rhai`](examples/pagoda/pagoda.rhai) |
| organic guardian | [`examples/guardian/guardiao.rhai`](examples/guardian/guardiao.rhai) |
| mechanical creature, iterative workflow | [`examples/crab/`](examples/crab/) |

For each model, render, inspect the image and JSON report, then improve the
silhouette, materials and details. A passing size check does not prove visual
quality. The [modeling method](METHOD.md) and [agent checklist](SKILL.md)
describe the review loop.

## Advanced toon rendering

![Paladin, Ember Scout and forge crab with the advanced toon style](docs/img/toon-advanced.jpg)

Use the opt-in CPU style for illustrated characters: three cel bands, selective
silhouette/occlusion/crease ink and material-tinted internal strokes. Smooth
named parts receive interpolated normals before cel quantization. Geometry and
GLB materials are unchanged. The interactive viewer still uses its original
materials.

```sh
geomeshy render examples/paladin/iter_02_paladin.rhai -o paladin.png --style toon-advanced --size 800x1000 --view 25,-6
```

See [Toon Advanced](docs/toon-advanced.md) for controls and review steps.

## CLI

```text
geomeshy build <model.geo|model.rhai>... [--out DIR]
geomeshy render <model.geo|model.rhai> -o <file.png> [--view NAME|YAW,PITCH]
geomeshy showcase <actor.geo|rhai> <scene.geo|rhai> -o <file.png>
geomeshy beauty <model.geo|model.rhai|model.glb> -o <file.png>
geomeshy eval <expression> -o <file.glb|obj|stl>
geomeshy run <dir> init|candidate|accept|reject|finish|studio ...
geomeshy compare <before.json> <after.json> [--allow-change PART]
geomeshy critic <reference.png> <candidate.png> [--view NAME]
geomeshy look <model> -o <file.png> [--views A,B] [--focus PART] [--angle YAW,PITCH]
geomeshy photo <model> -o <file.png> [--yaw D] [--pitch D] [--size WxH] [--samples N]
geomeshy turntable <model> -o <file.gif> [--frames N] [--seconds S]
geomeshy vary <model> -o <sheet.png> --set NAME=A,B,C|LOW..HIGH [--count N]
geomeshy uv <model> -o <layout.png> [--size N]
geomeshy bake <model> [--out DIR] [--size N] [--maps color,ao,normal] [--remove-hidden]
geomeshy api [TEXT]
geomeshy tools [--query TEXT]
geomeshy mcp --workspace <dir> [--allow-build]
```

`bake` unwraps a model automatically and writes a textured GLB with color, occlusion and
normal maps: see [texture baking](docs/texture-baking.md).

Run locally with `cargo run --locked -p geomeshy-cli --bin geomeshy -- <command>`, or install
the CLI from this checkout with `cargo install --path crates/geomeshy-cli`.
`.geo` is GeoMeshy's compact declarative language for static assemblies.
Use `.rhai` when a model needs formulas, repetition, imports or procedural
generation; both file types build into the same geometry and validation
pipeline. The Rust core is split into mesh, SDF, procedural geometry, rendering,
validation, export and workflow crates under [`crates/`](crates/). See the
[`.geo` language reference](docs/geo-language.md) for syntax and current limits.

Imported Rhai modules have one known naming restriction: a local function with
the same name and arity as an imported function can interfere with closures in
that module. Give local helpers distinct names; see the example workaround in
[`examples/crab/iter_03_claws.rhai`](examples/crab/iter_03_claws.rhai).

## Benchmarks and migration

The migration and Forma comparisons are in
[`benchmarks/migration.md`](benchmarks/migration.md). The report records
end-to-end build baselines, mesh counts, tokenizer-backed source counts and a
matched robot task. Source-token counts do not include prompts, retries or API
usage; those require generation traces from the model that produced each file.

The Rust workspace test suite runs with:

```bash
cargo test --locked --workspace
```

## License

MIT
