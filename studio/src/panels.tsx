/** Left and right panels and the activity list. */
import { Fragment, type ComponentChildren } from "preact";
import { useEffect, useMemo, useState } from "preact/hooks";
import { rpc } from "./api";
import { meters, number, t, when } from "./i18n";
import { hex, lookup } from "./parts";
import type { Shown } from "./shown";
import type { Asset, ModelFile, Operation, ProjectState, Report, Validation, Version } from "./types";
import { tree, type Folder } from "./tree";
import { Fold, IconButton } from "./ui";
import type { PartInfo } from "./viewer";

const MOST_PARTS = 300;

export function AssetList(p: {
  state: ProjectState;
  models: ModelFile[];
  shown: Shown | null;
  canBuild: boolean;
  onAsset(a: Asset): void;
  onFile(m: ModelFile): void;
  onBuild(model: string): void;
}) {
  const groups = useMemo(() => {
    const g = new Map<string, Asset[]>();
    for (const a of p.state.assets) g.set(a.category, [...(g.get(a.category) ?? []), a]);
    return [...g].sort((a, b) => (a[0] === "" ? 1 : b[0] === "" ? -1 : a[0].localeCompare(b[0])));
  }, [p.state.assets]);
  const known = new Set(p.state.assets.map((a) => a.model));
  const files = p.models.filter((m) => !known.has(m.path));
  const busy = new Set(p.state.operations.filter((o) => o.state === "running" || o.state === "queued").map((o) => o.model));
  const shownAsset = p.shown && p.shown.kind !== "file" ? p.shown.asset : null;
  const row = (m: ModelFile) => (
    <li key={m.path} class={p.shown?.kind === "file" && p.shown.path === (m.built ?? m.path) ? "row on" : "row"}>
      <button type="button" class="main" title={m.path} disabled={!m.built && !m.modified} onClick={() => p.onFile(m)}>
        <span class={busy.has(m.path) ? "dot busy" : "dot none"} />
        <span class="name">{m.path.split("/").pop()}</span>
      </button>
      {p.canBuild && !m.modified && <IconButton icon="play" label={t("build")} onClick={() => p.onBuild(m.path)} />}
    </li>
  );
  return (
    <>
    <Fold id="assets" class="assets" title={t("assets")}>
      {p.state.assets.length === 0 && <p class="hint">{t("noAssets")}</p>}
      {groups.map(([name, assets]) => (
        <div>
          {(name || groups.length > 1) && <h3>{name || t("noCategory")}</h3>}
          <ul>
            {assets.map((a) => (
              <li class={a.id === shownAsset ? "row on" : "row"}>
                <button type="button" class="main" title={a.model} onClick={() => p.onAsset(a)}>
                  <Dot v={a.version?.validation} busy={busy.has(a.model)} />
                  <span class="name">{a.name}</span>
                  <span class="note">v{a.version?.number ?? 0}</span>
                </button>
                {p.canBuild && <IconButton icon="play" label={t("build")} onClick={() => p.onBuild(a.model)} />}
              </li>
            ))}
          </ul>
        </div>
      ))}
    </Fold>
    <Fold id="files" class="assets" hidden={files.length === 0 && p.state.assets.length > 0} title={<>{t("files")} <span class="note">{files.length}</span></>}>
      {files.length === 0 && <p class="hint">{t("noFiles")}</p>}
      <FolderItems folder={tree(files)} row={row} />
    </Fold>
    </>
  );
}

/** Subfolders start open and can be closed one by one. */
function FolderItems(p: { folder: Folder; row(m: ModelFile): ComponentChildren }) {
  return (
    <ul>
      {p.folder.folders.map((f) => (
        <li key={f.path} class="folder">
          <details open>
            <summary title={f.path}>{f.name}</summary>
            <FolderItems folder={f} row={p.row} />
          </details>
        </li>
      ))}
      {p.folder.files.map(p.row)}
    </ul>
  );
}

function Dot({ v, busy }: { v: Validation | undefined; busy: boolean }) {
  const s = busy ? "busy" : (v?.state ?? "none");
  return <span class={`dot ${s}`} title={busy ? t("building") : v ? t(v.state) : ""} />;
}

