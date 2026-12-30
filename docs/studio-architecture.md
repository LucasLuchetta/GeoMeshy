# GeoMeshy Studio: architecture

The agent builds. The Studio shows, compares and lets a person decide. This page records what
the repository had, what was missing, how the Studio fits, and what comes next. To run it, read
[GeoMeshy Studio](studio.md). For message formats, read the [protocol](studio-protocol.md).

## Audit of the engine

Checked in the code at commit `ef0d62e`, not in the roadmap.

### What can be reused

| Need | Already in the engine |
| --- | --- |
| Building a model | `geomeshy_workflow::build`: GLB, OBJ, STL, HTML viewer, contact sheet, JSON report |
| Guarded revisions | `geomeshy_workflow::Run`: plan, candidate, accept or reject, per-part comparison |
| Part identity and change detection | `quality::component_report`: a fingerprint for each named part. `compare_reports` finds what changed and enforces an edit scope |
| Measurements | `check::report`: size, topology, declared `EXPECT` ranges |
| Editable parameters | `vary("name", default)` in Rhai, and `load_variant` to run a model with other values |
| Materials and hierarchy | Named GLB nodes and materials, pivots, rigid clips |
| UVs, baking, hidden faces | `uv`, `bake` |
| Skeletons, weights, clips | `skin` (`build_skin`, `build_animations`) |
| LOD and collision | Authored in the script (`build_lods`, `build_collision`) |
| Agent access | Local stdio MCP server, read-only by default |
| Script limits | Rhai without file, network or process access, with a time limit |

### What was missing

| Gap | Consequence |
| --- | --- |
| No project or asset identity. A build overwrites `out/` | No history outside guarded runs |
| No progress or events | Nothing can follow an agent |
| The MCP server is a separate process for each client, and builds inside its own loop | The Studio cannot ask it anything |
| The orbit viewer loads Three.js from a CDN | Not usable offline |
| `studio.html` is a static page for one run | No live view |
| Imported modules are not part of run snapshots | An old revision may not be reproducible |
| `vary` has no names, ranges or discovery | A parameter panel needs engine work first |
| LODs are not generated, and no engine import is tested | "Game-ready" cannot be claimed |

### Known limits that stay

- Release builds use `panic = "abort"`. A panic ends the process, so the Studio never runs models
  in its own process.
- `.geo` has no parameters.
- Some dependencies in `Cargo.lock` need a newer compiler than the declared Rust 1.82.

## Components

```text
 Claude Code / Codex / Antigravity          person
        | stdio (MCP)      | shell             | window
        v                  v                   v
  geomeshy mcp        geomeshy build     GeoMeshy Studio (Tauri or browser)
        |                  |                   | IPC or loopback: call, blob
        |                  |                   v
        |                  |             geomeshy-service ---- starts ----> geomeshy project worker
        |                  |                   |                                   |
        +------------------+--------+----------+-----------------------------------+
                                    v
                     <project>/.geomeshy   (geomeshy-project)
```

| Crate or folder | Role | Knows geometry |
| --- | --- | --- |
| `crates/geomeshy-project` | Store and event protocol | no |
| `crates/geomeshy-workflow`, `tracked.rs` | Builds that also report to a project | yes |
| `crates/geomeshy-service` | Requests, permissions, long polling, worker processes | no |
| `studio/` | Interface: Preact, Three.js | no |
| `studio/src-tauri/` | Desktop shell, a separate Cargo workspace | no |

### Main decision: files are the source of truth, not a daemon

The lowest-risk way to follow an agent is to let every process that builds write to the same
durable store. The alternative was a daemon that the MCP server must reach through a socket. That
adds start-up order, reconnection, versions and a new way for an agent's build to fail.

- An agent works the same with the Studio closed. Open it later and the history is there.
- A crash cannot lose finished work. Records are written to a temporary file and renamed. A version
  is complete on disk before an asset points to it.
- The Studio reads the full state at any time. Events only say when to read again.
- The engine and the MCP server gained no dependency on the Studio.

