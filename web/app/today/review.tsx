import { useEffect, useRef, useState, type ReactNode } from "react";

import type { DecidedPage, WaitingOne } from "../../client/shapes.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Sign, type SignName } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { pageAddress, whoDid } from "../journal/index.tsx";
import { LOOKS } from "../looks.ts";
import { oneWaiting, taskOf, TODAY } from "../questions.ts";
import { useNames } from "../tasks/names.ts";
import { Written } from "../tasks/words.tsx";
import { useAnswer, useGoing, useSpace, useMedia, useTelling, useWords } from "../using.tsx";
import { daysAgo, whyOf, wholeTime } from "../words.ts";
import { DID, isElsewhere, nextOf, type Choice, type OneThing } from "./going.ts";
import { useRowOf } from "./thing.ts";

const END = "";
const SIGNS: Record<Choice, SignName> = { yes: "check", no: "close", back: "back", said: "check" };
type Done = { choice: Choice; words?: string; undo?: { key: string; decision: number } };

/** Goes through all that waits, one after the other. What was there at the beginning stays in the list, with what was said
 * to it, and what comes in the meantime joins it. */
export function Review({ things, total, start }: { things: readonly OneThing[]; total: number; start: string }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [at, setAt] = useState(start);
  const [done, setDone] = useState<ReadonlyMap<string, Done>>(new Map());
  const [later, setLater] = useState<readonly string[]>([]);
  const [all, setAll] = useState(things);
  /** What was taken back waits again, also before Today knows it. */
  const [taken, setTaken] = useState<readonly string[]>([]);
  const news = things.filter(({ id }) => !all.some((one) => one.id === id));
  if (news.length) setAll([...all, ...news]);
  const ids = all.map(({ id }) => id);
  const chosen = new Map([...done].map(([id, { choice }]) => [id, choice]));
  const thing = all.find(({ id }) => id === at);
  const place = ids.indexOf(at);
  /** Whether somebody else has decided it in the meantime. */
  const isGone = thing !== undefined && !done.has(at) && !taken.includes(at) && !things.some(({ id }) => id === at);

  const goOn = (from: string, now: ReadonlyMap<string, Choice>, put = later) => setAt(nextOf(ids, from, now, put) ?? END);
  const settled = (id: string, what: Done, name: string) => {
    setDone((before) => new Map(before).set(id, what));
    goOn(id, new Map(chosen).set(id, what.choice));
    say({ says: `${name}: ${DID[what.choice].toLowerCase()}.`, ...(what.undo && { undo: () => void takeBack(id, what) }) });
  };
  const takeBack = async (id: string, { undo }: Done) => {
    if (!undo) return;
    try {
      await space.act("/v1/do/page.take_back", undo, [TODAY, oneWaiting(id)]);
      setDone((before) => new Map([...before].filter(([one]) => one !== id)));
      setTaken([...taken, id]);
      setAt(id);
    } catch (error) {
      tell(whyOf(error));
    }
  };
  const putOff = () => {
    const put = [...later.filter((id) => id !== at), at];
    setLater(put);
    goOn(at, chosen, put);
  };
  const move = (by: number) => setAt(ids[(place + by + ids.length) % ids.length] ?? END);
  const now = done.get(at);
  return (
    <Page look={LOOKS.today} title="What waits for you" short="What waits" way={[{ name: "Today", to: "/today" }]} isBare>
      <div className="review">
        <nav aria-label="What waits">
          <ul>
            {all.map((one) => (
              <SideRow key={one.id} thing={one} done={done.get(one.id)} isLater={later.includes(one.id)} isHere={one.id === at} onOpen={() => setAt(one.id)} />
            ))}
          </ul>
        </nav>
        {thing ? (
          <section className="review-main" key={at} aria-label={`${place + 1} of ${ids.length}`}>
            <div className="review-bar">
              <span className="soft">{`${place + 1} of ${ids.length}`}</span>
              <SignButton sign="back" name="The one before" onClick={() => move(-1)} />
              <SignButton sign="forward" name="The next one" onClick={() => move(1)} />
            </div>
            <One
              thing={thing}
              done={now}
              isGone={isGone}
              onDone={(what, name) => settled(at, what, name)}
              onBack={() => now && void takeBack(at, now)}
              onLater={putOff}
              onNext={() => goOn(at, chosen)}
              hasNext={nextOf(ids, at, chosen, later) !== undefined}
            />
          </section>
        ) : (
          <End done={[...done.values()]} left={ids.filter((id) => !done.has(id) && things.some((one) => one.id === id)).length} more={total - things.length} />
        )}
      </div>
    </Page>
  );
}

