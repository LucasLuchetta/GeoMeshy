/** Values of a version, tried live. */
import { useEffect, useMemo, useRef, useState } from "preact/hooks";
import { rpc } from "./api";
import { meters, t } from "./i18n";
import { Materials } from "./materials";
import { hex, limits, lookup, touches } from "./parts";
import type { Asset, Knob, Report, Texture, Trial, Version } from "./types";
import { CopyButton, Fold } from "./ui";

/** Which parts each value changes, by version. A version never changes, so neither does this. */
const influences = new Map<string, Record<string, string[]>>();
const PAUSE = 180;
const FEW = 8;

export function Adjust(p: {
  project: string;
  asset: Asset;
  version: Version;
  part: string | null;
  canBuild: boolean;
  /** Runs the work now, or after the user allowed builds. */
  onAllowed(work: () => Promise<void>): void;
  onTrial(t: Trial | null): void;
  onKept(): void;
  onError(e: Error): void;
}) {
  const { project, asset, version } = p;
  const [knobs, setKnobs] = useState<Knob[]>([]);
  const [edits, setEdits] = useState<Record<string, number>>({});
  const [report, setReport] = useState<Report | null>(null);
  /** Materials of every part, once one of them was changed. */
  const [textures, setTextures] = useState<Record<string, Texture> | null>(null);
  const [trial, setTrial] = useState<Trial | null>(null);
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState("");
  const [map, setMap] = useState<Record<string, string[]> | null>(influences.get(version.id) ?? null);
  const timer = useRef(0);
  const turn = useRef(0);

  useEffect(() => {
    let live = true;
    rpc<Knob[]>("version.knobs", { project, version: version.id }).then((k) => live && setKnobs(k.filter((x) => x.editable)), p.onError);
    rpc<Report>("version.report", { project, version: version.id }).then((r) => live && setReport(r), p.onError);
    return () => {
      live = false;
      turn.current++;
      clearTimeout(timer.current);
      p.onTrial(null);
      rpc("version.try_stop", { project }).catch(() => {});
    };
  }, [project, version.id]);

  // Only when it helps: a part is selected and there is something to sort.
  const wanted = !!p.part && p.canBuild && knobs.length > 1 && !map;
  useEffect(() => {
    if (!wanted) return;
    let live = true;
    rpc<Record<string, string[]>>("version.influence", { project, version: version.id }).then(
      (m) => {
        influences.set(version.id, m);
        if (live) setMap(m);
      },
      () => live && setMap({}),
    );
    return () => {
      live = false;
    };
  }, [wanted, version.id]);

  const run = async (values: Record<string, number>, textures: Record<string, Texture> | null) => {
    const mine = ++turn.current;
    setBusy(true);
    try {
      const r = await rpc<Trial>("version.try", { project, version: version.id, values, ...(textures && { textures }) });
      if (mine !== turn.current) return;
      setTrial(r);
      setProblem("");
      p.onTrial(r);
    } catch (e) {
      if (mine !== turn.current) return;
      if ((e as { code?: string }).code !== "superseded") setProblem((e as Error).message);
    }
    if (mine === turn.current) setBusy(false);
  };
  const reset = () => {
    turn.current++;
    clearTimeout(timer.current);
    setEdits({});
    setTextures(null);
    setTrial(null);
    setBusy(false);
    setProblem("");
    p.onTrial(null);
    rpc("version.try_stop", { project }).catch(() => {});
  };
  const change = (k: Knob, v: number) => {
    if (!Number.isFinite(v)) return;
    const next = { ...edits, [k.name]: k.whole ? Math.round(v) : v };
    if (next[k.name] === k.value) delete next[k.name];
    again(next, textures);
  };
  const again = (next: Record<string, number>, look: Record<string, Texture> | null) => {
    if (!Object.keys(next).length && !look) return reset();
    setEdits(next);
    setTextures(look);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => p.onAllowed(() => run(next, look)), PAUSE) as unknown as number;
  };
  // The report says `object/material` even when both have one name, and so must the model:
  // the object name alone would cover all its materials.
  const components = report?.quality?.components;
  const layer = p.part && components && !components[p.part] && lookup(components, p.part) ? `${p.part}/${p.part}` : p.part;
  const looks = textures ?? report?.textures ?? {};
  const entry = layer && (looks[layer] ? layer : Object.keys(looks).filter((k) => layer.startsWith(`${k}/`)).sort((a, b) => b.length - a.length)[0]);
  const paint = (v: Texture | null) => {
    const { [v ? layer! : entry!]: _, ...rest } = looks;
    const next = v ? { ...rest, [layer!]: v } : rest;
    const sorted = (x: object) => JSON.stringify(Object.entries(x).sort());
    again(edits, sorted(next) === sorted(report?.textures ?? {}) ? null : next);
  };
  const keep = async () => {
    try {
      await rpc("version.adjust", { project, version: version.id, values: edits, ...(textures && { textures }) });
      reset();
      p.onKept();
    } catch (e) {
      p.onError(e as Error);
    }
  };

  const [mine, others] = useMemo(() => {
    if (!p.part || !map) return [knobs, []];
    // A value nobody could measure is not hidden among "the others".
    const near = knobs.filter((k) => !map[k.name] || touches(map[k.name]!, p.part!));
    return [near, knobs.filter((k) => !near.includes(k))];
  }, [knobs, map, p.part]);
  const row = (k: Knob) => <Value key={k.name} knob={k} value={edits[k.name] ?? k.value} onChange={(v) => change(k, v)} />;
  const changed = Object.keys(edits).length > 0 || !!textures;
  const moved = trial && [...trial.changed, ...trial.added, ...trial.removed];
  return (
    <>
    {!knobs.length ? <NoValues model={asset.model} onError={p.onError} /> : <Fold id="values" class="adjust" title={<>
        {t("values")}
        {busy && <span class="dot busy" role="status" aria-label={t("trying")} />}
        {wanted && <span class="note">{t("measuring")}</span>}
      </>}>
      {p.part && map && mine.length === 0 && <p class="hint">{t("noValueHere")}</p>}
      {mine.slice(0, FEW).map(row)}
      {mine.length > FEW && (
        <details>
          <summary>{t("moreValues", { n: mine.length - FEW })}</summary>
          {mine.slice(FEW).map(row)}
        </details>
      )}
      {others.length > 0 && (
        <details>
          <summary>{t("otherValues", { n: others.length })}</summary>
          {others.map(row)}
        </details>
      )}
    </Fold>}
    {report && (asset.model.endsWith(".geo") ? (
      <Fold id="materials" title={t("library")}>
        <p class="hint">{t("materialGeo")}</p>
      </Fold>
    ) : (
      <Materials project={project} part={layer} value={entry ? looks[entry]! : null} shared={entry && entry !== layer ? entry : null} onChange={paint} onError={p.onError} />
    ))}
    {changed && <section class="trial">
      {busy && !trial && <p class="hint">{t("trying")}</p>}
      {problem && <p class="warn" role="alert">{t("tryFailed", { e: problem })}</p>}
      {changed && trial && !problem && (
        <p class="hint" role="status">
          {moved!.length ? t("tryChanges", { parts: moved!.slice(0, 6).join(", ") + (moved!.length > 6 ? "…" : "") }) : t("tryNothing")} {meters(trial.size_m)}
        </p>
      )}
      {changed && !!trial?.broken_locks.length && <p class="warn">{t("tryLocks", { parts: trial.broken_locks.join(", ") })}</p>}
      {changed && (
        <div class="actions">
          <button type="button" class="primary" disabled={busy || !!problem || !trial || version.id !== asset.current} onClick={keep}>
            {t("keepValues")}
          </button>
          <button type="button" onClick={reset}>
            {t("discard")}
          </button>
        </div>
      )}
      {changed && version.id !== asset.current && <p class="hint">{t("tryOld")}</p>}
    </section>}
    </>
  );
}

