import { useRef, useState, type ChangeEvent } from "react";

import type { Places } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { Page } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { folderAddress, placesIn } from "../questions.ts";
import { useAnswer, useGoing, useSpace, type Going } from "../using.tsx";
import { placeName, whyOf } from "../words.ts";
import { MOST_NOTES, cleanPath, importNotes, scanOf, startsTicked, withoutSource, type ImportResult, type Scan } from "./plan.ts";
import "./bring-in.css";
export { CleanSpace } from "./clean-space.tsx";

export type ReviewProps = {
  scan: Scan;
  selected: ReadonlySet<string>;
  onToggle: (path: string) => void;
  onAll: () => void;
  onNone: () => void;
  onChooseAgain: () => void;
  onImport: () => void;
};

/** The folder's notes by name, with the risky names marked and left unticked until a person says otherwise. */
export function Review({ scan, selected, onToggle, onAll, onNone, onChooseAgain, onImport }: ReviewProps) {
  const risky = scan.notes.filter(({ risky: is }) => is).length;
  const count = selected.size;
  return (
    <div className="bring-review" data-bring-review>
      <div className="bring-summary">
        <p>
          <b>{scan.notes.length === 1 ? "1 note found" : `${scan.notes.length} notes found`}</b> in “<bdi>{scan.source}</bdi>”.
          {scan.leftOut > 0 && ` ${scan.leftOut} other ${scan.leftOut === 1 ? "file stays" : "files stay"} out.`}
        </p>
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
      <div className="bring-list-head">
        <span className="soft">Notes in this folder</span>
        <span className="bring-picks">
          <button type="button" className="button quiet" onClick={onAll}>
            Tick all
          </button>
          <button type="button" className="button quiet" onClick={onNone}>
            Untick all
          </button>
        </span>
      </div>
      <ul className="bring-list">
        {scan.notes.map((note) => (
          <li key={note.path} className={note.risky ? "bring-note is-risky" : "bring-note"} data-risky={note.risky ? "true" : undefined}>
            <label>
              <input type="checkbox" checked={selected.has(note.path)} onChange={() => onToggle(note.path)} />
              <span className="bring-name">
                <bdi>{withoutSource(note.path, scan.source)}</bdi>
              </span>
              {note.risky && <span className="bring-risk">May hold private information</span>}
            </label>
          </li>
        ))}
      </ul>
      <div className="bring-actions">
        <button type="button" className="button line" onClick={onChooseAgain}>
          Choose another folder
        </button>
        <button type="button" className="button main" disabled={count === 0} onClick={onImport}>
          {count === 1 ? "Bring in 1 note" : `Bring in ${count} notes`}
        </button>
      </div>
    </div>
  );
}

/** What happened after the press: the pages made, and the notes that did not come in. */
function Finished({ result, link, onAgain }: { result: ImportResult; link: Going["link"]; onAgain: () => void }) {
  const count = result.pages.length;
  const folder = placeName(result.prefix);
  const open = link(folderAddress(result.prefix));
  return (
    <div className="bring-done" data-bring-done>
      <span className="bring-done-mark">
        <Sign name={count > 0 ? "check" : "close"} />
      </span>
      <h2>{count > 0 ? (count === 1 ? "Brought in 1 note" : `Brought in ${count} notes`) : "Nothing came in"}</h2>
      {count > 0 && (
        <p className="bring-lead">
          They are ordinary pages under Pages, in the folder “<bdi>{folder}</bdi>”. The folder you chose was not changed.
        </p>
      )}
      {count === 0 && <p className="bring-lead">The notes could not be saved. Nothing in the folder you chose was changed.</p>}
      {result.failed.length > 0 && (
        <div className="bring-failed">
          <h3>{result.failed.length === 1 ? "1 note did not come in" : `${result.failed.length} notes did not come in`}</h3>
          <ul>
            {result.failed.map(({ path, why }) => (
              <li key={path}>
                <bdi>{withoutSource(path, result.source)}</bdi> <span className="soft">{why}</span>
              </li>
            ))}
          </ul>
        </div>
      )}
      <div className="bring-done-acts">
        {count > 0 && (
          <a className="button main" href={open.href} onClick={open.onOpen}>
            Open {folder}
          </a>
        )}
        <button type="button" className="button line" onClick={onAgain}>
          Bring in more notes
        </button>
        <a className="button line" {...link("/home")}>
          Back to Home
        </a>
      </div>
    </div>
  );
}