export function PartList(p: { parts: PartInfo[]; selected: string | null; hidden: Set<string>; locked: string[] | null; onLocked(parts: string[]): void; onSelect(k: string | null): void; onHidden(h: Set<string>): void }) {
  const [filter, setFilter] = useState("");
  const matching = p.parts.filter((x) => x.key.toLowerCase().includes(filter.trim().toLowerCase()));
  const list = matching.slice(0, MOST_PARTS);
  const toggle = (k: string) => {
    const h = new Set(p.hidden);
    if (!h.delete(k)) h.add(k);
    p.onHidden(h);
  };
  return (
    <Fold
      id="parts"
      class="parts"
      title={<>{t("parts")} {p.parts.length > 0 && <span class="note">{p.parts.length}</span>}</>}
      action={
        p.hidden.size > 0 && (
          <button type="button" class="link" onClick={() => p.onHidden(new Set())}>
            {t("showAll")}
          </button>
        )
      }
    >
      {p.parts.length === 0 && <p class="hint">{t("noParts")}</p>}
      {p.parts.length > 12 && <input type="search" placeholder={t("filter")} aria-label={t("filter")} value={filter} onInput={(e) => setFilter(e.currentTarget.value)} />}
      <ul>
        {list.map((x) => {
          const off = p.hidden.has(x.key);
          const held = p.locked?.includes(x.key) ?? false;
          return (
            <li key={x.key} class={`row ${x.key === p.selected ? "on" : ""} ${off ? "off" : ""}`}>
              <button type="button" class="main" onClick={() => p.onSelect(x.key === p.selected ? null : x.key)}>
                <span class="swatch" style={{ background: x.material.color }} />
                <span class="name">{x.key}</span>
                <span class="note">{number(x.triangles)}</span>
              </button>
              {p.locked && (
                <IconButton
                  icon={held ? "lock" : "unlock"}
                  label={t(held ? "unlock" : "lock")}
                  on={held}
                  class={held ? "lock stay" : "lock"}
                  onClick={() => p.onLocked(held ? p.locked!.filter((k) => k !== x.key) : [...p.locked!, x.key])}
                />
              )}
              <IconButton icon={off ? "eyeOff" : "eye"} label={t(off ? "show" : "hide")} class={off ? "stay" : ""} onClick={() => toggle(x.key)} />
            </li>
          );
        })}
      </ul>
      {matching.length > list.length && <p class="hint">{t("more", { n: matching.length - list.length })}</p>}
    </Fold>
  );
}

/** Saves on Enter or when the field loses focus. */
function Field(p: { label: string; value: string; placeholder?: string; list?: string[]; onSave(v: string): void }) {
  const [v, setV] = useState(p.value);
  useEffect(() => setV(p.value), [p.value]);
  const id = `field-${p.label}`;
  return (
    <>
      <dt>
        <label for={id}>{p.label}</label>
      </dt>
      <dd>
        <input
          id={id}
          value={v}
          maxLength={80}
          placeholder={p.placeholder}
          list={p.list ? `${id}-list` : undefined}
          onInput={(e) => setV(e.currentTarget.value)}
          onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
          onBlur={() => v.trim() !== p.value && p.onSave(v)}
        />
        {p.list && (
          <datalist id={`${id}-list`}>
            {p.list.map((x) => (
              <option value={x} />
            ))}
          </datalist>
        )}
      </dd>
    </>
  );
}

