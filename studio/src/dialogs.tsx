import { useEffect, useState } from "preact/hooks";
import { rpc } from "./api";
import { t } from "./i18n";
import type { Client, ProjectState } from "./types";
import { Dialog } from "./ui";

export function Connect(p: { state: ProjectState; onClose(): void; onError(e: Error): void }) {
  const [clients, setClients] = useState<Client[]>([]);
  const [id, setId] = useState("claude-code");
  const [build, setBuild] = useState(true);
  const [copied, setCopied] = useState(false);
  const project = p.state.project.id;
  useEffect(() => {
    rpc<Client[]>("clients.setup", { project, build }).then(setClients, p.onError);
  }, [project, build]);
  useEffect(() => setCopied(false), [id, build]);
  const c = clients.find((x) => x.id === id);
  return (
    <Dialog title={t("connect")} onClose={p.onClose} wide>
      <p>{t("connectText")}</p>
      <div class="group tabs" role="group">
        {clients.map((x) => (
          <button type="button" class="text" aria-pressed={x.id === id} onClick={() => setId(x.id)}>
            {x.name}
          </button>
        ))}
      </div>
      {c && (
        <>
          <p class="hint">{c.id === "other" ? t("connectOther") : c.kind === "command" ? t("connectCommand") : t("connectFile", { where: c.where })}</p>
          <div class="code">
            <pre>{c.text}</pre>
            <button type="button" onClick={() => navigator.clipboard.writeText(c.text).then(() => setCopied(true), p.onError)}>
              {t(copied ? "copied" : "copy")}
            </button>
          </div>
        </>
      )}
      <label class="check">
        <input type="checkbox" checked={build} onChange={(e) => setBuild(e.currentTarget.checked)} /> {t("connectWrites")}
      </label>
      <h3>{t("connectLive")}</h3>
      {p.state.agents.length === 0 ? (
        <p class="hint">{t("connectWait")}</p>
      ) : (
        <ul>
          {p.state.agents.map((a) => (
            <li class="agent">
              <span class="dot live" /> {a.name} <span class="note">{a.version}</span>
            </li>
          ))}
        </ul>
      )}
    </Dialog>
  );
}

export function Confirm(p: { title: string; text: string; action: string; onYes(): void; onClose(): void }) {
  return (
    <Dialog title={p.title} onClose={p.onClose}>
      <p>{p.text}</p>
      <footer>
        <button type="button" onClick={p.onClose}>
          {t("cancel")}
        </button>
        <button
          type="button"
          class="primary"
          onClick={() => {
            p.onYes();
            p.onClose();
          }}
        >
          {p.action}
        </button>
      </footer>
    </Dialog>
  );
}
