/** The conversation with the agents: one line at the bottom, and what was said above it. */
import { useEffect, useRef, useState } from "preact/hooks";
import { rpc } from "./api";
import { t } from "./i18n";
import { base64, load } from "./reference";
import type { ProjectState, Request } from "./types";
import { CopyButton, Icon, IconButton } from "./ui";
import type { Point } from "./viewer";

const LISTENING = 120_000;
/** An agent that waits for requests: the named one, or any. */
const listener = (s: ProjectState, to: string) => s.agents.find((a) => (!to || a.name === to) && (a.listening ?? 0) > Date.now() - LISTENING);
const open = (r: Request) => r.state === "waiting" || r.state === "working";
const DOT = { waiting: "none", working: "busy", done: "passed", declined: "warnings", cancelled: "none" };
const says = (r: Request) => (r.state === "waiting" && r.to ? t("waitingFor", { agent: r.to }) : t(`request.${r.state}`, { agent: r.agent?.name ?? "" }));

const LARGEST = 2048;
/** A picture to work from. A JPEG is drawn again, because the engine does not read how the camera was turned. */
async function reference(file: File): Promise<Blob> {
  const i = await load(file).catch(() => Promise.reject(new Error(t("referenceBad"))));
  const type = file.type === "image/png" ? "image/png" : "image/jpeg";
  const scale = Math.min(1, LARGEST / Math.max(i.naturalWidth, i.naturalHeight));
  if (type === "image/png" && scale === 1) return file;
  const c = document.createElement("canvas");
  [c.width, c.height] = [Math.round(i.naturalWidth * scale), Math.round(i.naturalHeight * scale)];
  c.getContext("2d")!.drawImage(i, 0, 0, c.width, c.height);
  return new Promise((ok, no) => c.toBlob((b) => (b ? ok(b) : no(new Error(t("referenceBad")))), type, 0.95));
}