/** Bring a reviewed copy of a folder's Markdown notes into the space as ordinary pages. */
export function BringIn() {
  const space = useSpace();
  const { me } = space;
  const { link } = useGoing();
  const { value: places } = useAnswer<Places>(placesIn(""));
  const input = useRef<HTMLInputElement>(null);
  const [stage, setStage] = useState<"choose" | "review" | "working" | "done">("choose");
  const [scan, setScan] = useState<Scan>();
  const [selected, setSelected] = useState<Set<string>>(() => new Set());
  const [files, setFiles] = useState<Map<string, File>>(() => new Map());
  const [progress, setProgress] = useState({ done: 0, total: 0 });
  const [result, setResult] = useState<ImportResult>();
  const [why, setWhy] = useState("");
  const mayWrite = me.role !== "read";

  const choose = () => input.current?.click();
  const startOver = () => {
    setStage("choose");
    setScan(undefined);
    setSelected(new Set());
    setFiles(new Map());
    setResult(undefined);
    setProgress({ done: 0, total: 0 });
    setWhy("");
  };
  const another = () => {
    startOver();
    // The press opens the picker; the state above clears what was reviewed.
    input.current?.click();
  };
  const pick = (event: ChangeEvent<HTMLInputElement>) => {
    const picked = [...(event.currentTarget.files ?? [])];
    event.currentTarget.value = "";
    if (!picked.length) return;
    const map = new Map<string, File>();
    const listed = picked.map((file) => {
      const path = cleanPath(file.webkitRelativePath || file.name);
      map.set(path, file);
      return { path, size: file.size };
    });
    const next = scanOf(listed);
    setFiles(map);
    setScan(next);
    setSelected(startsTicked(next));
    setResult(undefined);
    setProgress({ done: 0, total: 0 });
    setWhy("");
    if (next.tooMany > 0) {
      setWhy(`This folder has ${next.tooMany.toLocaleString("en-GB")} Markdown notes. Bring in a folder of up to ${MOST_NOTES} notes at a time.`);
      setStage("choose");
    } else if (!next.notes.length) {
      setWhy(next.leftOut > 0 ? "No Markdown notes were found in that folder. Other files stay out." : "No Markdown notes were found in that folder.");
      setStage("choose");
    } else {
      setStage("review");
    }
  };
  const toggle = (path: string) => {
    setSelected((now) => {
      const next = new Set(now);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });
  };
  const bring = async () => {
    if (!scan || selected.size === 0) return;
    setWhy("");
    setProgress({ done: 0, total: selected.size });
    setStage("working");
    try {
      const made = await importNotes({
        space,
        scan,
        chosen: [...selected],
        existing: (places?.places ?? []).map(({ key }) => key),
        read: async (path) => {
          const file = files.get(path);
          if (!file) throw new Error("that note is no longer here");
          return file.text();
        },
        onProgress: (done, total) => setProgress({ done, total }),
      });
      setResult(made);
      setStage("done");
    } catch (error) {
      setWhy(whyOf(error));
      setStage("review");
    }
  };

  return (
    <Page look={LOOKS.bringIn} title="Bring in notes" short="Bring in notes">
      <div className="bring" data-bring-in>
        {!mayWrite ? (
          <p className="bring-lead">You may only read in this space, so you cannot bring notes in. Ask someone who may write.</p>
        ) : (
          <>
            <p className="bring-copy">
              <Sign name="copy" />
              <span>
                <b>A copy comes in.</b> The folder stays where it is and is not changed. Later edits in the folder do not come across.
              </span>
            </p>
            {stage === "choose" && (
              <div className="bring-choose">
                <p className="bring-lead">Choose a folder of Markdown notes. Factkeep shows the names first; nothing comes in until you press the button.</p>
                <div className="bring-pick">
                  <button type="button" className="button main" onClick={choose}>
                    Choose a folder…
                  </button>
                  <span className="soft">Only Markdown (.md) notes come in; pictures and other files stay out.</span>
                </div>
                {why && (
                  <p className="bring-error" role="alert">
                    {why}
                  </p>
                )}
              </div>
            )}
            {stage === "choose" && me.role === "manage" && (
              <p className="bring-other">
                Have several folders or files? <a {...link("/clean-space")}>Make a clean space</a>.
              </p>
            )}
            {stage === "review" && scan && (
              <>
                {why && (
                  <p className="bring-error" role="alert">
                    {why}
                  </p>
                )}
                <Review
                  scan={scan}
                  selected={selected}
                  onToggle={toggle}
                  onAll={() => setSelected(new Set(scan.notes.map(({ path }) => path)))}
                  onNone={() => setSelected(new Set())}
                  onChooseAgain={another}
                  onImport={() => void bring()}
                />
              </>
            )}
            {stage === "working" && scan && (
              <div className="bring-working" role="status" aria-live="polite">
                <h2>Bringing in notes…</h2>
                <p>
                  {progress.done} of {progress.total} saved. Keep this page open.
                </p>
                <progress className="bring-progress" value={progress.done} max={Math.max(progress.total, 1)} aria-label="Notes saved">
                  {progress.done} of {progress.total}
                </progress>
              </div>
            )}
            {stage === "done" && result && <Finished result={result} link={link} onAgain={startOver} />}
          </>
        )}
        {mayWrite && (
          <input
            ref={(node) => {
              input.current = node;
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
            aria-label="Choose a folder of Markdown notes"
            onChange={pick}
          />
        )}
      </div>
    </Page>
  );
}

export default BringIn;
