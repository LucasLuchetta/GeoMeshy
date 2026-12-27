import { useEffect, useState } from "preact/hooks";
import { rpc } from "./api";
import { bytes, t } from "./i18n";
import type { Client, ProjectState, Storage } from "./types";
import { Dialog } from "./ui";

export function Connect(p: { state: ProjectState; onClose(): void; onError(e: Error): void }) {
  const [clients, setClients] = useState<Client[]>([]);
  const [id, setId] = useState("claude-code");
  const [build, setBuild] = useState(true);
  const [copied, setCopied] = useState(false);
  const [done, setDone] = useState("");
  const project = p.state.project.id;
  useEffect(() => {
    rpc<Client[]>("clients.setup", { project, build }).then(setClients, p.onError);
  }, [project, build, done]);
  useEffect(() => {
    setCopied(false);
    setDone("");
  }, [id, build]);
  const [tested, setTested] = useState("");
  const change = (method: string) =>
    rpc<{ file: string; backup: string | null }>(method, { project, client: id, build }).then((r) => setDone(t(method === "clients.write" ? "clientWritten" : "clientRemoved", { file: r.file }) + (r.backup ? ` ${t("clientBackup", { file: r.backup })}` : "")), p.onError);
  const test = () => {
    setTested(t("testing"));
    rpc<{ version: string; ms: number }>("clients.test", { project }).then((r) => setTested(t("testOk", r)), (e: Error) => setTested(t("testBad", { error: e.message })));
  };
  const c = clients.find((x) => x.id === id);
  return (
    <Dialog title={t("connect")} onClose={p.onClose} wide>
      <p>{t("connectText")}</p>
      <div class="group tabs" role="group">
        {clients.map((x) => (
          <button type="button" class="text" aria-pressed={x.id === id} onClick={() => setId(x.id)}>
            {x.name}
            {x.detected && <small> · {t("detected")}</small>}
          </button>
        ))}
      </div>
      <label class="check">
        <input type="checkbox" checked={build} onChange={(e) => setBuild(e.currentTarget.checked)} /> {t("connectWrites")}
      </label>
      {c?.file && (
        <section class="setup">
          <h3>{t("setupHere")}</h3>
          <p>{t(`client.${c.state}`, { file: c.file })}</p>
          {c.state !== "unreadable" && (
            <>
              <details open={c.state === "none"}>
                <summary>{t("setupShow", { file: c.file })}</summary>
                <pre>{c.entry}</pre>
              </details>
              <p class="hint">{t("setupNote")} {t(`trust.${c.id}`)}</p>
              <div class="actions">
                {c.state !== "none" && (
                  <button type="button" onClick={() => change("clients.remove")}>
                    {t("setupRemove")}
                  </button>
                )}
                {c.state !== (build ? "build" : "read") && (
                  <button type="button" class="primary" onClick={() => change("clients.write")}>
                    {t(c.state === "none" ? "setupWrite" : "setupReplace", { file: c.file })}
                  </button>
                )}
              </div>
            </>
          )}
          {done && <p role="status">{done}</p>}
        </section>
      )}
      {c && (
        <>
          {c.file && <h3>{t("setupManual")}</h3>}
          <p class="hint">{c.id === "other" ? t("connectOther") : c.kind === "command" ? t("connectCommand") : t("connectFile", { where: c.where })}</p>
          <div class="code">
            <pre>{c.text}</pre>
            <button type="button" onClick={() => navigator.clipboard.writeText(c.text).then(() => setCopied(true), p.onError)}>
              {t(copied ? "copied" : "copy")}
            </button>
          </div>
        </>
      )}
      <h3>{t("connectTest")}</h3>
      <p>
        <button type="button" onClick={test}>
          {t("testNow")}
        </button>{" "}
        <span role="status">{tested}</span>
      </p>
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

interface Ask {
  title: string;
  text: string;
  action: string;
  yes(): void;
}

export function StorageDialog(p: { project: string; modified: string; memory: string; onClose(): void; onError(e: Error): void }) {
  const { project } = p;
  const [s, setS] = useState<Storage | null>(null);
  const [ask, setAsk] = useState<Ask | null>(null);
  const [note, setNote] = useState("");
  const load = () => rpc<Storage>("storage.list", { project }).then(setS, p.onError);
  // Builds change the numbers while this is open.
  useEffect(() => void load(), [project, p.modified]);
  const run = (method: string, params: object = {}) => {
    setNote("");
    rpc<number | true>(method, { project, ...params })
      .then((r) => typeof r === "number" && setNote(t("freed", { b: bytes(r) })), p.onError)
      .then(load);
  };
  const most = Math.max(1, ...(s?.assets.map((a) => a.bytes) ?? []));
  return (
    <>
      <Dialog title={t("usage")} onClose={p.onClose} wide>
        <p class="hint">{t("storageText")}</p>
        {s && (
          <div class="storage">
            {s.assets.length === 0 && <p>{t("storageNone")}</p>}
            <ul>
              {s.assets.map((a) => (
                <li key={a.asset}>
                  <span class="name" title={a.model}>
                    {a.name}
                    <small>{t("storedVersions", { n: a.versions })}</small>
                  </span>
                  <span class="size">
                    {bytes(a.bytes)}
                    <span class="meter">
                      <span style={{ width: `${(a.bytes / most) * 100}%` }} />
                    </span>
                  </span>
                  <span class="actions">
                    {a.old_versions > 0 && (
                      <button
                        type="button"
                        onClick={() =>
                          setAsk({
                            title: t("deleteOld"),
                            text: t("deleteOldText", { name: a.name, n: a.old_versions, b: bytes(a.old_bytes) }),
                            action: t("deleteOld"),
                            yes: () => run("storage.trash", { asset: a.asset, what: "old" }),
                          })
                        }
                      >
                        {t("deleteOld")} ({bytes(a.old_bytes)})
                      </button>
                    )}
                    <button
                      type="button"
                      onClick={() =>
                        setAsk({
                          title: t("deleteAllTitle"),
                          text: t("deleteAllText", { name: a.name, model: a.model }),
                          action: t("deleteAll"),
                          yes: () => run("storage.trash", { asset: a.asset, what: "all" }),
                        })
                      }
                    >
                      {t("deleteAll")}
                    </button>
                  </span>
                </li>
              ))}
            </ul>
            {(s.trash.length > 0 || s.trash_bytes > 0) && (
              <>
                <h3>
                  <span>
                    {t("trash")} <span class="note">{bytes(s.trash_bytes)}</span>
                  </span>
                  <button
                    type="button"
                    onClick={() => setAsk({ title: t("emptyTrashTitle"), text: t("emptyTrashText", { b: bytes(s.trash_bytes) }), action: t("emptyTrash"), yes: () => run("storage.empty_trash") })}
                  >
                    {t("emptyTrash")}
                  </button>
                </h3>
                <p class="hint">{t("trashNote")}</p>
                <ul>
                  {s.trash.map((a) => (
                    <li key={a.asset}>
                      <span class="name" title={a.model ?? ""}>
                        {a.name ?? a.asset}
                        <small>
                          {t("storedVersions", { n: a.versions })}
                          {a.whole && `, ${t("trashWhole")}`}
                        </small>
                      </span>
                      <span class="size">{bytes(a.bytes)}</span>
                      <span class="actions">
                        <button type="button" onClick={() => run("storage.restore", { asset: a.asset })}>
                          {t("restore")}
                        </button>
                      </span>
                    </li>
                  ))}
                </ul>
              </>
            )}
            {s.previews_bytes > 0 && (
              <h3>
                <span>
                  {t("previews")} <span class="note">{bytes(s.previews_bytes)}</span>
                </span>
                <button type="button" onClick={() => run("storage.clear_previews")}>
                  {t("clearPreviews")}
                </button>
              </h3>
            )}
            <p role="status">{note}</p>
          </div>
        )}
        <h3>{t("memoryNow")}</h3>
        <p class="hint">{p.memory}</p>
      </Dialog>
      {ask && <Confirm title={ask.title} text={ask.text} action={ask.action} onYes={ask.yes} onClose={() => setAsk(null)} />}
    </>
  );
}

export function NameDialog(p: { title: string; text: string; value: string; action: string; onYes(name: string): void; onClose(): void }) {
  const [name, setName] = useState(p.value);
  return (
    <Dialog title={p.title} onClose={p.onClose}>
      <p class="hint">{p.text}</p>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          p.onYes(name.trim());
          p.onClose();
        }}
      >
        <input class="full" aria-label={t("name")} maxLength={80} value={name} onInput={(e) => setName(e.currentTarget.value)} />
        <footer>
          <button type="button" onClick={p.onClose}>
            {t("cancel")}
          </button>
          <button type="submit" class="primary" disabled={!name.trim()}>
            {p.action}
          </button>
        </footer>
      </form>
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
