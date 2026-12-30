/** Values of a version, tried live. */
import { useEffect, useMemo, useRef, useState } from "preact/hooks";
import { rpc } from "./api";
import { Body, Colors } from "./figure";
import { meters, t } from "./i18n";
import { Materials } from "./materials";
import { hex, lookup, touches } from "./parts";
import type { Asset, BodyTrial, Character, Knob, Report, Texture, Trial, Version } from "./types";
import { CopyButton, Fold } from "./ui";
import { Value } from "./value";

/** Which parts each value changes, by version. A version never changes, so neither does this. */
const influences = new Map<string, Record<string, string[]>>();
const PAUSE = 180;
const FEW = 8;

export function Adjust(p: {
  project: string;
  asset: Asset;
  version: Version;
  character: Character | null;
  part: string | null;
  canBuild: boolean;
  /** Runs the work now, or after the user allowed builds. */
  onAllowed(work: () => Promise<void>): void;
  onTrial(t: Trial | BodyTrial | null): void;
  /** Colors of materials that need no build to be seen. */
  onTint(colors: Record<string, string>): void;
  onRow(y: number | null): void;
  onAsk(text: string): void;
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
  const measures = p.character?.measures ?? [];
  const colored = (e: Record<string, number>) => Object.entries(e).filter(([k]) => measures.some((m) => m.name === k && m.group === "color"));
  /** The next body to show, while one is being made. */
  const wish = useRef<{ values: Record<string, number>; look: Record<string, Texture> | null; done: boolean } | null>(null);
  const walking = useRef(false);

  useEffect(() => {
    let live = true;
    rpc<Knob[]>("version.knobs", { project, version: version.id }).then((k) => live && setKnobs(k.filter((x) => x.editable)), p.onError);
    rpc<Report>("version.report", { project, version: version.id }).then((r) => live && setReport(r), p.onError);
    return () => {
      live = false;
      turn.current++;
      wish.current = null;
      clearTimeout(timer.current);
      p.onTrial(null);
      p.onTint({});
      p.onRow(null);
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
  /** The body follows the slider. The clothes are made again when it is released. */
  const walk = async () => {
    if (walking.current) return;
    walking.current = true;
    while (wish.current) {
      const { values, look, done } = wish.current;
      wish.current = null;
      const mine = ++turn.current;
      setBusy(true);
      setTrial(null);
      try {
        const r = await rpc<BodyTrial>("version.try", { project, version: version.id, values, body: true });
        if (mine !== turn.current) continue;
        setProblem("");
        p.onTrial(r);
        if (done && !wish.current) void run(values, look);
      } catch (e) {
        if (mine !== turn.current) continue;
        setBusy(false);
        if ((e as { code?: string }).code !== "superseded") setProblem((e as Error).message);
      }
    }
    walking.current = false;
  };
  const reset = () => {
    turn.current++;
    wish.current = null;
    clearTimeout(timer.current);
    setEdits({});
    setTextures(null);
    setTrial(null);
    setBusy(false);
    setProblem("");
    p.onTrial(null);
    rpc("version.try_stop", { project }).catch(() => {});
  };
  // Never the edits of an older drawing of this panel: a slider can move faster than it.
  const latest = useRef(edits);
  latest.current = edits;
  const change = (k: Knob, v: number, done: boolean) => {
    if (!Number.isFinite(v)) return;
    const next = { ...latest.current, [k.name]: k.whole ? Math.round(v) : v };
    if (next[k.name] === k.value) delete next[k.name];
    again(next, textures, k.group === "body" ? done : null);
  };
  useEffect(() => p.onTint(Object.fromEntries(colored(edits).map(([k, v]) => [k.split(".")[1]!, hex(v)]))), [edits]);
  /** Colors of the script are shown at once; everything else is built. */
  const light = (e: Record<string, number>, look: object | null) => !look && colored(e).length === Object.keys(e).length;
  /** `released` is null for what is not a body measure. */
  const again = (next: Record<string, number>, look: Record<string, Texture> | null, released: boolean | null = null) => {
    if (!Object.keys(next).length && !look) return reset();
    latest.current = next;
    setEdits(next);
    setTextures(look);
    clearTimeout(timer.current);
    if (light(next, look)) {
      if (light(edits, textures) && Object.keys(edits).length) return;
      turn.current++;
      wish.current = null;
      setTrial(null);
      setBusy(false);
      setProblem("");
      return p.onTrial(null);
    }
    if (released !== null) {
      wish.current = { values: next, look, done: released };
      return p.onAllowed(walk);
    }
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
  const row = (k: Knob) => <Value key={k.name} knob={k} value={edits[k.name] ?? k.value} onChange={(v, done) => change(k, v, done)} />;
  const changed = Object.keys(edits).length > 0 || !!textures;
  const instant = changed && light(edits, textures);
  const figure = {
    measures,
    edits,
    material: p.part ? p.part.slice(p.part.lastIndexOf("/") + 1) : null,
    busy: busy && Object.keys(edits).some((k) => measures.some((m) => m.name === k && m.group === "body")),
    onChange: change,
    onRow: p.onRow,
    onAsk: p.onAsk,
  };
  const moved = trial && [...trial.changed, ...trial.added, ...trial.removed];
  return (
    <>
    <Body {...figure} />
    <Colors {...figure} />
    {!knobs.length ? p.character && !measures.length && <NoValues model={asset.model} onError={p.onError} /> : <Fold id="values" class="adjust" title={<>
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
      {busy && !trial && <p class="hint">{t(figure.busy ? "dressing" : "trying")}</p>}
      {problem && <p class="warn" role="alert">{t("tryFailed", { e: problem })}</p>}
      {problem && (
        <button type="button" class="link" onClick={() => p.onAsk(t("askValues", { values: Object.entries(edits).map(([k, v]) => `${k} = ${measures.find((m) => m.name === k)?.color ? hex(v) : Number(v.toFixed(5))}`).join(", "), e: problem.split("\n")[0] }))}>
          {t("askAgentFix")}
        </button>
      )}
      {changed && trial && !problem && (
        <p class="hint" role="status">
          {moved!.length ? t("tryChanges", { parts: moved!.slice(0, 6).join(", ") + (moved!.length > 6 ? "…" : "") }) : t("tryNothing")} {meters(trial.size_m)}
        </p>
      )}
      {changed && !!trial?.broken_locks.length && <p class="warn">{t("tryLocks", { parts: trial.broken_locks.join(", ") })}</p>}
      {changed && (
        <div class="actions">
          <button type="button" class="primary" disabled={busy || !!problem || !(trial || instant) || version.id !== asset.current} onClick={keep}>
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

function NoValues(p: { model: string; onError(e: Error): void }) {
  return (
    <Fold id="values" title={t("values")}>
      <p class="hint">{t("noValues")}</p>
      <CopyButton text={`Using GeoMeshy, expose in ${p.model} the few numbers and colors I may want to adjust as top-level constants, such as const HEIGHT = 1.8; or const CLOTH = 0x316C71;. Do not change how the model looks. Then build it.`} label={t("copyForAgent")} onError={p.onError} />
    </Fold>
  );
}
