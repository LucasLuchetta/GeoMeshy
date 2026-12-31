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
| `asset.exported` | `profile`, `folder` |
| `request.updated` | `request`, `state` |
| `agent.listening` | `session` |
| `asset.validation.completed` | `state`, `items` |


### Cursors

A cursor is `<journal>:<byte offset>`; treat it as opaque. Reading after a cursor returns whole
events and the next cursor. `reset: true` means that the cursor is no longer valid: read the state
again and continue from its cursor. The state takes its cursor before it reads anything, so an event
may be seen twice but never missed.

## Operations

`type`: `build`, `preview`, `bake`, `candidate`, `accept`, `variant`, `duplicate`, `continue`,
`adjust`, `export`.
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
`not_found`, `engine_missing`, `busy`, `superseded` (a newer trial took over), `stale` (the model file
changed), `error`.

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
| `version.character` | `project`, `version`. `measures`: the colors of `MATERIALS` and the body of `human(#{ ... })`, like knobs with a `group` (`color` or `body`) and names such as `body.trunk.0.width`; `editable` is false and `formula` is set when the script calculates it. `reference`: `REFERENCE` as written, null for what is calculated |
| `reference.save` | `project`, `version`, `picture` (PNG or JPEG in base64). Copies it next to the model file and returns its name. Replaces nothing |
| `picture.save` | `project`, `version`, `picture` (PNG in base64). Returns the new file in `exports/<model>` |
| `version.duplicate` | `project`, `version`, `name` |
| `version.continue` | `project`, `version`. Writes the model file; `kept` names a copy of unbuilt edits |
| `materials.list` | Optional `query`, `category`, `finish`, `offset`, `limit` (up to 200). Returns `{total, library, categories, finishes, items}` |
| `model.files` | `project`, `model`, `names`. Where the files that a model of another program names are, or null |
| `materials.get` | `id`, or the recipe of a [created material](materials.md#create-your-own) |
| `materials.save` | `id` (a recipe), `save`. Puts it in the user's library or takes it out. `materials.list` gives saved ones first, and only those with `category` `Mine` |
| `version.try` | `project`, `version`, `values` (knobs and measures), optional `textures`. Geometry only; returns the id of a `try` blob. With `body: true` only the human base is made, without clothes. Needs `build` |
| `version.try_stop` | `project` |
| `version.influence` | `project`, `version`. The parts that each value changes. Needs `build` |
| `version.adjust` | `project`, `version`, `values`, optional `textures`: the whole `TEXTURES` map, `{}` to remove it; optional `reference`: `{view, image, height, center, floor, top, box}`, one view of `REFERENCE`. Writes the model file and builds. Needs `build` |
| `version.quality` | `project`, `version`. `{ok, state, checks: [{id, level, items}], facts}` |
| `version.export` | `project`, `version`, `profile`, `folder`, `overwrite`, `force`. `state` is `exported`, `conflict` or `failed`. `obj` and `stl` need `build` |
| `request.create` | `project`, `version` (none to ask for something new), `file` (a model of another program on screen, without `version`), `text`, `parts`, `point`, `picture`, `reference` (PNG or JPEG in base64 to make something new from, only without `version` and `file`; it is kept in `references/`), `to` (name of the only agent that may take it; without it, any) |
| `request.direct` | `project`, `request`, `to`. Changes who may take a waiting request |
| `request.withdraw` | `project`, `request` |
| `asset.lock` | `project`, `asset`, `parts` |
| `variants.create` | `project`, `version`, `ranges` (`{name: [low, high]}`), `count` (1 to 12). Needs `build` |
| `model.build` | `project`, `model`. Needs the `build` permission |
| `operation.cancel` | `project`, `operation`. Only builds started from the Studio |
| `storage.list` | `project`. Bytes for each asset, the trash and the previews |
| `storage.trash` | `project`, `asset`, `what` (`old` or `all`). Refused while the model is being built |
| `storage.restore` | `project`, `asset` |
| `storage.empty_trash`, `storage.clear_previews` | `project`. Return the bytes freed. Cannot be undone |
| `clients.setup` | `project`, `build`. Text, file, whether the agent was found, and what its file holds now |
| `clients.write`, `clients.remove` | `project`, `client`, `build`. Change only the `geomeshy` entry; return `file` and `backup` |
| `clients.test` | `project`. Starts the engine as an agent would |
| `demo.folder`, `demo.create` | |

`blob(project, kind, id)` returns bytes: `material` (`red-brick` is a thumbnail; `red-brick/base_color`,
`/normal`, `/orm` and `/emission` are its maps, 256 px), `object` (SHA-256), `preview` (operation id), `try` (once),
`reference` (`version/picture`, only a picture that `REFERENCE` names) or `file` (a model of another program inside the project, or a texture, `.bin` or `.mtl` it uses).

The desktop application sends these through Tauri commands with the same names, `rpc` and `blob`.
`geomeshy studio` serves `POST /rpc` and `GET /blob` on 127.0.0.1 and expects the header
`X-GeoMeshy-Token`.