The cost is polling: the service looks at one file size every 80 ms while a window is open. The
[measurements](studio.md#measurements) show no measurable processor use.

### Opt-in tracking

A folder is tracked only when it has a `.geomeshy` folder, created by the Studio after asking, by
`geomeshy project init`, or by the MCP tool `init_project`. Everywhere else the CLI and MCP behave
exactly as before. If the store cannot be written, the build still succeeds and the problem goes to
stderr.

## Event flow

```text
agent: build_model ─► operation.started
                      operation.progress  stage=geometry
                      operation.progress  preview=<sha>      ─► viewport shows the geometry
                      operation.progress  stage=render
                      operation.progress  stage=validate
                      asset.created | asset.updated
                      asset.validation.completed
                      operation.completed                    ─► same sha: nothing is loaded again
```

Geometry is published before the contact sheet is drawn, so it appears early. Every running
operation and agent has a heartbeat. After 30 seconds of silence it is shown as interrupted or
gone, which covers processes that were killed.

## Storage

Sources, GLBs, sheets and reports are stored once by SHA-256. Versions are small records that point
to them, with a parent, so they form a tree. A version that changes only the source, or restores an
older model, adds almost nothing. Complete GLBs were chosen over geometry differences because every
version stays readable without replaying others. Tracked builds save the Rhai module sources read during evaluation, including imports from other modules, plus the modules named on
import lines that the build did not reach, so other values can still use them. Previews
are kept for the last 12 operations. `.geomeshy` ignores itself in Git.

Deleting moves records to `.geomeshy/trash` and can be undone. Emptying the trash deletes them and
every object that no remaining version mentions. Versions store their objects under the project lock,
so a build cannot lose content to it, and one unreadable version record stops the whole operation.

## Rendering

- One frame is drawn when something changes. An idle window draws nothing.
- After a new build, each part is compared with the one on screen. Parts with equal geometry keep
  their GPU buffers, and the camera, selection and hidden parts stay. The file is still read and
  parsed in full: a separate file for each part is not worth it at the sizes measured.
- On slow machines the resolution drops while the camera moves and returns when it stops.
- Shadows are optional and drawn once for each model.
- Only the model on screen is in memory. Versions load on demand.

## Technology of the interface

| Option | Memory and size | Viewport | Verdict |
| --- | --- | --- | --- |
| **Tauri 2** | System WebView, small binary, service in the same process | WebGL 2 | Chosen |
| Electron | Bundles Chromium and Node | WebGL 2 | Same interface, much heavier |
| Native Rust (egui, wgpu) | Smallest | Requires building a PBR viewport and every widget | Most work for the same result |

Preact replaces React: the same component model in a few kilobytes. Three.js is bundled, never
loaded from a network. The interface also runs in a normal browser through `geomeshy studio`. That
needs no system packages, and it is how the end-to-end test drives the real product.

Known risk: on Linux, Tauri uses WebKitGTK, whose WebGL speed depends on the driver.

## Security

| Risk | Measure |
| --- | --- |
| A project script runs because someone clicked | The Studio asks once for each project. The answer is kept in the user's configuration folder, where project files cannot change it |
| An agent rewrites history | MCP paths into `.geomeshy` are refused. An agent with its own shell can still write there: MCP is not a security boundary |
| Path traversal, links | Paths are relative, without `..`, and resolved links must stay in the project |
| A model crashes or never ends | A separate process, two at a time, cancellable, 30-minute limit |
| Another local program or website reaches the service | The desktop application opens no port. The browser mode listens on 127.0.0.1, needs a random token and checks `Host` |
| Names from an agent reach the interface | Rendered as text. The content security policy blocks inline scripts and other origins |

Not covered yet: a memory limit for workers.

## MCP integration

Existing tools report automatically. Two were added: `project_status` (read-only) and
`init_project`. A read-only server writes nothing, so it does not appear as connected.

MCP clients start conversations; servers cannot. The Studio therefore cannot push a request into
Claude Code. It stores a structured request in `.geomeshy/requests`, and the agent takes it with
`next_request`. A request in a project from somebody else reaches your agent like any other project
file, so agents should treat it as content of that project.

## Plan

| Phase | State | Scope |
| --- | --- | --- |
| 1. Foundation | Done | Store, protocol, service, desktop shell, viewport, projects, monitoring |
| 2. MCP | Done, except a test with each real client | Tracking, live viewport, setup for Claude Code, Codex and Antigravity |
| 3. History and variants | Done | Duplicate, restore and branch, comparison with one camera, variants from `vary` ranges, locked parts checked by `compare_reports` |
| 4. Refinement | Done | Values from `vary` and top-level constants, live trials, the parts each value changes, request inbox |
| 4b. Characters | First version | Reference over the model, body measures, colors, picture of the view. Face, pose, expression, animations and video come later |
| 5. Quality and export | Done, except a test inside Unity and Unreal | The GLB is read back and checked. Export profiles with real rules for each engine |
| 6. Distribution | Done, except signing | Installers for Windows and Linux, agent setup and removal, demo project |

Decisions that later phases depend on:

- **Parameters** edit the literal default in `vary("name", 1.2)`. The model file stays the only
  truth, so an agent sees what the person changed. A default that is not a literal is read-only.
- **Measures of a character** are read by a small parser of literals (`geomeshy-project/src/measures.rs`), not by
  running the script, so each one keeps the place of its characters and an edit replaces nothing else. Knobs
  stay separate: alternatives and influence would build a sewn character dozens of times.
- **The body alone** comes from the real script, stopped at its first `human(...)`. Pose and formulas are then
  right without a second description of the body.
- **The reference** is a flat object in the scene, turned to the camera of its view, so zoom and pan need nothing special.
- **Locked parts** are verified, not promised: a build that changes the fingerprint of a locked part
  is kept aside and does not become the current version.
- **Restoring** never discards unsaved edits to the model file. They are copied first. It moves the
  current pointer instead of adding a version, so the next build has the older version as its parent.
- **Library materials** live in the model file (`const TEXTURES`), so versions, copies, locks and
  agents need nothing new. The Studio edits that one statement as text; the engine checks names. Maps
  are made by code (`geomeshy-materials`) and put on the finished GLB (`geomeshy_export::texture_glb`),
  which works the same for plain, asset and rigged models. The viewer is unchanged: it loads a GLB.
  Thumbnails are made when they scroll into view, four at once, and only the interface keeps them.
- **Trials** build geometry only, in a process of their own, and are never recorded. A newer trial stops
  the older one.
- **The influence of a value** is measured, not declared: each value is nudged and the fingerprints of
  the parts are compared. No `PARAMS` metadata is needed.
- **Quality** is read from the finished file, so it also covers the exporter. The build report adds what
  only the mesh knows, such as open edges.
- **Export** has one implementation, in `geomeshy-workflow`, for the Studio and for agents.
- **Agent files** are changed only inside the project and only on request. The connection test starts our
  own engine, never the command found in a file.
- **The loopback server** uses the standard library with a thread for each connection. `tiny_http` was
  removed: its thread pool could leave a request unanswered while others waited for events.
- **Variants** are built from the stored source and imports of a version, in a scratch folder.
