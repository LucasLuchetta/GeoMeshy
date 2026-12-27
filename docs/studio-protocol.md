# Studio protocol, version 1

Shared by the engine, the service and the interface. Implemented in
[`geomeshy-project`](../crates/geomeshy-project/src/lib.rs) and
[`geomeshy-service`](../crates/geomeshy-service/src/lib.rs).

Readers must ignore event types and fields they do not know. The number changes only when an
existing field changes meaning.

## Events

One JSON object for each line in `.geomeshy/journal/<n>.jsonl`:

```json
{"protocol": 1, "id": "evt-…", "time": "2026-01-31T12:00:00.000Z", "type": "operation.progress",
 "project": "prj-…", "asset": "ast-…", "version": null, "operation": "op-…", "state": "running",
 "data": {"stage": "render"}}
```

| Type | `data` |
| --- | --- |
| `project.opened` | |
| `agent.connected`, `agent.disconnected` | `session`, `name` |
| `operation.queued`, `operation.started` | `type`, `model` |
| `operation.progress` | `stage` (`geometry`, `render`, `validate`), and `preview` when geometry can be shown |
| `operation.completed` | `version` is set when a version was recorded |
| `operation.failed`, `operation.cancelled`, `operation.interrupted` | `error` |
| `asset.created`, `asset.updated` | `model` and `number`, or `reason` |
| `asset.duplicated`, `asset.variant.created` | `model`, `number`, `aside` |
| `history.changed` | `reason` (`continue`), `kept` |
| `asset.trashed` | `versions`, `whole` |
| `asset.restored` | `versions` |
| `trash.emptied` | `bytes` |
| `asset.validation.completed` | `state`, `items` |

`asset.exported` is reserved for a later phase and is not sent today.

### Cursors

A cursor is `<journal>:<byte offset>`; treat it as opaque. Reading after a cursor returns whole
events and the next cursor. `reset: true` means that the cursor is no longer valid: read the state
again and continue from its cursor. The state takes its cursor before it reads anything, so an event
may be seen twice but never missed.

## Operations

`type`: `build`, `preview`, `bake`, `candidate`, `accept`, `variant`, `duplicate`, `continue`.
`state`: `queued` → `running` → `completed`, `failed`, `cancelled` or `interrupted`.

`beat` is renewed every 5 seconds. A running operation that is silent for 30 seconds is interrupted.

## Assets and versions

An asset is one model file. Its record holds a stable `id`, `name`, `category`, `model`, `created`,
`modified`, `current` and `versions`. A version never changes, but it can be deleted, so `parent` may name one that is gone: `number`, `parent`, `agent`,
`operation`, `source`, `imports`, `files`, `triangles`, `size_m`, `validation`. A build equal to the
current version creates none.

Optional fields: `note`, `parameters` (`{name: {from, to}}`, against the parent), `variant` (`from`,
`number`, `set`, `values`) and `broken_locks`. A version with `variant` or `broken_locks` did not become
current when it was built. An asset may have `locked` (part names) and `origin` (`asset`, `version`,
`name`, `number`).

`validation.state` is `passed`, `warnings` or `failed`. Items have a `level` (`error`, `warning`,
`info`), a `code` and `data`. It covers only the listed checks.

## Service requests

`call(method, params)` returns a value or `{code, message}`, with `code` one of `permission`,
`not_found`, `engine_missing`, `busy`, `error`.

| Method | Parameters |
| --- | --- |
| `app.info`, `projects.recent` | |
| `projects.forget` | `root` |
| `project.open` | `root`, `create`. Without `create`, a plain folder answers `needs_init` and is not changed |
| `project.state`, `project.models`, `project.usage` | `project` |
| `project.permit` | `project`, `permission` (`build`), `allow` |
| `events.wait` | `project`, `cursor`, `timeout_ms` (at most 25000) |
| `asset.versions` | `project`, `asset` |
| `asset.update` | `project`, `asset`, `name`, `category` |
| `version.report` | `project`, `version` |
| `version.knobs` | `project`, `version`. Values that `vary("name", number)` exposes |
| `version.duplicate` | `project`, `version`, `name` |
| `version.continue` | `project`, `version`. Writes the model file; `kept` names a copy of unbuilt edits |
| `asset.lock` | `project`, `asset`, `parts` |
| `variants.create` | `project`, `version`, `ranges` (`{name: [low, high]}`), `count` (1 to 12). Needs `build` |
| `model.build` | `project`, `model`. Needs the `build` permission |
| `operation.cancel` | `project`, `operation`. Only builds started from the Studio |
| `storage.list` | `project`. Bytes for each asset, the trash and the previews |
| `storage.trash` | `project`, `asset`, `what` (`old` or `all`). Refused while the model is being built |
| `storage.restore` | `project`, `asset` |
| `storage.empty_trash`, `storage.clear_previews` | `project`. Return the bytes freed. Cannot be undone |
| `clients.setup` | `project`, `build` |

`blob(project, kind, id)` returns bytes: `object` (SHA-256), `preview` (operation id) or `file` (a
GLB inside the project).

The desktop application sends these through Tauri commands with the same names, `rpc` and `blob`.
`geomeshy studio` serves `POST /rpc` and `GET /blob` on 127.0.0.1 and expects the header
`X-GeoMeshy-Token`.
