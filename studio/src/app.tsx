import { useCallback, useEffect, useRef, useState } from "preact/hooks";
import { desktop, pickFolder, requestedProject, rpc } from "./api";
import { Confirm, Connect, StorageDialog } from "./dialogs";
import { bytes, t } from "./i18n";
import { Activity, AssetList, describe, Inspector, PartList } from "./panels";
import { latest, result, running, versionOf, type Shown } from "./shown";
import { follow } from "./sync";
import type { ModelFile, Operation, ProjectState } from "./types";
import { Icon, IconButton } from "./ui";
import type { PartInfo, Viewer } from "./viewer";
import { Viewport } from "./viewport";

interface Opened {
  id: string;
  root: string;
}
interface Recent {
  root: string;
  name: string;
  exists: boolean;
}
interface OpenAnswer {
  needs_init: boolean;
  root: string;
  project?: { id: string };
}

const savedTheme = () => (localStorage.getItem("geomeshy.theme") === "light" ? "light" : "dark");

export function App() {
  const [project, setProject] = useState<Opened | null>(null);
  const [unready, setUnready] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [theme, setTheme] = useState(savedTheme);
  const fail = useCallback((e: Error) => setError(e.message), []);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem("geomeshy.theme", theme);
  }, [theme]);
  useEffect(() => {
    if (!error) return;
    const id = setTimeout(() => setError(null), 8000);
    return () => clearTimeout(id);
  }, [error]);

  const open = useCallback(async (root: string, create = false) => {
    try {
      const r = await rpc<OpenAnswer>("project.open", { root, create });
      if (r.needs_init) setUnready(r.root);
      else setProject({ id: r.project!.id, root: r.root });
    } catch (e) {
      fail(e as Error);
    }
  }, []);
  useEffect(() => void (requestedProject && open(requestedProject)), []);

  const flip = () => setTheme(theme === "dark" ? "light" : "dark");
  return (
    <>
      {project ? <Workspace key={project.id} project={project} onLeave={() => setProject(null)} onTheme={flip} onError={fail} /> : <Welcome onOpen={open} onError={fail} />}
      {unready && (
        <Confirm title={t("makeProject")} text={`${unready}\n${t("makeProjectText")}`} action={t("create")} onYes={() => open(unready, true)} onClose={() => setUnready(null)} />
      )}
      {error && (
        <p class="toast" role="alert">
          {error}
        </p>
      )}
    </>
  );
}

function Welcome(p: { onOpen(root: string): void; onError(e: Error): void }) {
  const [recent, setRecent] = useState<Recent[]>([]);
  const [path, setPath] = useState("");
  useEffect(() => void rpc<Recent[]>("projects.recent").then(setRecent, p.onError), []);
  return (
    <main class="welcome">
      <img src="/icon.png" alt="" width="64" height="64" />
      <h1>GeoMeshy Studio</h1>
      <p>{t("welcome")}</p>
      {desktop ? (
        <button type="button" class="primary" onClick={() => pickFolder().then((d) => d && p.onOpen(d), p.onError)}>
          <Icon name="folder" /> {t("openFolder")}
        </button>
      ) : (
        <form
          onSubmit={(e) => {
            e.preventDefault();
            if (path.trim()) p.onOpen(path);
          }}
        >
          <label for="path">{t("folderPath")}</label>
          <div>
            <input id="path" value={path} onInput={(e) => setPath(e.currentTarget.value)} spellcheck={false} />
            <button type="submit" class="primary">
              {t("open")}
            </button>
          </div>
        </form>
      )}
      <h2>{t("recent")}</h2>
      {recent.length === 0 && <p class="hint">{t("noRecent")}</p>}
      <ul>
        {recent.map((r) => (
          <li class="row">
            <button type="button" class="main" disabled={!r.exists} onClick={() => p.onOpen(r.root)}>
              <span class="name">
                {r.name}
                <small>{r.exists ? r.root : `${r.root}: ${t("missing")}`}</small>
              </span>
            </button>
            <IconButton icon="close" label={t("forget")} onClick={() => rpc<Recent[]>("projects.forget", { root: r.root }).then(setRecent, p.onError)} />
          </li>
        ))}
      </ul>
    </main>
  );
}

