/** Geometry reuse between two loads of a model. Works on plain arrays, without WebGL. */

import type { Report } from "./types";

/** Component name used by the engine reports: `part`, or `object/material` for assets. */
export function partKey(node: string, material: string): string {
  return material && material !== node ? `${node}/${material}` : node;
}

export function lookup<T>(components: Record<string, T> | undefined, key: string): T | undefined {
  return components?.[key] ?? components?.[`${key}/${key}`];
}

type Numbers = ArrayLike<number>;
export interface Arrays {
  attributes: Record<string, { array: Numbers; itemSize: number }>;
  index: { array: Numbers } | null;
}

function same(a: Numbers, b: Numbers): boolean {
  if (a.length !== b.length || a.constructor !== b.constructor) return false;
  for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false;
  return true;
}

export function sameGeometry(a: Arrays, b: Arrays): boolean {
  const names = Object.keys(a.attributes);
  if (names.length !== Object.keys(b.attributes).length || !a.index !== !b.index) return false;
  if (a.index && b.index && !same(a.index.array, b.index.array)) return false;
  return names.every((n) => {
    const [x, y] = [a.attributes[n]!, b.attributes[n]];
    return !!y && x.itemSize === y.itemSize && same(x.array, y.array);
  });
}

/** Component names that differ between two reports. */
export function difference(a: Report | null, b: Report | null) {
  const [x, y] = [a?.quality?.components ?? {}, b?.quality?.components ?? {}];
  const print = (c: object | undefined) => JSON.stringify(c);
  return {
    removed: Object.keys(x).filter((k) => !(k in y)),
    added: Object.keys(y).filter((k) => !(k in x)),
    changed: Object.keys(x).filter((k) => k in y && print(x[k]) !== print(y[k])),
  };
}

/** Whether a list of component names includes a part of the interface. */
export function touches(components: string[], part: string): boolean {
  return components.includes(part) || components.includes(`${part}/${part}`);
}

/** First and last position of a slider. A typed value may go beyond them. */
export function limits(k: { value: number; whole: boolean }): [number, number] {
  const v = k.value;
  if (k.whole) return v > 0 ? [1, Math.max(v * 2, v + 5)] : [v - 5, v + 5];
  return v === 0 ? [-1, 1] : v > 0 ? [v * 0.2, v * 2] : [v * 2, v * 0.2];
}

export const hex = (color: number) => `#${color.toString(16).padStart(6, "0")}`;