function SideRow({ thing, done, isLater, isHere, onOpen }: { thing: OneThing; done: Done | undefined; isLater: boolean; isHere: boolean; onOpen: () => void }) {
  const { name, look, says } = useRowOf(thing);
  return (
    <li>
      <button type="button" aria-current={isHere || undefined} className={done && "past"} onClick={onOpen}>
        {done ? <Sign name={SIGNS[done.choice]} /> : <Tile look={look} />}
        <span>
          <b>
            <bdi>{name}</bdi>
          </b>
          <small>{done ? DID[done.choice] : isLater ? "Later" : says}</small>
        </span>
      </button>
    </li>
  );
}

type Own = { thing: OneThing; done: Done | undefined; isGone: boolean; hasNext: boolean; onDone: (what: Done, name: string) => void; onBack: () => void; onLater: () => void; onNext: () => void };

/** One of them: what it is, who made it and when, what changes, why, what it touches, and the answers. */
function One(own: Own) {
  const { me } = useSpace();
  const { link } = useGoing();
  const { thing, done, isGone, hasNext, onNext, onBack } = own;
  const row = useRowOf(thing);
  const at = Date.parse(thing.at);
  const whole = row.to === undefined ? undefined : link(row.to);
  const title = useRef<HTMLHeadingElement>(null);
  // The keyboard goes with whoever goes on, and a screen reader says the name of the next one.
  useEffect(() => title.current?.focus({ preventScroll: true }), []);
  const head = (
    <>
      <div className="review-title">
        <Tile look={row.look} />
        <h1 ref={title} tabIndex={-1}>
          <bdi>{row.name}</bdi>
        </h1>
      </div>
      <p className="soft">
        {row.who && `${whoDid(row.who, me.name)}, `}
        <time dateTime={thing.at} title={wholeTime(at)}>
          {daysAgo(at, Date.now())}
        </time>
        {thing.tag && (
          <>
            {" "}
            <Label tone={thing.is === "ask" ? "blue" : "orange"}>{thing.tag}</Label>
          </>
        )}
      </p>
    </>
  );
  const open = whole && (
    <a className={isOnItsPage(thing) ? "button main" : "button line"} href={whole.href} onClick={whole.onOpen}>
      {isOnItsPage(thing) ? "Read it and decide" : "Open all of it"}
    </a>
  );
  if (done || isGone) {
    return (
      <>
        <div className="review-text">
          {head}
          <p className="review-said" role="status">
            <Sign name={done ? SIGNS[done.choice] : "check"} />
            <b>{done ? DID[done.choice] : "This waits no more"}</b>
            {done?.words && <bdi>“{done.words}”</bdi>}
            {done?.undo && (
              <button type="button" className="as-link" onClick={onBack}>
                Undo
              </button>
            )}
          </p>
        </div>
        <Answers keys={{ z: done?.undo ? onBack : undefined }}>
          <Button kind="main" onClick={onNext}>
            {hasNext ? "Next one" : "Finish"}
          </Button>
          {open}
        </Answers>
      </>
    );
  }
  if (thing.is === "ask") return <Asked {...own} head={head} name={row.name} open={open} />;
  if (thing.is === "mine" || isElsewhere(thing.one)) {
    return (
      <>
        <div className="review-text">
          {head}
          <p className="review-ask">{row.says}</p>
          {thing.is === "mine" && thing.one.why && <p>{thing.one.why}</p>}
        </div>
        <Answers keys={{ l: own.onLater }}>
          {open}
          <span className="room" />
          <LaterButton onLater={own.onLater} />
        </Answers>
      </>
    );
  }
  return <Wanted {...own} head={head} name={row.name} open={open} says={row.says} who={whoDid(row.who, me.name)} />;
}
const isOnItsPage = (thing: OneThing): boolean => thing.is === "mine" || (thing.is === "yes" && isElsewhere(thing.one));

const LaterButton = ({ onLater }: { onLater: () => void }) => (
  <Button onClick={onLater} title="It comes again at the end">
    <Sign name="clock" />
    Later <kbd>L</kbd>
  </Button>
);

