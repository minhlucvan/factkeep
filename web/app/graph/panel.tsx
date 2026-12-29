import { useId, useState, type ReactNode, type RefObject } from "react";

import type { Author, Page, Reviewed, TaskStory } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { DrawingButton, StandingTag } from "../../design/drawing.tsx";
import { pageAddress } from "../journal/index.tsx";
import { PenBox, useDeciding } from "../deciding.tsx";
import { graphOf, pageOf, reviewOf, taskOf } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { dayWords, nameOf, whyOf } from "../words.ts";
import { ThingRow } from "./row.tsx";
import { mayRefuse, maySayYes, mayTake } from "./taking.ts";
import { restsOnOlder, STATE_DOT, type LineKind, type Thing } from "../drawing/index.ts";
import { dayIn, firstWords, heldWords, KINDS, older, stateWords, whyOld, whyWaits } from "./words.ts";

type Own = { one: Thing; isTrace: boolean; part: RefObject<HTMLElement | null>; onChoose: (one: Thing) => void; onTrace: () => void; onClose: () => void };

/** All about the chosen thing, in words: how it stands, what it says, and where each of its lines leads. */
export function Panel({ one, isTrace, part, onChoose, onTrace, onClose }: Own) {
  const title = useId();
  const { me } = useSpace();
  const decides = maySayYes(me.role);
  const { key, kind, standing, state, version, place } = one;
  const stands = one.isApart ? "apart" : (standing ?? "none");
  const isWaiting = kind === "value" && standing === "waits";
  const { value: page, why } = useAnswer<Page>(kind === "page" || kind === "mandate" ? pageOf(key) : null);
  const { value: found } = useAnswer<Reviewed>(kind === "value" && version !== undefined ? reviewOf(key, version) : null);
  const { value: story } = useAnswer<TaskStory>(kind === "task" ? taskOf(key) : null);
  // An answer about another version says nothing of this one.
  const review = found?.version === version ? found : undefined;
  // What a program stored has no page to write in, only one that shows it with all that was said about it.
  const open = useGoing().link(kind === "value" ? `/w/${key}` : pageAddress(key));
  const trace = <Button onClick={onTrace}>{isTrace ? "Show on the map" : "Trace it"}</Button>;
  const text = kind === "page" ? firstWords(page?.doc, page?.links) : story?.task.goal;
  const list = (name: string, way: "in" | "out", line: LineKind) => <List name={name} things={tiedTo(one, way, line)} decides={decides} onChoose={onChoose} />;
  return (
    <aside ref={part} className="graph-box graph-panel" aria-labelledby={title} tabIndex={-1}>
      <DrawingButton isClose sign="close" name="Close" onClick={onClose} />
      <p className="soft">
        {KINDS[kind]}
        {place && ` in ${place.name}`}
      </p>
      <h2 id={title}>
        <bdi>{one.title}</bdi>
      </h2>
      {standing && (
        <>
          <StandingTag color={standing === "refused" ? "waits" : one.isApart ? "nobody" : STATE_DOT[standing]}>{stateWords(stands, decides)}</StandingTag>{" "}
          {one.out_of_date && <StandingTag color="old">{stateWords("old", decides)}</StandingTag>}
        </>
      )}
      {kind === "value" && <Value one={one} />}
      {isWaiting ? (
        <Waits key={one.id} part={part} one={one} review={review} decides={decides} onChoose={onChoose}>
          {trace}
        </Waits>
      ) : (
        <>
          <div className="graph-acts">
            {/* The value of a no does not stand here, and whoever takes the no back has to see it. */}
            {(kind === "page" || standing === "refused" || standing === "waits") && (
              <a className="button line" href={open.href} onClick={open.onOpen}>
                Open the page
              </a>
            )}
            {trace}
          </div>
          {state === "old" && (page || review) && <p className="graph-warns is-old">{whyOld(one, page?.values)}</p>}
        </>
      )}
      {kind === "page" && why !== undefined && <p role="alert">{whyOf(why)}</p>}
      {kind === "page" && page && <Properties page={page} />}
      {text && <p className="graph-text">{text}</p>}
      {list("Rests on", "out", "rests")}
      {list("What follows from it", "in", "rests")}
      {list("Links to", "out", "links")}
      {list(`Linked from`, "in", "links")}
      {list("Made by", "out", "made")}
      {list("Made or did", "in", "made")}
      {list("Approved by", "out", "approved")}
      {list("Approved", "in", "approved")}
      {page ? <Since at={page.at} by={page.by} /> : review ? <Since at={review.recorded_at} by={authorIn(review)} /> : story && <Since at={story.task.asked_at} by={{ person: story.task.asked_by }} />}
    </aside>
  );
}

/** The things at the other ends of these lines, each once. */
const tiedTo = (one: Thing, way: "in" | "out", kind: LineKind): Thing[] => [...new Set(one[way].filter((line) => line.kind === kind).map(({ from, to }) => (way === "in" ? from : to)))];

const authorIn = ({ versions }: Reviewed): Author => Object.fromEntries((versions as { wrote: [string, string][] }[])[0]?.wrote ?? []);

