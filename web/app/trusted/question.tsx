import { useEffect, useState, type RefObject } from "react";

import type { DidScriptTrustShown, ScriptKind, ScriptTrustShown, TrustFor } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { allOf } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { sentence, whyOf } from "../words.ts";
import { pastNote, questionLines, trustSet } from "./trust.ts";

export type QuestionAt = { name: string; version: number; path?: string };

type StoredBody = { value?: { _artifact?: { body?: { folder?: Record<string, { sha256: string; size: number }> } } } };

/** The script files of a view, in the order in which a person reads them. */
export function scriptPaths(folder: Record<string, { sha256: string; size: number }> | undefined, htmlPath: string | undefined): string[] {
  const scripts = Object.keys(folder ?? {})
    .filter((path) => /\.m?js$/i.test(path))
    .toSorted();
  return [...(htmlPath !== undefined ? [htmlPath] : []), ...scripts.filter((path) => path !== htmlPath)];
}

const MOST = 100_000;
const cut = (text: string): string => (text.length > MOST ? `${text.slice(0, MOST)}\n…` : text);

/** The script that a person looks at before they trust it: the page itself, and the scripts that it loads. */
export function SeeScript({ at, kind }: { at: QuestionAt; kind: ScriptKind }) {
  const space = useSpace();
  const [files, setFiles] = useState<{ path: string; text: string }[]>();
  const [why, setWhy] = useState("");
  const { value: stored } = useAnswer<StoredBody>(kind === "view" ? allOf(at.name, at.version) : null);
  useEffect(() => {
    let isOver = false;
    const folder = stored?.value?._artifact?.body?.folder;
    const paths = kind === "view" ? (folder === undefined || at.path === undefined ? undefined : scriptPaths(folder, at.path)) : [undefined];
    if (paths === undefined) return;
    Promise.all(
      paths.map(async (path) => {
        const text = await (await space.file(at.name, at.version, path)).text();
        return { path: path ?? "", text: cut(text) };
      }),
    ).then(
      (all) => !isOver && setFiles(all),
      (error: unknown) => !isOver && setWhy(whyOf(error)),
    );
    return () => {
      isOver = true;
    };
  }, [space, at.name, at.version, at.path, kind, stored]);
  if (why) return <p role="alert">{sentence(why)}</p>;
  if (!files) return <p className="soft">Opening…</p>;
  return (
    <div className="trusted-script">
      {files.map((file) => (
        <section key={file.path}>
          {file.path && <h4><bdi>{file.path}</bdi></h4>}
          <pre tabIndex={0} aria-label={file.path ? `The script ${file.path}` : "The script"}><code>{file.text}</code></pre>
        </section>
      ))}
    </div>
  );
}

type Ask = {
  state: ScriptTrustShown;
  kind: ScriptKind;
  me: string;
  at: QuestionAt;
  past?: boolean;
  busy?: boolean;
  onRun?: (audience: TrustFor) => void;
  onNo?: () => void;
};

/** What a person reads and chooses before they run the scripts of one version. */
export function QuestionAsk({ state, kind, me, at, past = false, busy = false, onRun, onNo }: Ask) {
  const [showScript, setShowScript] = useState(false);
  const note = pastNote(state, past);
  const canRun = state.can.me || state.can.everybody;
  return (
    <div className="trusted-question">
      <ul className="trusted-points">
        {questionLines(state, me).map((line) => <li key={line}>{line}</li>)}
      </ul>
      {note && <p className="soft">{note}</p>}
      {state.scripts_off && <p className="soft">Scripts are switched off here, so nothing will run.</p>}
      <p className="acts trusted-acts">
        {state.can.me && (
          <Button kind="main" disabled={busy || state.scripts_off} onClick={() => onRun?.("me")}>Run it for me</Button>
        )}
        {state.can.everybody && !past && (
          <Button disabled={busy || state.scripts_off} onClick={() => onRun?.("everybody")}>Run it for everybody</Button>
        )}
        <Button kind="quiet" aria-expanded={showScript} onClick={() => setShowScript((on) => !on)}>
          {showScript ? "Hide the script" : "See the script"}
        </Button>
        <Button kind="quiet" onClick={onNo}>No</Button>
      </p>
      {!canRun && <p className="soft">Only a person who may read this can run its scripts.</p>}
      {showScript && <SeeScript at={at} kind={kind} />}
    </div>
  );
}

/** The question in the dialog, with the two ways to run and the script to read. */
export function TrustQuestion({
  state,
  at,
  kind,
  me,
  past = false,
  question,
  isOpen,
  onOpen,
  back,
}: {
  state: ScriptTrustShown;
  at: QuestionAt;
  kind: ScriptKind;
  me: string;
  past?: boolean;
  question: string;
  isOpen: boolean;
  onOpen: (isOpen: boolean) => void;
  back?: RefObject<HTMLElement | null>;
}) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [busy, setBusy] = useState(false);
  const run = async (audience: TrustFor) => {
    if (busy) return;
    setBusy(true);
    try {
      await space.act<DidScriptTrustShown>("/v1/do/trust.set", trustSet(at.name, at.version, audience, true), [question]);
      say({ says: audience === "everybody" ? "It runs for everybody who may read it." : "It runs for you." });
      onOpen(false);
    } catch (error) {
      tell(whyOf(error));
    } finally {
      setBusy(false);
    }
  };
  return (
    <Dialog name={`Do you trust this ${kind}?`} back={back} isOpen={isOpen} onOpen={onOpen}>
      <QuestionAsk
        state={state}
        kind={kind}
        me={me}
        at={at}
        past={past}
        busy={busy}
        onRun={(audience) => void run(audience)}
        onNo={() => onOpen(false)}
      />
    </Dialog>
  );
}
