<div align="center">

<a href="#one-toolkit-for-the-whole-game"><img src="docs/img/brand/hero.webp" alt="GeoMeshy. Your AI agent can make all of this: a dragon, a war mech, a motorcycle, a ramen shop and a temple, written as code." width="100%"></a>

<a href="#just-ask-in-the-chat"><img src="docs/img/brand/btn-chat.svg" alt="Use it in your chat" height="44"></a> &nbsp;&nbsp;
<a href="#want-to-watch-there-is-a-studio"><img src="docs/img/brand/btn-studio.svg" alt="Studio (optional)" height="44"></a> &nbsp;&nbsp;
<a href="https://buymeacoffee.com/lucasluchetta"><img src="docs/img/brand/btn-coffee.svg" alt="Buy me a coffee" height="44"></a>

</div>

**GeoMeshy is a toolkit that helps AI agents make better 3D.** Agents write code well, but they usually model
blind: they stack boxes and spheres and never see the result. GeoMeshy gives them real modeling tools, a
render to look at and measurements to correct against.

You ask in the chat. What comes back is a GLB your game can load and a script you can read, diff and edit.

## Just ask in the chat

You do not need to learn a program or open a 3D editor. If your AI agent can run commands on your computer,
like Claude Code or Codex, the chat you already use is enough. Paste this and change the last line:

```text
Install GeoMeshy from https://github.com/LucasLuchetta/GeoMeshy with cargo (install Rust first if it is missing).
Read the AGENTS.md of that repository and use GeoMeshy for the 3D work.
Show me a picture after each round and give me the GLB at the end.

Make a red motorcycle for my game.
```

The agent writes the model, renders it, looks at the picture and fixes what is wrong. You answer the way you
would answer a person:

> *"Bigger rear wheel, and make the seat worn leather."*

The GLB lands in your project folder, ready for the engine. The first install compiles for a few minutes;
after that GeoMeshy runs on your machine, with no account or key of its own. Its scripts run with your
permissions, so use it in a folder you trust.

## What the toolkit gives your agent

| Your agent needs to | GeoMeshy gives it |
| --- | --- |
| **Know what is possible** | A search over the modeling tools by task, with exact signatures and examples: `geomeshy tools --query "hair"` |
| **Model beyond boxes** | Bevels, sculpting, distance fields, sewn clothes, hair, rigs and a posable human base |
| **See its work** | Views from any angle and close-ups of a single part, rendered on the CPU |
| **Match a reference** | The model drawn over your picture at the same scale, with the differences in meters |
| **Catch mistakes** | Dimensions and topology for each build, and a comparison between two versions |
| **Work by a method** | Written guides: build one part, look, fix the largest differences, repeat |

It works with any agent that can run commands, and with MCP clients as native tools. The agent brings the
eye and the decisions, so a stronger model still makes better models.

## One toolkit for the whole game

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

## Connect it once, use it in every chat

The message above is enough to start. To give the agent GeoMeshy as native tools, with the pictures arriving
inside the conversation, register it in your project. You need [stable Rust](https://rustup.rs). For Claude Code:

```bash
cargo install --locked --git https://github.com/LucasLuchetta/GeoMeshy geomeshy-cli --bin geomeshy
```

```bash
claude mcp add geomeshy -- geomeshy mcp --workspace "$PWD" --allow-build
```

Open a new chat in that folder and ask: *"Build a supply airship for my game with GeoMeshy."* Codex,
Antigravity and other MCP clients are in the [setup guide](docs/studio.md#claude-code).

> [!IMPORTANT]
> `--allow-build` lets the agent write files. Scripts run with your own permissions and there is no
> sandbox, so use it only in workspaces you trust.

## Want to watch? There is a Studio

The Studio is optional. It is a desktop window that follows the agent while you talk to it: see the model in
3D as it grows, compare versions and move sliders yourself.
[Download it](https://github.com/LucasLuchetta/GeoMeshy/releases/latest) for Windows or Linux; nothing to compile.

![The ember mage in the Studio, with sliders for the body and pickers for the colors](docs/img/studio-character.webp)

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

## What comes out

- **Any kind of model.** Hard surfaces with bevels, sculpted creatures, buildings, terrain, plants, cloth, hair and people.
- **Files your engine loads.** GLB, OBJ and STL, with named parts, PBR materials and pivots.
- **Materials.** More than 1,000 ready ones, automatic UVs, baked maps, and clear water, glass and gems.
- **Things that move.** Pivots for machines; skeletons, weights, clips and 51 facial expressions for characters.
- **Pictures.** Studio photos, turntables, lit scenes and short films, without a graphics card.
- **The same result every time.** One script and one seed give one mesh.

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
