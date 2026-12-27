/** Two versions with one camera: side by side, in turns, on top of each other, or as shapes. */
import { useEffect, useRef, useState } from "preact/hooks";
import { blob, rpc } from "./api";
import { number, t } from "./i18n";
import { difference } from "./parts";
import type { Asset, ProjectState, Report, Version } from "./types";
import { IconButton } from "./ui";
import { Viewer, type PartInfo, type View } from "./viewer";
import { KEYS, VIEWS } from "./views";

export interface Pick {
  asset: string;
  version: string;
}
type Mode = "side" | "turn" | "over" | "shape";
const MODES: Mode[] = ["side", "turn", "over", "shape"];
const SHAPES = [0xff6b35, 0x35b6ff];

interface Side {
  version: Version | null;
  report: Report | null;
  parts: PartInfo[];
}
const NONE: Side = { version: null, report: null, parts: [] };

function Choose(p: { label: string; assets: Asset[]; pick: Pick; versions: Version[]; onPick(p: Pick): void }) {
  return (
    <div class="choose">
      <span class={`mark ${p.label}`}>{p.label}</span>
      <select
        aria-label={`${p.label}: ${t("assets")}`}
        value={p.pick.asset}
        onChange={(e) => {
          const a = p.assets.find((x) => x.id === e.currentTarget.value);
          if (a?.current) p.onPick({ asset: a.id, version: a.current });
        }}
      >
        {p.assets.map((a) => (
          <option value={a.id}>{a.name}</option>
        ))}
      </select>
      <select aria-label={`${p.label}: ${t("versions")}`} value={p.pick.version} onChange={(e) => p.onPick({ ...p.pick, version: e.currentTarget.value })}>
        {p.versions.map((v) => (
          <option value={v.id}>v{v.number}</option>
        ))}
      </select>
    </div>
  );
}

