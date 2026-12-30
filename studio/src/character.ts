/** Measures and reference of a character. Plain functions, so they can be tested. */
import type { Knob, Reference } from "./types";

/** One view of the reference, ready to be placed: pixels of the picture and meters. */
export interface Board {
  view: string;
  image: string;
  center: number;
  floor: number;
  top: number;
  /** Meters between floor and top. */
  height: number;
  box: [number, number, number, number] | null;
}

const NAMED: Record<string, [number, number]> = { front: [0, 0], side: [90, 0], back: [180, 0] };

/** Yaw and pitch in degrees, as in renders: `side` is seen from +X. */
export function angles(view: string): [number, number] | null {
  if (NAMED[view]) return NAMED[view]!;
  const m = view.split(",").map((x) => (x.trim() ? Number(x) : NaN));
  return m.length === 2 && m.every(Number.isFinite) ? [m[0]!, m[1]!] : null;
}

/** From the model to the camera. */
export function toward([yaw, pitch]: [number, number]): [number, number, number] {
  const [y, p] = [(yaw * Math.PI) / 180, (pitch * Math.PI) / 180];
  return [Math.sin(y) * Math.cos(p), -Math.sin(p), Math.cos(y) * Math.cos(p)];
}

const ok = (x: unknown): x is number => typeof x === "number" && Number.isFinite(x);

/** Views that can be shown. One with a calculated number is left out. */
export function boards(r: Reference | null | undefined): Board[] {
  return (r?.views ?? []).flatMap((v) => {
    const [image, height] = [v.image ?? r?.image, v.height ?? r?.height];
    if (!v.view || !angles(v.view) || !image || !ok(height) || !ok(v.center) || !ok(v.floor) || !ok(v.top) || v.floor <= v.top) return [];
    const box = v.box?.length === 4 && v.box.every(ok) ? (v.box as Board["box"]) : null;
    return [{ view: v.view, image, center: v.center, floor: v.floor, top: v.top, height, box }];
  });
}

/** Where the part of the picture that is shown lies, in meters right of the axis and above the ground. */
export function place(b: Board, width: number, height: number) {
  const [l, t, r, d] = b.box ?? [0, 0, width, height];
  const k = b.height / (b.floor - b.top);
  return { left: (l - b.center) * k, right: (r - b.center) * k, bottom: (b.floor - d) * k, top: (b.floor - t) * k, crop: [l / width, 1 - d / height, (r - l) / width, (d - t) / height] as const };
}

/** First and last position of the slider of a body measure. */
export function reach(k: Knob): [number, number] {
  const [, key, sub, column] = k.name.split(".");
  const v = k.value;
  const round = (x: number) => Math.round(x * 1000) / 1000;
  if (column === "out" || column === "forward") return [round(v - 0.04), round(v + 0.04)];
  if (sub !== undefined || key === "height") return [round(v * 0.8), round(v * 1.2)];
  if (key === "ideal" || key === "male") return [Math.min(0, v), Math.max(1, v)];
  if (key === "legs" || key === "head") return [round(Math.min(0.8, v)), round(Math.max(1.25, v))];
  return [Math.min(-1.5, v), Math.max(1.5, v)];
}

export interface Row {
  /** Height of the row in the script, which is where it is on the body. */
  at: Knob;
  columns: Knob[];
}
/** Body measures the way they are read: whole body, levels, then rows of the trunk and the legs. */
export function sections(measures: Knob[]) {
  const body = measures.filter((k) => k.group === "body");
  const part = (k: Knob) => k.name.split(".");
  const rows = (which: string): Row[] => {
    const out = new Map<string, Knob[]>();
    for (const k of body) {
      const [root, key, row] = part(k);
      if (key === which && row !== undefined) out.set(`${root}.${row}`, [...(out.get(`${root}.${row}`) ?? []), k]);
    }
    return [...out.values()].flatMap((c) => (c[0]!.name.endsWith(".height") ? [{ at: c[0]!, columns: c.slice(1) }] : []));
  };
  return { whole: body.filter((k) => part(k).length === 2), levels: body.filter((k) => part(k)[1] === "levels"), trunk: rows("trunk"), leg: rows("leg") };
}
