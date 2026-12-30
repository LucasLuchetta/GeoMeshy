/** The two calls the interface makes, over Tauri IPC or the loopback server. */
import { invoke, isTauri } from "@tauri-apps/api/core";

export class Fault extends Error {
  constructor(public code: string, message: string) {
    super(message);
  }
}

export type Rpc = <T>(method: string, params?: Record<string, unknown>) => Promise<T>;

export const desktop = isTauri();

// The browser version receives its access token in the fragment, which is never sent to a
// server. It moves to the tab's own storage so that it does not stay in the address bar.
function launch(): { token: string; project: string | null } {
  if (desktop) return { token: "", project: null };
  const hash = new URLSearchParams(location.hash.slice(1));
  const token = hash.get("token");
  if (token) {
    sessionStorage.setItem("geomeshy.token", token);
    const p = hash.get("project");
    if (p) sessionStorage.setItem("geomeshy.project", p);
    history.replaceState(null, "", location.pathname + location.search);
  }
  return { token: sessionStorage.getItem("geomeshy.token") ?? "", project: sessionStorage.getItem("geomeshy.project") };
}
const start = launch();
export const requestedProject = start.project;

function fault(e: unknown): Fault {
  const f = e as { code?: string; message?: string };
  return new Fault(f?.code ?? "error", f?.message ?? String(e));
}

async function send(path: string, init: RequestInit): Promise<Response> {
  try {
    return await fetch(path, { ...init, headers: { "X-GeoMeshy-Token": start.token } });
  } catch {
    throw new Fault("offline", "the local service is not answering");
  }
}

export const rpc: Rpc = async <T>(method: string, params: Record<string, unknown> = {}) => {
  if (desktop) {
    return invoke<T>("rpc", { method, params }).catch((e) => {
      throw fault(e);
    });
  }
  const r = await send("/rpc", { method: "POST", body: JSON.stringify({ method, params }) });
  const body = await r.json();
  if (body.error) throw fault(body.error);
  return body.result as T;
};

export async function blob(project: string, kind: "object" | "preview" | "file" | "try" | "material" | "reference", id: string): Promise<ArrayBuffer> {
  if (desktop) {
    return invoke<ArrayBuffer>("blob", { project, kind, id }).catch((e) => {
      throw fault(e);
    });
  }
  const r = await send(`/blob?${new URLSearchParams({ project, kind, id }).toString().replaceAll("+", "%20")}`, {});
  if (!r.ok) throw fault((await r.json()).error);
  return r.arrayBuffer();
}

/** Native folder dialog; only the desktop application has one. */
export const pickFolder = () => invoke<string | null>("pick_folder");