function Value({ one: { standing, isApart, value, waits_value: next } }: { one: Thing }) {
  // Large letters are for a number or a few words.
  const kind = Math.max(value?.length ?? 0, (standing === "waits" && next?.length) || 0) > SHORT ? "graph-value is-long" : "graph-value";
  if (standing !== "waits") return <p className={kind}>{value}</p>;
  return (
    <p className={kind}>
      {value !== undefined && (
        <>
          <span className="unseen">Now </span>
          <s>{value}</s>
          <span className="unseen">{isApart ? ", and nobody approved this: " : ", and this waits: "}</span>
        </>
      )}
      {next}
    </p>
  );
}

/** With a longer value the button has only its first word. The value stands above it. */
const SHORT = 24;

/** A value that waits: why, what rests on it, and yes or no. They are the same ones as on its page. */
function Waits({ part, one, review, decides, onChoose, children }: { part: Own["part"]; one: Thing; review: Reviewed | undefined; decides: boolean; onChoose: (one: Thing) => void; children: ReactNode }) {
  const space = useSpace();
  const { place } = useGoing();
  const [isSending, setSending] = useState(false);
  const { key, version, waits_value: next = "" } = one;
  const after = [...restsOnOlder(one)];
  const says = review && whyWaits(review);
  const isReady = mayTake(one, review, space.me.role);
  const { approve, refuse, pen } = useDeciding(key, review, version === undefined ? [] : [graphOf(place.query.get("in")), reviewOf(key, version)]);
  const yes = async () => {
    setSending(true);
    // The button goes away, and the keyboard would go with it.
    if (await approve()) part.current?.focus();
    setSending(false);
  };
  const send = pen && (async (words: string) => {
    const isDone = await pen.send(words);
    if (isDone) part.current?.focus();
    return isDone;
  });
  return (
    <>
      {says && <p className="graph-warns">{says}</p>}
      {after.length > 0 && (
        <>
          <h3>{older(after.length)}</h3>
          {after.map((other) => (
            <ThingRow key={other.id} one={other} onChoose={onChoose} />
          ))}
        </>
      )}
      {decides && review && !isReady && <p className="graph-warns is-old">{whyNot(one, review)}</p>}
      <div className="graph-acts">
        {isReady && (
          <Button kind="main" disabled={isSending} onClick={() => void yes()}>
            {next && next.length <= SHORT ? `Yes, take ${next}` : "Yes"}
          </Button>
        )}
        {mayRefuse(one, review, space.me.role) && <Button onClick={refuse}>No</Button>}
        {children}
      </div>
      {pen && send && (
        <div className="graph-no" onKeyDown={(event) => event.key === "Escape" && (event.preventDefault(), part.current?.focus(), pen.onEnd())}>
          <PenBox pageKey={key} pen={{ ...pen, send }} />
        </div>
      )}
    </>
  );
}

function whyNot(one: Thing, { moved, unreadable, unchecked, latest, version }: Reviewed): string {
  if (latest !== version) return "A newer version came just now.";
  if (moved.length) return `It can be approved when it is brought up to date. ${whyOld(one)}`;
  if (unchecked || unreadable) return "It can be approved when everything under it can be read.";
  return "It cannot be approved now.";
}

function Properties({ page: { properties, links } }: { page: Page }) {
  const all = properties.list.filter(({ held }) => heldWords(held, links));
  if (!all.length) return null;
  return (
    <dl>
      {all.map(({ name, called = name, held }) => (
        <div key={name}>
          <dt><bdi>{called.replaceAll("_", " ")}</bdi></dt>
          <dd>
            <bdi>{heldWords(held, links)}</bdi>
          </dd>
        </div>
      ))}
    </dl>
  );
}

const FIRST = 6;
function List({ name, things, decides, onChoose }: { name: string; things: readonly Thing[]; decides: boolean; onChoose: (one: Thing) => void }) {
  const [isWhole, setWhole] = useState(false);
  const title = useId();
  if (!things.length) return null;
  const says = (one: Thing): string => {
    const day = dayIn(one.key);
    if (one.kind === "value") return one.value ?? "";
    if (one.kind === "task" && day) return dayWords(day).replace(/ \d{4}$/, "");
    return one.state === "old" ? stateWords(one.state, decides) : "";
  };
  return (
    <section aria-labelledby={title}>
      <h3 id={title}>
        {name} <span className="soft">{things.length}</span>
      </h3>
      {(isWhole ? things : things.slice(0, FIRST)).map((one) => (
        <ThingRow key={one.id} one={one} says={says(one)} onChoose={onChoose} />
      ))}
      {things.length > FIRST && !isWhole && (
        <button type="button" className="graph-row soft" onClick={() => setWhole(true)}>
          Show {things.length - FIRST} more
        </button>
      )}
    </section>
  );
}

function Since({ at, by: { agent, person } }: { at: string; by: Author }) {
  const who = agent ?? person;
  return (
    <p className="soft graph-since">
      Since <time dateTime={at}>{dayWords(at)}</time>
      {who && `, by ${nameOf(who)}`}
    </p>
  );
}
