# GeoMeshy

**3D models as code for AI agents.** GeoMeshy combines a Rust geometry engine,
a compact declarative language for static assemblies, Rhai for computed models,
fixed-view CPU renders, geometry checks and GLB/OBJ/STL exports. It needs no GPU,
Blender or image-generation service.

For image-based characters, see the experimental [local CPU reconstruction workflow](experiments/neural-lab/README.md).

## Discover native modeling tools

**For AI agents:** read [AGENTS.md](AGENTS.md) and the [task-to-tool index](docs/tool-discovery.md) before creating geometry. Facial anatomy, surface polish, mesh repair, volumetric CSG, hair, cloth and skeletal animation already have native operators and example scripts.

```sh
cargo run --locked -p geomeshy-cli --bin geomeshy -- tools --query "face"
```

Use MCP `discover_tools` for the same read-only index, or read the linked table without compiling anything.

## Gallery

### Island and village

![Island](docs/img/island.png)

The seeded layout places paths, buildings, vegetation, ponds and water before
the terrain and dressing are built.

### One generator, four biomes

![Dioramas](docs/img/dioramas.png)

A terrain block with soil strata and a river that becomes a waterfall where the
plateau ends. Props are chosen by biome, with spring, autumn, winter and desert
entry points in the Rhai example.

### Ember Scout — procedural character experiment

![Ember Scout in a stylized desert camp at sunset](docs/img/ember-scout.webp)

An experiment in creating a stylized low-poly RPG character through a regular
ChatGPT conversation. The assistant authored Rhai code, and GeoMeshy built the
actual 3D geometry locally, without Blender, neural 3D generation or Codex.

The local character build reported **11,144 triangles, 56 parts, zero open
edges**, and passing configured checks. Hair, facial features, clothing,
boots and accessories are constructed procedurally.

The gallery preview is a still from the separate Three.js cinematic experiment
with desert scenery, toon shading, a campfire and particle effects. The command
below reproduces the character geometry and standard GeoMeshy exports, not the
cinematic presentation.

```bash
cargo run --locked -p geomeshy-cli --bin geomeshy -- build examples/ember_scout/ember_scout.rhai --out out/ember_scout
```

[Character source](examples/ember_scout/ember_scout.rhai)

### Paladin of the Order

![Paladin](docs/img/paladin.png)

The hero is built from separate armor, cloth and weapon parts. Equipment can
also be built as a separate attachable set.

### Mechanical crab

![Mechanical crab](docs/img/crab.png)

Four saved iterations show the blockout, shell, claws and glowing details.
The glow, attachment hierarchy and fixed camera are all part of the asset.

### Retro isometric RPG assets

Build modular 3D ruins and a rigidly articulated knight, then create a single five-view pixel-art showcase.

![Ash Knight — front, side, back, three-quarter and game view](docs/img/retro-isometric-showcase.webp)

*Visual target from the external prototype; regenerate the corresponding native showcase with the command below.*

```bash
cargo run --locked -p geomeshy-cli --bin geomeshy -- showcase examples/dark_fantasy/ash_knight.rhai examples/dark_fantasy/showcase.rhai -o out/retro-isometric-showcase.png
```

See [the RPG workflow](docs/dark-fantasy-rpg.md) for capabilities, export limitations and validation steps.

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
cargo run --locked -p geomeshy-cli --bin geomeshy -- build examples/island/island.rhai
```

The CLI writes a PNG preview, JSON checks, GLB, OBJ, STL and HTML viewer under the model's parent directory/out by default; use --out DIR to choose a different location.

Start from an example close to the requested asset:

| request | example |
| --- | --- |
| terrain and islands | [`examples/island/island.rhai`](examples/island/island.rhai) |
| four biome diorama | [`examples/diorama/`](examples/diorama/) |
| dark fantasy isometric RPG | [`examples/dark_fantasy/`](examples/dark_fantasy/) |
| stylized low-poly scout | [`examples/ember_scout/ember_scout.rhai`](examples/ember_scout/ember_scout.rhai) |
| stylized hero and swappable gear | [`examples/paladin/`](examples/paladin/) |
| building | [`examples/pagoda/pagoda.rhai`](examples/pagoda/pagoda.rhai) |
| organic guardian | [`examples/guardian/guardiao.rhai`](examples/guardian/guardiao.rhai) |
| mechanical creature, iterative workflow | [`examples/crab/`](examples/crab/) |

For each model, render, inspect the image and JSON report, then improve the
silhouette, materials and details. A passing size check does not prove visual
quality. The [modeling method](METHOD.md) and [agent checklist](SKILL.md)
describe the review loop.

## CLI

```text
geomeshy build <model.geo|model.rhai>... [--out DIR]
geomeshy render <model.geo|model.rhai> -o <file.png> [--view NAME|YAW,PITCH]
geomeshy showcase <actor.geo|rhai> <scene.geo|rhai> -o <file.png>
geomeshy beauty <model.geo|model.rhai> -o <file.png>
geomeshy eval <expression> -o <file.glb|obj|stl>
geomeshy run <dir> init|candidate|accept|reject|finish|studio ...
geomeshy compare <before.json> <after.json> [--allow-change PART]
geomeshy critic <reference.png> <candidate.png> [--view NAME]
geomeshy look <model> -o <file.png> [--views A,B] [--focus PART] [--angle YAW,PITCH]
geomeshy photo <model> -o <file.png> [--yaw D] [--pitch D] [--size WxH] [--samples N]
geomeshy turntable <model> -o <file.gif> [--frames N] [--seconds S]
geomeshy api [TEXT]
geomeshy tools [--query TEXT]
geomeshy mcp --workspace <dir> [--allow-build]
```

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