export function Inspector(p: {
  state: ProjectState;
  shown: Shown | null;
  part: PartInfo | null;
  onVersion(a: Asset, v: Version): void;
  /** Tools for the version on screen. */
  tools(a: Asset, v: Version): ComponentChildren;
  onIsolate(key: string): void;
  onCompare(a: Asset, v: Version): void;
  onDuplicate(a: Asset, v: Version): void;
  onContinue(a: Asset, v: Version): void;
  onQuality(a: Asset, v: Version): void;
  onExport(a: Asset, v: Version): void;
  onVariants(a: Asset, v: Version): void;
  onGallery(): void;
  onOrigin(asset: string): void;
  onError(e: Error): void;
}) {
  const { state, shown } = p;
  const project = state.project.id;
  const asset = shown && shown.kind !== "file" ? state.assets.find((a) => a.id === shown.asset) : undefined;
  const [versions, setVersions] = useState<Version[]>([]);
  const [report, setReport] = useState<Report | null>(null);

  useEffect(() => {
    let live = true;
    if (!asset) setVersions([]);
    else rpc<Version[]>("asset.versions", { project, asset: asset.id }).then((v) => {
        if (!live) return;
        setVersions(v.reverse());
        // The old version on screen was deleted.
        if (shown?.kind === "version" && asset.version && !v.some((x) => x.id === shown.version)) p.onVersion(asset, asset.version);
      }, p.onError);
    return () => {
      live = false;
    };
  }, [project, asset?.id, asset?.modified]);

  const id = shown?.kind === "version" || shown?.kind === "trial" ? shown.version : null;
  useEffect(() => {
    let live = true;
    setReport(null);
    if (id) rpc<Report>("version.report", { project, version: id }).then((r) => live && setReport(r), p.onError);
    return () => {
      live = false;
    };
  }, [project, id]);

  const version = versions.find((v) => v.id === id) ?? (asset?.version?.id === id ? asset?.version : null);
  const facts = p.part ? lookup(report?.quality?.components, p.part.key) : undefined;
  const update = (change: object) => asset && rpc("asset.update", { project, asset: asset.id, ...change }).catch(p.onError);
  const categories = [...new Set(state.assets.map((a) => a.category).filter(Boolean))];
  const op = shown?.kind === "preview" ? state.operations.find((o) => o.id === shown.operation) : undefined;

  return (
    <>
      {op && (
        <section>
          <h2>{t("previewTitle")}</h2>
          <p class="hint">{t("previewText", { agent: op.agent.name })}</p>
        </section>
      )}
      {shown?.kind === "file" && (
        <section>
          <h2>{shown.outside ? shown.path.split("/").pop() : t("fileTitle")}</h2>
          <p class="hint">{t(shown.outside ? "outsideText" : "fileText")}</p>
        </section>
      )}
      {!shown && <p class="hint">{t("nothing")}</p>}
      {asset && version && (
        <section class="head">
          <h2>
            {asset.name} <span class="note">v{version.number}</span>
          </h2>
          <p class="hint">
            {t("trianglesOf", { n: number(version.triangles) })} · {meters(version.size_m)}
          </p>
          {version.note && <p>{version.note}</p>}
          {version.variant && <p class="hint">{t("variantOf", { n: version.variant.number })}</p>}
          {version.parameters && (
            <p class="hint">
              {Object.entries(version.parameters)
                .map(([k, x]) => (k.endsWith(".color") ? `${k}: ${hex(x.from)} → ${hex(x.to)}` : `${k}: ${number(x.from)} → ${number(x.to)}`))
                .join(", ")}
            </p>
          )}
          {version.broken_locks && <p class="warn">{t(version.id === asset.current ? "acceptedLocks" : "brokenLocks", { parts: version.broken_locks.join(", ") })}</p>}
          {version.conflict && version.id !== asset.current && <p class="warn">{t("conflict")}</p>}
          <div class="actions">
            {version.id !== asset.current && (
              <button type="button" class="primary" onClick={() => p.onContinue(asset, version)}>
                {t("continue")}
              </button>
            )}
            <button type="button" onClick={() => p.onCompare(asset, version)}>
              {t("compare")}
            </button>
            <button type="button" onClick={() => p.onExport(asset, version)}>
              {t("export")}
            </button>
          </div>
        </section>
      )}
      {asset && version && <Fragment key="tools">{p.tools(asset, version)}</Fragment>}
      {p.part && (
        <Fold
          key="part"
          id="part"
          closed
          title={<>{t("part")} <span class="note">{p.part.key}</span></>}
          action={
            <button type="button" class="link" onClick={() => p.onIsolate(p.part!.key)}>
              {t("isolate")}
            </button>
          }
        >
          <dl>
            <dt>{t("triangles")}</dt>
            <dd>{number(p.part.triangles)}</dd>
            {facts && (
              <>
                <dt>{t("size")}</dt>
                <dd>{meters(facts.size_m)}</dd>
                <dt>{t("pieces")}</dt>
                <dd>{number(facts.connected_components)}</dd>
                <dt>{t("openEdges")}</dt>
                <dd>{number(facts.open_edges)}</dd>
              </>
            )}
            {p.part.material.name && (
              <>
                <dt>{t("material")}</dt>
                <dd>{p.part.material.name}</dd>
              </>
            )}
            <dt>{t("color")}</dt>
            <dd>
              <span class="swatch" style={{ background: p.part.material.color }} /> {p.part.material.textured ? t("textured") : p.part.material.color}
            </dd>
            <dt>{t("metallic")}</dt>
            <dd>{p.part.material.mapped ? t("textured") : number(Math.round(p.part.material.metallic * 100) / 100)}</dd>
            <dt>{t("roughness")}</dt>
            <dd>{p.part.material.mapped ? t("textured") : number(Math.round(p.part.material.roughness * 100) / 100)}</dd>
          </dl>
        </Fold>
      )}
      {asset && versions.length > 0 && (
        <Fold
          key="versions"
          id="versions"
          title={<>{t("versions")} <span class="note">{versions.length}</span></>}
          action={
            versions.some((v) => v.variant) && (
              <button type="button" class="link" onClick={p.onGallery}>
                {t("gallery")}
              </button>
            )
          }
        >
          <ul>
            {versions.map((v) => (
              <li key={v.id} class={v.id === id ? "row on" : "row"}>
                <button type="button" class="main" onClick={() => p.onVersion(asset, v)}>
                  <Dot v={v.validation} busy={false} />
                  <span class="name">
                    v{v.number} {v.id === asset.current && <em>{t("current")}</em>} <em>{branch(v, versions, asset.current)}</em>
                  </span>
                  <span class="note">
                    {v.agent.name} · {when(v.created)}
                  </span>
                </button>
              </li>
            ))}
          </ul>
          {version && (
            <div class="actions">
              <button type="button" onClick={() => p.onVariants(asset, version)}>
                {t("makeAlternatives")}
              </button>
              <button type="button" onClick={() => p.onDuplicate(asset, version)}>
                {t("duplicate")}
              </button>
            </div>
          )}
        </Fold>
      )}
      {asset && version && <Checks v={version.validation} onQuality={() => p.onQuality(asset, version)} />}
      {asset && (
        <Fold key="details" id="details" closed title={t("details")}>
          <dl>
            <Field key={`${asset.id}n`} label={t("name")} value={asset.name} onSave={(name) => name.trim() && update({ name })} />
            <Field key={`${asset.id}c`} label={t("category")} value={asset.category} placeholder={t("noCategory")} list={categories} onSave={(category) => update({ category })} />
            <dt>{t("model")}</dt>
            <dd class="path">{asset.model}</dd>
            {asset.origin && (
              <>
                <dt>{t("origin")}</dt>
                <dd>
                  <button type="button" class="link" disabled={!state.assets.some((a) => a.id === asset.origin!.asset)} onClick={() => p.onOrigin(asset.origin!.asset)}>
                    {asset.origin.name} v{asset.origin.number}
                  </button>
                </dd>
              </>
            )}
          </dl>
        </Fold>
      )}
    </>
  );
}