function Workspace(p: { project: Opened; onLeave(): void; onTheme(): void; onError(e: Error): void }) {
  const project = p.project.id;
  const [state, setState] = useState<ProjectState | null>(null);
  const [online, setOnline] = useState(true);
  const [models, setModels] = useState<ModelFile[]>([]);
  const [engine, setEngine] = useState(true);
  const [shown, setShown] = useState<Shown | null>(null);
  const [live, setLive] = useState(true);
  const [parts, setParts] = useState<PartInfo[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [hidden, setHidden] = useState(new Set<string>());
  const [dialog, setDialog] = useState<"connect" | "storage" | null>(null);
  const [asking, setAsking] = useState<string | null>(null);
  const [activity, setActivity] = useState(false);
  const [usage, setUsage] = useState("");
  const viewer = useRef<Viewer | null>(null);

  useEffect(() => {
    const refreshModels = () => rpc<ModelFile[]>("project.models", { project }).then(setModels, p.onError);
    refreshModels();
    rpc<{ engine: string | null }>("app.info").then((i) => setEngine(!!i.engine), p.onError);
    // Agents write files outside the store, so look again when the window gets attention.
    addEventListener("focus", refreshModels);
    const stop = follow(rpc, project, p.project.root, {
      state: setState,
      online: setOnline,
      events: (e) => e.some((x) => x.type.startsWith("asset.") || x.type === "operation.started") && refreshModels(),
    });
    return () => {
      removeEventListener("focus", refreshModels);
      stop();
    };
  }, [project]);

  // Following: new geometry takes the viewport as soon as it exists.
  useEffect(() => {
    if (!live || !state) return;
    const next = latest(state);
    if (!next && shown && shown.kind !== "file") setShown(null);
    if (next && (next.glb !== shown?.glb || next.kind !== shown?.kind)) setShown(next);
  }, [state, live]);

  // Hidden parts belong to one model.
  const subject = shown ? (shown.kind === "file" ? shown.path : (shown.asset ?? "preview")) : null;
  useEffect(() => {
    setSelected(null);
    setHidden(new Set());
  }, [subject]);

  // What is on screen may have been deleted.
  useEffect(() => {
    if (!state || live || !shown || shown.kind === "file" || !shown.asset) return;
    if (!state.assets.some((a) => a.id === shown.asset)) setShown(null);
  }, [state, live, shown]);

  const look = (s: Shown | null) => {
    if (!s) return;
    setLive(false);
    setShown(s);
  };
  const build = async (model: string) => {
    if (!state?.permissions.build) return setAsking(model);
    try {
      await rpc("model.build", { project, model });
      setLive(true);
    } catch (e) {
      p.onError(e as Error);
    }
  };
  const permitAndBuild = async (model: string) => {
    try {
      await rpc("project.permit", { project, permission: "build", allow: true });
      await rpc("model.build", { project, model });
      setLive(true);
    } catch (e) {
      p.onError(e as Error);
    }
  };
  const measure = async () => {
    setDialog("storage");
    const u = await rpc<{ service: number | null }>("project.usage", { project }).catch(() => null);
    const s = viewer.current?.stats();
    if (u) setUsage(t("usageText", { g: bytes(s?.geometryBytes ?? 0), m: bytes(u.service) }) + (s?.software ? ` ${t("software")}.` : ""));
  };

  if (!state) return <main class="welcome">{!online && <p>{t("offline")}</p>}</main>;
  const work = running(state);
  const now = work[work.length - 1];
  return (
    <div class="workspace">
      <header class="topbar">
        <button type="button" class="brand" title={t("openFolderTitle")} onClick={p.onLeave}>
          <img src="/icon.png" alt="" width="22" height="22" /> {state.project.name}
        </button>
        <span class="space" />
        <button type="button" class="follow" aria-pressed={live} title={t("liveHint")} onClick={() => setLive(!live)}>
          <span class={live ? "dot live" : "dot none"} /> {t(live ? "following" : "live")}
        </button>
        <button type="button" onClick={() => setDialog("connect")}>
          <Icon name="plug" /> {state.agents.length ? t("agents", { n: state.agents.length }) : t("connect")}
        </button>
        <IconButton icon="theme" label={t("theme")} onClick={p.onTheme} />
      </header>
      <aside class="left">
        <AssetList
          state={state}
          models={models}
          shown={shown}
          canBuild={engine}
          onAsset={(a) => look(versionOf(a))}
          onFile={(m) => m.built && look({ kind: "file", path: m.built, glb: m.built })}
          onBuild={build}
        />
        <PartList parts={parts} selected={selected} hidden={hidden} onSelect={setSelected} onHidden={setHidden} />
      </aside>
      <Viewport
        project={project}
        shown={shown}
        selected={selected}
        hidden={hidden}
        onSelect={setSelected}
        onParts={setParts}
        onViewer={(v) => {
          viewer.current = v;
          if (location.search === "?debug") (window as unknown as { viewer: Viewer | null }).viewer = v;
        }}
      />
      <aside class="right">
        <Inspector
          state={state}
          shown={shown}
          part={parts.find((x) => x.key === selected) ?? null}
          onVersion={(a, v) => look({ kind: "version", asset: a.id, version: v.id, glb: v.files.glb! })}
          onIsolate={(k) => setHidden(new Set(parts.map((x) => x.key).filter((x) => x !== k)))}
          onError={p.onError}
        />
        {state.permissions.build && (
          <button type="button" class="link revoke" onClick={() => rpc("project.permit", { project, permission: "build", allow: false }).then(() => setState({ ...state, permissions: { build: false } }), p.onError)}>
            {t("revoke")}
          </button>
        )}
      </aside>
      {activity && (
        <Activity
          state={state}
          onShow={(o: Operation) => look(result(state, o))}
          onCancel={(o) => rpc("operation.cancel", { project, operation: o.id }).catch(p.onError)}
          onClose={() => setActivity(false)}
        />
      )}
      <footer class="status">
        <button type="button" class="now" aria-expanded={activity} onClick={() => setActivity(!activity)}>
          <span class={now ? "dot busy" : "dot none"} />
          {now ? `${now.agent.name} · ${describe(now)}` : t("idle")}
        </button>
        {!online && <span class="warn">{t("offline")}</span>}
        {!engine && <span class="warn">{t("noEngine")}</span>}
        <span class="space" />
        <button type="button" onClick={measure}>
          {t("usage")}
        </button>
      </footer>
      {dialog === "connect" && <Connect state={state} onClose={() => setDialog(null)} onError={p.onError} />}
      {dialog === "storage" && <StorageDialog project={project} modified={state.assets.map((a) => a.modified).join()} memory={usage} onClose={() => setDialog(null)} onError={p.onError} />}
      {asking && <Confirm title={t("permitTitle")} text={t("permitText", { model: asking })} action={t("allow")} onYes={() => permitAndBuild(asking)} onClose={() => setAsking(null)} />}
    </div>
  );
}
