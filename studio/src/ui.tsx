/** Small shared pieces. */
import type { ComponentChildren } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { t } from "./i18n";

const PATHS = {
  folder: "M2 4.5h4l1.5 2H14v6.5H2z",
  eye: "M1.5 8S4 3.8 8 3.8 14.5 8 14.5 8 12 12.2 8 12.2 1.5 8 1.5 8zM8 6.3a1.7 1.7 0 1 0 0 3.4 1.7 1.7 0 0 0 0-3.4z",
  eyeOff: "M2 2l12 12M6.4 4.1C7 3.9 7.4 3.8 8 3.8c4 0 6.5 4.2 6.5 4.200s-.8 1.3-2.2 2.500M4 5.300C2.4 6.5 1.5 8 1.5 8S4 12.2 8 12.200c.9 0 1.7-.2 2.4-.5",
  focus: "M2 5.500V2h3.500M10.5 2H14v3.500M14 10.500V14h-3.500M5.5 14H2v-3.500M8 6.200a1.8 1.8 0 1 0 0 3.6 1.8 1.8 0 0 0 0-3.600z",
  grid: "M2 2h12v12H2zM6 2v12M10 2v12M2 6h12M2 10h12",
  axes: "M4 12V2.500M4 12h9.500M4 12l-2 2M2.5 4L4 2.5 5.5 4M12 10.500l1.5 1.5-1.5 1.5",
  edges: "M8 1.800l5.5 3.100v6.200L8 14.200l-5.5-3.100V4.900zM8 8l5.5-3.100M8 8v6.200M8 8L2.5 4.9",
  flat: "M8 2l6 11H2zM8 2v11",
  ortho: "M2.5 5.500h8v8h-8zM5.5 5.500v-3h8v8h-3M10.5 5.500l3-3",
  theme: "M8 2a6 6 0 1 0 0 12zM8 2a6 6 0 0 1 0 12",
  plug: "M5.5 2v3.500M10.5 2v3.500M3.5 5.500h9V8a4.5 4.5 0 0 1-9 0zM8 12.500V15",
  lock: "M4 7.500h8v6H4zM5.5 7.500V5a2.5 2.5 0 0 1 5 0v2.500",
  unlock: "M4 7.500h8v6H4zM5.5 7.500V5a2.5 2.5 0 0 1 4.8-.9",
  close: "M4 4l8 8M12 4l-8 8",
  play: "M5 3l8 5-8 5z",
  light: "M8 1.500v1.500M8 13v1.500M1.5 8H3M13 8h1.500M3.4 3.400l1 1M11.6 11.600l1 1M3.4 12.600l1-1M11.6 4.400l1-1M8 5.200a2.8 2.8 0 1 0 0 5.6 2.8 2.8 0 0 0 0-5.600z",
  send: "M8 13V3.500M4 7.200L8 3.200l4 4",
  pin: "M8 14.500S3.500 10 3.500 6.500a4.500 4.500 0 0 1 9 0C12.500 10 8 14.500 8 14.500zM8 5a1.600 1.600 0 1 0 0 3.200A1.600 1.600 0 0 0 8 5z",
  chevron: "M4 6l4 4 4-4",
  overlay: "M2 2.500h8v8H2zM6 5.500h8v8H6zM4 13.500h.01M12 2.500h.01",
  lines: "M2 3.500h12M2 8h12M2 12.500h12M4 2v3M4 6.500v3M4 11v3",
  picture: "M2 4.500h2.800L6 3h4l1.200 1.500H14v8.500H2zM8 6.200a2.300 2.300 0 1 0 0 4.600 2.300 2.300 0 0 0 0-4.600z",
};

export function Icon({ name }: { name: keyof typeof PATHS }) {
  return (
    <svg class="icon" viewBox="0 0 16 16" aria-hidden="true">
      <path d={PATHS[name]} />
    </svg>
  );
}

export function IconButton(p: { icon: keyof typeof PATHS; label: string; on?: boolean; class?: string; onClick(e: MouseEvent): void }) {
  return (
    <button type="button" class={`tool ${p.class ?? ""}`} title={p.label} aria-label={p.label} aria-pressed={p.on} onClick={p.onClick}>
      <Icon name={p.icon} />
    </button>
  );
}

export function Dialog(p: { title: string; onClose(): void; children: ComponentChildren; wide?: boolean }) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => ref.current?.showModal(), []);
  return (
    <dialog ref={ref} class={p.wide ? "wide" : ""} aria-label={p.title} onClose={p.onClose}>
      <header>
        <h2>{p.title}</h2>
        <IconButton icon="close" label={t("close")} onClick={() => ref.current?.close()} />
      </header>
      {p.children}
    </dialog>
  );
}

/** A section that folds away. Whether it is open is remembered for every project. */
export function Fold(p: { id: string; title: ComponentChildren; class?: string; closed?: boolean; hidden?: boolean; action?: ComponentChildren; children: ComponentChildren }) {
  const key = `geomeshy.fold.${p.id}`;
  const [open, setOpen] = useState(() => (localStorage.getItem(key) ?? (p.closed ? "0" : "1")) === "1");
  return (
    <section class={`fold ${p.class ?? ""}`} hidden={p.hidden}>
      <details
        open={open}
        onToggle={(e) => {
          if (e.target !== e.currentTarget || e.currentTarget.open === open) return;
          setOpen(e.currentTarget.open);
          localStorage.setItem(key, e.currentTarget.open ? "1" : "0");
        }}
      >
        <summary>
          <Icon name="chevron" />
          <h2>{p.title}</h2>
        </summary>
        <div class="body">{p.children}</div>
      </details>
      {p.action && <div class="action">{p.action}</div>}
    </section>
  );
}

export function CopyButton(p: { text: string; label: string; link?: boolean; onError(e: Error): void }) {
  const [done, setDone] = useState(false);
  return (
    <button type="button" class={p.link ? "link" : ""} onClick={() => navigator.clipboard.writeText(p.text).then(() => setDone(true), p.onError)}>
      {done ? t("copied") : p.label}
    </button>
  );
}
