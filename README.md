<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/brand/hero-dark.webp">
  <source media="(prefers-color-scheme: light)" srcset="docs/img/brand/hero-light.webp">
  <img src="docs/img/brand/hero-dark.webp" alt="GeoMeshy: 3D models as code for AI agents" width="100%">
</picture>

<a href="https://github.com/LucasLuchetta/GeoMeshy/stargazers"><img src="https://img.shields.io/github/stars/LucasLuchetta/GeoMeshy?logo=github&logoColor=white&label=stars&style=flat-square&labelColor=0d1016&color=ff6b35" alt="Stars"></a>
<a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-1.82%2B-ff6b35?logo=rust&logoColor=white&style=flat-square&labelColor=0d1016&color=ff6b35" alt="Rust 1.82 or newer"></a>
<a href="#use-it-with-your-ai-agent"><img src="https://img.shields.io/badge/MCP-server-ff6b35?style=flat-square&labelColor=0d1016&color=ff6b35" alt="MCP server"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-ff6b35?style=flat-square&labelColor=0d1016&color=ff6b35" alt="MIT license"></a>

[Quick start](#quick-start) · [Gallery](#gallery) · [Use with AI agents](#use-it-with-your-ai-agent) · [Docs](#documentation) · [Roadmap](ROADMAP.md)

<a href="https://buymeacoffee.com/lucasluchetta"><img src="docs/img/brand/buy-me-a-coffee.svg" alt="Buy me a coffee" height="40"></a>

</div>

## Why GeoMeshy

AI agents are good at writing code and bad at clicking through a 3D editor. GeoMeshy lets them do
what they are good at: describe a model in a short script, look at the render, fix what is wrong
and export a file your game can load. It all runs on your own CPU, with no API key.

- **Readable.** A model is a text file with named parts, so you can review it, diff it and edit it.
- **Repeatable.** The same script and seed give the same mesh every time.
- **Self-checking.** Builds come with multi-view renders, dimensions and topology reports.
- **Portable.** Every build writes GLB, OBJ, STL and an HTML orbit viewer.

## Gallery

One `.rhai` script per model, built and rendered on the CPU by GeoMeshy. Click a name to read the code.

### Characters from a reference

| | |
| :---: | :---: |
| <img src="docs/img/ember-mage.webp" alt="The ember mage walking, posing and lighting a flame" width="300"> | <img src="docs/img/sweater.jpg" alt="A character sheet, and the model made from it in the same three views" width="480"> |
| **[Ember mage](examples/ember_mage/ember_mage.rhai)** · 437,340 triangles · [scene and film](examples/ember_mage/cinder_ring.rhai) | **[Sweater and jeans](examples/sweater/sweater.rhai)** · 313,000 triangles · reference above, model below |

The agent measures the picture, shapes a [CC0 human base](docs/human.md), sews the clothes from flat pieces, then
compares its render with the reference at the same scale and corrects. The
[guide](docs/character-from-reference.md) teaches the reasoning, with the mistakes we made. It is not one-shot:
expect a few rounds, mostly on the face.

### Props, creatures and places

| | |
| :---: | :---: |
| ![Forge crab turning](docs/img/crab.gif) | ![Harbor village turning](docs/img/island.gif) |
| **[Forge crab](examples/crab/iter_05_forge_crab.rhai)** · 28,542 triangles | **[Harbor village](examples/island/iter_02_harbor_village.rhai)** · 59,220 triangles |

![Four seasons turning](docs/img/seasons.gif)

**[Four seasons](examples/diorama/iter_02_seasons.rhai)** · 96,754 triangles

### A whole scene in one file

![Castle at dusk](docs/img/castle.jpg)

[Castle at dusk](examples/castle/castle.rhai): 3,600 parts, painted ground, grass, torches and dusk
light, with the camera recovered from a screenshot. Rendered by `geomeshy beauty`, which uses a
local Chrome or Edge. See [scenes](docs/scene.md).

<details>
<summary><b>More stills</b></summary>

| Harbor village | Four seasons |
| :---: | :---: |
| ![Harbor village](docs/img/island.jpg) | ![Spring, autumn, winter and desert blocks](docs/img/seasons.jpg) |

| [Ash Knight](examples/dark_fantasy/iter_02_ash_knight.rhai) | [Ember Scout](examples/ember_scout/iter_02_ember_scout.rhai) | [Paladin](examples/paladin/iter_02_paladin.rhai) |
| :---: | :---: | :---: |
| ![Ash Knight](docs/img/ash-knight.jpg) | ![Ember Scout](docs/img/ember-scout.jpg) | ![Paladin](docs/img/paladin.jpg) |

The [crab iterations](examples/crab/) show how a model grows from blockout to detail.

</details>

## Features

**Modeling**

- Characters with faces, hands, hair, armor and cloth, plus props, buildings, terrain and full scenes.
- Signed distance fields, volumetric CSG, surface smoothing and mesh repair.
- `vary` builds many versions of a model at once and compares them on one sheet.

**Game assets**

- Named parts, PBR materials and pivots kept in the GLB.
- [Automatic UVs and baking](docs/texture-baking.md): color, occlusion and normal maps, with optional
  hidden-face removal.
- Skeletons, vertex weights and animation clips with `skin`.

**Rendering without a GPU**

- `photo` for soft-shadow stills and `turntable` for looping GIFs.
- [Toon Advanced](docs/toon-advanced.md) for cel shading with selective ink lines:

![Paladin, Ember Scout and forge crab with the advanced toon style](docs/img/toon-advanced.jpg)

## Quick start

You need [stable Rust](https://rustup.rs).

```bash
cargo install --locked --git https://github.com/LucasLuchetta/GeoMeshy geomeshy-cli --bin geomeshy
```

Get the examples and build your first model:

```bash
git clone https://github.com/LucasLuchetta/GeoMeshy
cd GeoMeshy
geomeshy build examples/game_assets/supply_airship.rhai --out out
```

Open the HTML file in `out/` to orbit the model, or drop the GLB into your engine. Then try a still
and a turntable:

```bash
geomeshy photo examples/crab/iter_05_forge_crab.rhai -o crab.png --yaw -26 --pitch -20
geomeshy turntable examples/crab/iter_05_forge_crab.rhai -o crab.gif --pitch -20
```

## Use it with your AI agent

GeoMeshy ships a local [MCP](https://modelcontextprotocol.io) server. The agent can search the
modeling tools, read the exact API, preview a model as an image and build it. For Claude Code:

```bash
claude mcp add geomeshy -- geomeshy mcp --workspace "$PWD" --allow-build
```

For other MCP clients:

```json
{
  "mcpServers": {
    "geomeshy": {
      "command": "geomeshy",
      "args": ["mcp", "--workspace", "/absolute/path/to/project", "--allow-build"]
    }
  }
}
```

> [!IMPORTANT]
> `--allow-build` lets the agent write files. Scripts run with your own permissions and there is no
> sandbox, so use it only in workspaces you trust. Leave the flag out for read-only access.

**Agents working in this repository:** read [AGENTS.md](AGENTS.md) and the
[task-to-tool index](docs/tool-discovery.md) before creating geometry. `geomeshy tools --query "face"`
searches the native operators, and [SKILL.md](SKILL.md) has the review checklist.

### Watch and adjust in the Studio

[GeoMeshy Studio](docs/studio.md) is a local viewer that follows the agent and keeps every version. It needs no API key.

![The ember mage in the Studio, with sliders for the body and pickers for the colors](docs/img/studio-character.webp)

Put the reference over the model at the same scale, move the measures of the body and pick colors. The Studio
changes only that number in the script and leaves the rest as the agent wrote it.

![The reference over the model, with height lines](docs/img/studio-reference.webp)

## Compared with Blender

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

## Start from an example

| request | example |
| --- | --- |
| game asset with named materials | [`examples/game_assets/`](examples/game_assets/) |
| terrain and islands | [`examples/island/`](examples/island/) |
| full scene from a picture, with ground and lights | [`examples/castle/castle.rhai`](examples/castle/castle.rhai) |
| four biome diorama | [`examples/diorama/`](examples/diorama/) |
| dark fantasy isometric RPG | [`examples/dark_fantasy/`](examples/dark_fantasy/) |
| small complete character, one part for each technique | [`examples/from_reference/`](examples/from_reference/) |
| person in everyday clothes, from a three-view drawing | [`examples/sweater/`](examples/sweater/) |
| anime character with sewn clothes, acting and a trailer | [`examples/ember_mage/`](examples/ember_mage/) |
| stylized explorer and armored knight | [`examples/ember_scout/`](examples/ember_scout/), [`examples/paladin/`](examples/paladin/) |
| building | [`examples/pagoda/pagoda.rhai`](examples/pagoda/pagoda.rhai) |
| organic guardian | [`examples/guardian/guardiao.rhai`](examples/guardian/guardiao.rhai) |
| mechanical creature, iterative workflow | [`examples/crab/`](examples/crab/) |

Render, look at the image and the JSON report, then improve the silhouette, materials and details.
A passing check does not prove visual quality; the [modeling method](METHOD.md) describes the loop.

## Documentation

| I want to | Read |
| --- | --- |
| Make a character from a reference picture | [Character from a reference](docs/character-from-reference.md) |
| Make a game prop, ship or building | [Game assets](docs/game-assets.md) |
| Add textures and UVs | [Texture baking](docs/texture-baking.md) |
| Render a full lit scene | [Scenes](docs/scene.md) |
| Sculpt faces, smooth or repair a mesh | [Mesh modifiers](docs/mesh-modifiers.md) |
| Make retro isometric RPG art | [Dark fantasy workflow](docs/dark-fantasy-rpg.md) |
| Find the right tool for a task | [Tool discovery](docs/tool-discovery.md) |
| Write simple assemblies in `.geo` | [Language reference](docs/geo-language.md) |
| Give parts brick, wood, metal and 1,000+ other PBR materials | [Native materials](docs/materials.md) |
| Watch agents work and browse versions | [GeoMeshy Studio](docs/studio.md) |
| Put the reference over a character and adjust its body and colors by hand | [Studio: adjust a character](docs/studio.md#adjust-a-character) |
| Run guarded, reviewable revisions | [Agent pipeline](docs/agent-pipeline.md) |
| Rebuild a character from an image (experimental) | [Neural lab](experiments/neural-lab/README.md) |

<details>
<summary><b>All CLI commands</b></summary>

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
geomeshy photo <model> -o <file.png> [--yaw D] [--pitch D] [--size WxH] [--samples N]
geomeshy turntable <model> -o <file.gif> [--frames N] [--seconds S]
geomeshy vary <model> -o <sheet.png> --set NAME=A,B,C|LOW..HIGH [--count N]
geomeshy uv <model> -o <layout.png> [--size N]
geomeshy bake <model> [--out DIR] [--size N] [--maps color,ao,normal] [--remove-hidden]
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
[`examples/crab/iter_03_claws.rhai`](examples/crab/iter_03_claws.rhai).

</details>

## Contributing

Bug reports, models and engine changes are welcome. The Rust core is split into small crates under
[`crates/`](crates/); the [repository map](docs/agent-tools.md#repository-map) says what each one does.
Run the tests before opening a pull request:

```bash
cargo test --locked --workspace
```

Speed and mesh-count history is in the [migration benchmark](benchmarks/migration.md).

## Support the project

GeoMeshy is free and open source. A star helps other people find it, and showing what you built in
an [issue](https://github.com/LucasLuchetta/GeoMeshy/issues) helps decide what comes next.

If it saved you time, you can also [buy me a coffee](https://buymeacoffee.com/lucasluchetta).

## License

[MIT](LICENSE). The embedded human base is [MakeHuman data under CC0](crates/geomeshy-human/data/README.md).
