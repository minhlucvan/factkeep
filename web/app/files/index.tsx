import { useEffect, useState } from "react";

import type { FileLook, FileLooked } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Button } from "../../design/button.tsx";
import { Tabs } from "../../design/tabs.tsx";
import { lookedAt } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { sentence, whyOf } from "../words.ts";
import { isAllTold, isOpening, noWords, notCompared, whatChanged, whyUnopened } from "./says.ts";
import { Grid, Missing, Simple } from "./shown.tsx";
import "./files.css";

export { Plain } from "./plain-shown.tsx";

type Lies = { name: string; version: number; path?: string };
type Own = { at: Lies; /** The version that it is compared with. */ since?: number | null | undefined; /** The place where a search found something. */ aim?: string | undefined; /** Says that a person could look at it. */ onRead?: (() => void) | undefined; /** Whether it surely has other bytes than that version. */ isOther?: boolean; /** Says that all that changed is told in here. */ onTold?: (() => void) | undefined; /** Says that nobody can see anything of it here. */ onHidden?: (() => void) | undefined };

/** A file for Excel, Word or PowerPoint in words, as the server read it. No such file is ever opened in the browser. */
export function Office(own: Own) {
  // Another version begins anew: nothing of an older one may stay while someone says yes to this one.
  return <Look key={lookedAt(own.at.name, own.at.version, { path: own.at.path, since: own.since, at: own.aim })} {...own} />;
}

function Look({ at: { name, version, path }, since, aim, isOther = false, onRead, onTold, onHidden }: Own) {
  const { value, why } = useAnswer<FileLooked>(lookedAt(name, version, { path, since }));
  // The answer begins at the place, and names its sheet. Without that place in this version, the file is shown as always.
  const { value: found, why: whyNotFound } = useAnswer<FileLooked>(aim === undefined ? null : lookedAt(name, version, { path, since, at: aim }));
  const [chosen, setChosen] = useState<string>();
  // An older server cannot show it, and then the download is all there is.
  const isUnknown = why instanceof Refusal && why.isUnknown;
  const isRead = value !== undefined || isUnknown;
  useEffect(() => {
    if (isRead) onRead?.();
    // It is told once, and `onRead` is a new one with each drawing.
  }, [isRead]);
  const isTold = value !== undefined && isAllTold(value.file, since);
  useEffect(() => {
    if (isTold) onTold?.();
    // The same.
  }, [isTold]);
  const isHidden = isUnknown || value?.file.unopened !== undefined;
  useEffect(() => {
    if (isHidden) onHidden?.();
    // The same.
  }, [isHidden]);
  if (isUnknown) return <p role="alert">{whyUnopened()}</p>;
  if (!value) return isOpening(why) ? <p className="soft">Opening…</p> : <p role="alert">{sentence(whyOf(why))}</p>;
  if (aim !== undefined && !found && isOpening(whyNotFound)) return <p className="soft">Opening…</p>;
  const { file } = value;
  if (file.unopened) return <p role="alert">{whyUnopened(file.unopened.why)}</p>;
  const nothing = noWords(file);
  const { sheets = [] } = file;
  const sheet = chosen ?? found?.file.sheet ?? file.sheet;
  const uncompared = since ? notCompared(file, since) : undefined;
  const changed = whatChanged(file, since, isOther);
  return (
    <div className="file-shown">
      <Missing file={file} />
      {uncompared && <p role="status">{uncompared}</p>}
      {changed && <p className="soft small">{changed}</p>}
      {sheets.length > 1 && sheet !== undefined && <Tabs name="Sheets" all={sheets.map(({ name, hidden, gone, changed }) => ({ id: name, name: `${name}${gone ? ", gone" : hidden ? ", hidden" : ""}`, ...(changed && { count: changed }) }))} at={sheet} onChoose={setChosen} />}
      {nothing && <p>{nothing}</p>}
      <Parts key={sheet} at={{ name, version, ...(path !== undefined && { path }) }} since={since} first={sheet === file.sheet ? file : undefined} sheet={sheet} found={found && found.file.sheet === sheet ? found.file : undefined} />
    </div>
  );
}

/** So many cells or paragraphs come at once. */
const PART = 5_000;

/** One sheet or text. A long one comes in parts, and each is asked for with a press. */
function Parts({ at: { name, version, path }, since, first, sheet, found }: Pick<Own, "at" | "since"> & { /** What begins at the place of a search, if it is in here. */ found: FileLook | undefined; first: FileLook | undefined; sheet: string | undefined }) {
  // What is far down begins at the place itself. Else the page would load all that stands before it.
  const isFar = (found?.from ?? 0) >= PART;
  const start = isFar ? found : first;
  const [all, setAll] = useState<readonly FileLook[]>(start ? [start] : []);
  const [isMore, setMore] = useState(!start);
  const aim = (found?.cells ?? found?.paragraphs)?.[0]?.at;
  const from = all.at(-1)?.next ?? 0;
  const { value, why } = useAnswer<FileLooked>(isMore ? lookedAt(name, version, { path, since, sheet, from }) : null);
  useEffect(() => {
    if (!isMore || !value) return;
    setAll((all) => [...all, value.file]);
    setMore(false);
  }, [isMore, value]);
  const [one] = all;
  const cells = all.flatMap(({ cells = [] }) => cells);
  return (
    <>
      {(one?.from ?? 0) > 0 && (
        <p>
          <Button
            kind="quiet"
            onClick={() => {
              setAll([]);
              setMore(true);
            }}
          >
            Show from the beginning
          </Button>
        </p>
      )}
      {one && (one.sheet !== undefined ? <Grid sheet={one.sheet} cells={cells} aim={aim} /> : <Simple paragraphs={all.flatMap(({ paragraphs = [] }) => paragraphs)} {...(one.slides && { slides: one.slides })} isPart={from > 0} aim={aim} />)}
      {isMore && !isOpening(why) ? <p role="alert">{sentence(whyOf(why))}</p> : isMore ? <p className="soft">Opening…</p> : null}
      {!isMore && from > 0 && (
        <p>
          <Button onClick={() => setMore(true)}>Show more</Button>
        </p>
      )}
    </>
  );
}
