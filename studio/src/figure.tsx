/** Body measures and material colors that the script holds as plain numbers. */
import { sections, reach, type Row } from "./character";
import { t } from "./i18n";
import type { Knob } from "./types";
import { Fold, Icon } from "./ui";
import { Value } from "./value";

export interface FigureProps {
  measures: Knob[];
  edits: Record<string, number>;
  /** Material of the selected part. */
  material: string | null;
  /** Shows that the clothes are being made again. */
  busy: boolean;
  onChange(k: Knob, v: number, done: boolean): void;
  /** A height to point at on the model. */
  onRow(y: number | null): void;
  onAsk(text: string): void;
}

const last = (k: Knob) => k.name.slice(k.name.lastIndexOf(".") + 1);
const label = (k: Knob) => {
  const id = `measure.${last(k)}`;
  const text = t(id);
  return text === id ? last(k).replaceAll("_", " ") : text;
};

function Locked(p: { knob: Knob; name: string; onAsk(text: string): void }) {
  return (
    <div class="value locked" title={p.knob.formula}>
      <span>
        <Icon name="lock" /> {p.name}
      </span>
      <button type="button" class="link" onClick={() => p.onAsk(t("askLocked", { name: p.knob.name, formula: p.knob.formula ?? "?" }))}>
        {t("askAgentShort")}
      </button>
    </div>
  );
}

export function Colors(p: FigureProps) {
  const colors = p.measures.filter((k) => k.group === "color");
  const name = (k: Knob) => k.name.split(".")[1]!;
  const sorted = [...colors.filter((k) => name(k) === p.material), ...colors.filter((k) => name(k) !== p.material)];
  const row = (k: Knob) =>
    k.editable ? <Value key={k.name} knob={k} name={name(k)} value={p.edits[k.name] ?? k.value} onChange={(v) => p.onChange(k, v, true)} /> : <Locked key={k.name} knob={k} name={name(k)} onAsk={p.onAsk} />;
  if (!colors.length) return null;
  return (
    <Fold id="colors" class="adjust" title={t("colors")}>
      {sorted.map(row)}
      {colors.some((k) => k.value === 0xffffff) && <p class="hint">{t("colorPainted")}</p>}
    </Fold>
  );
}

export function Body(p: FigureProps) {
  const s = sections(p.measures);
  if (!p.measures.some((k) => k.group === "body")) return null;
  const now = (k: Knob) => p.edits[k.name] ?? k.value;
  const row = (k: Knob, at?: number) => {
    const y = at ?? (k.name.includes(".levels.") || last(k) === "height" ? now(k) : null);
    return (
      <div key={k.name} onPointerEnter={() => p.onRow(y)} onPointerLeave={() => p.onRow(null)} onFocusCapture={() => p.onRow(y)} onBlurCapture={() => p.onRow(null)}>
        {k.editable ? <Value knob={k} name={label(k)} range={reach(k)} value={now(k)} onChange={(v, done) => p.onChange(k, v, done)} /> : <Locked knob={k} name={label(k)} onAsk={p.onAsk} />}
      </div>
    );
  };
  const rows = (id: string, list: Row[]) =>
    list.length > 0 && (
      <details>
        <summary>{t(id, { n: list.length })}</summary>
        {/* From the top down, as on the body. */}
        {[...list].sort((a, b) => b.at.value - a.at.value).map((r) => {
          const [size, place] = [r.columns.filter((k) => ["width", "depth"].includes(last(k))), r.columns.filter((k) => ["out", "forward"].includes(last(k)))];
          return (
            <fieldset key={r.at.name}>
              <legend>{t("atHeight", { y: now(r.at).toFixed(2) })}</legend>
              {size.map((k) => row(k, now(r.at)))}
              <details>
                <summary>{t("rowPlace")}</summary>
                {[r.at, ...place].map((k) => row(k, now(r.at)))}
              </details>
            </fieldset>
          );
        })}
      </details>
    );
  return (
    <Fold id="body" class="adjust figure" title={<>
        {t("figure")}
        {p.busy && <span class="dot busy" role="status" aria-label={t("trying")} />}
      </>}>
      {s.whole.map((k) => row(k))}
      {s.levels.length > 0 && <h3>{t("levels")}</h3>}
      {s.levels.map((k) => row(k))}
      {s.levels.length > 0 && Object.keys(p.edits).some((k) => k.endsWith(".height") || k.includes(".levels.")) && <p class="hint">{t("bodyFixed")}</p>}
      {rows("trunkRows", s.trunk)}
      {rows("legRows", s.leg)}
    </Fold>
  );
}
