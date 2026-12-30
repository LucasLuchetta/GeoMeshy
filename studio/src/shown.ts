/** Decides what the viewport shows while agents work. Pure, so it can be tested. */
import type { Asset, ModelFile, Operation, ProjectState } from "./types";

export type Shown =
  | { kind: "version"; asset: string; version: string; glb: string }
  | { kind: "preview"; operation: string; asset: string | null; glb: string }
  /** A version with other values, not kept yet. */
  | { kind: "trial"; asset: string; version: string; glb: string; body?: boolean }
  /** `glb` tells one content from another. */
  | { kind: "file"; path: string; glb: string; outside?: boolean };

export const outside = (m: ModelFile): Shown => ({ kind: "file", path: m.path, glb: `${m.path}#${m.modified}`, outside: true });

export const versionOf = (a: Asset): Shown | null =>
  a.version?.files.glb ? { kind: "version", asset: a.id, version: a.version.id, glb: a.version.files.glb } : null;

const busy = (o: Operation) => o.state === "running" || o.state === "queued";
export const running = (s: ProjectState) => s.operations.filter(busy);

/** What an operation has to show: its version, or the geometry it has so far. */
export function result(s: ProjectState, o: Operation): Shown | null {
  const asset = s.assets.find((a) => a.id === o.asset);
  // Its asset was deleted: do not bring the geometry back through a preview.
  if (!asset && (o.asset || o.result_version)) return null;
  if (o.result_version && asset?.version?.id === o.result_version) return versionOf(asset);
  // Kept aside, or no longer current. What was exported is what was previewed.
  if (o.result_version && asset && o.preview) return { kind: "version", asset: asset.id, version: o.result_version, glb: o.preview };
  if (o.preview && o.state !== "cancelled") return { kind: "preview", operation: o.id, asset: o.asset, glb: o.preview };
  return null;
}

/** The newest thing with geometry. Operations come oldest first. */
export function latest(s: ProjectState): Shown | null {
  for (let i = s.operations.length - 1; i >= 0; i--) {
    const o = s.operations[i]!;
    // Only a few previews stay on disk; an old one is not worth jumping back to.
    if (!busy(o) && o.result_version === null && i < s.operations.length - 6) continue;
    // Alternatives and older versions are looked at on request.
    if (o.type === "variant" || (o.result_version && !s.assets.some((a) => a.current === o.result_version))) continue;
    const r = result(s, o);
    if (r) return r;
  }
  const newest = [...s.assets].sort((a, b) => (a.modified < b.modified ? 1 : -1))[0];
  return newest ? versionOf(newest) : null;
}

/** Same model, so the camera should not move. */
export function sameSubject(a: Shown | null, b: Shown): boolean {
  if (!a) return false;
  if (a.kind === "file" || b.kind === "file") return a.kind === b.kind && a.kind === "file" && b.kind === "file" && a.path === b.path;
  if (a.asset || b.asset) return a.asset === b.asset;
  return a.kind === "preview" && b.kind === "preview";
}
