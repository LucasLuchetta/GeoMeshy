/** The reference: controls over the model, and the window that calibrates a picture. */
import { useEffect, useRef, useState } from "preact/hooks";
import { blob, rpc } from "./api";
import { angles, boards, type Board } from "./character";
import { t } from "./i18n";
import type { Asset, Character, Reference, Version } from "./types";
import { Dialog, Icon, IconButton } from "./ui";
import type { Viewer } from "./viewer";

// A version never changes, so neither does what its script says.
const known = new Map<string, Character>();

export function useCharacter(project: string, version: string | null, onError: (e: Error) => void): Character | null {
  const [got, setGot] = useState<{ version: string; value: Character } | null>(null);
  useEffect(() => {
    if (!version || known.has(version)) return;
    let live = true;
    rpc<Character>("version.character", { project, version }).then((value) => {
      known.set(version, value);
      if (live) setGot({ version, value });
    }, onError);
    return () => {
      live = false;
    };
  }, [project, version]);
  if (!version) return null;
  return known.get(version) ?? (got?.version === version ? got.value : null);
}

/** A picture of the project, as an element that can be drawn. */
export async function load(data: Blob): Promise<HTMLImageElement> {
  const url = URL.createObjectURL(data);
  try {
    const i = new Image();
    i.src = url;
    await i.decode();
    return i;
  } finally {
    URL.revokeObjectURL(url);
  }
}
const loadNamed = async (project: string, version: string, image: string) => load(new Blob([await blob(project, "reference", `${version}/${image}`)]));

/** Lines of `levels`, with the floor and the top. */
const lines = (r: Reference, b: Board): Record<string, number> => ({
  [t("floor")]: 0,
  ...Object.fromEntries(Object.entries(r.levels ?? {}).filter((e): e is [string, number] => typeof e[1] === "number")),
  [t("crown")]: b.height,
});

export function Overlay(p: { project: string; version: string; reference: Reference | null; viewer: Viewer | null; canEdit: boolean; onOrtho(): void; onCalibrate(view: string | null): void; onError(e: Error): void }) {
  const list = boards(p.reference);
  const [view, setView] = useState<string | null>(null);
  const [mix, setMix] = useState(0.5);
  const [ruled, setRuled] = useState(true);
  const pictures = useRef(new Map<string, HTMLImageElement>());
  const [ready, setReady] = useState(0);
  const board = list.find((b) => b.view === view) ?? null;

  useEffect(() => {
    if (!board || pictures.current.has(board.image)) return;
    let live = true;
    loadNamed(p.project, p.version, board.image).then((i) => {
      pictures.current.set(board.image, i);
      if (live) setReady((n) => n + 1);
    }, (e) => live && p.onError(e));
    return () => {
      live = false;
    };
  }, [p.version, board?.image]);
  const key = JSON.stringify([board, p.reference?.levels]);
  useEffect(() => {
    p.viewer?.setBoard(board, board ? (pictures.current.get(board.image) ?? null) : null, mix, board && ruled ? lines(p.reference!, board) : {});
  }, [p.viewer, key, mix, ruled, ready]);
  useEffect(() => () => p.viewer?.setBoard(null, null, 0, {}), [p.viewer]);

  const look = (b: Board) => {
    setView(b.view);
    // Perspective would never match a flat drawing.
    p.onOrtho();
    requestAnimationFrame(() => p.viewer?.viewBoard(b));
  };
  return (
    <div class="group reference" role="group" aria-label={t("reference")}>
      {list.length === 0 ? (
        <button type="button" class="text" title={p.canEdit ? "" : t("tryOld")} disabled={!p.canEdit} onClick={() => p.onCalibrate(null)}>
          <Icon name="overlay" /> {t("referenceLoad")}
        </button>
      ) : (
        <>
          <button type="button" class="text" aria-pressed={!!board} onClick={() => (board ? setView(null) : look(list[0]!))}>
            <Icon name="overlay" /> {t("reference")}
          </button>
          {board && list.map((b) => (
            <button type="button" class="text" aria-pressed={b.view === view} onClick={() => look(b)}>
              {viewName(b.view)}
            </button>
          ))}
          {board && <input type="range" aria-label={t("opacity")} title={t("opacity")} min="0" max="1" step="0.01" value={mix} onInput={(e) => setMix(Number(e.currentTarget.value))} />}
          {board && <IconButton icon="lines" label={t("heightLines")} on={ruled} onClick={() => setRuled(!ruled)} />}
          {p.canEdit && board && (
            <button type="button" class="text" onClick={() => p.onCalibrate(view)}>
              {t("referenceEdit")}
            </button>
          )}
        </>
      )}
    </div>
  );
}

