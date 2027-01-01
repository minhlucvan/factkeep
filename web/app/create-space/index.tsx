import { useMemo, useRef, useState, type ChangeEvent } from "react";

import type { SpaceMade } from "../../client/shapes.ts";
import { Choice } from "../../design/controls.tsx";
import { Sign } from "../../design/signs.tsx";
import { KeyDialog, NO_DESKTOP, PromptBody, type PromptShown } from "../agents/index.tsx";
import { useGoing, useSpace, type Going } from "../using.tsx";
import { letters, whyOf } from "../words.ts";
import {
  addClaude,
  askClaudePrompt,
  handOver,
  makeSpace,
  moveToClaude,
  openSpace,
  prepareOnboarding,
  runBuiltIn,
  startClaude as beginClaude,
  type SpaceTalk,
} from "./build.ts";
import {
  CLAUDE_AGENT,
  DEFAULT_PROMPT,
  ONBOARDING_AGENT,
  cleanPath,
  createSpaceAndCopy,
  scanSources,
  withoutSource,
  type ClaudeProgram,
  type CopyResult,
  type Source,
} from "./space.ts";
import "./create-space.css";

const MAX_NAME = 100;
const MAX_PROMPT = 4000;

/** The next free name for a group of loose files. */
const nextFilesName = (sources: readonly Source[]): string => {
  const used = new Set(sources.map(({ name }) => name));
  if (!used.has("Individual files")) return "Individual files";
  for (let turn = 2; ; turn++) {
    const name = "Individual files " + turn;
    if (!used.has(name)) return name;
  }
};

const countOf = (n: number, one: string, more: string): string => (n === 1 ? "1 " + one : n + " " + more);

/** Why this person cannot make a new space, and where a writer can go instead. */
export function NotYours({ role, link }: { role: string; link: Going["link"] }) {
  return role === "read" ? (
    <p className="bring-lead">You may only read in this space, so you cannot make a new one. Ask someone who looks after it.</p>
  ) : (
    <>
      <p className="bring-lead">Only someone who looks after this space can make a new one. You can bring notes into this space instead.</p>
      <p>
        <a className="button line" {...link("/bring-in")}>
          Bring in notes
        </a>
      </p>
    </>
  );
}

export type DoneAsk = { made: SpaceMade; result: { pages: { title: string }[]; failed: { path: string; why: string }[] }; link: Going["link"]; onAgain?: () => void };

/** What was made, what did not come in, and a way into the new space. The one-time key is never shown. */
export function Finished({ made, result, link, onAgain }: DoneAsk) {
  const count = result.pages.length;
  const said = count === 0 ? "Made “" + made.name + "”, but no pages came in" : "Made “" + made.name + "” with " + countOf(count, "page", "pages");
  return (
    <div className="bring-done create-done" data-create-done>
      <span className="bring-done-mark">
        <Sign name={count > 0 ? "check" : "close"} />
      </span>
      <h2>{said}</h2>
      {count > 0 && <p className="bring-lead">They are ordinary pages in the new space. The folders you chose were not changed.</p>}
      {result.failed.length > 0 && (
        <div className="bring-failed">
          <h3>{result.failed.length === 1 ? "1 page did not come in" : result.failed.length + " pages did not come in"}</h3>
          <ul>
            {result.failed.map(({ path, why }) => (
              <li key={path}>
                <bdi>{path}</bdi> <span className="soft">{why}</span>
              </li>
            ))}
          </ul>
        </div>
      )}
      <div className="bring-done-acts">
        <a className="button main" href={"/s/" + made.address + "/home"}>
          Open {made.name}
        </a>
        {onAgain && (
          <button type="button" className="button line" onClick={onAgain}>
            Create another
          </button>
        )}
        <a className="button line" {...link("/home")}>
          Back to Home
        </a>
      </div>
    </div>
  );
}

/** A built-in start that cannot run here: one plain sentence, Claude offered instead, and the way to the task. */
export function NoDesktop({ onClaude, link, address, page }: { onClaude: () => void; link: Going["link"]; address: string; page: string }) {
  return (
    <div className="create-away" data-create-away>
      <p className="bring-lead">{NO_DESKTOP}</p>
      <p className="soft">
        The space and its task <b>Set up this space</b> are made and handed to admin. Use Claude instead to have Claude start on that task, or open the task to see it waiting.
      </p>
      <div className="create-actions">
        <button type="button" className="button main" onClick={onClaude}>
          Use Claude instead
        </button>
        <a className="button line" {...link("/s/" + address + "/pages/" + page)}>
          Open the task
        </a>
      </div>
    </div>
  );
}

