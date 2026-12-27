/** Keeps a copy of the project state. Events only say when to read the state again, so a
 * lost connection or a missed event can delay the interface but never leave it wrong. */
import type { Rpc } from "./api";
import type { EventBatch, ProjectState, StudioEvent } from "./types";

export interface SyncHandlers {
  state(s: ProjectState): void;
  events(e: StudioEvent[]): void;
  online(ok: boolean): void;
}

const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));

export function follow(
  rpc: Rpc,
  project: string,
  root: string,
  on: SyncHandlers,
  pace = { settle: 100, retry: 500, longest: 5000, wait: 20000 },
): () => void {
  let stopped = false;
  const refresh = async () => {
    const s = await rpc<ProjectState>("project.state", { project });
    if (!stopped) on.state(s);
    return s;
  };
  (async () => {
    let retry = pace.retry;
    while (!stopped) {
      try {
        let { cursor } = await refresh();
        if (stopped) return;
        on.online(true);
        retry = pace.retry;
        for (;;) {
          const batch = await rpc<EventBatch>("events.wait", { project, cursor, timeout_ms: pace.wait });
          if (stopped) return;
          if (batch.reset) break;
          cursor = batch.cursor;
          if (batch.events.length) on.events(batch.events);
          // Also after a quiet wait: an agent that died leaves no event.
          await refresh();
          // Bursts of events become one refresh.
          await sleep(pace.settle);
        }
      } catch (e) {
        if (stopped) return;
        on.online(false);
        await sleep(retry);
        retry = Math.min(retry * 2, pace.longest);
        // A restarted service does not know which projects were open.
        if ((e as { code?: string }).code === "not_found") await rpc("project.open", { root }).catch(() => {});
      }
    }
  })();
  return () => {
    stopped = true;
  };
}
