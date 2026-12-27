/** What an engine would find in the files of a version, and writing them for a destination. */
import { useEffect, useState } from "preact/hooks";
import { rpc } from "./api";
import { bytes, number, t } from "./i18n";
import type { Asset, Exported, Found, Quality, Version } from "./types";
import { Dialog } from "./ui";

const PROFILES = ["godot", "unity", "unreal", "glb", "gltf", "obj", "stl"] as const;

const said = (i: Found) => {
  const d = i.data;
  const plain = d !== null && typeof d === "object" ? (d as Record<string, unknown>) : { n: d, what: d };
  const range = Array.isArray(plain.range) ? plain.range.join(" – ") : "";
  return i.code === "engine" ? String(plain.text) : t(`find.${i.code}`, { ...plain, range } as Record<string, string | number>);
};

function Findings({ q }: { q: Quality }) {
  const of = (l: string) => q.checks.flatMap((c) => c.items.filter((i) => i.level === l).map((i) => ({ i, c: c.id })));
  const names = (l: string) => q.checks.filter((c) => c.level === l).map((c) => t(`check.${c.id}`)).join(", ");
  return (
    <div class="quality">
      {(["error", "warning", "info"] as const).map((l) => {
        const list = of(l);
        return (
          <section key={l}>
            <h3>
              {t(`level.${l}`)} <span class="note">{list.length}</span>
            </h3>
            {list.length > 0 && (
              <ul class="findings">
                {list.map(({ i, c }) => (
                  <li class={l}>
                    <b>{t(`check.${c}`)}:</b> {said(i)}
                  </li>
                ))}
              </ul>
            )}
          </section>
        );
      })}
      <p>
        <b>{t("level.ok")}:</b> {names("ok") || "–"}
      </p>
      <p>
        <b>{t("level.na")}:</b> {names("na") || "–"}
      </p>
    </div>
  );
}

function Facts({ q }: { q: Quality }) {
  const f = q.facts;
  const rows: [string, string][] = [
    ["triangles", number(Number(f.triangles))],
    ["vertices", number(Number(f.vertices))],
    ["draw_calls", number(Number(f.draw_calls))],
    ["materials", number(Number(f.materials))],
    ["images", Number(f.images) ? `${f.images} (${f.largest_image} px)` : "0"],
    ["joints", number(Number(f.joints))],
    ["clips", f.clips.map((c) => `${c.name} ${c.seconds} s`).join(", ") || "0"],
    ["lods", f.lods.map((n) => number(n)).join(" → ") || "0"],
    ["collision", f.collision_triangles === undefined ? "–" : number(Number(f.collision_triangles))],
    ["bytes", bytes(Number(f.bytes))],
  ];
  return (
    <dl class="facts">
      {rows.map(([k, v]) => (
        <div key={k}>
          <dt>{t(`fact.${k}`)}</dt>
          <dd>{v}</dd>
        </div>
      ))}
    </dl>
  );
}

export function QualityDialog(p: { project: string; asset: Asset; version: Version; onExport(): void; onClose(): void; onError(e: Error): void }) {
  const [q, setQ] = useState<Quality | null>(null);
  useEffect(() => void rpc<Quality>("version.quality", { project: p.project, version: p.version.id }).then(setQ, p.onError), [p.version.id]);
  return (
    <Dialog title={`${t("quality")}: ${p.asset.name} v${p.version.number}`} onClose={p.onClose} wide>
      {!q ? (
        <p class="hint">{t("checking")}</p>
      ) : (
        <>
          <p class={`verdict ${q.state}`}>{t(`quality.${q.state}`)}</p>
          <Facts q={q} />
          <Findings q={q} />
          <p class="hint">{t("qualityNote")}</p>
          <div class="actions">
            <button type="button" class="primary" onClick={p.onExport}>
              {t("export")}
            </button>
          </div>
        </>
      )}
    </Dialog>
  );
}

export function ExportDialog(p: { project: string; asset: Asset; version: Version; onAllowed(work: () => void): void; onClose(): void; onError(e: Error): void }) {
  const base = p.asset.model.split("/").pop()!.replace(/\.\w+$/, "");
  const [profile, setProfile] = useState<(typeof PROFILES)[number]>("godot");
  const [folder, setFolder] = useState("");
  const [busy, setBusy] = useState(false);
  const [r, setR] = useState<Exported | null>(null);
  const [force, setForce] = useState(false);
  const target = folder.trim() || `exports/${base}/${profile}`;
  const run = (more: object = {}) => {
    const go = () => {
      setBusy(true);
      rpc<Exported>("version.export", { project: p.project, version: p.version.id, profile, folder, force, ...more })
        .then(setR, p.onError)
        .finally(() => setBusy(false));
    };
    // OBJ and STL are made from the mesh, so the script runs again.
    if (profile === "obj" || profile === "stl") p.onAllowed(go);
    else go();
  };
  const change = (f: () => void) => {
    f();
    setR(null);
    setForce(false);
  };
  return (
    <Dialog title={`${t("export")}: ${p.asset.name} v${p.version.number}`} onClose={p.onClose} wide>
      <div class="group tabs" role="group" aria-label={t("destination")}>
        {PROFILES.map((x) => (
          <button type="button" class="text" aria-pressed={x === profile} onClick={() => change(() => setProfile(x))}>
            {t(`profile.${x}`)}
          </button>
        ))}
      </div>
      <p class="hint">{t(`profileText.${profile}`)}</p>
      <label for="folder">{t("exportFolder")}</label>
      <input id="folder" value={folder} placeholder={`exports/${base}/${profile}`} spellcheck={false} onInput={(e) => change(() => setFolder(e.currentTarget.value))} />
      {!r && (
        <div class="actions">
          <button type="button" class="primary" disabled={busy} onClick={() => run()}>
            {t(busy ? "exporting" : "export")}
          </button>
        </div>
      )}
      {r?.state === "exported" && (
        <div role="status">
          <p class="verdict passed">{t("exported", { folder: r.folder! })}</p>
          <ul class="files">
            {r.files.map((f) => typeof f !== "string" && (
              <li>
                {f.file.split("/").pop()} <span class="note">{bytes(f.bytes)}</span>
              </li>
            ))}
          </ul>
        </div>
      )}
      {r?.state === "conflict" && (
        <div role="alert">
          <p>{t("exportConflict", { folder: target })}</p>
          <ul class="files">{r.files.map((f) => <li>{String(f).split("/").pop()}</li>)}</ul>
          <div class="actions">
            <button type="button" class="danger" disabled={busy} onClick={() => run({ overwrite: true })}>
              {t("replaceFiles")}
            </button>
          </div>
        </div>
      )}
      {r?.state === "failed" && (
        <div role="alert">
          <p class="verdict failed">{t("exportFailed")}</p>
          <label class="check">
            <input type="checkbox" checked={force} onChange={(e) => setForce(e.currentTarget.checked)} /> {t("exportAnyway")}
          </label>
          <div class="actions">
            <button type="button" disabled={!force || busy} onClick={() => run()}>
              {t("export")}
            </button>
          </div>
        </div>
      )}
      {r && <Findings q={r.report} />}
    </Dialog>
  );
}