/** The answers stand below the text, and the letters on them do the same. Whoever writes only writes. */
function Answers({ keys, children }: { keys: Record<string, (() => void) | undefined>; children: ReactNode }) {
  const last = useRef(keys);
  useEffect(() => {
    last.current = keys;
  });
  useEffect(() => {
    const hear = (event: KeyboardEvent) => {
      if (event.metaKey || event.ctrlKey || event.altKey || event.repeat || event.defaultPrevented) return;
      if (event.target instanceof Element && event.target.closest("input, textarea, select, [contenteditable], [role=dialog], [role=menu]")) return;
      const does = last.current[event.key.toLowerCase()];
      if (!does) return;
      event.preventDefault();
      does();
    };
    addEventListener("keydown", hear);
    return () => removeEventListener("keydown", hear);
  }, []);
  return <div className="review-answers">{children}</div>;
}

type WithHead = Own & { head: ReactNode; name: string; open: ReactNode };

/** A question of an agent, which is answered right here. */
function Asked({ thing, head, name, open, onDone, onLater }: WithHead) {
  const space = useSpace();
  const { tell } = useTelling();
  const [words, type] = useWords(thing.id, "answer");
  const [isSending, setSending] = useState(false);
  // Whoever answers begins to write, and the first letter must not press "Later". On a phone the keys would hide the question.
  const hasKeys = useMedia("(hover: hover)");
  if (thing.is !== "ask") return null;
  const { one } = thing;
  const send = async () => {
    if (!words.trim()) return tell("An answer needs words.");
    setSending(true);
    try {
      await space.act("/v1/do/task.answer", { task: one.key, saw: one.version, text: words, drop: false }, [TODAY, taskOf(one.key)]);
      type("");
      onDone({ choice: "said", words }, name);
    } catch (error) {
      tell(whyOf(error));
      setSending(false);
    }
  };
  return (
    <>
      <div className="review-text">
        {head}
        <p className="review-ask">
          <Written words={typeof one.state === "object" ? one.state.waiting : one.title} />
        </p>
        <p>{open}</p>
      </div>
      <Answers keys={{ l: onLater }}>
        <Note label="Your answer" hint="Answer in your own words" words={words} type={type} onSend={() => void send()} isFirst={hasKeys} />
        <Button kind="main" disabled={isSending} onClick={() => void send()}>
          Answer
        </Button>
        <LaterButton onLater={onLater} />
      </Answers>
    </>
  );
}

/** A page that waits for a yes. Nobody can say yes before all that it changes stands there. */
function Wanted({ thing, head, name, open, says, who, onDone, onLater }: WithHead & { says: string; who: string }) {
  const space = useSpace();
  const { tell } = useTelling();
  const question = oneWaiting(thing.id);
  const { value, why, isFresh } = useAnswer<WaitingOne>(question);
  const [isBack, setBack] = useState(false);
  const [words, type] = useWords(thing.id, "note");
  const [isSending, setSending] = useState(false);
  const decide = async (act: "approve" | "refuse") => {
    if (!value || isSending) return;
    if (act === "refuse" && !words.trim()) return tell(`Say what ${who === "You" ? "is wrong" : `${who} should do differently`}.`);
    setSending(true);
    try {
      // It names the version that stands here. If a newer one came, the server says so, and that one is shown.
      const { decision } = await space.act<DecidedPage>("/v1/do/page.decide", { key: value.key, saw: value.version, act, ...(act === "refuse" && { text: words }), ...(value.shown && { shown: value.shown }) }, [TODAY, question]);
      type("");
      onDone({ choice: act === "approve" ? "yes" : "back", ...(act === "refuse" && { words }), ...(decision && { undo: { key: value.key, decision: decision.version } }) }, name);
    } catch (error) {
      tell(whyOf(error));
      space.answers.again(question);
      setSending(false);
    }
  };
  if (!value) {
    return (
      <>
        <div className="review-text">
          {head}
          <p className="review-ask">{says}</p>
          <Waiting why={why} />
        </div>
        <Answers keys={{ l: onLater }}>
          {open}
          <span className="room" />
          <LaterButton onLater={onLater} />
        </Answers>
      </>
    );
  }
  const canSay = isFresh && !isSending;
  return (
    <>
      <div className="review-text">
        {head}
        <Changes one={value} />
        <Why one={value} says={says} />
        <p>{open}</p>
      </div>
      {isBack ? (
        <Answers keys={{}}>
          <Note label="What should be different" hint={`What should ${who === "You" ? "be different" : `${who} do differently`}?`} words={words} type={type} onSend={() => void decide("refuse")} isFirst />
          <Button kind="main" disabled={!canSay} onClick={() => void decide("refuse")}>
            Send back
          </Button>
          <Button onClick={() => setBack(false)}>Cancel</Button>
        </Answers>
      ) : (
        <Answers keys={{ y: canSay ? () => void decide("approve") : undefined, n: () => setBack(true), b: () => setBack(true), l: onLater }}>
          <Button kind="main" disabled={!canSay} onClick={() => void decide("approve")}>
            Yes <kbd>Y</kbd>
          </Button>
          <Button onClick={() => setBack(true)}>
            No, send it back <kbd>N</kbd>
          </Button>
          <span className="room" />
          <LaterButton onLater={onLater} />
        </Answers>
      )}
    </>
  );
}

