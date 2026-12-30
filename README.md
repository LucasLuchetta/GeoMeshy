<div align="center">

<a href="examples/ember_mage/cinder_ring.rhai"><img src="docs/img/brand/hero.webp" alt="GeoMeshy. Your AI agent can make this: 3D models written as code, ready for your game." width="100%"></a>

<a href="https://github.com/LucasLuchetta/GeoMeshy/releases/latest"><img src="docs/img/brand/btn-studio.svg" alt="Download the Studio" height="44"></a> &nbsp;&nbsp;
<a href="#start-in-five-minutes"><img src="docs/img/brand/btn-start.svg" alt="Quick start" height="44"></a> &nbsp;&nbsp;
<a href="https://buymeacoffee.com/lucasluchetta"><img src="docs/img/brand/btn-coffee.svg" alt="Buy me a coffee" height="44"></a>

</div>

GeoMeshy lets an AI agent build 3D the way it works best: by writing a short script, looking at the
render and fixing what is wrong. You get a GLB your game can load, and a text file you can read, diff and edit.

## From a drawing to a game character

| | |
| :---: | :---: |
| <img src="docs/img/ember-mage.webp" alt="The ember mage walking, posing and lighting a flame" width="300"> | <img src="docs/img/sweater.jpg" alt="A character sheet, and the model made from it in the same three views" width="480"> |
| **[Ember mage](examples/ember_mage/ember_mage.rhai)**, with her own [scene and film](examples/ember_mage/cinder_ring.rhai) | **[Sweater and jeans](examples/sweater/sweater.rhai)**: drawing above, model below |

It is not one-shot. The agent compares its render with the drawing at the same scale and corrects, so
expect a few rounds, mostly on the face. The [guide](docs/character-from-reference.md) shows how.

## And everything around the character

[![Four seasons turning](docs/img/seasons-wide.webp)](examples/diorama/iter_02_seasons.rhai)

**[Four seasons](examples/diorama/iter_02_seasons.rhai)**: spring, autumn, winter and desert in one script

| [Forge crab](examples/crab/iter_05_forge_crab.rhai) | [Harbor village](examples/island/iter_02_harbor_village.rhai) |
| :---: | :---: |
| ![Forge crab turning](docs/img/crab.gif) | ![Harbor village turning](docs/img/island.gif) |

Click a model to read the script that made it. [See all examples](examples/).

## Start in five minutes

**With the Studio, nothing to compile.** [Download it](https://github.com/LucasLuchetta/GeoMeshy/releases/latest)
for Windows or Linux, create the demo project and choose **Connect agent**. You watch the agent work, compare
versions and adjust the model yourself.

![The ember mage in the Studio, with sliders for the body and pickers for the colors](docs/img/studio-character.webp)

**With your agent in the terminal.** You need [stable Rust](https://rustup.rs). For Claude Code:

```bash
cargo install --locked --git https://github.com/LucasLuchetta/GeoMeshy geomeshy-cli --bin geomeshy
claude mcp add geomeshy -- geomeshy mcp --workspace "$PWD" --allow-build
```

Then ask: *"Build a supply airship for my game with GeoMeshy."* Codex, Antigravity and
other MCP clients are in the [Studio guide](docs/studio.md#follow-your-agent).

> [!IMPORTANT]
> `--allow-build` lets the agent write files. Scripts run with your own permissions and there is no
> sandbox, so use it only in workspaces you trust.

## Six times faster than Blender at this one job

![The same airship built and rendered by Blender 5.2 and by GeoMeshy](docs/img/blender-vs-geomeshy.png)

The same airship, from script to GLB: 1.1 s against 6.8 s, on a laptop CPU. Blender does far more than
GeoMeshy; most of its time here is startup and export.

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

## What you get

- **Files your engine loads.** GLB, OBJ and STL, with named parts, PBR materials and pivots.
- **Characters that move.** Skeletons, weights, animation clips and 51 facial expressions.
- **Textures.** Automatic UVs, baked maps and more than 1,000 ready materials.
- **The same result every time.** One script and one seed give one mesh.
- **Checks.** Each build reports its dimensions and topology, with renders from several views.

## Documentation

| I want to | Read |
| --- | --- |
| Make a character from a picture | [Character from a reference](docs/character-from-reference.md) |
| Make a prop, ship or building | [Game assets](docs/game-assets.md) |
| Build a full lit scene | [Scenes](docs/scene.md) |
| Add textures and materials | [Baking](docs/texture-baking.md) · [Materials](docs/materials.md) |
| Use the Studio | [GeoMeshy Studio](docs/studio.md) |
| See every command | [Command line](docs/cli.md) |

**Agents working in this repository:** read [AGENTS.md](AGENTS.md) and the
[task-to-tool index](docs/tool-discovery.md) before creating geometry.

## Contributing

Bug reports, models and engine changes are welcome. Run `cargo test --locked --workspace` before opening a
pull request. The [repository map](docs/agent-tools.md#repository-map) says what each crate does.

---

<div align="center">

<a href="https://buymeacoffee.com/lucasluchetta"><img src="docs/img/brand/coffee.webp" alt="Was GeoMeshy useful to you? If you would like to help me with a coffee, I would be grateful." width="100%"></a>

[MIT](LICENSE). The embedded human base is [MakeHuman data under CC0](crates/geomeshy-human/data/README.md).

</div>
