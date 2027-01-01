import { useEffect, useMemo, useRef, useState, type ChangeEvent, type ReactNode } from "react";

import type { Agents, SpaceMade, Tasks } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { Page } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { AGENTS } from "../questions.ts";
import { useAnswer, useGoing, useSpace, type Going } from "../using.tsx";
import { letters, nameOf, whyOf } from "../words.ts";
import {
  BUILD_TASKS,
  askForChanges,
  dropBuild,
  makeSpace,
  markdownOf,
  openSpace,
  pageReadOf,
  readKept,
  startBuild,
  type PageRead,
} from "./build.ts";
import {
  briefKey,
  buildScope,
  cleanPath,
  createSpaceAndCopy,
  createSpaceFromPlan,
  planKey,
  readBrief,
  readPlan,
  scanSources,
  withoutSource,
  wordsOfKey,
  type BuildMeta,
  type CopyResult,
  type Plan,
  type PlanResult,
  type Source,
} from "./space.ts";
import "./create-space.css";

const MAX_NAME = 100;
const MAX_INSTRUCTION = 4000;

/** The next free name for a group of loose files. */
const nextFilesName = (sources: readonly Source[]): string => {
  const used = new Set(sources.map(({ name }) => name));
  if (!used.has("Individual files")) return "Individual files";
  for (let turn = 2; ; turn++) {
    const name = `Individual files ${turn}`;
    if (!used.has(name)) return name;
  }
};

