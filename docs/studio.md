# GeoMeshy Studio

Watch your AI agent build 3D models, look at every version, and decide. The Studio runs on your
computer, uses the agent you already have, and needs no API key, no cloud and no graphics card.

It currently covers the first three phases of the [plan](studio-architecture.md#plan). A parameter
editor and export profiles are **not** there yet.

## Start

You need [stable Rust](https://rustup.rs) and Node.js 22 or newer to build it. There are no
installers yet.

### In the browser

No system packages needed.

```bash
cd studio && npm ci && npm run build && cd ..
```

```bash
cargo build --release --locked -p geomeshy-cli
```

```bash
target/release/geomeshy studio path/to/your/project
```

The page is served only to this computer. The address holds an access token, so do not share it.

### As a desktop application

On Linux, install the WebView packages first:

```bash
sudo apt-get install libwebkit2gtk-4.1-dev librsvg2-dev
```

Windows uses WebView2, which is already part of Windows 11. Then:

```bash
cd studio && npm ci && npm run desktop
```

The program and its packages are in `studio/src-tauri/target/release/`. The `geomeshy` engine is
packed with it.

## Follow your agent

1. Open a folder. The Studio asks before it starts tracking: it adds a `.geomeshy` folder and leaves
   your files alone.
2. Choose **Connect agent** and copy the configuration. The paths are already filled in.
3. Ask your agent for a model: "Create a wooden crate with iron corners using GeoMeshy."

The model appears as soon as it has geometry, before the build ends. Every `build_model` becomes a
version. Look at an older version, or turn **Follow** off, and the viewport stays there while the
agent works.

### Claude Code

Run inside the project:

```bash
claude mcp add geomeshy -- geomeshy mcp --workspace "$PWD" --allow-build
```

### OpenAI Codex

Add to `~/.codex/config.toml`. The longer time limit is for large models: Codex stops a tool after
60 seconds by default.

```toml
[mcp_servers.geomeshy]
command = "geomeshy"
args = ["mcp", "--workspace", "/absolute/path/to/project", "--allow-build"]
tool_timeout_sec = 900
```

### Antigravity

Add to `.agents/mcp_config.json` in the project, or to the file that **Manage MCP Servers > View raw
config** opens. Older versions keep it in another folder.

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

Other MCP clients usually accept the same JSON.

**What was tested:** Claude Code connects with the command above and is recognized. The Codex and
Antigravity settings follow their documentation and were not run against those programs.

To remove the integration, run `claude mcp remove geomeshy` or delete the entry from the file.

### Agents that use the command line

Inside a tracked project, `geomeshy build` is followed too. Set `GEOMESHY_AGENT=codex` to show who
did it.

## Viewport

| Action | How |
| --- | --- |
| Orbit, pan, zoom | Drag, right-drag, wheel |
| Select a part | Click it, or use the list. `Esc` clears |
| Center the selection or the model | `F` |
| Front, back, left, right, top, bottom | `1` to `6` |
| Three-quarter view | `0` |
| Orthographic | `O` |

Parts are the named layers of the model. A model made as a single part can only be selected whole:
ask the agent to name its parts.

## Versions and alternatives

Select a version on the right:

- **Compare** opens two versions with one camera and one scale: side by side, in turns (`Space`),
  overlaid, or as silhouettes. The table shows measured differences. The Studio does not judge looks;
  **Copy question for the agent** asks your agent to look at both.
- **Duplicate** makes an independent asset with its own model file. A model that imports others gets a
  folder with its own copies.
- **Continue from here** puts an older version back in the model file and makes it current. Newer
  versions stay, so the next build starts a branch. Edits that were never built are saved to
  `<name>_unsaved` first.
- **Alternatives** builds up to 12 versions with other values, between limits you set, without
  touching the model file. They become current only if you continue from one.

Alternatives need adjustable values: numbers written as `vary("name", 0.5)` in the main model file.
For changes that are not one number, such as another armor, copy the request in the same window for
your agent. It uses `duplicate_model`, so each alternative keeps its link to the original.

**Lock** a part in the parts list to protect it. A build that changes, moves or removes it is kept in
the history but does not become current, and the agent is told why. Locks compare final positions, so
making the legs longer also changes a locked head above them. Agents have no tool to remove a lock.

## Permissions and privacy

- Looking at a project runs nothing. The first **Build** asks for permission, because it runs the
  model script. Take it back at the bottom of the right panel.
- `--allow-build` is the same choice for your agent. Without it the agent can only read, and the
  Studio cannot show it as connected.
- Nothing leaves your computer.
- To stop tracking, delete the `.geomeshy` folder. This deletes the version history.

## Free disk space

Every version keeps its files, and nothing is removed automatically. The 1.1-million-triangle
paladin takes about 120 MB per version. **Memory and storage**, at the bottom right, lists the
assets with the largest first:

- **Delete other versions** keeps the current one. Alternatives go too.
- **Delete** removes the asset and its history. The model file stays, so it can be built again.
- **Empty trash** frees the space for good. Until then, **Restore** brings everything back.
- **Clear** removes previews of finished work.

This manages the history in `.geomeshy` only. Exported GLB, OBJ, STL and HTML files in your folders
are not listed or deleted. Agents have no tool to delete history.

## Problems

| What you see | What to do |
| --- | --- |
| "The interface is not in this build" | Run `npm run build` in `studio`, then build the CLI again |
| The agent does not appear | It appears when it starts or at its first GeoMeshy call. Check that its `--workspace` is the folder you opened |
| "The geomeshy program was not found" | Set `GEOMESHY_ENGINE` to its full path |
| No model and a WebGL message | Update the graphics driver, or use the browser version |

## Development

| Command, in `studio` | Purpose |
| --- | --- |
| `npm test` | Interface logic |
| `npm run e2e` | Real service, browser and MCP client. Needs Playwright and a release build |
| `npm run bench` | The measurements below |
| `npm run desktop:dev` | Desktop application with live reload |

`cargo test --locked -p geomeshy-project -p geomeshy-service --features geomeshy-service/http`
covers the store, the protocol, permissions, cancellation and the loopback server.

## Measurements

Release build on a 4-core 2.3 GHz Xeon. This machine has no graphics card, so frame times are
software rendering in headless Chromium: treat them as the worst case.

| Model | Triangles | Parts | Load | Frame | Geometry memory |
| --- | ---: | ---: | ---: | ---: | ---: |
| robot_detail | 4,728 | 11 | 32 ms | 32 ms | 0.5 MB |
| iter_02_paladin | 44,922 | 20 | 37 ms | 91 ms | 1.4 MB |
| iter_02_seasons | 96,754 | 62 | 40 ms | 137 ms | 5.3 MB |
| castle | 242,588 | 20 | 70 ms | 75 ms | 25 MB |

A 1,107,752-triangle paladin appeared 0.7 s after it was clicked, with 208 ms per frame and 120 MB
of geometry.

The viewport lowers its resolution while the camera moves when frames are slow, and stops drawing
when nothing changes.

| Cost | Value |
| --- | ---: |
| Service start | 3.6 ms |
| Service memory | 6.9 MB |
| Processor use while idle | 0% |
| Same build, untracked and tracked | 124 ms, 126 ms |
| Loading an unchanged model again | 0 parts sent |

The desktop application was run from its Linux package: 6 MB to download, 0% processor use while
idle, and about 800 MB of memory across its processes with the castle open. Most of that is the
system WebView with software rendering.

## Not tested

Windows and macOS, a real graphics card, and complete sessions with Codex or Antigravity.
