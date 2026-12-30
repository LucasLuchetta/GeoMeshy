import { useCallback, useEffect, useRef, useState } from "preact/hooks";
import { desktop, pickFolder, requestedProject, rpc } from "./api";
import { Chat } from "./chat";
import { Compare, type Pick } from "./compare";
import { Confirm, Connect, NameDialog, StorageDialog } from "./dialogs";
import { bytes, t } from "./i18n";
import { Activity, AssetList, describe, Inspector, PartList } from "./panels";
import { ExportDialog, QualityDialog } from "./quality";
import { Calibrate, Overlay, useCharacter } from "./reference";
import { Adjust } from "./refine";
import { latest, outside, result, running, versionOf, type Shown } from "./shown";
import { follow } from "./sync";
import type { Asset, BodyTrial, ModelFile, Operation, ProjectState, Request, Trial, Version } from "./types";
import { Icon, IconButton } from "./ui";
import { Gallery, VariantsDialog } from "./variants";
import type { PartInfo, Point, Viewer } from "./viewer";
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

function Welcome(p: { onOpen(root: string, create?: boolean): void; onError(e: Error): void }) {
  const [recent, setRecent] = useState<Recent[]>([]);
  const [path, setPath] = useState("");
  const [demo, setDemo] = useState("");
  useEffect(() => void rpc<string>("demo.folder").then(setDemo, () => {}), []);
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
      {demo && (
        <p class="demo">
          <button type="button" onClick={() => rpc<string>("demo.create").then((d) => p.onOpen(d, true), p.onError)}>
            {t("demo")}
          </button>
          <small>{t("demoText", { folder: demo })}</small>
        </p>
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
  const [pair, setPair] = useState<[Pick, Pick] | null>(null);
  const [gallery, setGallery] = useState(false);
  const [task, setTask] = useState<{ kind: "copy" | "continue" | "variants" | "quality" | "export"; asset: Asset; version: Version } | null>(null);
  const [pin, setPin] = useState<Point | "placing" | null>(null);
  const [said, setSaid] = useState("");
  const [draft, setDraft] = useState<{ text: string } | null>(null);
  const [calibrating, setCalibrating] = useState<{ view: string | null } | null>(null);
  const [ortho, setOrtho] = useState(false);
  const seen = shown && (shown.kind === "version" || shown.kind === "trial") ? shown.version : null;
  const character = useCharacter(project, seen, p.onError);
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

  // Saved again in the other program.
  useEffect(() => {
    if (shown?.kind !== "file" || !shown.outside) return;
    const now = models.find((m) => m.path === shown.path);
    if (now?.modified && outside(now).glb !== shown.glb) setShown(outside(now));
  }, [models]);

  // Hidden parts belong to one model.
  const subject = shown ? (shown.kind === "file" ? shown.path : (shown.asset ?? "preview")) : null;
  useEffect(() => {
    setSelected(null);
    setHidden(new Set());
    setPin(null);
    setGallery(false);
  }, [subject]);

  const closePair = useCallback(() => setPair(null), []);
  useEffect(() => {
    if (state && pair?.some((x) => !state.assets.some((a) => a.id === x.asset))) setPair(null);
  }, [state, pair]);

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
    if (!state?.permissions.build) {
      pending.current = null;
      return setAsking(model);
    }
    try {
      await rpc("model.build", { project, model });
      setLive(true);
    } catch (e) {
      p.onError(e as Error);
    }
  };
  const permitAndBuild = async (model: string) => {
    const wanted = pending.current;
    pending.current = null;
    try {
      await rpc("project.permit", { project, permission: "build", allow: true });
      // Now, not with the next event: a slider asks again at once.
      setState((s) => s && { ...s, permissions: { build: true } });
      if (wanted) return await wanted();
      await rpc("model.build", { project, model });
      setLive(true);
    } catch (e) {
      p.onError(e as Error);
    }
  };
  // Work that waits for the build permission.
  const pending = useRef<(() => Promise<void>) | null>(null);
  const allowed = (model: string, work: () => Promise<void>) => {
    if (state?.permissions.build) return void work().catch(p.onError);
    pending.current = work;
    setAsking(model);
  };
  const tryOut = (a: Asset, v: Version, r: Trial | BodyTrial | null) => {
    if (r) look({ kind: "trial", asset: a.id, version: v.id, glb: r.glb, body: "body" in r });
    else setShown((s) => (s?.kind === "trial" ? { kind: "version", asset: a.id, version: v.id, glb: v.files.glb! } : s));
  };
  const vary = async (a: Asset, v: Version, ranges: Record<string, [number, number]>, count: number) => {
    const start = async () => {
      await rpc("variants.create", { project, version: v.id, ranges, count });
      setGallery(true);
    };
    allowed(a.model, start);
  };
  const duplicate = async (v: Version, name: string) => {
    try {
      const c = await rpc<{ asset: string; version: string; model: string }>("version.duplicate", { project, version: v.id, name });
      // The copy must be known before it is shown, or it would look deleted.
      setState(await rpc<ProjectState>("project.state", { project }));
      look({ kind: "version", asset: c.asset, version: c.version, glb: v.files.glb! });
      setSaid(t("duplicated", { model: c.model }));
    } catch (e) {
      p.onError(e as Error);
    }
  };
  const goOn = async (a: Asset, v: Version) => {
    try {
      const r = await rpc<{ kept: string | null }>("version.continue", { project, version: v.id });
      setSaid(t("continued", { n: v.number, model: a.model }) + (r.kept ? ` ${t("keptEdits", { file: r.kept })}` : ""));
    } catch (e) {
      p.onError(e as Error);
    }
  };
  /** Against where it came from, or else the current version. */
  const compareWith = (a: Asset, v: Version) => {
    const now = { asset: a.id, version: v.id };
    const origin = !v.parent && a.origin && state?.assets.some((x) => x.id === a.origin!.asset) ? { asset: a.origin.asset, version: a.origin.version } : null;
    const from = v.id !== a.current && !v.variant && a.current ? a.current : v.parent;
    setPair([origin ?? { asset: a.id, version: from ?? v.id }, now]);
  };
  useEffect(() => {
    if (!said) return;
    const id = setTimeout(() => setSaid(""), 9000);
    return () => clearTimeout(id);
  }, [said]);
  const measure = async () => {
    setDialog("storage");
    const u = await rpc<{ service: number | null }>("project.usage", { project }).catch(() => null);
    const s = viewer.current?.stats();
    if (u) setUsage(t("usageText", { g: bytes(s?.geometryBytes ?? 0), m: bytes(u.service) }) + (s?.software ? ` ${t("software")}.` : ""));
  };

  if (!state) return <main class="welcome">{!online && <p>{t("offline")}</p>}</main>;
  const work = running(state);
  const now = work[work.length - 1];
  const asset = shown && shown.kind !== "file" ? state.assets.find((a) => a.id === shown.asset) : undefined;
  const version = seen && asset?.version?.id === seen ? asset.version : null;
  const savePicture = async () => {
    try {
      setSaid(t("pictureSaved", { file: await rpc<string>("picture.save", { project, version: seen, picture: viewer.current!.still(2048) }) }));
    } catch (e) {
      p.onError(e as Error);
    }
  };
  const showVersion = (a: Asset, v: Version) => look({ kind: "version", asset: a.id, version: v.id, glb: v.files.glb! });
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
          onFile={(m) => (m.modified ? look(outside(m)) : m.built && look({ kind: "file", path: m.built, glb: m.built }))}
          onBuild={build}
        />
        <PartList parts={parts} selected={selected} hidden={hidden}
          locked={asset ? (asset.locked ?? []) : null}
          onLocked={(k) => rpc("asset.lock", { project, asset: asset!.id, parts: k }).catch(p.onError)}
          onSelect={setSelected}
          onHidden={setHidden}
        />
      </aside>
      {pair ? (
        <Compare state={state} a={pair[0]} b={pair[1]} onPick={(a, b) => setPair([a, b])} onClose={closePair} onError={p.onError} />
      ) : (
        <>
          <Viewport
            project={project}
            shown={shown}
            selected={selected}
            hidden={hidden}
            pin={pin}
            ortho={ortho}
            onOrtho={setOrtho}
            onPicture={seen ? savePicture : null}
            tools={seen && !asset?.model.endsWith(".geo") && character && (
              <Overlay
                key={asset?.id}
                project={project}
                version={seen}
                reference={character.reference}
                viewer={viewer.current}
                canEdit={!!version}
                onOrtho={() => setOrtho(true)}
                onCalibrate={(view) => setCalibrating({ view })}
                onError={p.onError}
              />
            )}
            onSelect={(k, point) => {
              if (pin === "placing" && !point) return k === null && setPin(null);
              if (pin === "placing") setPin(point!);
              setSelected(k);
            }}
            onParts={(x) => (shown?.kind === "trial" && shown.body ? undefined : setParts(x))}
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
              onVersion={showVersion}
              tools={(a, v) => (
                  <Adjust
                    key={v.id}
                    project={project}
                    asset={a}
                    version={v}
                    character={seen === v.id ? character : null}
                    part={selected}
                    canBuild={state.permissions.build}
                    onAllowed={(work) => allowed(a.model, work)}
                    onTrial={(r) => tryOut(a, v, r)}
                    onTint={(c) => viewer.current?.setTints(c)}
                    onRow={(y) => viewer.current?.setRuler(y)}
                    onAsk={(text) => setDraft({ text })}
                    onKept={() => setLive(true)}
                    onError={p.onError}
                  />
              )}
              onCompare={compareWith}
              onDuplicate={(asset, version) => setTask({ kind: "copy", asset, version })}
              onContinue={(asset, version) => setTask({ kind: "continue", asset, version })}
              onQuality={(asset, version) => setTask({ kind: "quality", asset, version })}
              onExport={(asset, version) => setTask({ kind: "export", asset, version })}
              onVariants={(asset, version) => setTask({ kind: "variants", asset, version })}
              onGallery={() => setGallery(true)}
              onOrigin={(id) => {
                const from = state.assets.find((a) => a.id === id);
                if (from) look(versionOf(from));
              }}
              onIsolate={(k) => setHidden(new Set(parts.map((x) => x.key).filter((x) => x !== k)))}
              onError={p.onError}
            />
            {state.permissions.build && (
              <button type="button" class="link revoke" onClick={() => rpc("project.permit", { project, permission: "build", allow: false }).then(() => setState({ ...state, permissions: { build: false } }), p.onError)}>
                {t("revoke")}
              </button>
            )}
          </aside>
        </>
      )}
      <Chat
        state={state}
        hidden={!!pair}
        subject={asset?.name ?? (shown?.kind === "file" ? shown.path.split("/").pop()! : null)}
        version={shown?.kind === "version" || shown?.kind === "trial" ? shown.version : (asset?.current ?? null)}
        file={shown?.kind === "file" ? shown.path : null}
        part={selected}
        single={parts.length === 1}
        pin={pin}
        draft={draft}
        onPin={setPin}
        onPart={setSelected}
        picture={() => viewer.current?.picture(880, getComputedStyle(document.documentElement).getPropertyValue("--ground").trim()) ?? null}
        onRefresh={() => rpc<ProjectState>("project.state", { project }).then(setState, () => {})}
        onResult={(r: Request) => {
          const made = state.assets.find((a) => a.id === r.result_asset);
          if (r.version) setPair([{ asset: r.asset!, version: r.version }, { asset: r.result_asset!, version: r.result_version! }]);
          else if (made) look(versionOf(made));
        }}
        onError={p.onError}
      />
      {gallery && !pair && asset && !activity && (
        <Gallery
          state={state}
          asset={asset}
          shown={shown?.kind === "version" ? shown.version : null}
          onShow={(v) => showVersion(asset, v)}
          onCompare={(v) => compareWith(asset, v)}
          onClose={() => setGallery(false)}
          onError={p.onError}
        />
      )}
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
      {task?.kind === "copy" && (
        <NameDialog
          title={t("duplicateTitle", { name: task.asset.name, n: task.version.number })}
          text={t("duplicateText")}
          value={t("copyName", { name: task.asset.name })}
          action={t("duplicate")}
          onYes={(name) => duplicate(task.version, name)}
          onClose={() => setTask(null)}
        />
      )}
      {task?.kind === "continue" && (
        <Confirm title={t("continueTitle", { n: task.version.number })} text={t("continueText", { model: task.asset.model })} action={t("continue")} onYes={() => goOn(task.asset, task.version)} onClose={() => setTask(null)} />
      )}
      {task?.kind === "quality" && (
        <QualityDialog project={project} asset={task.asset} version={task.version} onExport={() => setTask({ ...task, kind: "export" })} onClose={() => setTask((x) => (x?.kind === "quality" ? null : x))} onError={p.onError} />
      )}
      {task?.kind === "export" && (
        <ExportDialog project={project} asset={task.asset} version={task.version} onAllowed={(work) => allowed(task.asset.model, async () => work())} onClose={() => setTask(null)} onError={p.onError} />
      )}
      {task?.kind === "variants" && (
        <VariantsDialog project={project} asset={task.asset} version={task.version} onStart={(r, n) => vary(task.asset, task.version, r, n)} onClose={() => setTask(null)} onError={p.onError} />
      )}
      {calibrating && asset && version && character && (
        <Calibrate
          project={project}
          asset={asset}
          version={version}
          reference={character.reference}
          view={calibrating.view}
          height={character.measures.find((k) => k.name === "body.height")?.value ?? version.size_m?.height ?? 1.7}
          onAllowed={(work) => allowed(asset.model, work)}
          onSaved={() => {
            setLive(true);
            setSaid(t("referenceSaved"));
          }}
          onClose={() => setCalibrating(null)}
          onError={p.onError}
        />
      )}
      {said && (
        <p class="toast calm" role="status">
          {said}
        </p>
      )}
    </div>
  );
}
