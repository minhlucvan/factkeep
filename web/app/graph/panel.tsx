import { useId, useState, type ReactNode, type RefObject } from "react";

import type { Author, Page, Reviewed, TaskStory } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { DrawingButton, StandingTag } from "../../design/drawing.tsx";
import { pageAddress } from "../journal/index.tsx";
import { graphOf, pageOf, reviewOf, taskOf } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { dayWords, nameOf, wayName, whyOf } from "../words.ts";
import { ThingRow } from "./row.tsx";
import { maySayYes, mayTake } from "./taking.ts";
import { followsFrom, STATE_DOT, type LineKind, type Thing } from "./things.ts";
import { dayIn, firstWords, heldWords, KINDS, reached, stateWords, whyOld, whyWaits } from "./words.ts";

type Own = { one: Thing; isTrace: boolean; part: RefObject<HTMLElement | null>; onChoose: (one: Thing) => void; onTrace: () => void; onClose: () => void };

/** All about the chosen thing, in words: how it stands, what it says, and where each of its lines leads. */
export function Panel({ one, isTrace, part, onChoose, onTrace, onClose }: Own) {
  const title = useId();
  const { me } = useSpace();
  const decides = maySayYes(me.role);
  const { key, kind, standing, state, version, place } = one;
  const isWaiting = kind === "value" && standing === "waits";
  const { value: page, why } = useAnswer<Page>(kind === "page" || kind === "agent" || kind === "mandate" ? pageOf(key) : null);
  const { value: found } = useAnswer<Reviewed>(kind === "value" && version !== undefined ? reviewOf(key, version) : null);
  const { value: story } = useAnswer<TaskStory>(kind === "task" ? taskOf(key) : null);
  // An answer about another version says nothing of this one.
  const review = found?.version === version ? found : undefined;
  const open = useGoing().link(pageAddress(key));
  const trace = <Button onClick={onTrace}>{isTrace ? "Show on the map" : "Trace it"}</Button>;
  const text = kind === "page" ? firstWords(page?.doc) : story?.task.goal;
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
          <StandingTag color={STATE_DOT[standing]}>{stateWords(standing, decides)}</StandingTag>{" "}
          {one.out_of_date && <StandingTag color="old">{stateWords("old", decides)}</StandingTag>}
        </>
      )}
      {kind === "value" && <Value one={one} />}
      {isWaiting ? (
        <Waits one={one} review={review} decides={decides} onChoose={onChoose}>
          {trace}
        </Waits>
      ) : (
        <>
          <div className="graph-acts">
            {kind === "page" && (
              <a className="button line" href={open.href} onClick={open.onOpen}>
                Open the page
              </a>
            )}
            {trace}
          </div>
          {state === "old" && (page || review) && <p className="graph-warns is-old">{whyOld(page?.values, (page?.moved?.map((moved) => moved.key) ?? review?.moved ?? []).map((moved) => titleOf(one, moved)))}</p>}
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

/** What people call a source of this thing. One that is not in the graph has only its key. */
const titleOf = (one: Thing, key: string): string => one.out.find(({ to }) => to.key === key)?.to.title ?? wayName(key);

const authorIn = ({ versions }: Reviewed): Author => Object.fromEntries((versions as { wrote: [string, string][] }[])[0]?.wrote ?? []);

function Value({ one: { standing, value, waits_value: next } }: { one: Thing }) {
  if (standing !== "waits") return <p className="graph-value">{value}</p>;
  return (
    <p className="graph-value">
      {value !== undefined && (
        <>
          <span className="unseen">Now </span>
          <s>{value}</s>
          <span className="unseen">, and this waits: </span>
        </>
      )}
      {next}
    </p>
  );
}

/** With a longer value the button has only its first word. The value stands above it. */
const SHORT = 24;

/** A value that waits: why, what rests on it, and the yes. It is the same one as on its page. */
function Waits({ one, review, decides, onChoose, children }: { one: Thing; review: Reviewed | undefined; decides: boolean; onChoose: (one: Thing) => void; children: ReactNode }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const { place } = useGoing();
  const [isSending, setSending] = useState(false);
  const { key, version, waits_value: next = "" } = one;
  const after = [...followsFrom(one)].filter(({ out_of_date: isOld }) => isOld);
  const says = review && whyWaits(review);
  const isReady = mayTake(one, review, space.me.role);
  const yes = async () => {
    if (!review || version === undefined) return;
    setSending(true);
    try {
      const done = await space.act<{ problem?: string } | null>("/api/decide", { key, version, shown: review.shown, act: "approve", words: "" }, [graphOf(place.query.get("in")), reviewOf(key, version)]);
      // It counts all the same, so nobody sends it again.
      if (done?.problem) tell(done.problem);
      else say({ says: "You said yes." });
    } catch (error) {
      tell(whyOf(error));
    }
    setSending(false);
  };
  return (
    <>
      {says && <p className="graph-warns">{says}</p>}
      {after.length > 0 && (
        <>
          <h3>{reached(after.length)}</h3>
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
        {children}
      </div>
    </>
  );
}

function whyNot(one: Thing, { moved, unreadable, unchecked, latest, version }: Reviewed): string {
  if (latest !== version) return "A newer version came just now.";
  if (moved.length) return `It can be approved when it is brought up to date. ${whyOld([], moved.map((key) => titleOf(one, key)))}`;
  if (unchecked || unreadable) return "It can be approved when everything under it can be read.";
  return "It cannot be approved now.";
}

function Properties({ page: { properties } }: { page: Page }) {
  const all = properties.list.filter(({ held }) => heldWords(held));
  if (!all.length) return null;
  return (
    <dl>
      {all.map(({ name, held }) => (
        <div key={name}>
          <dt>{name.replaceAll("_", " ")}</dt>
          <dd>
            <bdi>{heldWords(held)}</bdi>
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
