import { useEffect, useRef, useState } from "react";

import { useGoing, useSpace } from "../using.tsx";
import { sentence, whyOf } from "../words.ts";
import reads from "pdfjs-dist/build/pdf.worker.min.mjs?url";
import draws from "./inside.ts?worker&url";
import { whereIs } from "./parts.ts";
import { lacks, told, whyNot, type Given, type Lack, type Part, type Why } from "./told.ts";

type Own = { at: { name: string; version: number; path?: string }; title: string; /** Says that a person could look at it. */ onRead?: (() => void) | undefined; /** Says that nobody can see anything of it here. */ onHidden?: (() => void) | undefined };

/** The pages of a PDF, below each other. They stand in a closed frame: nothing in the file runs, and nothing gets out. */
export function Pdf({ at: { name, version, path }, title, onRead, onHidden }: Own) {
  const space = useSpace();
  const { before } = useGoing().place;
  const frame = useRef<HTMLIFrameElement>(null);
  const [isDrawn, setDrawn] = useState(false);
  const [high, setHigh] = useState<number>();
  const [lack, setLack] = useState<ReadonlySet<Lack>>(new Set());
  const [not, setNot] = useState<Why>();
  const [why, setWhy] = useState("");
  const hear = useRef(onRead);
  hear.current = onRead;
  useEffect(() => {
    const [here, there] = [frame.current, new MessageChannel()];
    if (!here) return;
    const line = there.port1;
    setDrawn(false);
    setLack(new Set());
    setNot(undefined);
    setWhy("");
    let isOver = false;
    const given = new Set<string>();
    const give = async (what: string) => {
      const address = whereIs(what);
      // Each comes once, however often it is asked for.
      if (given.has(what)) return;
      given.add(what);
      const bytes = address && (await space.part(address).then((part) => part.arrayBuffer()).catch(() => undefined));
      if (!isOver) line.postMessage({ what, ...(bytes && { bytes }) } satisfies Part, bytes ? [bytes] : []);
    };
    line.onmessage = ({ data }) => {
      const said = told(data);
      if (said?.is === "high") setHigh(said.by);
      if (said?.is === "lacks") setLack((all) => (all.has(said.what) ? all : new Set([...all, said.what])));
      if (said?.is === "wants") void give(said.what);
      if (said?.is === "not") setNot(said.why);
      if (said?.is === "drawn") setDrawn(true);
    };
    const isThere = new Promise((done) => here.addEventListener("load", done, { once: true }));
    here.src = `${before}/pdf`;
    Promise.all([space.part(draws).then((part) => part.text()), space.part(reads).then((part) => part.text()), space.file(name, version, path).then((file) => file.arrayBuffer()), isThere]).then(
      ([drawing, reading, file]) => {
        // A closed frame has no name that a message could be sent to. It gets only what this person may read anyway.
        if (!isOver) here.contentWindow?.postMessage({ draws: drawing, reads: reading, file } satisfies Given, "*", [there.port2, file]);
      },
      (error: unknown) => !isOver && setWhy(sentence(whyOf(error))),
    );
    return () => {
      isOver = true;
      line.close();
    };
  }, [space, before, name, version, path]);
  // Nobody can see more of a locked or a damaged one here, and they are told so. What did not come may come the next time.
  const isRead = isDrawn || not === "locked" || not === "damaged";
  useEffect(() => {
    if (isRead) hear.current?.();
  }, [isRead]);
  const isHidden = not === "locked" || not === "damaged";
  useEffect(() => {
    if (isHidden) onHidden?.();
    // It is told once, and `onHidden` is a new one with each drawing.
  }, [isHidden]);
  const missing = lacks(lack);
  const problem = why || (not && whyNot(not));
  return (
    <>
      {problem && <p role="alert">{problem}</p>}
      {missing && !problem && <p role="status">{missing}</p>}
      {!isDrawn && !problem && <p className="soft">Opening…</p>}
      <iframe ref={frame} className="made-pdf" sandbox="allow-scripts" title={title} referrerPolicy="no-referrer" hidden={Boolean(problem)} style={{ height: high }} />
    </>
  );
}