function Value({ knob: k, value, onChange }: { knob: Knob; value: number; onChange(v: number): void }) {
  const [lo, hi] = limits(k);
  const [text, setText] = useState<string | null>(null);
  const id = `value-${k.name}`;
  const step = k.whole ? 1 : Number(((hi - lo) / 200).toPrecision(1));
  return (
    <div class={value === k.value ? "value" : "value edited"}>
      <label for={id}>{k.name}</label>
      {k.color ? (
        <input id={id} type="color" value={hex(value)} onInput={(e) => onChange(parseInt(e.currentTarget.value.slice(1), 16))} />
      ) : (
        <>
          <input type="range" aria-label={k.name} min={Math.min(lo, value)} max={Math.max(hi, value)} step={step} value={value} onInput={(e) => onChange(Number(e.currentTarget.value))} />
          <input
            id={id}
            inputMode="decimal"
            value={text ?? String(Number(value.toFixed(5)))}
            onInput={(e) => setText(e.currentTarget.value)}
            onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
            onBlur={() => {
              if (text?.trim()) onChange(Number(text.replace(",", ".")));
              setText(null);
            }}
          />
        </>
      )}
    </div>
  );
}

function NoValues(p: { model: string; onError(e: Error): void }) {
  return (
    <Fold id="values" title={t("values")}>
      <p class="hint">{t("noValues")}</p>
      <CopyButton text={`Using GeoMeshy, expose in ${p.model} the few numbers and colors I may want to adjust as top-level constants, such as const HEIGHT = 1.8; or const CLOTH = 0x316C71;. Do not change how the model looks. Then build it.`} label={t("copyForAgent")} onError={p.onError} />
    </Fold>
  );
}