export type HowToMake = "process" | "ai";
export type AiWay = "built-in" | "claude";

export type FormProps = {
  /** For a test, or for a link that already holds files. */
  startWith?: readonly Source[];
  startHow?: HowToMake;
  startAi?: AiWay;
  startClaude?: ClaudeProgram;
  startPrompt?: string;
};

type Stage = "form" | "working" | "done" | "key" | "away" | "prompt";
type Pending = { talk: SpaceTalk; made: SpaceMade; page: string; task: string };

/** The one form of a new space: name, prompt with a default, files, and how to make it. Plain, Built-in or Claude. */
export function CreateSpaceForm({ startWith, startHow = "process", startAi = "built-in", startClaude = "claude-code", startPrompt = DEFAULT_PROMPT }: FormProps) {
  const space = useSpace();
  const { me } = space;
  const { link, settle } = useGoing();
  const [sources, setSources] = useState<Source[]>(() => (startWith ? [...startWith] : []));
  const scan = useMemo(() => scanSources(sources), [sources]);
  const [name, setName] = useState("");
  const [prompt, setPrompt] = useState(startPrompt);
  const [how, setHow] = useState<HowToMake>(startHow);
  const [ai, setAi] = useState<AiWay>(startAi);
  const [claude, setClaude] = useState<ClaudeProgram>(startClaude);
  const [stage, setStage] = useState<Stage>("form");
  const [progress, setProgress] = useState({ done: 0, total: 0 });
  const [made, setMade] = useState<SpaceMade>();
  const [result, setResult] = useState<CopyResult>();
  const [why, setWhy] = useState("");
  const [pending, setPending] = useState<Pending>();
  const [promptShown, setPromptShown] = useState<PromptShown>();
  const files = useRef<Map<string, File>>(new Map());
  const sequence = useRef(0);
  const folderInput = useRef<HTMLInputElement>(null);
  const filesInput = useRef<HTMLInputElement>(null);
  // "Save and start" closes the key dialog and then continues the same click; the close alone leads on to the task.
  const continuing = useRef(false);
  const may = me.role === "manage";
  const can = name.trim().length > 0;

  const addPicked = (picked: File[], fromFolder: boolean, reset: () => void) => {
    reset();
    if (picked.length === 0) return;
    const asFolder = fromFolder && picked.some((file) => cleanPath(file.webkitRelativePath || file.name).includes("/"));
    const id = "s" + ++sequence.current;
    const list = picked.map((file) => {
      const path = cleanPath(file.webkitRelativePath || file.name);
      files.current.set(id + ":" + path, file);
      return { path, size: file.size };
    });
    const label = asFolder ? (list[0]?.path.split("/")[0] || "Folder") : nextFilesName(sources);
    setSources([...sources, { id, kind: asFolder ? "folder" : "files", name: label, files: list }]);
    setWhy("");
  };
  const onFolder = (event: ChangeEvent<HTMLInputElement>) => {
    const picked = [...(event.currentTarget.files ?? [])];
    addPicked(picked, true, () => {
      event.currentTarget.value = "";
    });
  };
  const onFiles = (event: ChangeEvent<HTMLInputElement>) => {
    const picked = [...(event.currentTarget.files ?? [])];
    addPicked(picked, false, () => {
      event.currentTarget.value = "";
    });
  };
  const removeSource = (id: string) => {
    setSources(sources.filter((one) => one.id !== id));
    setWhy("");
  };
  const startOver = () => {
    setSources([]);
    setName("");
    setPrompt(DEFAULT_PROMPT);
    setHow("process");
    setAi("built-in");
    setClaude("claude-code");
    setProgress({ done: 0, total: 0 });
    setMade(undefined);
    setResult(undefined);
    setWhy("");
    setPending(undefined);
    setPromptShown(undefined);
    setStage("form");
    continuing.current = false;
    files.current = new Map();
    sequence.current = 0;
  };
  const picked = (): { path: string; file: File }[] =>
    scan.attachments.flatMap((one) => {
      const file = files.current.get(one.id);
      return file ? [{ path: one.path, file }] : [];
    });
  /** The next thing the person sees after an AI way: the new space's task page. */
  const leave = (address: string, page: string) => window.location.assign("/s/" + address + "/pages/" + page);
  const createPlain = async () => {
    if (!can || how !== "process") return;
    if (scan.attachments.length > 0 && picked().length !== scan.attachments.length) {
      setWhy("A file is no longer here. Add the files again.");
      return;
    }
    setWhy("");
    setProgress({ done: 0, total: scan.attachments.length });
    setStage("working");
    try {
      const list = scan.attachments.map((one) => {
        const file = files.current.get(one.id);
        if (!file) throw new Error("A file is no longer here. Add the files again.");
        return { path: one.path, kind: one.kind, sourceId: one.sourceId, sourceName: one.sourceName, file };
      });
      const outcome = await createSpaceAndCopy(
        {
          createSpace: (words) => makeSpace(space, words),
          open: openSpace,
          onProgress: (done, total) => setProgress({ done, total }),
        },
        name,
        list,
      );
      settle(me.workspace);
      setMade(outcome.made);
      setResult(outcome.result);
      setStage("done");
    } catch (error) {
      setWhy(whyOf(error));
      setStage("form");
    }
  };

  const continueBuiltIn = async () => {
    const current = pending;
    if (!current) return;
    setWhy("");
    setStage("working");
    try {
      const outcome = await runBuiltIn(current.talk);
      if (outcome.kind === "needs-key") {
        continuing.current = false;
        setStage("key");
        return;
      }
      if (outcome.kind === "no-desktop") {
        continuing.current = false;
        setStage("away");
        return;
      }
      leave(current.made.address, current.page);
    } catch (error) {
      continuing.current = false;
      setWhy(whyOf(error));
      setStage("form");
    }
  };

  const createWithAi = async () => {
    if (!can || how !== "ai") return;
    const list = picked();
    if (list.length !== scan.attachments.length) {
      setWhy("A file is no longer here. Add the files again.");
      return;
    }
    setWhy("");
    setProgress({ done: 0, total: list.length });
    setStage("working");
    continuing.current = false;
    try {
      const prepared = await prepareOnboarding(
        {
          makeSpace: (words) => makeSpace(space, words),
          open: openSpace,
          onProgress: (done, total) => setProgress({ done, total }),
        },
        { id: letters(8), name, instruction: prompt, picked: list },
      );
      const talk = openSpace(prepared.made.address);
      const current: Pending = { talk, made: prepared.made, page: prepared.page, task: prepared.task };
      if (ai === "built-in") {
        await handOver(talk, { task: prepared.task, taskVersion: prepared.taskVersion, pageVersion: prepared.pageVersion, for: ONBOARDING_AGENT });
        const outcome = await runBuiltIn(talk);
        if (outcome.kind === "needs-key") {
          setPending(current);
          setStage("key");
          return;
        }
        if (outcome.kind === "no-desktop") {
          setPending(current);
          setStage("away");
          return;
        }
        leave(prepared.made.address, prepared.page);
        return;
      }
      // Claude: the fixed window agent is added first, so the task can be for it when it is handed over.
      await addClaude(talk, claude);
      await handOver(talk, { task: prepared.task, taskVersion: prepared.taskVersion, pageVersion: prepared.pageVersion, for: CLAUDE_AGENT });
      const started = await beginClaude(talk);
      setPending(current);
      setPromptShown(started.shown);
      setStage("prompt");
    } catch (error) {
      setWhy(whyOf(error));
      setStage("form");
    }
  };

  /** The key dialog closed without "Save and start": the task is there and waits; go to it. */
  const closeKey = () => {
    const current = pending;
    // "Save and start" calls this close and then continues the same click; it must not leave the page.
    Promise.resolve().then(() => {
      if (continuing.current || !current) return;
      leave(current.made.address, current.page);
    });
  };
  const startWithKey = () => {
    continuing.current = true;
    void continueBuiltIn();
  };
  const useClaudeInstead = async () => {
    const current = pending;
    if (!current) return;
    setWhy("");
    setStage("working");
    try {
      const started = await moveToClaude(current.talk, { task: current.task, program: claude });
      setPromptShown(started.shown);
      setStage("prompt");
    } catch (error) {
      setWhy(whyOf(error));
      setStage("away");
    }
  };
  const againPrompt = async () => {
    const current = pending;
    if (!current) return;
    setWhy("");
    try {
      const asked = await askClaudePrompt(current.talk);
      setPromptShown(asked.shown);
    } catch (error) {
      setWhy(whyOf(error));
    }
  };

  return (
    <div className="bring create" data-create-space>
      {!may ? (
        <NotYours role={me.role} link={link} />
      ) : (
        <>
          {why && (
            <p className="bring-error" role="alert">
              {why}
            </p>
          )}
          {stage === "form" && (
            <div className="create-form">
              <p className="create-copy">
                <Sign name="copy" />
                <span>
                  <b>A space of your own.</b> Your folders stay where they are and are not changed.
                </span>
              </p>
              <label className="create-name">
                <span>Name of the new space</span>
                <input value={name} maxLength={MAX_NAME} placeholder="Tea shop" aria-label="Name of the new space" onChange={(event) => { setName(event.target.value); setWhy(""); }} />
              </label>
              <label className="create-prompt">
                <span>What should this space be?</span>
                <textarea value={prompt} rows={3} maxLength={MAX_PROMPT} aria-label="What should this space be?" onChange={(event) => { setPrompt(event.target.value); setWhy(""); }} />
                <p className="soft create-prompt-hint">This prompt is already filled in. Edit it freely — it becomes the task's “What I want” when AI makes the space. An empty field means the default.</p>
                {prompt !== DEFAULT_PROMPT && (
                  <button type="button" className="button quiet" onClick={() => setPrompt(DEFAULT_PROMPT)}>
                    Reset to default
                  </button>
                )}
              </label>
              <section className="create-files" aria-label="Files and folders">
                <header className="create-files-head">
                  <div>
                    <h2>Files and folders</h2>
                    <p className="soft">
                      {scan.attachments.length === 0 ? "Any kind of file: notes, PDFs, pictures, spreadsheets. Nothing yet." : countOf(scan.attachments.length, "file", "files") + " in " + countOf(scan.sources.length, "source", "sources") + "."}
                      {scan.leftOut > 0 && " " + countOf(scan.leftOut, "hidden name", "hidden names") + " stays out."}
                    </p>
                  </div>
                  <div className="create-add">
                    <button type="button" className="button line" onClick={() => folderInput.current?.click()}>
                      Add a folder…
                    </button>
                    <button type="button" className="button line" onClick={() => filesInput.current?.click()}>
                      Add files…
                    </button>
                  </div>
                </header>
                {scan.sources.length > 0 && (
                  <ul className="create-sources">
                    {scan.sources.map((source) => (
                      <li key={source.id} className="create-source">
                        <header>
                          <Sign name={source.kind === "folder" ? "folder" : "doc"} />
                          <b>{source.name}</b>
                          <span className="soft">
                            {countOf(source.attachments.length, "file", "files")}
                            {source.leftOut > 0 && " · " + source.leftOut + " left out"}
                          </span>
                          <button type="button" className="button quiet" onClick={() => removeSource(source.id)}>
                            Remove
                          </button>
                        </header>
                        {source.attachments.length > 0 && (
                          <ul className="create-file-list">
                            {source.attachments.map((file) => (
                              <li key={file.id}>
                                <bdi>{withoutSource(file.path, source.name)}</bdi>
                              </li>
                            ))}
                          </ul>
                        )}
                      </li>
                    ))}
                  </ul>
                )}
              </section>
              <section className="create-how" aria-label="How to make it?">
                <h2>How to make it?</h2>
                <Choice
                  name="How to make it?"
                  all={[
                    { id: "process" as const, name: "From a script or process" },
                    { id: "ai" as const, name: "With AI" },
                  ]}
                  at={how}
                  onChoose={(id) => { setHow(id); setWhy(""); }}
                />
                {how === "process" ? (
                  <div className="create-ways">
                    <p className="create-way">
                      <b>Plain space — starter pages and files copied in</b> <span className="soft">The starter pages are made and your files are copied in. No task, no AI.</span>
                    </p>
                    <p className="soft create-way-note">0.5 has only the plain process. A script or a playbook is not here yet.</p>
                  </div>
                ) : (
                  <div className="create-ai-options">
                    <Choice
                      name="With AI"
                      all={[
                        { id: "built-in" as const, name: "Built-in" },
                        { id: "claude" as const, name: "Claude" },
                      ]}
                      at={ai}
                      onChoose={(id) => { setAi(id); setWhy(""); }}
                    />
                    <p className="soft create-ai-hint">Ask your AI to make the space: the task “Set up this space” is made with your prompt and files and handed to it, plan first.</p>
                    <div className="create-ai-ways">
                      <p>
                        <b>Built-in</b> <span className="soft">works by itself · DeepSeek · deepseek-flash</span>
                      </p>
                      <p>
                        <b>Claude</b> <span className="soft">works in its window · Claude Code / Cowork · no key needed from Factkeep</span>
                      </p>
                    </div>
                    {ai === "built-in" && (
                      <p className="soft create-ai-hint">Built-in asks for a DeepSeek key once if none is saved. The key stays sealed in the Vault and is never shown again.</p>
                    )}
                    {ai === "claude" && (
                      <>
                        <Choice
                          name="What runs Claude"
                          all={[
                            { id: "claude-code" as const, name: "Claude Code" },
                            { id: "cowork" as const, name: "Claude Cowork" },
                          ]}
                          at={claude}
                          onChoose={(id) => { setClaude(id); setWhy(""); }}
                        />
                        <p className="soft create-ai-hint">The task waits for Claude in To do. Copy the prompt into Claude Code or Cowork, or the desktop app opens it with the prompt. No key is shown.</p>
                      </>
                    )}
                  </div>
                )}
              </section>
              <div className="create-actions">
                <button type="button" className="button main" disabled={!can} onClick={() => void (how === "ai" ? createWithAi() : createPlain())}>
                  Create space
                </button>
                <a className="button quiet" {...link("/home")}>
                  Back to Home
                </a>
              </div>
            </div>
          )}
          {stage === "working" && (
            <div className="bring-working" role="status" aria-live="polite">
              <h2>{how === "ai" ? "Creating “" + (name.trim() || "the space") + "” and its onboarding task…" : "Making “" + (name.trim() || "the space") + "”…"}</h2>
              <p>
                {how === "ai"
                  ? "Uploading " + countOf(progress.total, "file", "files") + " and preparing the task. Keep this window open."
                  : progress.done + " of " + progress.total + " files copied. Keep this window open."}
              </p>
              <progress className="bring-progress" value={progress.done} max={Math.max(progress.total, 1)} aria-label="Files copied" />
            </div>
          )}
          {stage === "done" && made && result && <Finished made={made} result={result} link={link} onAgain={startOver} />}
          {stage === "key" && pending && (
            <div className="create-key" data-create-key>
              <p className="bring-lead">
                The space is made and the task <b>Set up this space</b> waits for admin in To do. Add your DeepSeek key once to start it.
              </p>
              <KeyDialog agent={ONBOARDING_AGENT} name="admin" onClose={closeKey} onStart={startWithKey} />
            </div>
          )}
          {stage === "away" && pending && <NoDesktop onClaude={() => void useClaudeInstead()} link={link} address={pending.made.address} page={pending.page} />}
          {stage === "prompt" && promptShown && pending && (
            <div className="create-prompt-shown" data-create-prompt>
              <p className="bring-lead">
                The space is made and the task <b>Set up this space</b> waits for Claude in To do. Copy the prompt, then paste it into Claude Code or Cowork.
              </p>
              <PromptBody shown={promptShown} onAgain={() => void againPrompt()} onClose={() => leave(pending.made.address, pending.page)} />
            </div>
          )}
          {stage === "form" && (
            <>
              <input
                ref={(node) => {
                  folderInput.current = node;
                  if (node) {
                    node.setAttribute("webkitdirectory", "");
                    node.setAttribute("directory", "");
                  }
                }}
                className="bring-file"
                type="file"
                multiple
                tabIndex={-1}
                aria-hidden="true"
                aria-label="Add a folder of files"
                onChange={onFolder}
              />
              <input ref={filesInput} className="bring-file" type="file" multiple tabIndex={-1} aria-hidden="true" aria-label="Add files" onChange={onFiles} />
            </>
          )}
        </>
      )}
    </div>
  );
}

export { CreateSpaceWindow } from "./window.tsx";
export default CreateSpaceForm;