/** Says where a version came from when it is not simply the one before it. */
function branch(v: Version, all: Version[], current: string | null): string {
  if (v.variant) return t("variantTag", { n: v.variant.number });
  if ((v.broken_locks || v.conflict) && v.id !== current) return t("asideTag");
  const from = all.find((x) => x.id === v.parent);
  return from && from.number !== v.number - 1 ? t("branchTag", { n: from.number }) : "";
}

function Checks({ v, onQuality }: { v: Validation; onQuality(): void }) {
  return (
    <Fold id="checks" closed title={<>{t("checks")} <span class="note"><Dot v={v} busy={false} /> {t(v.state)}</span></>}>
      <ul class="findings">
        {v.items.map((i) => (
          <li class={i.level}>{i.code === "engine" ? String(i.data.text) : t(`find.${i.code}`, { ...i.data, range: Array.isArray(i.data.range) ? i.data.range.join(" – ") : "" })}</li>
        ))}
      </ul>
      <p class="hint">{t("checksNote")}</p>
      <div class="actions">
        <button type="button" onClick={onQuality}>
          {t("quality")}
        </button>
      </div>
    </Fold>
  );
}

export function describe(o: Operation): string {
  const what = t(`op.${o.type}`);
  const state = o.state === "running" && o.stage ? t(`stage.${o.stage}`) : t(`state.${o.state}`);
  return `${what}${o.model ? ` ${o.model.split("/").pop()}` : ""}: ${state}`;
}

export function Activity(p: { state: ProjectState; onShow(o: Operation): void; onCancel(o: Operation): void; onClose(): void }) {
  return (
    <section class="activity" aria-label={t("activity")}>
      <h2>
        {t("activity")}
        <IconButton icon="close" label={t("close")} onClick={p.onClose} />
      </h2>
      <ul>
        {[...p.state.operations].reverse().map((o) => (
          <li key={o.id} class="row">
            <button type="button" class="main" onClick={() => p.onShow(o)}>
              <span class={`dot ${o.state}`} />
              <span class="name">
                {describe(o)}
                {o.error && o.state !== "cancelled" && <small>{o.error}</small>}
              </span>
              <span class="note">
                {o.agent.name} · {when(o.started)}
              </span>
            </button>
            {p.state.cancellable.includes(o.id) && <IconButton icon="close" label={t("cancel")} class="stay" onClick={() => p.onCancel(o)} />}
          </li>
        ))}
      </ul>
    </section>
  );
}