const countOf = (n: number, one: string, more: string): string => (n === 1 ? `1 ${one}` : `${n} ${more}`);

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
  const said = count === 0 ? `Made “${made.name}”, but no pages came in` : `Made “${made.name}” with ${countOf(count, "page", "pages")}`;
  return (
    <div className="bring-done create-done" data-create-done>
      <span className="bring-done-mark">
        <Sign name={count > 0 ? "check" : "close"} />
      </span>
      <h2>{said}</h2>
      {count > 0 && <p className="bring-lead">They are ordinary pages in the new space. The folders you chose were not changed.</p>}
      {result.failed.length > 0 && (
        <div className="bring-failed">
          <h3>{result.failed.length === 1 ? "1 page did not come in" : `${result.failed.length} pages did not come in`}</h3>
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
        <a className="button main" href={`/s/${made.address}/home`}>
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

type Stage = "form" | "working" | "done";

export type FormProps = {
  /** For a test, or for a link that already holds files. */
  startWith?: readonly Source[];
  startAi?: boolean;
  startAgent?: string;
  startInstruction?: string;
};

/** Name, files, and perhaps an assistant to plan a new space. */
export function CreateSpaceForm({ startWith, startAi = false, startAgent, startInstruction = "" }: FormProps) {
  const space = useSpace();
  const { me } = space;
  const { link, go, settle } = useGoing();
  const [sources, setSources] = useState<Source[]>(() => (startWith ? [...startWith] : []));
  const scan = useMemo(() => scanSources(sources), [sources]);
  const [name, setName] = useState("");
  const [ai, setAi] = useState(startAi);
  const [agent, setAgent] = useState<string | undefined>(startAgent);
  const [instruction, setInstruction] = useState(startInstruction);
  const [stage, setStage] = useState<Stage>("form");
  const [progress, setProgress] = useState({ done: 0, total: 0 });
  const [made, setMade] = useState<SpaceMade>();
  const [result, setResult] = useState<CopyResult>();
  const [why, setWhy] = useState("");
  const files = useRef<Map<string, File>>(new Map());
  const sequence = useRef(0);
  const folderInput = useRef<HTMLInputElement>(null);
  const filesInput = useRef<HTMLInputElement>(null);
  const may = me.role === "manage";
  const { value: agentList } = useAnswer<Agents>(may && ai ? AGENTS : null);
  const agents = agentList?.agents ?? [];
  const chosen = agent ?? (agents.find((one) => one.agent === "agents/admin")?.agent ?? agents[0]?.agent);
  const canPlain = name.trim().length > 0;
  const canAi = name.trim().length > 0 && chosen !== undefined && (instruction.trim().length > 0 || scan.attachments.length > 0);

  // A person may pick files, then type, then turn AI on or off; nothing is sent until the button is pressed.
  const addPicked = (picked: File[], fromFolder: boolean, reset: () => void) => {
    reset();
    if (picked.length === 0) return;
    const asFolder = fromFolder && picked.some((file) => cleanPath(file.webkitRelativePath || file.name).includes("/"));
    const id = `s${++sequence.current}`;
    const list = picked.map((file) => {
      const path = cleanPath(file.webkitRelativePath || file.name);
      files.current.set(`${id}:${path}`, file);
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
    setAi(false);
    setAgent(undefined);
    setInstruction("");
    setProgress({ done: 0, total: 0 });
    setMade(undefined);
    setResult(undefined);
    setWhy("");
    setStage("form");
    files.current = new Map();
    sequence.current = 0;
  };
  const picked = (): { path: string; file: File }[] =>
    scan.attachments.flatMap((one) => {
      const file = files.current.get(one.id);
      return file ? [{ path: one.path, file }] : [];
    });
  const createPlain = async () => {
    if (!canPlain || scan.attachments.length > 0 && picked().length !== scan.attachments.length) {
      if (scan.attachments.length > 0 && picked().length !== scan.attachments.length) setWhy("A file is no longer here. Add the files again.");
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
  const beginAi = async () => {
    if (!canAi || chosen === undefined) return;
    const list = picked();
    if (list.length !== scan.attachments.length) {
      setWhy("A file is no longer here. Add the files again.");
      return;
    }
    setWhy("");
    setProgress({ done: 0, total: list.length });
    setStage("working");
    try {
      const id = letters(8);
      await startBuild({
        space,
        id,
        name,
        agent: chosen,
        instruction,
        picked: list,
        onProgress: (done, total) => setProgress({ done, total }),
      });
      go(`/create-space?build=${id}`);
    } catch (error) {
      setWhy(whyOf(error));
      setStage("form");
    }
  };

  return (
    <Page look={LOOKS.createSpace} title="Create a space" short="Create a space">
      <div className="bring create" data-create-space>
        {!may ? (
          <NotYours role={me.role} link={link} />
        ) : (
          <>
            <p className="bring-copy">
              <Sign name="copy" />
              <span>
                <b>A space of your own.</b> Your folders stay where they are and are not changed.
              </span>
            </p>
            {why && (
              <p className="bring-error" role="alert">
                {why}
              </p>
            )}
            {stage === "form" && (
              <div className="create-form">
                <label className="create-name">
                  <span>Name of the new space</span>
                  <input value={name} maxLength={MAX_NAME} placeholder="Tea shop" aria-label="Name of the new space" onChange={(event) => { setName(event.target.value); setWhy(""); }} />
                </label>
                <section className="create-files" aria-label="Files and folders">
                  <header className="create-files-head">
                    <div>
                      <h2>Files and folders</h2>
                      <p className="soft">
                        {scan.attachments.length === 0 ? "Any kind of file: notes, PDFs, pictures, spreadsheets. Nothing yet." : `${countOf(scan.attachments.length, "file", "files")} in ${countOf(scan.sources.length, "source", "sources")}.`}
                        {scan.leftOut > 0 && ` ${countOf(scan.leftOut, "hidden name", "hidden names")} stays out.`}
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
                            <span className="soft">{countOf(source.attachments.length, "file", "files")}{source.leftOut > 0 && ` · ${source.leftOut} left out`}</span>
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
                <section className="create-ai" aria-label="Start with AI">
                  <label className="create-toggle">
                    <input type="checkbox" checked={ai} onChange={(event) => { setAi(event.target.checked); setWhy(""); }} />
                    <span>
                      <b>Start with AI</b>
                      <span className="soft">Let an assistant read the files and write a plan first. You approve the plan before the space is made.</span>
                    </span>
                  </label>
                  {ai && (
                    <div className="create-ai-options">
                      <fieldset className="create-pick">
                        <legend>Which assistant?</legend>
                        {agents.length === 0 ? (
                          <p className="soft">Looking for the assistants of this space…</p>
                        ) : (
                          agents.map((one) => (
                            <label key={one.agent} className="create-assistant">
                              <input type="radio" name="assistant" checked={chosen === one.agent} onChange={() => setAgent(one.agent)} />
                              <span>
                                <b>{nameOf(one.agent)}</b>
                                {one.job && <span className="soft"> — {one.job}</span>}
                              </span>
                            </label>
                          ))
                        )}
                      </fieldset>
                      <label className="create-instruction">
                        <span>What should the assistant do?</span>
                        <textarea
                          value={instruction}
                          rows={4}
                          maxLength={MAX_INSTRUCTION}
                          placeholder="What is this space for? What should it arrange, keep or leave out?"
                          aria-label="What should the assistant do?"
                          onChange={(event) => { setInstruction(event.target.value); setWhy(""); }}
                        />
                      </label>
                      <p className="soft create-ai-hint">The assistant gets a task with these files and writes a plan. You will see the plan before anything is made.</p>
                    </div>
                  )}
                </section>
                <div className="create-actions">
                  <button type="button" className="button main" disabled={ai ? !canAi : !canPlain} onClick={() => void (ai ? beginAi() : createPlain())}>
                    {ai ? "Start with AI" : "Create space"}
                  </button>
                  <a className="button quiet" {...link("/home")}>
                    Back to Home
                  </a>
                </div>
              </div>
            )}
            {stage === "working" && (
              <div className="bring-working" role="status" aria-live="polite">
                <h2>{ai ? `Getting “${name.trim() || "the space"}” ready for the assistant…` : `Making “${name.trim() || "the space"}”…`}</h2>
                <p>{ai ? `Uploading ${countOf(progress.total, "file", "files")}. Keep this page open.` : `${progress.done} of ${progress.total} files copied. Keep this page open.`}</p>
                <progress className="bring-progress" value={progress.done} max={Math.max(progress.total, 1)} aria-label="Files copied" />
              </div>
            )}
            {stage === "done" && made && result && <Finished made={made} result={result} link={link} onAgain={startOver} />}
            {(stage === "form" || stage === "working") && (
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
    </Page>
  );
}

export type BuildProps = { id: string };

/** One build: wait for the assistant's plan, review it, ask for changes or create the space from it. */
export function Build({ id }: BuildProps) {
  const space = useSpace();
  const { me } = space;
  const { link, settle } = useGoing();
  const briefQ = pageReadOf(briefKey(id));
  const planQ = pageReadOf(planKey(id));
  const { value: briefValue } = useAnswer<PageRead>(briefQ);
  const { value: planValue } = useAnswer<PageRead>(planQ);
  const { value: tasksValue } = useAnswer<Tasks>(BUILD_TASKS);
  const [stage, setStage] = useState<Stage>("form");
  const [baseVersion, setBaseVersion] = useState(0);
  const [feedback, setFeedback] = useState("");
  const [isAsking, setAsking] = useState(false);
  const [isSending, setSending] = useState(false);
  const [progress, setProgress] = useState({ done: 0, total: 0 });
  const [made, setMade] = useState<{ made: SpaceMade; result: PlanResult }>();
  const [why, setWhy] = useState("");
  useEffect(() => {
    const timer = setInterval(() => {
      for (const question of [briefQ, planQ, BUILD_TASKS]) space.answers.again(question);
    }, 3000);
    return () => clearInterval(timer);
  }, [space, briefQ, planQ]);
  const may = me.role === "manage";
  const brief = markdownOf(briefValue);
  const meta: BuildMeta | undefined = brief ? readBrief(brief) : undefined;
  const planWords = markdownOf(planValue);
  const version = planValue?.version ?? 0;
  const read = planWords !== undefined && meta ? readPlan(planWords, meta.files, meta.name) : undefined;
  const isRevising = baseVersion > 0 && version <= baseVersion;
  const buildTasks = (tasksValue?.lines ?? []).filter((one) => one.scope === buildScope(id));
  const finishedWithout = planWords === undefined && buildTasks.some((one) => one.stage === "done" || one.stage === "dropped");
  const create = async () => {
    if (!meta || !read?.plan || stage === "working") return;
    setWhy("");
    setProgress({ done: 0, total: read.plan.pages.length + 2 });
    setStage("working");
    try {
      const outcome = await createSpaceFromPlan(
        {
          createSpace: (words) => makeSpace(space, words),
          open: openSpace,
          read: (sha256) => readKept(me.workspace, sha256),
          onProgress: (done, total) => setProgress({ done, total }),
        },
        meta,
        read.plan,
      );
      settle(me.workspace);
      await dropBuild(space, [
        { key: briefKey(id), version: briefValue?.version ?? 0 },
        { key: planKey(id), version },
      ]);
      setMade(outcome);
      setStage("done");
    } catch (error) {
      setWhy(whyOf(error));
      setStage("form");
    }
  };
  const sendChanges = async () => {
    if (!meta || feedback.trim() === "" || isSending) return;
    setSending(true);
    setWhy("");
    try {
      await askForChanges(space, meta, version, feedback);
      setBaseVersion(version);
      setAsking(false);
      setFeedback("");
    } catch (error) {
      setWhy(whyOf(error));
    }
    setSending(false);
  };
  if (!may) {
    return (
      <Page look={LOOKS.createSpace} title="Create a space" short="Create a space">
        <div className="bring create">
          <NotYours role={me.role} link={link} />
        </div>
      </Page>
    );
  }
  const again = (
    <a className="button line" {...link("/create-space")}>
      Start over
    </a>
  );
  return (
    <Page look={LOOKS.createSpace} title="Create a space" short="Create a space">
      <div className="bring create" data-create-build={id}>
        {made && <Finished made={made.made} result={made.result} link={link} />}
        {!made && stage === "working" && (
          <div className="bring-working" role="status" aria-live="polite">
            <h2>Making “{read?.plan?.title ?? meta?.name ?? "the space"}”…</h2>
            <p>
              {progress.done} of {progress.total} pages written. Keep this page open.
            </p>
            <progress className="bring-progress" value={progress.done} max={Math.max(progress.total, 1)} aria-label="Pages written" />
          </div>
        )}
        {!made && stage !== "working" && (
          <>
            {why && (
              <p className="bring-error" role="alert">
                {why}
              </p>
            )}
            {!meta ? (
              <div className="bring-working" role="status" aria-live="polite">
                <h2>Reading the build…</h2>
                <p>The files and the assistant's task are kept in this space. This takes a moment.</p>
              </div>
            ) : (
              <>
                <p className="bring-copy">
                  <Sign name="agent" />
                  <span>
                    <b>New space: {meta.name}.</b> {nameOf(meta.agent)} is planning it from {countOf(meta.files.length, "file", "files")}.
                  </span>
                </p>
                {meta.instruction.trim() !== "" && (
                  <blockquote className="create-asked">
                    <span className="soft">What you asked for</span>
                    <p>{meta.instruction}</p>
                  </blockquote>
                )}
                {planWords === undefined ? (
                  finishedWithout ? (
                    <div className="create-wait" role="status">
                      <h2>The assistant finished without writing a plan</h2>
                      <p>{nameOf(meta.agent)} ended the task, and the plan page is not there. Nothing was made.</p>
                      <div className="create-actions">{again}</div>
                    </div>
                  ) : (
                    <div className="bring-working create-wait" role="status" aria-live="polite">
                      <h2>{nameOf(meta.agent)} is planning “{meta.name}”…</h2>
                      <p>The assistant has a task with the files. When it writes the plan, it appears here for you to read. You can close this page; the task waits for the assistant.</p>
                      <div className="create-actions">{again}</div>
                    </div>
                  )
                ) : isRevising ? (
                  <div className="bring-working create-wait" role="status" aria-live="polite">
                    <h2>The assistant is revising the plan…</h2>
                    <p>It has your words and the previous plan. The new plan appears here when it is ready.</p>
                  </div>
                ) : read === undefined ? (
                  <div className="create-wait" role="status">
                    <h2>Reading the plan…</h2>
                  </div>
                ) : read.why !== undefined || read.plan === undefined ? (
                  <div className="create-plan">
                    <h2>The plan cannot be used yet</h2>
                    <p className="bring-error" role="alert">
                      {read.why ?? "The plan has no list for the app that it can read."}
                    </p>
                    {read.human !== "" && (
                      <details className="create-human" open>
                        <summary>What the assistant wrote</summary>
                        <pre>{read.human}</pre>
                      </details>
                    )}
                    {changes({ isAsking, isSending, feedback, setAsking, setFeedback, send: sendChanges })}
                    {!isAsking && <div className="create-actions">{again}</div>}
                  </div>
                ) : (
                  <PlanReview
                    plan={read.plan}
                    human={read.human}
                    meta={meta}
                    isAsking={isAsking}
                    isSending={isSending}
                    feedback={feedback}
                    setAsking={setAsking}
                    setFeedback={setFeedback}
                    send={sendChanges}
                    create={() => void create()}
                    again={again}
                  />
                )}
              </>
            )}
          </>
        )}
      </div>
    </Page>
  );
}

type ChangesAsk = { isAsking: boolean; isSending: boolean; feedback: string; setAsking: (on: boolean) => void; setFeedback: (words: string) => void; send: () => Promise<void> };

function changes({ isAsking, isSending, feedback, setAsking, setFeedback, send }: ChangesAsk) {
  if (!isAsking) return null;
  return (
    <div className="create-change" role="group" aria-label="What should be different?">
      <label>
        <span>What should be different?</span>
        <textarea value={feedback} rows={3} maxLength={MAX_INSTRUCTION} placeholder="Keep the prices together, and put the invoices under Suppliers." aria-label="What should be different?" onChange={(event) => setFeedback(event.target.value)} />
      </label>
      <div className="create-actions">
        <button type="button" className="button main" disabled={feedback.trim() === "" || isSending} onClick={() => void send()}>
          {isSending ? "Sending…" : "Send to the assistant"}
        </button>
        <button type="button" className="button quiet" onClick={() => { setAsking(false); setFeedback(""); }}>
          Never mind
        </button>
      </div>
    </div>
  );
}

export type PlanReviewProps = {
  plan: Plan;
  human: string;
  meta: BuildMeta;
  isAsking: boolean;
  isSending: boolean;
  feedback: string;
  setAsking: (on: boolean) => void;
  setFeedback: (words: string) => void;
  send: () => Promise<void>;
  create: () => void;
  again: ReactNode;
};

/** The plan, what the space will hold, and the two answers. */
export function PlanReview({ plan, human, meta, isAsking, isSending, feedback, setAsking, setFeedback, send, create, again }: PlanReviewProps) {
  const brought = plan.pages.filter((page) => (page as { from?: string }).from !== undefined);
  const written = plan.pages.filter((page) => (page as { text?: string }).text !== undefined);
  return (
    <div className="create-plan">
      <header className="create-plan-head">
        <h2>Plan for “{plan.title}”</h2>
        <p className="soft">Written by {nameOf(meta.agent)}. Nothing is made until you press Create the space.</p>
      </header>
      {plan.purpose !== "" && <p className="create-purpose">{plan.purpose}</p>}
      <section className="create-holding" aria-label="What the space will hold">
        <h3>What the space will hold</h3>
        {plan.pages.length === 0 ? (
          <p className="soft">No pages yet. The home page and the purpose page are still written.</p>
        ) : (
          <ul className="create-plan-pages">
            {plan.pages.map((page) => {
              const source = (page as { from?: string }).from;
              const cut = page.key.indexOf("/");
              const where = cut < 0 ? "" : wordsOfKey(page.key.slice(0, cut));
              return (
                <li key={page.key}>
                  {where !== "" && <span className="create-folder">{where}</span>}
                  <b>{page.title}</b>
                  <span className="soft create-key">{page.key}</span>
                  <span className="create-origin">{source !== undefined ? `from ${source}` : "new page written by the assistant"}</span>
                </li>
              );
            })}
          </ul>
        )}
      </section>
      {plan.leftOut.length > 0 && (
        <section className="create-left" aria-label="What stays out">
          <h3>What stays out</h3>
          <ul>
            {plan.leftOut.map((one) => (
              <li key={one.from}>
                <bdi>{one.from}</bdi>
                {one.why !== "" && <span className="soft"> — {one.why}</span>}
              </li>
            ))}
          </ul>
        </section>
      )}
      <p className="soft create-count">
        {countOf(brought.length, "file", "files")} to bring in{written.length > 0 && `, ${countOf(written.length, "new page", "new pages")} written by the assistant`}. The home page and the page that says what this space is for are added too.
      </p>
      {human !== "" && (
        <details className="create-human">
          <summary>The assistant’s plan in its own words</summary>
          <pre>{human}</pre>
        </details>
      )}
      {changes({ isAsking, isSending, feedback, setAsking, setFeedback, send })}
      {!isAsking && (
        <div className="create-actions">
          <button type="button" className="button main" onClick={create}>
            Create the space
          </button>
          <button type="button" className="button line" onClick={() => setAsking(true)}>
            Ask for changes
          </button>
          {again}
        </div>
      )}
    </div>
  );
}

/** Create a space, or open the build of one that an assistant is planning. */
export function CreateSpace({ query = new URLSearchParams() }: { query?: URLSearchParams }) {
  const build = query.get("build");
  return build ? <Build id={build} /> : <CreateSpaceForm />;
}

export default CreateSpace;
