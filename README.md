# GeoMeshy

A toolkit for AI agents to generate 3D faster and procedurally. The agent writes a script, GeoMeshy turns it
into a mesh and a render, and the agent looks at the picture and adjusts.

It runs on the CPU, from the command line or over MCP, and exports GLB, OBJ and STL.

## Use it from the chat

If your AI agent can run commands on your computer, like Claude Code or Codex, paste this and change the last
line:

```text
Install GeoMeshy from https://github.com/LucasLuchetta/GeoMeshy with cargo (install Rust first if it is missing).
Read the AGENTS.md of that repository and use GeoMeshy for the 3D work.
Show me a picture after each round and give me the GLB at the end.

Make a red motorcycle for my game.
```

The first install compiles for a few minutes. Scripts run with your permissions, so use it in a folder you
trust.

## What is in it

- **Modeling:** primitives, bevels, distance fields, sculpting, cloth, hair, rigs and a posable human base.
- **Materials:** a procedural library, automatic UVs and baked maps.
- **Rendering:** stills, turntables, scenes and short films, for the agent to check its work.
- **Checks:** dimensions and topology for each build, version comparison, and comparison with a reference picture.
- **Tool search:** `geomeshy tools --query "hair"` lists functions, signatures and examples for a task.

Models are scripts, so they can be edited, given other parameters and built again with the same result.

## Examples

Each one is a script in this repository, rendered with GeoMeshy. They took several rounds of corrections, and
the result depends a lot on the agent you use.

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
| **Characters** | |
| <img src="docs/img/ember-mage.webp" alt="The ember mage walking, posing and lighting a flame" width="300"> | <img src="docs/img/sweater.jpg" alt="A character sheet, and the model made from it in the same three views" width="480"> |
| **[Ember mage](examples/ember_mage/ember_mage.rhai)**, with a [scene and film](examples/ember_mage/cinder_ring.rhai) | **[Sweater and jeans](examples/sweater/sweater.rhai)**: drawing above, model below |

[See all examples](examples/).

## Set it up over MCP

This gives the agent GeoMeshy as native tools, with the renders inside the conversation. You need [stable Rust](https://rustup.rs). For Claude Code:

```bash
cargo install --locked --git https://github.com/LucasLuchetta/GeoMeshy geomeshy-cli --bin geomeshy
```

```bash
claude mcp add geomeshy -- geomeshy mcp --workspace "$PWD" --allow-build
```

Then open a new chat in that folder. Codex, Antigravity and other MCP clients are in the [setup guide](docs/studio.md#claude-code).

> [!IMPORTANT]
> `--allow-build` lets the agent write files. Scripts run with your own permissions and there is no
> sandbox, so use it only in workspaces you trust.

## Studio (optional)

A desktop window that follows the agent: view the model in 3D, compare versions and change parameters.
[Download](https://github.com/LucasLuchetta/GeoMeshy/releases/latest) for Windows or Linux.

![The ember mage in the Studio, with sliders for the body and pickers for the colors](docs/img/studio-character.webp)

## Build time

![The same airship built and rendered by Blender 5.2 and by GeoMeshy](docs/img/blender-vs-geomeshy.png)

One airship, from script to GLB on a laptop CPU: 1.1 s, against 6.8 s in Blender. Most of Blender's time here
is startup and export, and Blender does far more than GeoMeshy.

<details>
<summary>How it was measured</summary>

Ryzen 5 5500U laptop, CPU only, median of three runs for each model and five for the GeoMeshy
still, one run for the Cycles still. Times are for the whole command. Most of Blender's model time
is startup and export: the modeling script alone took 1.3 s, against 0.3 s for a complete GeoMeshy
build. Cycles was timed as a full command too and follows more light bounces than `geomeshy
photo`, which uses two, so read the images as equivalent for previews and not as the same
renderer. The airship comes from a private game, so its source is not in this repository. A public
one to try is [`supply_airship.rhai`](examples/game_assets/supply_airship.rhai).

</details>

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

## License

[MIT](LICENSE). The embedded human base is [MakeHuman data under CC0](crates/geomeshy-human/data/README.md).

If it was useful to you, you can [buy me a coffee](https://buymeacoffee.com/lucasluchetta).
