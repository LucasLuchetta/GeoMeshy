/** Shapes of the service answers. See docs/studio-protocol.md. */

export type OperationState = "queued" | "running" | "completed" | "failed" | "cancelled" | "interrupted";

export interface Agent {
  id: string;
  name: string;
  version: string;
  connected: string;
  /** When it last asked for requests, in milliseconds. */
  listening?: number;
}

export interface Actor {
  name: string;
  via: "mcp" | "cli" | "studio";
  session: string | null;
}

export interface Finding {
  level: "error" | "warning" | "info";
  code: string;
  data: Record<string, unknown>;
}

export interface Validation {
  state: "passed" | "warnings" | "failed";
  items: Finding[];
}

export interface Size {
  width: number;
  height: number;
  depth: number;
}

export interface Version {
  id: string;
  asset: string;
  number: number;
  parent: string | null;
  created: string;
  agent: Actor;
  operation: string;
  files: Record<string, string>;
  triangles: number | null;
  size_m: Size | null;
  validation: Validation;
  note?: string;
  variant?: { from: string; number: number; set: string; values: Record<string, number> };
  /** Locked parts this build changed; it did not become the current version. */
  broken_locks?: string[];
  /** The model file changed while these values were being built. */
  conflict?: boolean;
  parameters?: Record<string, { from: number; to: number }>;
}

/** Geometry of a version with other values; nothing is recorded. */
export interface Trial {
  glb: string;
  changed: string[];
  added: string[];
  removed: string[];
  broken_locks: string[];
  triangles: number;
  size_m: Size;
}
/** Only the body, for as long as a slider moves. */
export interface BodyTrial {
  glb: string;
  body: true;
}

export interface Request {
  id: string;
  created: string;
  state: "waiting" | "working" | "done" | "declined" | "cancelled";
  text: string;
  /** Nothing when it asks for something new. */
  asset: string | null;
  version: string | null;
  number: number | null;
  model: string | null;
  /** A model of another program that was on screen. */
  file?: string | null;
  /** The picture in the project that a new model is made from. */
  reference?: string | null;
  parts: string[];
  /** Name of the only agent that may take it. */
  to?: string | null;
  agent: Actor | null;
  reply: string | null;
  result_version: string | null;
  result_asset?: string | null;
}

export interface Knob {
  name: string;
  value: number;
  whole: boolean;
  editable: boolean;
  /** `0xRRGGBB` in the source. */
  color: boolean;
  /** Written inside `MATERIALS` or inside the body of `human(...)`. */
  group?: "color" | "body";
  /** What the script says when the value is calculated; it cannot be edited here. */
  formula?: string;
}

/** `REFERENCE` as the script has it. What is calculated there is null. */
export interface Reference {
  image?: string | null;
  height?: number | null;
  levels?: Record<string, number | null> | null;
  views?: { view: string | null; image?: string | null; center?: number | null; floor?: number | null; top?: number | null; height?: number | null; box?: (number | null)[] | null }[] | null;
}
export interface Character {
  measures: Knob[];
  reference: Reference | null;
}

export interface Asset {
  id: string;
  name: string;
  category: string;
  model: string;
  created: string;
  modified: string;
  current: string | null;
  versions: number;
  version: Version | null;
  locked?: string[];
  origin?: { asset: string; version: string; name: string; number: number } | null;
}

export interface Operation {
  id: string;
  type: string;
  state: OperationState;
  stage: string | null;
  agent: Actor;
  asset: string | null;
  model: string | null;
  result_version: string | null;
  preview: string | null;
  started: string;
  ended: string | null;
  error: string | null;
}

export interface ProjectState {
  protocol: number;
  cursor: string;
  root: string;
  project: { id: string; name: string };
  assets: Asset[];
  operations: Operation[];
  agents: Agent[];
  requests: Request[];
  permissions: { build: boolean };
  cancellable: string[];
}

export interface StudioEvent {
  id: string;
  type: string;
  asset: string | null;
  version: string | null;
  operation: string | null;
}

export interface EventBatch {
  events: StudioEvent[];
  cursor: string;
  reset: boolean;
}

export interface ModelFile {
  path: string;
  built: string | null;
  /** A model of another program: when the file changed, in milliseconds. */
  modified?: number;
}

export interface Storage {
  total: number;
  assets: { asset: string; name: string; model: string; versions: number; bytes: number; old_versions: number; old_bytes: number }[];
  trash: { asset: string; name: string | null; model: string | null; whole: boolean; versions: number; bytes: number }[];
  trash_bytes: number;
  previews_bytes: number;
}

export interface Component {
  triangles: number;
  size_m: Size;
  open_edges: number;
  nonmanifold_edges: number;
  degenerate_tris: number;
  connected_components: number;
}

export interface Report {
  quality?: { components: Record<string, Component> };
  /** `TEXTURES` of the model: library materials by part. */
  textures?: Record<string, Texture>;
}
export interface Texture {
  material: string;
  scale: number;
  turned?: boolean;
  tint?: number;
  resolution?: number;
}
export interface LibraryMaterial {
  id: string;
  name: string;
  category: string;
  finish: string | null;
  tags: string[];
  meters: number;
  glows: boolean;
  /** Made for a model: its id is the whole recipe. */
  custom: boolean;
  saved: boolean;
}
export interface MaterialPage {
  total: number;
  library: number;
  categories: string[];
  finishes: string[];
  items: LibraryMaterial[];
}

export interface Found {
  level: "error" | "warning" | "info";
  code: string;
  data: unknown;
}
/** What `version.quality` found. A check is `na` when the model has nothing to check. */
export interface Quality {
  ok: boolean;
  state: "passed" | "warnings" | "failed";
  checks: { id: string; level: "ok" | "na" | Found["level"]; items: Found[] }[];
  facts: Record<string, unknown> & { clips: { name: string; seconds: number }[]; lods: number[]; mesh_size: number[] | null };
}
export interface Exported {
  state: "exported" | "failed" | "conflict";
  profile: string;
  folder?: string;
  files: ({ file: string; bytes: number } | string)[];
  report: Quality;
}

export interface Client {
  detected: boolean;
  /** The file of the project that holds its configuration. */
  file: string | null;
  state: "none" | "build" | "read" | "other" | "unreadable" | null;
  entry: string | null;
  id: string;
  name: string;
  kind: "command" | "file";
  where: string;
  text: string;
}
