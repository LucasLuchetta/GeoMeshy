# <img src="docs/img/brand/icon.png" alt="" width="36"> GeoMeshy

A toolkit for AI agents to generate 3D faster and procedurally.

| [![War mech](docs/img/war-mech.webp)](examples/war_mech/war_mech.rhai) | [![Motorcycle](docs/img/motorcycle.webp)](examples/motorcycle/motorcycle.rhai) | [![Dragon](docs/img/dragon.webp)](examples/dragon/dragon.rhai) |
| :---: | :---: | :---: |
| [War mech](examples/war_mech/war_mech.rhai) | [Motorcycle](examples/motorcycle/motorcycle.rhai) | [Dragon](examples/dragon/dragon.rhai) |
| [![Ramen shop](docs/img/neon-ramen.webp)](examples/neon_ramen/neon_ramen.rhai) | [![Temple ruin](docs/img/sky-temple.webp)](examples/sky_temple/sky_temple.rhai) | [![Treasure chest](docs/img/treasure-chest.webp)](examples/game_assets/treasure_chest.rhai) |
| [Ramen shop](examples/neon_ramen/neon_ramen.rhai) | [Temple ruin](examples/sky_temple/sky_temple.rhai) | [Treasure chest](examples/game_assets/treasure_chest.rhai) |

Each model is a script that an agent wrote, rendered and corrected over several rounds. Click one to read it, or
[see all examples](examples/).

## How it works

1. The agent searches the toolkit for the functions it needs.
2. It writes a script, and GeoMeshy builds the mesh and renders it on the CPU.
3. It looks at the picture and the measurements, fixes the script and builds again.
4. You get a GLB, OBJ or STL, and the script to edit later.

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

## Also included

- **Studio:** an optional window to follow the agent, for [Windows and Linux](https://github.com/LucasLuchetta/GeoMeshy/releases/latest).
- **Characters:** a posable human base, clothes, hair and rigs. See the [guide](docs/character-from-reference.md).
- **Materials:** a procedural library, automatic UVs and [baked maps](docs/texture-baking.md).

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
