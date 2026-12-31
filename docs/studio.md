# GeoMeshy Studio

Watch your AI agent build 3D models, look at every version, and decide. The Studio runs on your
computer, uses the agent you already have, and needs no API key, no cloud and no graphics card.

## Install

Neither Rust nor Node.js is needed.

1. Download the file for your system. Every green run of the
   [Studio workflow](https://github.com/LucasLuchetta/GeoMeshy/actions/workflows/studio.yml) keeps
   installers under **Artifacts** for 30 days (GitHub asks you to sign in). Tagged versions appear in
   [Releases](https://github.com/LucasLuchetta/GeoMeshy/releases).
2. Install it.

   | System | File | How |
   | --- | --- | --- |
   | Windows 10 or 11 | `*-setup.exe` | Run it. It installs for your user only |
   | Ubuntu, Debian | `*.deb` | `sudo apt install ./GeoMeshy*.deb` |
   | Other Linux | `*.AppImage` | Make it executable and open it |

3. Open **GeoMeshy Studio** and choose **Create the demo project**. Build the lantern, then choose
   **Connect agent**.

The installers are **not signed**. Windows shows "Windows protected your PC": choose **More info**,
then **Run anyway**, only if you downloaded the file from this repository. The `geomeshy` engine and
its MCP server are inside, and nothing else runs in the background.

## Build it yourself

You need [stable Rust](https://rustup.rs) and Node.js 22 or newer.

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
   your files alone. Models in subfolders are listed too, at any depth, under the folders they are
   in. Hidden folders, links, `target`, `node_modules`, `out`, `dist` and `build` are skipped.
2. Choose **Connect agent**. It shows which agents it found, writes the configuration into this
   project when you press the button, and tests the connection. Or copy the text yourself.
3. Ask your agent for a model: "Create a wooden crate with iron corners using GeoMeshy."

The model appears as soon as it has geometry, before the build ends. Every `build_model` becomes a
version. Look at an older version, or turn **Follow** off, and the viewport stays there while the
agent works.

What the button writes is shown first. Only the `geomeshy` entry changes, in `.mcp.json` (Claude
Code), `.codex/config.toml` (Codex) or `.agents/mcp_config.json` (Antigravity) of the project. The
file as it was is copied to `.geomeshy/backups`, and **Remove** takes the entry out again. The settings
in your home folder are never touched. A file with unusual syntax is left alone. The entry holds paths
of this computer, so do not commit it to a shared repository.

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

## Change values

The **Values** section lists the numbers and colors a model declares: `vary("name", 0.5)`, or
`const HEIGHT = 1.8;` and `const CLOTH = 0x316C71;` at the top of the file. Select a part to see first
the values that change it.

Moving a value builds only the geometry and shows it as a trial. Nothing is saved until you press
**Keep**, which writes the values to the model file and makes a version. If the file changed since that
version, the Studio refuses instead of overwriting it.

## Adjust a character

A model built on the [human base](human.md) gets two more sections, and a reference to compare with. The
Studio reads all of it from the numbers in the script and changes only the number that you change: comments,
spacing and everything the agent wrote stay as they were. Each **Keep** is a version, so it can be undone.

- **Reference** (below the model) puts the picture of the script's [`REFERENCE`](likeness.md) over the model at
  the same scale, with the opacity you choose and the height lines. It is shown only straight from its view
  and without perspective, because from anywhere else it would not match.
- **Load reference…** or **Adjust…** opens the picture. Click the top, the floor and the middle of the figure, drag
  around it when the picture has more than one, and give its height in meters. The picture is copied next to
  the model file and the view is written in `REFERENCE`, where your agent and `geomeshy likeness` use it too.
- **Body** has the height, the levels (knee, waist, shoulders…) and the rows of widths of the trunk and the legs. While you
  drag, only the body is shown, in a plain suit. When you let go, the clothes are made again, which can take
  half a minute. A line on the model shows the height of the row.
- **Colors** has the color of every material. It changes at once. Materials that are white in the script are
  painted by it, so a color there tints that paint.

A value that the script calculates, such as `WAIST * 1.1`, has a lock and **Ask the agent**, which starts the
request for you. The same is offered when a model fails with the new values: clothes that were cut at fixed
heights do not follow every body.

![Marking the top, the floor and the middle of a figure in its picture](img/studio-calibrate.webp)

The camera button saves the view as a PNG without background in `exports/<model>`. The first version has no
controls for face, pose, expression or animations; ask your agent for those.

## Materials

The **Materials** section holds the [native library](materials.md). Select a part, search in English or
Portuguese, or filter by kind and finish, and click a material: it appears on the part as a trial. Change the
size of the pattern or turn it, then **Keep** it or discard it. Keeping writes `const TEXTURES` in the model
file and makes a version, so agents, copies and older versions all have it. **Remove material** gives the part
its own color again.

When an agent [creates a material](materials.md#create-your-own), select the part that has it and press **Save to
my library** to use it in every project. Your saved materials are first in the list, and alone under **My
library**.

A `.geo` file cannot hold materials, and models that compute `TEXTURES` must be changed in the file.

## Panels

Every section on the left and on the right folds away when you click its title, and stays that way the next
time. What can be edited comes first: values, then materials. Select a part to see what applies to it.

## Models from other programs

GLB, glTF, OBJ, STL and FBX files of the folder are listed with the others. Click one to see it: turn it,
hide parts, select them and change the shading. When you save it again in the other program, the Studio
shows the new one as soon as its window gets the focus. Files are only read, never changed.

- Textures are looked for where the file says, next to it, and in `textures`, in any letter case. PNG, JPEG
  and WebP can be shown. Those that are missing are named below the model.
- Materials of OBJ and FBX files are translated and can look a little different.
- Rigged models stand still in the pose of the file; animations are not played.
- STL files are taken as Z up, as printing programs write them, and one unit as one meter.
- Draco, Meshopt and KTX2 compression, FBX older than version 7 and files above 512 MB are not read.
- These models have no versions, adjustable values, quality report or export. You can ask an agent for a new model based on one.

## Talk to the agent

Write in the bar at the bottom and press Enter (Shift+Enter starts a new line). The labels above it say what
the request is about: the model on screen, the selected part, and the spot you pointed to with the pin. The
agent also gets a picture of the view. With no model on screen, or for a file of another program, you ask for
something new. The line above the bar shows the last answer; click it to read the whole conversation, with
**Compare before and after** for each change.

**New from picture…** asks for a new model made from a PNG or JPEG, whatever is on screen; pasting a picture in the
bar does the same. Words are optional: say what it is, its height, or what should be different. The picture is
kept in `references/` of the project. The agent sees it, builds the model and compares both, and the model
names the picture in `REFERENCE`, so **Reference** shows it over the result. An agent does the modeling: the
Studio alone does not turn a picture into geometry.

The request waits in the project until your agent reads it with `next_request`. MCP servers cannot start a
conversation, so the Studio says whether an agent is listening. If none is, tell yours: "Take the next
GeoMeshy request".

With more than one agent connected, the list next to the bar chooses who gets the request; the project remembers it.
With **Any agent**, the first one that asks takes it. A request for one agent waits for it, also when it
is not connected, until you press **Let any agent take it**. Two windows of the same agent have the same
name and count as one choice. Agents that were connected before an update must be restarted to follow this.

A part that has no name of its own cannot be selected. Point to the spot instead, or ask the agent to
name the parts.

## Check and export

**Quality report** reads the stored GLB, LODs and collision mesh the way an engine would. It lists
errors, warnings, information and what does not apply: geometry, topology, size, normals, UVs,
materials, textures, hierarchy, skeleton, skin weights, animations, LODs and collision. It cannot say
whether a model looks right.

**Export** writes to `exports/<model>/<destination>` unless you name another folder of the project.

| Destination | What it does |
| --- | --- |
| Godot 4 | One GLB. The collision mesh becomes a `-colonly` node, from which Godot makes a static body. LODs stay out because Godot makes its own |
| Unity | GLB, `_LOD1`… and `_collision` files. Needs the glTFast package |
| Unreal | The same files. Warns when colors are stored in vertices |
| GLB, glTF | One file, or `.gltf` with its buffer and images beside it |
| OBJ, STL | Built again from the stored source. No skeleton or animation |

Nothing is written when a check finds errors, unless you accept them. Files that differ are replaced
only after you confirm. Agents have the same rules with `quality_report` and `export_model`, and cannot
accept errors.

**What was tested:** all destinations for four example models against the Khronos glTF validator, and
the Godot files by importing them in Godot 4.4 (triangles, colors, collision and animations). Unity and
Unreal were **not** run.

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

If the Studio or an agent is closed in the middle of a build, the work is marked as interrupted within
30 seconds and the last good version stays current.

## Development

| Command, in `studio` | Purpose |
| --- | --- |
| `npm test` | Interface logic |
| `npm run e2e` | Real service, browser and MCP client. Needs Playwright and a release build |
| `npm run characters` | The character tools with the three characters of the examples. Takes a few minutes |
| `npm run exports` | Every export destination against the Khronos validator, and Godot when `GODOT` names it |
| `npm run bench` | The measurements below |
| `npm run desktop:dev` | Desktop application with live reload |

`cargo test --locked -p geomeshy-project -p geomeshy-service --features geomeshy-service/http`
covers the store, the protocol, permissions, cancellation and the loopback server.

## Measurements

Release build on a 4-core 2.3 GHz Xeon. This machine has no graphics card, so frame times are
software rendering in headless Chromium: treat them as the worst case.

| Model | Triangles | Parts | Load | Frame | Geometry memory |
| --- | ---: | ---: | ---: | ---: | ---: |
| robot_detail | 4,728 | 11 | 26 ms | 34 ms | 0.5 MB |
| iter_02_paladin | 44,922 | 20 | 32 ms | 98 ms | 1.4 MB |
| iter_02_seasons | 96,754 | 62 | 45 ms | 153 ms | 5.3 MB |
| castle | 242,588 | 20 | 75 ms | 126 ms | 25 MB |

A 1,107,752-triangle paladin appeared 0.7 s after it was clicked, with 208 ms per frame and 120 MB
of geometry.

The viewport lowers its resolution while the camera moves when frames are slow, and stops drawing
when nothing changes.

| Cost | Value |
| --- | ---: |
| Service start | 4.5 ms |
| Service memory | 7.6 MB |
| Processor use while idle | 0% |
| Same build, untracked and tracked | 139 ms, 148 ms |
| 16 library thumbnails, once for each window | 1.3 s of processor time |
| Loading an unchanged model again | 0 parts sent |

The desktop application was run from its Linux package: 6 MB to download, 0% processor use while
idle, and about 800 MB of memory across its processes with the castle open. Most of that is the
system WebView with software rendering.

## Not tested

macOS, a real graphics card, the desktop window on Windows (its installer and engine are tested), Unity,
Unreal, and complete sessions with Codex or Antigravity.
