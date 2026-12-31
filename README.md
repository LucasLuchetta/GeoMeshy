<div align="center">

<a href="#one-tool-for-the-whole-game"><img src="docs/img/brand/hero.webp" alt="GeoMeshy. Your AI agent can make all of this: a dragon, a war mech, a motorcycle, a ramen shop and a temple, written as code." width="100%"></a>

<a href="https://github.com/LucasLuchetta/GeoMeshy/releases/latest"><img src="docs/img/brand/btn-studio.svg" alt="Download the Studio" height="44"></a> &nbsp;&nbsp;
<a href="#start-in-five-minutes"><img src="docs/img/brand/btn-start.svg" alt="Quick start" height="44"></a> &nbsp;&nbsp;
<a href="https://buymeacoffee.com/lucasluchetta"><img src="docs/img/brand/btn-coffee.svg" alt="Buy me a coffee" height="44"></a>

</div>

GeoMeshy lets an AI agent build 3D the way it works best: by writing a script, looking at the render and
fixing what is wrong. Vehicles, creatures, buildings, props, places and characters all come out of the same
tool, as a GLB your game can load and a text file you can read, diff and edit.

## One tool for the whole game

Everything below is a script in this repository, modeled and rendered by GeoMeshy on a CPU. No downloaded
models, no image generator, no Blender.

| Machines | Vehicles |
| :---: | :---: |
| [![A walking war mech with a rotary cannon and a missile pod](docs/img/war-mech.webp)](examples/war_mech/war_mech.rhai) | [![A red motorcycle with hubless wheels](docs/img/motorcycle.webp)](examples/motorcycle/motorcycle.rhai) |
| **[War mech](examples/war_mech/war_mech.rhai)**: 20 moving parts, each with its pivot at the joint | **[Motorcycle](examples/motorcycle/motorcycle.rhai)**: paint, leather, rubber and real glass |
| **Creatures** | **Buildings** |
| [![A dragon on a rock](docs/img/dragon.webp)](examples/dragon/dragon.rhai) | [![A ramen shop at night with neon signs](docs/img/neon-ramen.webp)](examples/neon_ramen/neon_ramen.rhai) |
| **[Dragon](examples/dragon/dragon.rhai)**: sculpted from distance fields | **[Neon ramen shop](examples/neon_ramen/neon_ramen.rhai)**: neon, wet asphalt and rain puddles |
| **Places** | **Props** |
| [![A ruined temple on a floating rock with water](docs/img/sky-temple.webp)](examples/sky_temple/sky_temple.rhai) | [![An open treasure chest full of coins](docs/img/treasure-chest.webp)](examples/game_assets/treasure_chest.rhai) |
| **[Temple ruin](examples/sky_temple/sky_temple.rhai)**: rock, plants and clear water | **[Treasure chest](examples/game_assets/treasure_chest.rhai)**: struck coins and cut gems |

Click a model to read the script that made it. [See all examples](examples/).

## Characters too, from a drawing

| | |
| :---: | :---: |
| <img src="docs/img/ember-mage.webp" alt="The ember mage walking, posing and lighting a flame" width="300"> | <img src="docs/img/sweater.jpg" alt="A character sheet, and the model made from it in the same three views" width="480"> |
| **[Ember mage](examples/ember_mage/ember_mage.rhai)**, with her own [scene and film](examples/ember_mage/cinder_ring.rhai) | **[Sweater and jeans](examples/sweater/sweater.rhai)**: drawing above, model below |

None of this is one-shot. The agent renders, compares and corrects, so expect several rounds for a model like
these. For characters it measures against your drawing at the same scale; the
[guide](docs/character-from-reference.md) shows how.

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

- **Any kind of model.** Hard surfaces with bevels, sculpted creatures, buildings, terrain, plants, cloth, hair and people.
- **Files your engine loads.** GLB, OBJ and STL, with named parts, PBR materials and pivots.
- **Materials.** More than 1,000 ready ones, automatic UVs, baked maps, and clear water, glass and gems.
- **Things that move.** Pivots for machines; skeletons, weights, clips and 51 facial expressions for characters.
- **Pictures.** Studio photos, turntables, lit scenes and short films, without a graphics card.
- **The same result every time.** One script and one seed give one mesh.
- **Checks.** Each build reports its dimensions and topology, with renders from several views.

## Documentation

| I want to | Read |
| --- | --- |
| Make a prop, vehicle, machine or building | [Game assets](docs/game-assets.md) |
| Sculpt a creature or repair a mesh | [Mesh tools](docs/mesh-modifiers.md) |
| Make a character from a picture | [Character from a reference](docs/character-from-reference.md) |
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
