/** Left and right panels and the activity list. */
import { useEffect, useMemo, useState } from "preact/hooks";
import { rpc } from "./api";
import { meters, number, t, when } from "./i18n";
import { lookup } from "./parts";
import type { Shown } from "./shown";
import type { Asset, ModelFile, Operation, ProjectState, Report, Validation, Version } from "./types";
import { IconButton } from "./ui";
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
  return (
    <section class="assets">
      <h2>{t("assets")}</h2>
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
      <details hidden={files.length === 0 && p.state.assets.length > 0} open={p.state.assets.length === 0}>
        <summary>
          {t("files")} <span class="note">{files.length}</span>
        </summary>
        {files.length === 0 && <p class="hint">{t("noFiles")}</p>}
        <ul>
          {files.map((m) => (
            <li class={p.shown?.kind === "file" && p.shown.path === m.built ? "row on" : "row"}>
              <button type="button" class="main" title={m.path} disabled={!m.built} onClick={() => p.onFile(m)}>
                <span class={busy.has(m.path) ? "dot busy" : "dot none"} />
                <span class="name">{m.path.split("/").pop()}</span>
                <span class="note dir">{m.path.split("/").slice(0, -1).pop()}</span>
              </button>
              {p.canBuild && <IconButton icon="play" label={t("build")} onClick={() => p.onBuild(m.path)} />}
            </li>
          ))}
        </ul>
      </details>
    </section>
  );
}

function Dot({ v, busy }: { v: Validation | undefined; busy: boolean }) {
  const s = busy ? "busy" : (v?.state ?? "none");
  return <span class={`dot ${s}`} title={busy ? t("building") : v ? t(v.state) : ""} />;
}

export function PartList(p: { parts: PartInfo[]; selected: string | null; hidden: Set<string>; onSelect(k: string | null): void; onHidden(h: Set<string>): void }) {
  const [filter, setFilter] = useState("");
  const matching = p.parts.filter((x) => x.key.toLowerCase().includes(filter.trim().toLowerCase()));
  const list = matching.slice(0, MOST_PARTS);
  const toggle = (k: string) => {
    const h = new Set(p.hidden);
    if (!h.delete(k)) h.add(k);
    p.onHidden(h);
  };
  return (
    <section class="parts">
      <h2>
        {t("parts")} {p.parts.length > 0 && <span class="note">{p.parts.length}</span>}
        {p.hidden.size > 0 && (
          <button type="button" class="link" onClick={() => p.onHidden(new Set())}>
            {t("showAll")}
          </button>
        )}
      </h2>
      {p.parts.length === 0 && <p class="hint">{t("noParts")}</p>}
      {p.parts.length > 12 && <input type="search" placeholder={t("filter")} aria-label={t("filter")} value={filter} onInput={(e) => setFilter(e.currentTarget.value)} />}
      <ul>
        {list.map((x) => {
          const off = p.hidden.has(x.key);
          return (
            <li key={x.key} class={`row ${x.key === p.selected ? "on" : ""} ${off ? "off" : ""}`}>
              <button type="button" class="main" onClick={() => p.onSelect(x.key === p.selected ? null : x.key)}>
                <span class="swatch" style={{ background: x.material.color }} />
                <span class="name">{x.key}</span>
                <span class="note">{number(x.triangles)}</span>
              </button>
              <IconButton icon={off ? "eyeOff" : "eye"} label={t(off ? "show" : "hide")} class={off ? "stay" : ""} onClick={() => toggle(x.key)} />
            </li>
          );
        })}
      </ul>
      {matching.length > list.length && <p class="hint">{t("more", { n: matching.length - list.length })}</p>}
    </section>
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
  onIsolate(key: string): void;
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

  const id = shown?.kind === "version" ? shown.version : null;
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
      {p.part && (
        <section>
          <h2>
            {t("part")}
            <button type="button" class="link" onClick={() => p.onIsolate(p.part!.key)}>
              {t("isolate")}
            </button>
          </h2>
          <p class="title">{p.part.key}</p>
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
            <dd>{number(Math.round(p.part.material.metallic * 100) / 100)}</dd>
            <dt>{t("roughness")}</dt>
            <dd>{number(Math.round(p.part.material.roughness * 100) / 100)}</dd>
          </dl>
        </section>
      )}
      {op && (
        <section>
          <h2>{t("previewTitle")}</h2>
          <p class="hint">{t("previewText", { agent: op.agent.name })}</p>
        </section>
      )}
      {shown?.kind === "file" && (
        <section>
          <h2>{t("fileTitle")}</h2>
          <p class="hint">{t("fileText")}</p>
        </section>
      )}
      {!shown && <p class="hint">{t("nothing")}</p>}
      {asset && (
        <section>
          <h2>{asset.name}</h2>
          <dl>
            <Field key={`${asset.id}n`} label={t("name")} value={asset.name} onSave={(name) => name.trim() && update({ name })} />
            <Field key={`${asset.id}c`} label={t("category")} value={asset.category} placeholder={t("noCategory")} list={categories} onSave={(category) => update({ category })} />
            <dt>{t("model")}</dt>
            <dd class="path">{asset.model}</dd>
            {version && (
              <>
                <dt>{t("triangles")}</dt>
                <dd>{number(version.triangles)}</dd>
                <dt>{t("size")}</dt>
                <dd>{meters(version.size_m)}</dd>
              </>
            )}
          </dl>
        </section>
      )}
      {version && <Checks v={version.validation} />}
      {asset && versions.length > 0 && (
        <section>
          <h2>
            {t("versions")} <span class="note">{versions.length}</span>
          </h2>
          <ul>
            {versions.map((v) => (
              <li key={v.id} class={v.id === id ? "row on" : "row"}>
                <button type="button" class="main" onClick={() => p.onVersion(asset, v)}>
                  <Dot v={v.validation} busy={false} />
                  <span class="name">
                    v{v.number} {v.id === asset.current && <em>{t("current")}</em>}
                  </span>
                  <span class="note">
                    {v.agent.name} · {when(v.created)}
                  </span>
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
    </>
  );
}

function Checks({ v }: { v: Validation }) {
  return (
    <section>
      <h2>{t("checks")}</h2>
      <p class={`verdict ${v.state}`}>
        <Dot v={v} busy={false} /> {t(v.state)}
      </p>
      <ul class="findings">
        {v.items.map((i) => (
          <li class={i.level}>{i.code === "engine" ? String(i.data.text) : t(`find.${i.code}`, { ...i.data, range: Array.isArray(i.data.range) ? i.data.range.join(" – ") : "" })}</li>
        ))}
      </ul>
      <p class="hint">{t("checksNote")}</p>
    </section>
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