export function Chat(p: {
  state: ProjectState;
  hidden: boolean;
  /** Name of what is on screen, and its version, or the file of another program. */
  subject: string | null;
  version: string | null;
  file: string | null;
  part: string | null;
  /** The model is a single part, so selecting says nothing about where. */
  single: boolean;
  pin: Point | "placing" | null;
  /** Words another panel wants to put in the field, to be finished and sent by the user. */
  draft: { text: string } | null;
  onPin(v: Point | "placing" | null): void;
  onPart(k: null): void;
  picture(): string | null;
  onRefresh(): void;
  onResult(r: Request): void;
  onError(e: Error): void;
}) {
  const project = p.state.project.id;
  const [text, setText] = useState("");
  const [sending, setSending] = useState(false);
  const [talk, setTalk] = useState(false);
  /** With a picture the request is for a new model, whatever is on screen. */
  const [from, setFrom] = useState<{ data: Blob; url: string; name: string } | null>(null);
  useEffect(() => () => void (from && URL.revokeObjectURL(from.url)), [from]);
  const field = useRef<HTMLTextAreaElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const requests = p.state.requests;
  const last = requests[requests.length - 1];
  const waiting = requests.some((r) => r.state === "waiting");
  // The choice stays with the project, also while that agent is away.
  const choice = `geomeshy.agent.${project}`;
  const [to, setTo] = useState(() => localStorage.getItem(choice) ?? "");
  const choose = (name: string) => {
    setTo(name);
    if (name) localStorage.setItem(choice, name);
    else localStorage.removeItem(choice);
  };
  const names = [...new Set([...p.state.agents.map((a) => a.name), ...(to ? [to] : [])])].sort();
  const here = (name: string) => p.state.agents.some((a) => a.name === name);
  const who = listener(p.state, to);
  const point = p.pin && p.pin !== "placing" ? p.pin : null;

  // The field grows with the text, up to the limit in the style.
  useEffect(() => {
    const f = field.current!;
    f.style.height = "auto";
    f.style.height = `${f.scrollHeight + 2}px`;
  }, [text, p.hidden]);
  useEffect(() => list.current?.scrollTo(0, list.current.scrollHeight), [talk, last?.id, last?.state]);

  const send = async () => {
    if ((!text.trim() && !from) || sending) return;
    setSending(true);
    try {
      // Without a model on screen there is nothing to picture.
      const seen = p.version || p.file;
      if (from) await rpc("request.create", { project, text: text.trim() || t("fromPictureText"), reference: base64(await from.data.arrayBuffer()), to: to || null });
      else await rpc("request.create", { project, version: p.version, file: p.file, text, parts: seen && p.part ? [p.part] : [], point: seen ? point : null, picture: seen ? p.picture() : null, to: to || null });
      setText("");
      setFrom(null);
      setTalk(true);
      p.onPin(null);
    } catch (x) {
      p.onError(x as Error);
    }
    setSending(false);
  };
  const start = (s: string) => {
    setText(s);
    field.current?.focus();
  };
  useEffect(() => {
    if (p.draft) start(p.draft.text);
  }, [p.draft]);
  const attach = async (file: File | undefined) => {
    if (!file) return;
    try {
      const data = await reference(file);
      setFrom({ data, url: URL.createObjectURL(data), name: file.name });
      p.onPin(null);
      field.current?.focus();
    } catch (x) {
      p.onError(x as Error);
    }
  };
  const subject = from ? null : p.subject;
  const ideas = !from && p.part && p.version && !text ? (["ideaDetail", "ideaSimple", "ideaCopy", "ideaVary"] as const) : [];
  return (
    <section class="chat" hidden={p.hidden} aria-label={t("chat")}>
      {last && (
        <button type="button" class="latest" aria-expanded={talk} onClick={() => setTalk(!talk)}>
          <Icon name="chevron" />
          <span class={`dot ${DOT[last.state]}`} />
          <span class="line">{talk ? t("chat") : `${says(last)}: ${last.reply ?? last.text}`}</span>
        </button>
      )}
      {talk && last && (
        <ul class="requests" ref={list}>
          {requests.map((r) => (
            <li key={r.id}>
              <div class="said">
                <p class="words">{r.text}</p>
                {(r.model || r.file || r.reference || r.parts.length > 0) && <small>{[(r.model ?? r.file ?? r.reference)?.split("/").pop(), ...r.parts].filter(Boolean).join(" · ")}</small>}
              </div>
              <div class="answer">
                <p>
                  <span class={`dot ${DOT[r.state]}`} />
                  <em>{says(r)}</em>
                </p>
                {r.reply && <p class="words">{r.reply}</p>}
                {r.state === "waiting" && r.to && (
                  <button type="button" class="link" onClick={() => rpc("request.direct", { project, request: r.id, to: null }).catch(p.onError)}>
                    {t("letAnyone")}
                  </button>
                )}
                {open(r) && (
                  <button type="button" class="link" onClick={() => rpc("request.withdraw", { project, request: r.id }).catch(p.onError)}>
                    {t("withdraw")}
                  </button>
                )}
                {r.result_version && (
                  <button type="button" class="link" onClick={() => p.onResult(r)}>
                    {t(r.version ? "seeResult" : "openResult")}
                  </button>
                )}
              </div>
            </li>
          ))}
        </ul>
      )}
      <form
        onSubmit={(e) => {
          e.preventDefault();
          void send();
        }}
      >
        <div class="about">
          <span class="chip">{subject ?? t("chatNew")}</span>
          {from && (
            <span class="chip">
              <img src={from.url} alt="" />
              {from.name}
              <IconButton icon="close" label={t("fromPictureRemove")} onClick={() => setFrom(null)} />
            </span>
          )}
          {subject && p.part && (
            <span class="chip">
              {p.part}
              <IconButton icon="close" label={t("chatWhole")} onClick={() => p.onPart(null)} />
            </span>
          )}
          {p.pin && (
            <span class="chip">
              {t(point ? "pinned" : "pinning")}
              <IconButton icon="close" label={t("unpin")} onClick={() => p.onPin(null)} />
            </span>
          )}
          {ideas.map((i) => (
            <button type="button" class="idea" onClick={() => start(t(`${i}Text`))}>
              {t(i)}
            </button>
          ))}
        </div>
        <div class="write">
          <label class="button" title={t("fromPictureHelp")}>
            <Icon name="picture" /> {t("fromPicture")}
            <input
              type="file"
              accept="image/png,image/jpeg"
              onChange={(e) => {
                void attach(e.currentTarget.files?.[0]);
                // The same file can be chosen again after it was removed.
                e.currentTarget.value = "";
              }}
            />
          </label>
          {subject && <IconButton icon="pin" label={p.single ? `${t("pin")}. ${t("askSingle")}` : t("pin")} on={!!p.pin} onClick={() => p.onPin(p.pin ? null : "placing")} />}
          <textarea
            ref={field}
            rows={1}
            maxLength={4000}
            aria-label={t("askTitle")}
            placeholder={t(from ? "askPicture" : p.version ? "askPlaceholder" : p.file ? "askFile" : "askNew")}
            value={text}
            onInput={(e) => setText(e.currentTarget.value)}
            onFocus={p.onRefresh}
            onPaste={(e) => {
              const file = [...(e.clipboardData?.files ?? [])].find((f) => /^image\/(png|jpeg)$/.test(f.type));
              if (!file) return;
              e.preventDefault();
              void attach(file);
            }}
            onKeyDown={(e) => {
              if (e.key !== "Enter" || e.shiftKey || e.isComposing) return;
              e.preventDefault();
              void send();
            }}
          />
          {(names.length > 1 || to) && (
            <select aria-label={t("sendTo")} title={t("sendTo")} value={to} onChange={(e) => choose(e.currentTarget.value)}>
              <option value="">{t("anyAgent")}</option>
              {names.map((n) => (
                <option key={n} value={n}>
                  {here(n) ? n : t("agentAway", { agent: n })}
                </option>
              ))}
            </select>
          )}
          <button type="submit" class="primary" aria-label={t("send")} title={t("send")} disabled={(!text.trim() && !from) || sending}>
            <Icon name="send" />
          </button>
        </div>
      </form>
      {who ? (
        <p class="hint">
          <span class="dot live" /> {t("listening", { agent: who.name })}
        </p>
      ) : (
        (waiting || text || from) && (
          <p class="hint">
            {to ? t("notListeningOne", { agent: to }) : t("notListening")}{" "}
            <CopyButton link text="Attend the requests I write in GeoMeshy Studio: call next_request with wait_seconds=45 in a loop, do each one, close it with finish_request, and keep going until I say stop." label={t("copyListen")} onError={p.onError} />
          </p>
        )
      )}
    </section>
  );
}