const NAMED = ["front", "side", "back"];
const viewName = (v: string) => (NAMED.includes(v) ? t(`ref.${v}`) : `${angles(v)?.[0]}°`);

type Mark = "top" | "floor" | "center";
type Marks = Record<Mark, number | null>;
const MARKS: Mark[] = ["top", "floor", "center"];

export function base64(b: ArrayBuffer): string {
  const u = new Uint8Array(b);
  let s = "";
  for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode(...u.subarray(i, i + 0x8000));
  return btoa(s);
}

/** Say once where the figure is in the picture: top, floor and middle. */
export function Calibrate(p: { project: string; asset: Asset; version: Version; reference: Reference | null; view: string | null; height: number; onAllowed(work: () => Promise<void>): void; onSaved(): void; onClose(): void; onError(e: Error): void }) {
  const list = boards(p.reference);
  const start = list.find((b) => b.view === p.view) ?? null;
  const [view, setView] = useState(p.view ?? "front");
  const [file, setFile] = useState<File | null>(null);
  const [image, setImage] = useState<HTMLImageElement | null>(null);
  const [marks, setMarks] = useState<Marks>({ top: start?.top ?? null, floor: start?.floor ?? null, center: start?.center ?? null });
  const [box, setBox] = useState<Board["box"]>(start?.box ?? null);
  const [tool, setTool] = useState<Mark | "box">("top");
  const [height, setHeight] = useState(String(Number((p.reference?.height ?? p.height).toFixed(3))));
  const [busy, setBusy] = useState(false);
  const drag = useRef<[number, number] | null>(null);
  /** The picture the script has for this view. */
  const known = list.find((b) => b.view === view)?.image ?? p.reference?.image ?? null;

  useEffect(() => {
    if (file || !known) return;
    let live = true;
    loadNamed(p.project, p.version.id, known).then((i) => live && setImage(i), p.onError);
    return () => {
      live = false;
    };
  }, [known, file]);
  const pick = (v: string) => {
    setView(v);
    const b = list.find((x) => x.view === v);
    if (file) return;
    setMarks({ top: b?.top ?? null, floor: b?.floor ?? null, center: b?.center ?? null });
    setBox(b?.box ?? null);
    setTool("top");
  };
  const open = async (f: File | undefined) => {
    if (!f) return;
    try {
      setImage(await load(f));
      setFile(f);
      setMarks({ top: null, floor: null, center: null });
      setBox(null);
      setTool("top");
    } catch {
      p.onError(new Error(t("referenceBad")));
    }
  };
  const spot = (e: PointerEvent): [number, number] => {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const f = (x: number, size: number, n: number) => Math.round(Math.min(Math.max(x / size, 0), 1) * n * 10) / 10;
    return [f(e.clientX - r.left, r.width, image!.naturalWidth), f(e.clientY - r.top, r.height, image!.naturalHeight)];
  };
  const down = (e: PointerEvent) => {
    if (!image || e.button !== 0) return;
    e.preventDefault();
    const [x, y] = spot(e);
    if (tool === "box") {
      drag.current = [x, y];
      (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
      return;
    }
    const next = { ...marks, [tool]: tool === "center" ? x : y };
    setMarks(next);
    // On to what is still missing.
    setTool(MARKS.find((m) => next[m] === null) ?? tool);
  };
  const move = (e: PointerEvent) => {
    if (!drag.current) return;
    const [[a, b], [c, d]] = [drag.current, spot(e)];
    if (Math.abs(a - c) > 3 && Math.abs(b - d) > 3) setBox([Math.round(Math.min(a, c)), Math.round(Math.min(b, d)), Math.round(Math.max(a, c)), Math.round(Math.max(b, d))]);
  };
  const meters = Number(height.replace(",", "."));
  const ready = !!image && MARKS.every((m) => marks[m] !== null) && marks.floor! > marks.top! && meters > 0 && Number.isFinite(meters);
  const save = () =>
    p.onAllowed(async () => {
      setBusy(true);
      try {
        const name = file ? await rpc<string>("reference.save", { project: p.project, version: p.version.id, picture: base64(await file.arrayBuffer()) }) : known;
        await rpc("version.adjust", { project: p.project, version: p.version.id, values: {}, reference: { view, image: name, height: meters, ...marks, box } });
        p.onSaved();
        p.onClose();
      } catch (e) {
        p.onError(e as Error);
      }
      setBusy(false);
    });
  const at = (v: number, all: number) => `${(v / all) * 100}%`;
  const names = [...new Set([...NAMED, ...list.map((b) => b.view)])];
  return (
    <Dialog title={t("referenceTitle", { name: p.asset.name })} onClose={p.onClose} wide>
      <p class="hint">{t("referenceText")}</p>
      <div class="calibrate-row">
        <div class="group tabs" role="group" aria-label={t("view")}>
          {names.map((v) => (
            <button type="button" class="text" aria-pressed={v === view} onClick={() => pick(v)}>
              {viewName(v)}
            </button>
          ))}
        </div>
        <label class="button">
          <Icon name="folder" /> {t(image ? "referenceOther" : "referencePick")}
          <input type="file" accept="image/png,image/jpeg" onChange={(e) => void open(e.currentTarget.files?.[0])} />
        </label>
      </div>
      {image && (
        <>
          <div class="group tabs" role="group" aria-label={t("referenceMark")}>
            {([...MARKS, "box"] as const).map((m) => (
              <button type="button" class="text" aria-pressed={m === tool} onClick={() => setTool(m)}>
                {(m === "box" ? box : marks[m] !== null) ? "✓ " : ""}
                {t(`mark.${m}`)}
              </button>
            ))}
          </div>
          <p class="hint steady" role="status">{t(`markText.${tool}`)}</p>
          <div class="calibrate" onPointerDown={down} onPointerMove={move} onPointerUp={() => (drag.current = null)}>
            <Picture image={image} name={file?.name ?? known ?? ""} />
            {box && <span class="area" style={{ left: at(box[0], image.naturalWidth), top: at(box[1], image.naturalHeight), width: at(box[2] - box[0], image.naturalWidth), height: at(box[3] - box[1], image.naturalHeight) }} />}
            {marks.top !== null && <span class="line" style={{ top: at(marks.top, image.naturalHeight) }}>{t("mark.top")}</span>}
            {marks.floor !== null && <span class="line" style={{ top: at(marks.floor, image.naturalHeight) }}>{t("mark.floor")}</span>}
            {marks.center !== null && <span class="line up" style={{ left: at(marks.center, image.naturalWidth) }} />}
          </div>
          <label class="tall">
            {t("referenceHeight")} <input inputMode="decimal" value={height} onInput={(e) => setHeight(e.currentTarget.value)} /> m
          </label>
        </>
      )}
      <footer>
        <button type="button" onClick={p.onClose}>
          {t("cancel")}
        </button>
        <button type="button" class="primary" disabled={!ready || busy} onClick={save}>
          {t("referenceKeep")}
        </button>
      </footer>
    </Dialog>
  );
}

/** Drawn on a canvas: its address was already given back. */
function Picture({ image, name }: { image: HTMLImageElement; name: string }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = ref.current!;
    [c.width, c.height] = [image.naturalWidth, image.naturalHeight];
    c.getContext("2d")!.drawImage(image, 0, 0);
  }, [image]);
  return <canvas ref={ref} title={name} />;
}
