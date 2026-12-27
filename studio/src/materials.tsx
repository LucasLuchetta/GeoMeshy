/** The native material library: search, look, and put a material on the selected part. */
import { useEffect, useRef, useState } from "preact/hooks";
import { blob, rpc } from "./api";
import { number, t } from "./i18n";
import { Fold } from "./ui";
import type { LibraryMaterial, MaterialPage, Texture } from "./types";

const PAGE = 48;
const AT_ONCE = 4;
const KEPT = 400;

// Pictures are made by the service when they are first seen. The newest are kept.
const pictures = new Map<string, Promise<string>>();
const queue: (() => void)[] = [];
let busy = 0;
const next = () => {
  while (busy < AT_ONCE && queue.length) {
    busy++;
    queue.pop()!();
  }
};
function picture(project: string, id: string): Promise<string> {
  const old = pictures.get(id);
  if (old) {
    pictures.delete(id);
    pictures.set(id, old);
    return old;
  }
  const made = new Promise<void>((ok) => (queue.push(ok), next()))
    .then(() => blob(project, "material", id))
    .then((b) => URL.createObjectURL(new Blob([b], { type: "image/png" })))
    .finally(() => (busy--, next()));
  made.catch(() => pictures.delete(id));
  pictures.set(id, made);
  for (const [k, v] of pictures) {
    if (pictures.size <= KEPT) break;
    pictures.delete(k);
    v.then(URL.revokeObjectURL, () => {});
  }
  return made;
}

/** An image that is asked for when it scrolls into view. */
function Picture(p: { project: string; id: string; alt: string }) {
  const at = useRef<HTMLImageElement>(null);
  const [src, setSrc] = useState("");
  useEffect(() => {
    let live = true;
    const seen = new IntersectionObserver((e) => {
      if (!e.some((x) => x.isIntersecting)) return;
      seen.disconnect();
      picture(p.project, p.id).then((s) => live && setSrc(s), () => {});
    });
    seen.observe(at.current!);
    return () => {
      live = false;
      seen.disconnect();
    };
  }, [p.id]);
  return <img ref={at} src={src || undefined} alt={p.alt} class={src ? "" : "blank"} />;
}

/** The search outlives the panel, which is made again for every version. */
let last = { query: "", category: "", finish: "plain" };

