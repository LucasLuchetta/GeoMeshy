/** Alternatives of one version: choose what may change, then look at the results. */
import { useEffect, useState } from "preact/hooks";
import { blob, rpc } from "./api";
import { number, t } from "./i18n";
import type { Asset, Knob, Operation, ProjectState, Version } from "./types";
import { Dialog, IconButton } from "./ui";

interface Range {
  on: boolean;
  lo: string;
  hi: string;
}

/** A first guess of 20% around the default; the user sets the real limits. */
function guess(k: Knob): Range {
  const d = Math.abs(k.value) * 0.2 || 0.1;
  const f = (x: number) => String(k.whole ? Math.round(x) : Number(x.toPrecision(3)));
  return k.whole ? { on: false, lo: f(k.value - Math.max(1, d)), hi: f(k.value + Math.max(1, d)) } : { on: false, lo: f(k.value - d), hi: f(k.value + d) };
}

export function VariantsDialog(p: { project: string; asset: Asset; version: Version; onStart(ranges: Record<string, [number, number]>, count: number): void; onClose(): void; onError(e: Error): void }) {
  const [knobs, setKnobs] = useState<Knob[] | null>(null);
  const [ranges, setRanges] = useState<Record<string, Range>>({});
  const [count, setCount] = useState(4);
  const [copied, setCopied] = useState(false);
  const { asset, version } = p;
  useEffect(() => {
    rpc<Knob[]>("version.knobs", { project: p.project, version: version.id }).then((k) => {
      setKnobs(k);
      setRanges(Object.fromEntries(k.map((x) => [x.name, guess(x)])));
    }, p.onError);
  }, [version.id]);
  const usable = knobs?.filter((k) => k.editable && !k.color) ?? [];
  const chosen = usable.filter((k) => ranges[k.name]?.on);
  const limits = chosen.map((k): [string, [number, number]] => [k.name, [Number(ranges[k.name]!.lo), Number(ranges[k.name]!.hi)]]);
  const ready = limits.length > 0 && limits.every(([k, [lo, hi]]) => lo < hi && ranges[k]!.lo.trim() !== "" && ranges[k]!.hi.trim() !== "");
  const locked = asset.locked ?? [];
  const ask =
    `Using GeoMeshy, make 4 alternatives of ${asset.model} (version ${version.number}). For each one call duplicate_model with version="${version.id}", edit the new file and build it. ` +
    (locked.length ? `Keep these parts exactly as they are: ${locked.join(", ")}. ` : "") +
    "Vary: ";
  const set = (k: string, r: Partial<Range>) => setRanges((x) => ({ ...x, [k]: { ...x[k]!, ...r } }));
  return (
    <Dialog title={t("variantsOf", { name: asset.name, n: version.number })} onClose={p.onClose} wide>
      {knobs && usable.length > 0 && (
        <form
          onSubmit={(e) => {
            e.preventDefault();
            p.onStart(Object.fromEntries(limits), count);
            p.onClose();
          }}
        >
          <p class="hint">{t("variantsText")}</p>
          <table class="knobs">
            <thead>
              <tr>
                <th scope="col">{t("value")}</th>
                <th scope="col">{t("now")}</th>
                <th scope="col">{t("from")}</th>
                <th scope="col">{t("to")}</th>
              </tr>
            </thead>
            <tbody>
              {usable.map((k) => {
                const r = ranges[k.name] ?? guess(k);
                return (
                  <tr>
                    <td>
                      <label class="check">
                        <input type="checkbox" checked={r.on} onChange={(e) => set(k.name, { on: e.currentTarget.checked })} /> {k.name}
                      </label>
                    </td>
                    <td>{number(k.value)}</td>
                    {(["lo", "hi"] as const).map((side) => (
                      <td>
                        <input
                          type="number"
                          step={k.whole ? 1 : "any"}
                          aria-label={`${k.name}: ${t(side === "lo" ? "from" : "to")}`}
                          value={r[side]}
                          disabled={!r.on}
                          onInput={(e) => set(k.name, { [side]: e.currentTarget.value })}
                        />
                      </td>
                    ))}
                  </tr>
                );
              })}
            </tbody>
          </table>
          <p class="hint">{locked.length ? t("variantsLocked", { parts: locked.join(", ") }) : t("variantsNoLocks")}</p>
          <footer>
            <label class="check">
              {t("howMany")} <input type="number" min="1" max="12" value={count} onInput={(e) => setCount(Math.min(12, Math.max(1, Math.round(Number(e.currentTarget.value)) || 1)))} />
            </label>
            <span class="space" />
            <button type="submit" class="primary" disabled={!ready}>
              {t("makeVariants")}
            </button>
          </footer>
        </form>
      )}
      {knobs && (
        <>
          {usable.length === 0 && <p>{t("noKnobs")}</p>}
          <h3>{t("variantsAgent")}</h3>
          <div class="code">
            <pre>{ask}…</pre>
            <button type="button" onClick={() => navigator.clipboard.writeText(ask).then(() => setCopied(true), p.onError)}>
              {t(copied ? "copied" : "copy")}
            </button>
          </div>
        </>
      )}
    </Dialog>
  );
}

export const valuesText = (v: Record<string, number>) =>
  Object.entries(v)
    .map(([k, x]) => `${k} ${number(x)}`)
    .join(", ");

function Sheet(p: { project: string; id: string; alt: string }) {
  const [url, setUrl] = useState("");
  useEffect(() => {
    let made = "";
    let live = true;
    blob(p.project, "object", p.id).then(
      (d) => live && setUrl((made = URL.createObjectURL(new Blob([d], { type: "image/png" })))),
      () => {},
    );
    return () => {
      live = false;
      if (made) URL.revokeObjectURL(made);
    };
  }, [p.project, p.id]);
  return url ? <img src={url} alt={p.alt} /> : <span class="blank" />;
}

/** Pictures of every variant of an asset, newest set first. */
export function Gallery(p: { state: ProjectState; asset: Asset; shown: string | null; onShow(v: Version): void; onCompare(v: Version): void; onClose(): void; onError(e: Error): void }) {
  const [versions, setVersions] = useState<Version[]>([]);
  const project = p.state.project.id;
  useEffect(() => {
    rpc<Version[]>("asset.versions", { project, asset: p.asset.id }).then((v) => setVersions(v.filter((x) => x.variant).reverse()), p.onError);
  }, [project, p.asset.id, p.asset.modified]);
  const waiting = p.state.operations.filter((o: Operation) => o.type === "variant" && o.model === p.asset.model && (o.state === "queued" || o.state === "running")).length;
  return (
    <section class="activity gallery" aria-label={t("variants")}>
      <h2>
        {t("variants")}
        {waiting > 0 && (
          <span class="note">
            <span class="dot busy" /> {t("variantsWaiting", { n: waiting })}
          </span>
        )}
        <IconButton icon="close" label={t("close")} onClick={p.onClose} />
      </h2>
      <ul>
        {versions.map((v) => (
          <li key={v.id} class={v.id === p.shown ? "on" : ""}>
            <button type="button" class="main" onClick={() => p.onShow(v)}>
              {v.files.sheet && <Sheet project={project} id={v.files.sheet} alt={`v${v.number}`} />}
              <span>
                v{v.number} <span class="note">{valuesText(v.variant!.values)}</span>
              </span>
              {v.broken_locks && <span class="warn">{t("brokenLocks", { parts: v.broken_locks.join(", ") })}</span>}
            </button>
            <button type="button" class="link" onClick={() => p.onCompare(v)}>
              {t("compareOrigin")}
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