export function Compare(p: { state: ProjectState; a: Pick; b: Pick; onPick(a: Pick, b: Pick): void; onClose(): void; onError(e: Error): void }) {
  const project = p.state.project.id;
  const hosts = [useRef<HTMLDivElement>(null), useRef<HTMLDivElement>(null)];
  const viewers = useRef<Viewer[]>([]);
  const [sides, setSides] = useState<[Side, Side]>([NONE, NONE]);
  const [versions, setVersions] = useState<Record<string, Version[]>>({});
  const [mode, setMode] = useState<Mode>("side");
  const [front, setFront] = useState(1);
  const [mix, setMix] = useState(50);
  const [copied, setCopied] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    try {
      for (const h of hosts) viewers.current.push(new Viewer(h.current!));
      const [a, b] = viewers.current as [Viewer, Viewer];
      a.onCamera = () => b.follow(a);
      b.onCamera = () => a.follow(b);
      if (location.search === "?debug") (window as unknown as { compared: Viewer[] }).compared = viewers.current;
    } catch {
      setProblem(t("noWebgl"));
    }
    return () => viewers.current.splice(0).forEach((v) => v.dispose());
  }, []);

  const known = p.state.assets.map((a) => a.modified).join();
  useEffect(() => {
    for (const asset of new Set([p.a.asset, p.b.asset])) {
      rpc<Version[]>("asset.versions", { project, asset }).then((v) => setVersions((x) => ({ ...x, [asset]: v.reverse() })), p.onError);
    }
  }, [project, p.a.asset, p.b.asset, known]);

  const loaded = useRef(["", ""]);
  const picks = [p.a, p.b] as const;
  picks.forEach((pick, i) => {
    const version = versions[pick.asset]?.find((v) => v.id === pick.version) ?? null;
    useEffect(() => {
      const viewer = viewers.current[i];
      if (!version || !viewer) return;
      let live = true;
      const other = () => viewers.current[1 - i]!;
      Promise.all([blob(project, "object", version.files.glb!).then((d) => viewer.load(d, true)), rpc<Report>("version.report", { project, version: version.id })])
        .then(([r, report]) => {
          if (!live || !r) return;
          setProblem(null);
          setSides((s) => s.map((x, k) => (k === i ? { version, report, parts: r.parts } : x)) as [Side, Side]);
          // The same scale for both: frame what contains the two.
          const first = !loaded.current[0] || !loaded.current[1];
          loaded.current[i] = version.id;
          if (loaded.current[1 - i]) {
            const all = viewer.extent.clone().union(other().extent);
            viewer.bounds = other().bounds = all;
            if (first) viewer.view("threeQuarter");
            else other().onCamera();
          }
        })
        .catch((e) => live && setProblem(t("loadFailed", { e: e.message })));
      return () => {
        live = false;
      };
    }, [project, version?.id]);
  });

  useEffect(() => {
    viewers.current.forEach((v, i) => {
      v.setShading(mode === "shape" ? "shape" : "material", false, false, SHAPES[i]);
      v.setHelpers(mode === "side", false);
    });
  }, [mode]);

  const look = (v: View) => viewers.current[0]?.view(v);
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey || document.querySelector("dialog[open]") || (e.target as HTMLElement).closest("input,select,textarea")) return;
      const v = KEYS[e.key];
      if (v) look(v);
      else if (e.key === "f") viewers.current[0]?.frameSelection();
      else if (e.key === "Escape") p.onClose();
      else if (e.key === " " && !(e.target as HTMLElement).closest("button")) {
        e.preventDefault();
        setFront((x) => 1 - x);
      }
    };
    addEventListener("keydown", key);
    return () => removeEventListener("keydown", key);
  }, [p.onClose]);

  const [a, b] = sides;
  const d = difference(a.report, b.report);
  const materials = (s: Side) => new Set(s.parts.map((x) => x.material.name || x.material.color)).size;
  const rows: [string, string, string][] =
    a.version && b.version
      ? [
          [t("triangles"), number(a.version.triangles), number(b.version.triangles)],
          [t("parts"), number(a.parts.length), number(b.parts.length)],
          [t("materials"), number(materials(a)), number(materials(b))],
          [t("width"), meters3(a.version, "width"), meters3(b.version, "width")],
          [t("height"), meters3(a.version, "height"), meters3(b.version, "height")],
          [t("depth"), meters3(a.version, "depth"), meters3(b.version, "depth")],
          [t("checks"), t(a.version.validation.state), t(b.version.validation.state)],
          ...FINDINGS.map((f): [string, string, string] => [t(`count.${f}`), count(a.version!, f), count(b.version!, f)]),
        ]
      : [];
  const question = `Use the GeoMeshy tool compare_versions with a="${p.a.version}" and b="${p.b.version}", look at both images and tell me which one is better and why.`;
  return (
    <>
      <section class={`viewport compare ${mode}`} aria-label={t("compare")}>
        <div class="stack">
          {hosts.map((h, i) => (
            <div class="canvas" ref={h} style={{ visibility: mode === "turn" && front !== i ? "hidden" : "visible", opacity: mode === "over" && i === 1 ? mix / 100 : 1 }} />
          ))}
        </div>
        <div class="bar top">
          <div class="group" role="group" aria-label={t("compare")}>
            {MODES.map((m) => (
              <button type="button" class="text" aria-pressed={mode === m} onClick={() => setMode(m)}>
                {t(`mode.${m}`)}
              </button>
            ))}
          </div>
          {mode === "turn" && (
            <div class="group" role="group">
              {["A", "B"].map((x, i) => (
                <button type="button" class="text" aria-pressed={front === i} title={t("space")} onClick={() => setFront(i)}>
                  {x}
                </button>
              ))}
            </div>
          )}
          {mode === "over" && (
            <label class="group mix">
              A <input type="range" min="0" max="100" value={mix} aria-label={t("mode.over")} onInput={(e) => setMix(Number(e.currentTarget.value))} /> B
            </label>
          )}
          {mode === "shape" && (
            <p class="group legend">
              <span class="mark A" /> {t("only", { n: "A" })} <span class="mark B" /> {t("only", { n: "B" })} <span class="mark both" /> {t("both")}
            </p>
          )}
        </div>
        <div class="bar bottom">
          <div class="group" role="group" aria-label={t("view")}>
            {VIEWS.map((v) => (
              <button type="button" class="text" onClick={() => look(v)}>
                {t(v)}
              </button>
            ))}
          </div>
        </div>
        {problem && (
          <p class="problem" role="alert">
            {problem}
          </p>
        )}
      </section>
      <aside class="right">
        <section>
          <h2>
            {t("compare")} <IconButton icon="close" label={t("close")} onClick={p.onClose} />
          </h2>
          <Choose label="A" assets={p.state.assets} pick={p.a} versions={versions[p.a.asset] ?? []} onPick={(x) => p.onPick(x, p.b)} />
          <Choose label="B" assets={p.state.assets} pick={p.b} versions={versions[p.b.asset] ?? []} onPick={(x) => p.onPick(p.a, x)} />
        </section>
        <section>
          <table>
            <thead>
              <tr>
                <td />
                <th scope="col">A</th>
                <th scope="col">B</th>
              </tr>
            </thead>
            <tbody>
              {rows.map(([name, x, y]) => (
                <tr class={x === y ? "" : "differs"}>
                  <th scope="row">{name}</th>
                  <td>{x}</td>
                  <td>{y}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
        {a.report && b.report && (
          <section>
            <h2>{t("partsDiffer")}</h2>
            {!d.added.length && !d.removed.length && !d.changed.length && <p class="hint">{t("samePart")}</p>}
            {(["changed", "removed", "added"] as const).map(
              (k) =>
                d[k].length > 0 && (
                  <p class="diff">
                    <span class="hint">{t(`diff.${k}`)}</span> {d[k].slice(0, 40).join(", ")}
                    {d[k].length > 40 && ` +${d[k].length - 40}`}
                  </p>
                ),
            )}
          </section>
        )}
        <section>
          <p class="hint">{t("askAgent")}</p>
          <button type="button" onClick={() => navigator.clipboard.writeText(question).then(() => setCopied(true), p.onError)}>
            {t(copied ? "copied" : "copyQuestion")}
          </button>
        </section>
      </aside>
    </>
  );
}

const FINDINGS = ["open_edges", "nonmanifold_edges", "degenerate_tris"];
const count = (v: Version, code: string) => number(Number(v.validation.items.find((i) => i.code === code)?.data.count ?? 0));
const meters3 = (v: Version, k: "width" | "height" | "depth") => (v.size_m ? `${number(v.size_m[k])}\u00a0m` : "–");