function Note({ label, hint, words, type, onSend, isFirst = false }: { label: string; hint: string; words: string; type: (words: string) => void; onSend: () => void; isFirst?: boolean }) {
  const box = useRef<HTMLTextAreaElement>(null);
  useEffect(() => {
    if (isFirst) box.current?.focus();
  }, [isFirst]);
  return (
    <textarea
      ref={box}
      rows={2}
      aria-label={label}
      placeholder={hint}
      value={words}
      onChange={({ target }) => type(target.value)}
      onKeyDown={(event) => {
        if (event.key !== "Enter" || !(event.metaKey || event.ctrlKey) || event.nativeEvent.isComposing) return;
        event.preventDefault();
        onSend();
      }}
    />
  );
}

/** What stands there now, and what would stand there. */
function Changes({ one: { before, changes = [], more, trashed } }: { one: WaitingOne }) {
  if (trashed) return <p className="review-ask">With a yes it stays in the trash.</p>;
  if (before === undefined) return <p className="review-ask">All of it is new. Nothing stood there before.</p>;
  if (!changes.length) return <p className="review-ask">Its values and its words are as before.</p>;
  return (
    <>
      {changes.map(({ property, before: was, after }, at) => (
        <div key={at} className="change" role="group" aria-label={property ?? "The text"}>
          {property && (
            <h2>
              <bdi>{property}</bdi>
            </h2>
          )}
          <div>
            <small>Now</small>
            <bdi className={property && "value"}>{was ?? <span className="soft">Nothing</span>}</bdi>
          </div>
          <div>
            <small>New</small>
            <bdi className={property && "value"}>{after ?? <span className="soft">It goes away</span>}</bdi>
          </div>
        </div>
      ))}
      {more > 0 && <p className="soft">{`${more} more changes stand on the page. Look at them before you say yes.`}</p>}
    </>
  );
}

function Why({ one: { reason, reaches = [], reaches_total, why, place }, says }: { one: WaitingOne; says: string }) {
  const { link } = useGoing();
  const called = useNames([...reaches.map(({ key }) => key), ...(place ? [place] : [])]);
  return (
    <dl className="why">
      <dt>Why</dt>
      <dd>
        {reason ? <Written words={reason} /> : says}
        {why && !reason?.includes(why.replace(/\.$/, "")) && ` ${why}`}
      </dd>
      {place && (
        <>
          <dt>Goes to</dt>
          <dd>
            <bdi>{called(place)}</bdi>
          </dd>
        </>
      )}
      <dt>Touches</dt>
      <dd>
        {reaches_total === 0
          ? "No other page rests on it."
          : reaches.map(({ key }, at) => {
              const { href, onOpen } = link(pageAddress(key));
              return (
                <span key={key}>
                  {at > 0 && ", "}
                  <a href={href} onClick={onOpen}>
                    <bdi>{called(key)}</bdi>
                  </a>
                </span>
              );
            })}
        {reaches_total > reaches.length && ` and ${reaches_total - reaches.length} more`}
        {reaches_total > 0 && `. ${reaches_total === 1 ? "It is" : "They are"} out of date as soon as you say yes.`}
      </dd>
    </dl>
  );
}

function End({ done, left, more }: { done: readonly Done[]; left: number; more: number }) {
  const { link } = useGoing();
  const day = link("/today");
  const count = (choice: Choice) => done.filter((one) => one.choice === choice).length;
  const parts = ([[count("yes"), "yes"], [count("back"), "sent back"], [count("said"), "answered"], [left, "for later"]] as const).filter(([many]) => many > 0).map(([many, words]) => `${many} ${words}`);
  return (
    <section className="review-end">
      <Tile look={{ sign: "check", tone: "green" }} isLarge />
      <h1>{left ? "That is all for now" : "That is all"}</h1>
      <p className="soft">
        {parts.join(", ")}
        {parts.length > 0 && ". "}
        {done.some(({ undo }) => undo) && "You can still change your mind: press one in the list."}
        {more > 0 && ` ${more} more wait in Today.`}
      </p>
      <a className="button main" href={day.href} onClick={day.onOpen}>
        Go on with your day
      </a>
    </section>
  );
}