export function Materials(p: {
  project: string;
  /** Name of the part in the model, or nothing when none is selected. */
  part: string | null;
  value: Texture | null;
  /** The value comes from an entry for the whole object. */
  shared: string | null;
  onChange(v: Texture | null): void;
  onError(e: Error): void;
}) {
  const [query, setQuery] = useState(last.query);
  const [category, setCategory] = useState(last.category);
  const [finish, setFinish] = useState(last.finish);
  const [page, setPage] = useState<MaterialPage | null>(null);
  const [items, setItems] = useState<LibraryMaterial[]>([]);
  const [about, setAbout] = useState<LibraryMaterial | null>(null);
  const turn = useRef(0);
  const list = useRef<HTMLUListElement>(null);
  const load = async (offset: number) => {
    const mine = ++turn.current;
    try {
      const r = await rpc<MaterialPage>("materials.list", { query, category, finish, offset, limit: PAGE });
      if (mine !== turn.current) return;
      setPage(r);
      setItems((x) => (offset ? [...x, ...r.items] : r.items));
      if (!offset) list.current?.scrollTo(0, 0);
    } catch (e) {
      if (mine === turn.current) p.onError(e as Error);
    }
  };
  useEffect(() => {
    last = { query, category, finish };
    const id = setTimeout(() => load(0), 150);
    return () => clearTimeout(id);
  }, [query, category, finish]);

  // Facts of the material in use, which may not be in the list.
  const used = p.value?.material ?? null;
  useEffect(() => {
    let live = true;
    setAbout(null);
    if (used) rpc<LibraryMaterial>("materials.get", { id: used }).then((m) => live && setAbout(m), () => {});
    return () => {
      live = false;
    };
  }, [used]);
  const save = async (m: LibraryMaterial) => {
    try {
      const now = await rpc<LibraryMaterial>("materials.save", { id: m.id, save: !m.saved });
      setAbout((x) => (x?.id === now.id ? now : x));
      load(0);
    } catch (e) {
      p.onError(e as Error);
    }
  };
  const more = (e: Event) => {
    const x = e.currentTarget as HTMLElement;
    if (page && items.length < page.total && x.scrollTop + x.clientHeight > x.scrollHeight - 200) load(items.length);
  };
  return (
    <Fold id="materials" class="materials" title={<>{t("library")} {page && <span class="note">{number(page.total)}</span>}</>}>
      {!p.part && <p class="hint">{t("materialSelect")}</p>}
      {p.value && (
        <div class="used">
          <div class="maps">
            {[used!, ...["base_color", "normal", "orm", ...(about?.glows ? ["emission"] : [])].map((m) => `${used}/${m}`)].map((id) => (
              <figure key={id}>
                <Picture project={p.project} id={id} alt="" />
                <figcaption>{t(`map.${(id.split("/")[1] ?? "look") as "look"}`)}</figcaption>
              </figure>
            ))}
          </div>
          <p class="name">{about?.name ?? used}</p>
          {p.shared && <p class="hint">{t("materialShared", { object: p.shared })}</p>}
          <div class="value">
            <label for="material-scale">{t("materialScale")}</label>
            {/* Doubling is as far as halving. */}
            <input type="range" aria-label={t("materialScale")} min={-3} max={3} step={0.1} value={Math.log2(p.value.scale)} onInput={(e) => p.onChange({ ...p.value!, scale: Number((2 ** Number(e.currentTarget.value)).toPrecision(3)) })} />
            <input id="material-scale" inputMode="decimal" key={p.value.scale} defaultValue={String(p.value.scale)} onKeyDown={(e) => e.key === "Enter" && e.currentTarget.blur()}
              onBlur={(e) => {
                const v = Number(e.currentTarget.value.replace(",", "."));
                if (v >= 0.01 && v <= 1000) v !== p.value!.scale && p.onChange({ ...p.value!, scale: v });
                else e.currentTarget.value = String(p.value!.scale);
              }}
            />
          </div>
          <label class="check">
            <input type="checkbox" checked={!!p.value.turned} onChange={(e) => p.onChange({ ...p.value!, turned: e.currentTarget.checked || undefined })} /> {t("materialTurned")}
          </label>
          <div class="actions">
            {about?.custom && (
              <button type="button" onClick={() => save(about)}>
                {t(about.saved ? "materialForget" : "materialSave")}
              </button>
            )}
            <button type="button" onClick={() => p.onChange(null)}>
              {t("materialRemove")}
            </button>
          </div>
        </div>
      )}
      {p.part && <>
      <input type="search" placeholder={t("materialSearch")} aria-label={t("materialSearch")} value={query} onInput={(e) => setQuery(e.currentTarget.value)} />
      <div class="filters">
        <select aria-label={t("materialKind")} value={category} onChange={(e) => setCategory(e.currentTarget.value)}>
          <option value="">{t("materialAll")}</option>
          <option value="Mine">{t("materialMine")}</option>
          {page?.categories.map((c) => <option value={c}>{t(`mat.${c}` as "mat.Bricks")}</option>)}
        </select>
        <select aria-label={t("materialFinish")} value={finish} onChange={(e) => setFinish(e.currentTarget.value)}>
          <option value="">{t("materialAnyFinish")}</option>
          {["plain", ...(page?.finishes ?? [])].map((f) => <option value={f}>{t(`finish.${f}` as "finish.plain")}</option>)}
        </select>
      </div>
      {page?.total === 0 && <p class="hint">{t(category === "Mine" && !query ? "materialMineNone" : "materialNone")}</p>}
      <ul ref={list} class="swatches" onScroll={more}>
        {items.map((m) => (
          <li key={m.id}>
            <button type="button" title={m.name} aria-label={m.name} aria-pressed={m.id === used} disabled={!p.part} onClick={() => p.onChange({ ...(p.value ?? { scale: 1 }), material: m.id })}>
              <Picture project={p.project} id={m.id} alt="" />
            </button>
          </li>
        ))}
      </ul>
      </>}
    </Fold>
  );
}
