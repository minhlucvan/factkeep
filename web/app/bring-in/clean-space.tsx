import { useMemo, useRef, useState, type ChangeEvent } from "react";

import type { SpaceMade } from "../../client/shapes.ts";
import { Wire } from "../../client/wire.ts";
import { Sign } from "../../design/signs.tsx";
import { Page } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { useGoing, useSpace, type Going } from "../using.tsx";
import { whyOf } from "../words.ts";
import { cleanStartsTicked, createCleanSpaceAndCopy, mergeTicked, scanSources, type CleanNote, type CleanResult, type CleanSource, type SourceScan } from "./clean.ts";
import { cleanPath, MOST_NOTES, withoutSource } from "./plan.ts";
import "./bring-in.css";
import "./clean-space.css";

export type CleanSpaceProps = { startWith?: CleanSource[] };

type Stage = "choose" | "review" | "working" | "done";

/** The next free name for a group of individual files. */
const nextFilesName = (sources: readonly CleanSource[]): string => {
  const used = new Set(sources.map(({ name }) => name));
  if (!used.has("Individual files")) return "Individual files";
  for (let turn = 2; ; turn++) {
    const name = `Individual files ${turn}`;
    if (!used.has(name)) return name;
  }
};

const noteCount = (source: Pick<SourceScan, "tooMany" | "notes">): number => (source.tooMany > 0 ? source.tooMany : source.notes.length);

/** What was made, the notes that did not come in, and a way into the new space. The one-time key is never shown. */
function Finished({ made, result, link, onAgain }: { made: SpaceMade; result: CleanResult; link: Going["link"]; onAgain: () => void }) {
  const count = result.pages.length;
  const said = count === 0 ? `Made “${made.name}”, but no notes came in` : count === 1 ? `Made “${made.name}” with 1 note` : `Made “${made.name}” with ${count} notes`;
  return (
    <div className="bring-done" data-clean-done>
      <span className="bring-done-mark">
        <Sign name={count > 0 ? "check" : "close"} />
      </span>
      <h2>{said}</h2>
      {count > 0 && <p className="bring-lead">They are ordinary pages in the new space. The folders you chose were not changed.</p>}
      {result.failed.length > 0 && (
        <div className="bring-failed">
          <h3>{result.failed.length === 1 ? "1 note did not come in" : `${result.failed.length} notes did not come in`}</h3>
          <ul>
            {result.failed.map(({ sourceId, sourceName, path, why }) => (
              <li key={`${sourceId}:${path}`}>
                <bdi>{withoutSource(path, sourceName)}</bdi> <span className="soft">{why}</span>
              </li>
            ))}
          </ul>
        </div>
      )}
      <div className="bring-done-acts">
        <a className="button main" href={`/s/${made.address}/home`}>
          Open {made.name}
        </a>
        <button type="button" className="button line" onClick={onAgain}>
          {count === 0 ? "Try again" : "Make another"}
        </button>
        <a className="button line" {...link("/home")}>
          Back to Home
        </a>
      </div>
    </div>
  );
}

