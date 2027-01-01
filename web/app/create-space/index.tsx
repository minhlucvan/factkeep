import { useMemo, useRef, useState, type ChangeEvent } from "react";

import type { SpaceMade } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { Page } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { useGoing, useSpace, type Going } from "../using.tsx";
import { letters, whyOf } from "../words.ts";
import { makeSpace, openSpace, prepareOnboarding } from "./build.ts";
import { cleanPath, createSpaceAndCopy, scanSources, withoutSource, type CopyResult, type Source } from "./space.ts";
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
  startInstruction?: string;
};

/** Name, files, and perhaps an onboarding task for the assistant of the new space. */
export function CreateSpaceForm({ startWith, startAi = false, startInstruction = "" }: FormProps) {
  const space = useSpace();
  const { me } = space;
  const { link, settle } = useGoing();
  const [sources, setSources] = useState<Source[]>(() => (startWith ? [...startWith] : []));
  const scan = useMemo(() => scanSources(sources), [sources]);
  const [name, setName] = useState("");
  const [ai, setAi] = useState(startAi);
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
  const canPlain = name.trim().length > 0;
  const canAi = name.trim().length > 0 && (instruction.trim().length > 0 || scan.attachments.length > 0);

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
    if (!canPlain) return;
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
  const beginAi = async () => {
    if (!canAi) return;
    const list = picked();
    if (list.length !== scan.attachments.length) {
      setWhy("A file is no longer here. Add the files again.");
      return;
    }
    setWhy("");
    setProgress({ done: 0, total: list.length });
    setStage("working");
    try {
      const outcome = await prepareOnboarding(
        {
          makeSpace: (words) => makeSpace(space, words),
          open: openSpace,
          onProgress: (done, total) => setProgress({ done, total }),
        },
        { id: letters(8), name, instruction, picked: list },
      );
      // The new space comes first, and its task page is the next thing the person sees.
      window.location.assign(`/s/${outcome.made.address}/pages/${outcome.page}`);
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
                      <span className="soft">Make the space, then hand its onboarding task to AI. Factkeep creates the space first and puts a real task in it, with your files as inputs. You read the task, then tap Hand over when you are ready.</span>
                    </span>
                  </label>
                  {ai && (
                    <div className="create-ai-options">
                      <p className="create-assistant-line">
                        <b>Assistant: admin</b> <span className="soft">— the built-in assistant of the new space.</span>
                      </p>
                      <label className="create-instruction">
                        <span>What should the space be for?</span>
                        <textarea
                          value={instruction}
                          rows={4}
                          maxLength={MAX_INSTRUCTION}
                          placeholder="What is this space for? What should the assistant arrange, keep or leave out?"
                          aria-label="What should the space be for?"
                          onChange={(event) => { setInstruction(event.target.value); setWhy(""); }}
                        />
                      </label>
                      <p className="soft create-ai-hint">
                        After you press <b>Create space and task</b>, the new space opens with the task <b>Set up this space</b>. Hand it over to admin there. Admin writes a plan first; you approve the plan; then admin builds the space. You can edit the task page before you hand it over.
                      </p>
                    </div>
                  )}
                </section>
                <div className="create-actions">
                  <button type="button" className="button main" disabled={ai ? !canAi : !canPlain} onClick={() => void (ai ? beginAi() : createPlain())}>
                    {ai ? "Create space and task" : "Create space"}
                  </button>
                  <a className="button quiet" {...link("/home")}>
                    Back to Home
                  </a>
                </div>
              </div>
            )}
            {stage === "working" && (
              <div className="bring-working" role="status" aria-live="polite">
                <h2>{ai ? `Creating “${name.trim() || "the space"}” and its onboarding task…` : `Making “${name.trim() || "the space"}”…`}</h2>
                <p>
                  {ai
                    ? `Uploading ${countOf(progress.total, "file", "files")} and preparing the task. Keep this page open.`
                    : `${progress.done} of ${progress.total} files copied. Keep this page open.`}
                </p>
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

/** Create a space, or make one with an onboarding task for its assistant. */
export function CreateSpace() {
  return <CreateSpaceForm />;
}

export default CreateSpace;
