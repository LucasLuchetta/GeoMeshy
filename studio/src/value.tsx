/** One adjustable number or color. */
import { useState } from "preact/hooks";
import { hex, limits } from "./parts";
import type { Knob } from "./types";

export function Value(p: { knob: Knob; name?: string; range?: [number, number]; value: number; /** `done` is false while a slider is held. */ onChange(v: number, done: boolean): void }) {
  const { knob: k, value } = p;
  const [lo, hi] = p.range ?? limits(k);
  const [text, setText] = useState<string | null>(null);
  const id = `value-${k.name}`;
  const step = k.whole ? 1 : Number(((hi - lo) / 200).toPrecision(1));
  return (
    <div class={value === k.value ? "value" : "value edited"}>
      <label for={id}>{p.name ?? k.name}</label>
      {k.color ? (
        <input id={id} type="color" value={hex(value)} onInput={(e) => p.onChange(parseInt(e.currentTarget.value.slice(1), 16), true)} />
      ) : (
        <>
          <input
            type="range"
            aria-label={p.name ?? k.name}
            min={Math.min(lo, value)}
            max={Math.max(hi, value)}
            step={step}
            value={value}
            onInput={(e) => p.onChange(Number(e.currentTarget.value), false)}
            onChange={(e) => p.onChange(Number(e.currentTarget.value), true)}
          />
          <input
            id={id}
            inputMode="decimal"
            value={text ?? String(Number(value.toFixed(5)))}
            onInput={(e) => setText(e.currentTarget.value)}
            onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
            onBlur={() => {
              if (text?.trim()) p.onChange(Number(text.replace(",", ".")), true);
              setText(null);
            }}
          />
        </>
      )}
    </div>
  );
}
