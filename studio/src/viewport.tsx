/** Viewport and its controls. */
import type { ComponentChildren } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { blob, rpc } from "./api";
import { t } from "./i18n";
import { sameSubject, type Shown } from "./shown";
import { Icon, IconButton } from "./ui";
import { Viewer, type Light, type LoadResult, type PartInfo, type Point, type Shading } from "./viewer";
import { KEYS, VIEWS } from "./views";

export interface ViewportProps {
  project: string;
  shown: Shown | null;
  selected: string | null;
  hidden: Set<string>;
  pin: Point | "placing" | null;
  ortho: boolean;
  onOrtho(on: boolean): void;
  /** Saves the view as a picture; null when what is shown is not a version. */
  onPicture: (() => void) | null;
  /** The reference, for a model that can have one. */
  tools: ComponentChildren;
  onSelect(key: string | null, point?: Point): void;
  onParts(parts: PartInfo[]): void;
  onViewer(v: Viewer | null): void;
}

export function Viewport(p: ViewportProps) {
  const host = useRef<HTMLDivElement>(null);
  const viewer = useRef<Viewer | null>(null);
  const drawn = useRef<Shown | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [missing, setMissing] = useState<string[]>([]);
  const [change, setChange] = useState<LoadResult | null>(null);
  const [shading, setShading] = useState<Shading>("material");
  const [edges, setEdges] = useState(false);
  const [flat, setFlat] = useState(false);
  const [grid, setGrid] = useState(true);
  const [axes, setAxes] = useState(false);
  const { ortho, onOrtho } = p;
  const flip = useRef(() => {});
  flip.current = () => onOrtho(!ortho);
  const [light, setLight] = useState<Light>("studio");
  const select = useRef(p.onSelect);
  select.current = p.onSelect;

  useEffect(() => {
    try {
      const v = new Viewer(host.current!);
      v.onPick = (k, point) => select.current(k, point);
      viewer.current = v;
      p.onViewer(v);
    } catch {
      setProblem(t("noWebgl"));
    }
    return () => {
      viewer.current?.dispose();
      viewer.current = null;
      p.onViewer(null);
    };
  }, []);

  // Load when the content changes. A version whose geometry is already on screen as a
  // preview has the same hash and costs nothing.
  useEffect(() => {
    const v = viewer.current;
    if (!v) return;
    const next = p.shown;
    if (!next) {
      v.empty();
      drawn.current = null;
      p.onParts([]);
      return;
    }
    if (drawn.current?.glb === next.glb) {
      drawn.current = next;
      return;
    }
    let current = true;
    const [kind, id] = next.kind === "version" ? (["object", next.glb] as const) : next.kind === "preview" ? (["preview", next.operation] as const) : next.kind === "trial" ? (["try", next.glb] as const) : (["file", next.path] as const);
    const keep = sameSubject(drawn.current, next);
    setMissing([]);
    const content = async () => {
      if (next.kind !== "file" || !next.outside) return blob(p.project, kind, id);
      const { open, Compressed } = await import("./foreign");
      try {
        const r = await open(next.path, {
          read: (path) => blob(p.project, "file", path),
          find: (names) => rpc("model.files", { project: p.project, model: next.path, names }),
        });
        if (current) setMissing(r.missing);
        return r.scene;
      } catch (e) {
        throw e instanceof Compressed ? new Error(t("compressed")) : e;
      }
    };
    content()
      .then((data) => (current ? v.load(data, keep, next.kind === "trial" && next.body) : null))
      .then((r) => {
        if (!r) return;
        drawn.current = next;
        setProblem(null);
        setChange(keep && !(next.kind === "trial" && next.body) ? r : null);
        p.onParts(r.parts);
      })
      .catch((e) => current && e.code !== "superseded" && setProblem(t("loadFailed", { e: e.message })));
    return () => {
      current = false;
    };
  }, [p.project, p.shown?.glb, p.shown?.kind]);

  useEffect(() => {
    if (!change) return;
    const id = setTimeout(() => setChange(null), 4000);
    return () => clearTimeout(id);
  }, [change]);

  useEffect(() => viewer.current?.select(p.selected), [p.selected]);
  useEffect(() => viewer.current?.setPin(p.pin === "placing" ? null : p.pin), [p.pin]);
  useEffect(() => viewer.current?.setHidden(p.hidden), [p.hidden]);
  useEffect(() => viewer.current?.setShading(shading, edges, flat), [shading, edges, flat]);
  useEffect(() => viewer.current?.setHelpers(grid, axes), [grid, axes]);
  useEffect(() => viewer.current?.setLight(light), [light]);
  useEffect(() => viewer.current?.setOrthographic(ortho), [ortho]);

  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey || document.querySelector("dialog[open]") || (e.target as HTMLElement).closest("input,select,textarea")) return;
      const view = KEYS[e.key];
      if (view) viewer.current?.view(view);
      else if (e.key === "f") viewer.current?.frameSelection();
      else if (e.key === "o") flip.current();
      else if (e.key === "Escape") select.current(null);
    };
    addEventListener("keydown", key);
    return () => removeEventListener("keydown", key);
  }, []);

  const shadings: [Shading, string][] = [["material", t("shadingMaterial")], ["clay", t("shadingClay")], ["wire", t("shadingWire")]];
  return (
    <section class={p.pin === "placing" ? "viewport placing" : "viewport"} aria-label="3D">
      <div class="canvas" ref={host} />
      <div class="bar top">
        <div class="group" role="group">
          {shadings.map(([s, label]) => (
            <button type="button" class="text" aria-pressed={shading === s} onClick={() => setShading(s)}>
              {label}
            </button>
          ))}
        </div>
        <div class="group" role="group">
          <IconButton icon="edges" label={t("edges")} on={edges} onClick={() => setEdges(!edges)} />
          <IconButton icon="flat" label={t("flat")} on={flat} onClick={() => setFlat(!flat)} />
          <IconButton icon="grid" label={t("grid")} on={grid} onClick={() => setGrid(!grid)} />
          <IconButton icon="axes" label={t("axes")} on={axes} onClick={() => setAxes(!axes)} />
        </div>
        <label class="group pick" title={t("light")}>
          <Icon name="light" />
          <select aria-label={t("light")} value={light} onChange={(e) => setLight(e.currentTarget.value as Light)}>
            <option value="studio">{t("lightStudio")}</option>
            <option value="neutral">{t("lightNeutral")}</option>
            <option value="game">{t("lightGame")}</option>
          </select>
        </label>
      </div>
      <div class="bar bottom">
        {p.tools}
        <div class="group" role="group" aria-label={t("view")}>
          {VIEWS.map((v) => (
            <button type="button" class="text" onClick={() => viewer.current?.view(v)}>
              {t(v)}
            </button>
          ))}
        </div>
        <div class="group" role="group">
          <IconButton icon="focus" label={`${t("frame")} (F)`} onClick={() => viewer.current?.frameSelection()} />
          <IconButton icon="ortho" label={`${t("ortho")} (O)`} on={ortho} onClick={() => flip.current()} />
          {p.onPicture && <IconButton icon="picture" label={t("savePicture")} onClick={p.onPicture} />}
        </div>
      </div>
      {problem && <p class="problem" role="alert">{problem}</p>}
      {!change && missing.length > 0 && <p class="change" role="status">{t("texturesMissing", { names: missing.slice(0, 4).join(", ") + (missing.length > 4 ? "…" : "") })}</p>}
      {change && <p class="change" role="status">{t("updated", { n: change.updated, t: change.parts.length })}</p>}
    </section>
  );
}