/** Make a new space from folders and individual files, after a reviewed copy. */
export function CleanSpace({ startWith }: CleanSpaceProps) {
  const space = useSpace();
  const { me } = space;
  const { link, settle } = useGoing();
  const [sources, setSources] = useState<CleanSource[]>(() => (startWith ? [...startWith] : []));
  const scan = useMemo(() => scanSources(sources), [sources]);
  const [selected, setSelected] = useState<Set<string>>(() => cleanStartsTicked(scanSources(startWith ?? [])));
  const [stage, setStage] = useState<Stage>(() => (startWith?.length ? "review" : "choose"));
  const [name, setName] = useState("Clean space");
  const [progress, setProgress] = useState({ done: 0, total: 0 });
  const [made, setMade] = useState<SpaceMade>();
  const [result, setResult] = useState<CleanResult>();
  const [why, setWhy] = useState("");
  const files = useRef<Map<string, File>>(new Map());
  const sequence = useRef(0);
  const folderInput = useRef<HTMLInputElement>(null);
  const filesInput = useRef<HTMLInputElement>(null);
  const mayManage = me.role === "manage";
  const found = scan.tooMany > 0 ? scan.tooMany : scan.notes.length;
  const risky = scan.notes.filter(({ risky: is }) => is).length;
  const canCreate = name.trim().length > 0 && selected.size > 0 && scan.tooMany === 0;

  const addPicked = (picked: File[], fromFolder: boolean, reset: () => void) => {
    reset();
    if (!picked.length) return;
    const asFolder = fromFolder && picked.some((file) => cleanPath(file.webkitRelativePath || file.name).includes("/"));
    const id = `s${++sequence.current}`;
    const list = picked.map((file) => {
      const path = cleanPath(file.webkitRelativePath || file.name);
      files.current.set(`${id}:${path}`, file);
      return { path, size: file.size };
    });
    const label = asFolder ? list[0]?.path.split("/")[0] || "Folder" : nextFilesName(sources);
    const source: CleanSource = { id, kind: asFolder ? "folder" : "files", name: label, files: list };
    const next = [...sources, source];
    const nextScan = scanSources(next);
    setSources(next);
    setSelected((now) => mergeTicked(now, scan, nextScan));
    setStage("review");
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
    const next = sources.filter((one) => one.id !== id);
    const nextScan = scanSources(next);
    setSources(next);
    setSelected((now) => mergeTicked(now, scan, nextScan));
    if (!next.length) setStage("choose");
    setWhy("");
  };
  const toggle = (id: string) => {
    setSelected((now) => {
      const next = new Set(now);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };
  const startOver = () => {
    setSources([]);
    setSelected(new Set());
    setName("Clean space");
    setProgress({ done: 0, total: 0 });
    setMade(undefined);
    setResult(undefined);
    setWhy("");
    setStage("choose");
    files.current = new Map();
    sequence.current = 0;
  };
  const create = async () => {
    if (!canCreate) return;
    setWhy("");
    setProgress({ done: 0, total: selected.size });
    setStage("working");
    try {
      const outcome = await createCleanSpaceAndCopy({
        space,
        name,
        scan,
        chosen: [...selected],
        read: async (note) => {
          const file = files.current.get(note.id);
          if (!file) throw new Error("that note is no longer here");
          return file.text();
        },
        open: (address) => {
          const wire = new Wire(`/s/${address}`);
          return { act: (path, body) => wire.act(path, body) };
        },
        onProgress: (done, total) => setProgress({ done, total }),
      });
      settle(me.workspace);
      setMade(outcome.made);
      setResult(outcome.result);
      setStage("done");
    } catch (error) {
      setWhy(whyOf(error));
      setStage("review");
    }
  };

  return (
    <Page look={LOOKS.cleanSpace} title="Make a clean space" short="Clean space">
      <div className="bring clean" data-clean-space>
        {!mayManage ? (
          me.role === "read" ? (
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
          )
        ) : (
          <>
            <p className="bring-copy">
              <Sign name="copy" />
              <span>
                <b>A new space, with a copy.</b> Your folders stay where they are and are not changed.
              </span>
            </p>
            {why && (
              <p className="bring-error" role="alert">
                {why}
              </p>
            )}
            {stage === "choose" && (
              <div className="bring-choose">
                <p className="bring-lead">Pick folders and files for the new space. Factkeep shows every source and note first; nothing is made until you press the button.</p>
                <div className="bring-pick">
                  <button type="button" className="button main" onClick={() => folderInput.current?.click()}>
                    Add a folder…
                  </button>
                  <button type="button" className="button line" onClick={() => filesInput.current?.click()}>
                    Add files…
                  </button>
                </div>
                <p className="soft clean-hint">Only Markdown (.md) notes come in, up to {MOST_NOTES} together. Pictures and other files stay out.</p>
              </div>
            )}
            {stage === "review" && (
              <div className="clean-review">
                <label className="clean-name">
                  <span>Name of the new space</span>
                  <input
                    value={name}
                    maxLength={100}
                    placeholder="Clean space"
                    aria-label="Name of the new space"
                    onChange={(event) => {
                      setName(event.target.value);
                      setWhy("");
                    }}
                  />
                </label>
                <div className="bring-summary">
                  <p>
                    {`${found === 1 ? "1 note found" : `${found} notes found`} in ${scan.sources.length} ${scan.sources.length === 1 ? "source" : "sources"}.${
                      scan.leftOut > 0 ? ` ${scan.leftOut} other ${scan.leftOut === 1 ? "file stays" : "files stay"} out.` : ""
                    }`}
                  </p>
                  {scan.tooMany > 0 && (
                    <p className="bring-error" role="alert">
                      These sources hold {scan.tooMany.toLocaleString("en-GB")} Markdown notes. Make a clean space from up to {MOST_NOTES} at a time.
                    </p>
                  )}
                  {risky > 0 && (
                    <p className="bring-warning" role="note">
                      <Sign name="shield" />
                      <span>
                        {risky === 1
                          ? "1 name may hold private information or a secret. It starts unticked; read it before you tick it."
                          : `${risky} names may hold private information or a secret. They start unticked; read one before you tick it.`}
                      </span>
                    </p>
                  )}
                </div>
                {scan.tooMany === 0 && found > 0 && (
                  <div className="bring-list-head">
                    <span className="soft">Sources and notes</span>
                    <span className="bring-picks">
                      <button type="button" className="button quiet" onClick={() => setSelected(new Set(scan.notes.map(({ id }) => id)))}>
                        Tick all
                      </button>
                      <button type="button" className="button quiet" onClick={() => setSelected(new Set())}>
                        Untick all
                      </button>
                    </span>
                  </div>
                )}
                {scan.sources.map((source) => (
                  <section key={source.id} className="clean-source" aria-label={`Source ${source.name}`}>
                    <header className="clean-source-head">
                      <Sign name={source.kind === "folder" ? "folder" : "doc"} />
                      <b>{source.name}</b>
                      <span className="soft">
                        {noteCount(source) === 1 ? "1 note" : `${noteCount(source)} notes`}
                        {source.leftOut > 0 && ` · ${source.leftOut} left out`}
                      </span>
                      <button type="button" className="button quiet" onClick={() => removeSource(source.id)}>
                        Remove
                      </button>
                    </header>
                    {scan.tooMany > 0 ? null : source.notes.length > 0 ? (
                      <ul className="bring-list clean-notes">
                        {source.notes.map((note: CleanNote) => (
                          <li key={note.id} className={note.risky ? "bring-note is-risky" : "bring-note"} data-risky={note.risky ? "true" : undefined}>
                            <label>
                              <input type="checkbox" checked={selected.has(note.id)} onChange={() => toggle(note.id)} />
                              <span className="bring-name">
                                <bdi>{withoutSource(note.path, source.name)}</bdi>
                              </span>
                              {note.risky && <span className="bring-risk">May hold private information</span>}
                            </label>
                          </li>
                        ))}
                      </ul>
                    ) : (
                      <p className="soft clean-empty">No Markdown notes in this source.</p>
                    )}
                  </section>
                ))}
                <div className="clean-actions">
                  <div className="clean-add">
                    <button type="button" className="button line" onClick={() => folderInput.current?.click()}>
                      Add a folder…
                    </button>
                    <button type="button" className="button line" onClick={() => filesInput.current?.click()}>
                      Add files…
                    </button>
                  </div>
                  <button type="button" className="button main" disabled={!canCreate} onClick={() => void create()}>
                    {selected.size === 1 ? "Create space with 1 note" : `Create space with ${selected.size} notes`}
                  </button>
                </div>
              </div>
            )}
            {stage === "working" && (
              <div className="bring-working" role="status" aria-live="polite">
                <h2>Making “{name.trim() || "Clean space"}”…</h2>
                <p>
                  {progress.done} of {progress.total} notes copied. Keep this page open.
                </p>
                <progress className="bring-progress" value={progress.done} max={Math.max(progress.total, 1)} aria-label="Notes copied">
                  {progress.done} of {progress.total}
                </progress>
              </div>
            )}
            {stage === "done" && made && result && <Finished made={made} result={result} link={link} onAgain={startOver} />}
            {(stage === "choose" || stage === "review") && (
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
                  aria-label="Add a folder of Markdown notes"
                  onChange={onFolder}
                />
                <input
                  ref={filesInput}
                  className="bring-file"
                  type="file"
                  multiple
                  tabIndex={-1}
                  aria-hidden="true"
                  aria-label="Add individual Markdown files"
                  onChange={onFiles}
                />
              </>
            )}
          </>
        )}
      </div>
    </Page>
  );
}

export default CleanSpace;
