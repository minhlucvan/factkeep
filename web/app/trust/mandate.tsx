import { useEffect, useRef, useState, type ReactNode } from "react";

import type { Accepted, AcceptedWay, Called, LeftOver, MandateChange, MandateCheck, MandateInWords, MandateList, MandateStory, MandateWord, PageAt, Tried, Undone } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Button } from "../../design/button.tsx";
import { Menu } from "../../design/menu.tsx";
import { OneLine } from "../../design/one-line.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Title } from "../../design/title.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { pageAddress, taskAddress, whatMoved } from "../journal/index.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { acceptedBy, calledOf, leftBy, MANDATES, mandateOf, TODAY, triedOf } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { dayWords, daysAgo, isMandate, large, lastPart, mandateAddress, mandateAt, mandateName, nameOf, placeName, whyOf, wholeTime } from "../words.ts";
import { Part } from "./part.tsx";
import { BACK, Wish } from "./saying.tsx";
import { besides, changesInWords, checkName, dayFrom, daysToPick, dayTyped, exampleDay, givenBy, howItWent, noGiver, pausedBy, resultOf, signOf, type Since, timeFrom, undoAsk, whyInWords } from "./telling.ts";
import { limitsOf, originOf, pluginName } from "./terms.ts";
import { type Draft, draftOn } from "./draft.ts";
import { Terms } from "./terms.tsx";
import "./trust.css";

/** So many days a try looks back. */
const DAYS = 30;
/** So many of what it accepted stand there at first. */
const FIRST = 10;
/** So many names stand in one sentence. */
const NAMED = 5;

/** One mandate: what it says, how it went, and how a person stops it. `/trust/tea-prices` */
export function Mandate({ name }: { name: string }) {
  const key = mandateAt(name);
  const { value, why } = useAnswer<MandateStory>(mandateOf(key));
  const { me } = useSpace();
  const isGone = why instanceof Refusal && why.status === 404;
  /** What was typed and not saved: limits, words and the title. It lives here, so that no newer version takes it away. */
  const [typed, setTyped] = useState<Draft>();
  /** What they see while a box is open. Else what they type there would go to a version that came meanwhile. */
  const [held, setHeld] = useState<MandateStory>();
  const story = held ?? value;
  // The one that waits is changed, if there is one. All else calls it by the title that a person approved.
  const newest = story?.next ?? story?.now;
  const open = typed ? draftOn(typed, newest).open : 0;
  const isKept = open > 0 || typed?.from.version === newest?.version;
  const draft = isKept ? typed : undefined;
  const own: Drafting = { draft, isDraft: open > 0, onDraft: setTyped, onBox: (isOpen) => setHeld(isOpen ? story : undefined) };
  const writes = newest !== undefined && me.role !== "read" && !story?.changing;
  const toWords = () => document.getElementById("own-words")?.focus();
  const box = newest && <Title title={draft?.title ?? newest.title} writes={writes} onTitle={(title) => setTyped({ ...(draft ?? { from: newest, typed: {} }), title })} onEnter={toWords} />;
  return (
    <Page look={LOOKS.trust} title={mandateName(key, story?.title)} heading={box} way={[BACK]}>
      <div className="tiptap">
        <div className="news trust one-mandate">
          {isGone ? (
            <p role="alert">
              There is no such mandate. <Way to={pageAddress(key)}>Look for a page there</Way>
            </p>
          ) : story ? <Story one={story} {...own} /> : <Waiting why={why} />}
          {draft && open > 0 && !newest && (isGone || story) && <Terms one={{ mandate: key, title: story?.title ?? draft.from.title, called: story?.called ?? {} }} version={draft.from} blocks={undefined} writes={false} isGone draft={draft} onDraft={setTyped} />}
        </div>
      </div>
    </Page>
  );
}

const useDecides = (): boolean => {
  const { role } = useSpace().me;
  return role === "approve" || role === "manage";
};

function Way({ to, isQuiet = false, children }: { to: string; isQuiet?: boolean; children: ReactNode }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a href={href} className={isQuiet ? "men" : undefined} onClick={onOpen}>
      {children}
    </a>
  );
}

/** The exact version. What stands there today can be another one. */
const exactly = ({ key, version }: PageAt): string => `/w/${key}?v=${version}`;

/** A sentence whose places can be pressed. */
function Told({ words, called }: { words: readonly MandateWord[]; called: Readonly<Record<string, string>> }) {
  return words.map((word, at) => {
    if ("text" in word) return <bdi key={at}>{word.text}</bdi>;
    if ("day" in word) return dayWords(word.day);
    const isSomeone = /^(agents|people)\//.test(word.place);
    return (
      <Way key={at} isQuiet to={word.place.startsWith("agents/") ? `/${word.place}` : isSomeone ? "/people" : isMandate(word.place) ? mandateAddress(word.place) : pageAddress(word.place)}>
        <bdi>{isSomeone ? nameOf(word.place) : isMandate(word.place) ? mandateName(word.place, called[word.place]) : (called[word.place] ?? placeName(word.place))}</bdi>
      </Way>
    );
  });
}

function Checks({ all, called, isNew = false }: { all: readonly MandateCheck[]; called: Readonly<Record<string, string>>; isNew?: boolean }) {
  return (
    <Part name={all.length === 1 ? "Its check" : "Its checks"}>
      {all.length ? (
        <ul>
          {all.map((check, at) => (
            <li key={at}>
              <Tile look={{ sign: signOf(check.name), tone: "grey" }} />
              <b>{check.name ?? "A check that this page cannot explain"}</b>
              <span className="x">
                {check.name === undefined ? <code>{check.says.map((word) => ("text" in word ? word.text : "")).join("")}</code> : <Told words={check.says} called={called} />}
                {isNew && check.but && <span className="soft under">{check.but}</span>}
              </span>
            </li>
          ))}
        </ul>
      ) : (
        <p>It has none. Every change that it is about is taken over.</p>
      )}
    </Part>
  );
}

function Policies({ one: { policies, looks, more_policies: more } }: { one: MandateStory }) {
  return (
    <Part name="Policies here">
      {policies.length ? (
        <ul>
          {policies.map(({ key, title, about, only_for: words = [] }) => (
            <li key={key}>
              <Tile look={lookOf(key, looks[key] ?? {})} />
              <b>
                <Way to={pageAddress(key)}>
                  <bdi>{title}</bdi>
                </Way>
              </b>
              <span className="x">
                {words.length > 0 && `Only for ${words.join(", ")}. `}
                <bdi>{about}</bdi>
              </span>
            </li>
          ))}
        </ul>
      ) : (
        <p className="soft">No policy holds here.</p>
      )}
      {more > 0 && <p className="soft">{`And ${more} more.`}</p>}
    </Part>
  );
}

type Drafting = { draft: Draft | undefined; isDraft: boolean; onDraft: (draft: Draft | undefined) => void; onBox: (isOpen: boolean) => void };

function Story({ one, ...own }: { one: MandateStory } & Drafting) {
  const decides = useDecides();
  const { now, next } = one;
  if (!now && !next) return <p>{one.problem ? large(one.problem) : "Nobody gave this mandate, and nothing waits. It accepts nothing."} <Way to={`/w/${one.mandate}`}>Look at its versions</Way></p>;
  return (
    <>
      {next && <Next one={one} next={next} decides={decides} {...own} />}
      {now && <Given one={one} now={now} decides={decides} {...own} />}
    </>
  );
}

/** The mandates around it and inside it. A change counts only where each of them says yes. */
function Nested({ one }: { one: MandateStory }) {
  const { value } = useAnswer<MandateList>(MANDATES);
  const { me } = useSpace();
  const all = value?.mandates ?? [];
  const around = (one.around ?? []).flatMap((key) => all.find(({ mandate }) => mandate === key) ?? []);
  const inside = all.filter(({ mandate, approved }) => approved !== undefined && mandate.startsWith(`${one.mandate}/`));
  const from = originOf(one, me.name);
  const list = (some: typeof all) => (
    <ul>
      {some.map((other) => (
        <li key={other.mandate}>
          <Tile look={LOOKS.trust} />
          <b>
            <Way to={mandateAddress(other.mandate)}>
              <bdi>{mandateName(other.mandate, other.title)}</bdi>
            </Way>
          </b>
          <span className="x">{`${limitsOf(other.says)}${other.without_giver ? ". It stopped" : other.paused ? ". It is paused" : other.over ? ". It is over" : ""}`}</span>
        </li>
      ))}
    </ul>
  );
  return (
    <>
      {from && <p className="soft">{`It came ${from}.`}</p>}
      {around.length > 0 && (
        <Part name="Limits around it">
          <p>{around.length === 1 ? "A change counts only if this one says yes too." : "A change counts only if each of these says yes too."}</p>
          {list(around)}
        </Part>
      )}
      {inside.length > 0 && (
        <Part name="Stricter inside it">
          <p>What one of these covers counts only if that one says yes too.</p>
          {list(inside)}
        </Part>
      )}
      {one.without?.length ? (
        <p className="soft">
          <Told words={one.without} called={one.called} />
        </p>
      ) : null}
    </>
  );
}

/** What waits for a yes: the sentence, what an agent made of it, and what it would have done, before the button. */
function Next({ one, next, decides, ...own }: { one: MandateStory; next: NonNullable<MandateStory["next"]>; decides: boolean } & Drafting) {
  const space = useSpace();
  const { me } = space;
  const { say, tell } = useTelling();
  const { go, link } = useGoing();
  const leave = link("/trust");
  /** The version of which they say what should be different. */
  const [changing, setChanging] = useState<number>();
  const isChanging = changing === next.version;
  const [isBusy, setBusy] = useState(false);
  const { value: tried, why } = useAnswer<Tried>(next.says ? triedOf(next.says, DAYS, one.mandate) : null);
  const by = one.suggested_by === me.name ? "You" : one.suggested_by ? nameOf(one.suggested_by) : "Someone";
  const { suggested_asked: asked, suggested_plugin: plugin } = one;
  const until = next.says?.until;
  const yes = async () => {
    setBusy(true);
    try {
      await space.act("/v1/do/page.decide", { key: one.mandate, saw: next.version, act: "approve", shown: one.shown }, [MANDATES, TODAY]);
      say({ says: "You gave this mandate." });
      go("/trust");
    } catch (error) {
      tell(whyOf(error));
      setBusy(false);
    }
  };
  return (
    <section aria-label="Waits for a yes">
      {one.now && <p className="yellow">{one.without_giver ? "A newer version waits for a yes. Until then nothing is accepted." : "A newer version waits for a yes. Until then the one below holds."}</p>}
      {one.now && one.now.title !== next.title && (
        <p className="yellow">
          <span>
            It is called “<bdi>{one.now.title}</bdi>” until then, and “<bdi>{next.title}</bdi>” after a yes.
          </span>
        </p>
      )}
      <p className="soft">
        {asked ? (
          <>
            {asked.by === me.name ? "You" : nameOf(asked.by)} said: “<bdi>{asked.words}</bdi>” {by} made this of it:
          </>
        ) : (
          plugin ? `The plugin ${pluginName(plugin)} brought this:` : by === "You" ? "You wrote this:" : `${by} suggests this:`
        )}
      </p>
      <p className="says">
        <Told words={next.words} called={one.called} />
      </p>
      {next.problem && <p className="yellow">{large(next.problem)}</p>}
      <Terms one={one} version={next} blocks={one.next_words} was={one.now?.says} writes={me.role !== "read" && !one.changing} hidesWords={!decides} {...own} />
      {one.now && <Besides was={one.now} next={next} called={one.called} decides={decides} />}
      <Checks all={next.checks} called={one.called} isNew />
      {!one.now && <Nested one={one} />}
      {next.says && (
        <Part name={`What it would have done in the last ${DAYS} days`}>{tried ? <WouldHave tried={tried} /> : <Waiting why={why} />}</Part>
      )}
      {!one.now && <Policies one={one} />}
      <div className="acts">
        {decides && next.says && (
          <Button kind="main" disabled={isBusy || own.isDraft || !tried || one.changing !== undefined} onClick={() => void yes()}>
            {`Yes, until ${dayWords(until ?? "")}`}
          </Button>
        )}
        {me.role !== "read" && (
          <Button aria-expanded={isChanging || one.changing !== undefined} disabled={one.changing !== undefined} onClick={() => setChanging(isChanging ? undefined : next.version)}>
            Change something
          </Button>
        )}
        <a className="button line" href={leave.href} onClick={leave.onOpen}>
          Not now
        </a>
      </div>
      {one.changing && (
        <div className="ask">
          <div className="q">
            <Sign name="pen" />
            <bdi>{one.changing.words}</bdi>
          </div>
          <div className="ans" role="status">
            <p>
              {one.changing.for ? `${nameOf(one.changing.for)} is changing it.` : "The next agent that can will change it."} You can say yes when the new one is here. <Way to={taskAddress(one.changing.task)}>Look at the task</Way>
            </p>
          </div>
        </div>
      )}
      {isChanging && !one.changing && (
        <Wish name="What should be different?" hint="Such as: leave out Harbour Roast" change={one.mandate} touches={[mandateOf(one.mandate)]} isFirst>
          {() => <p>It is a task now.</p>}
        </Wish>
      )}
    </section>
  );
}

/** What else a yes would change, whoever wrote it: several people and agents can have changed this version one after the other. */
function Besides({ was, next, called, decides }: { was: MandateInWords; next: MandateInWords; called: Readonly<Record<string, string>>; decides: boolean }) {
  const { gone, come, isOtherText } = besides(was, next);
  // Who does not decide does not get the words that wait.
  const hasOtherText = decides && isOtherText;
  if (!gone.length && !come.length && !hasOtherText) return null;
  const line = (what: string, check: MandateCheck, at: number) => (
    <li key={`${what} ${at}`}>
      <b>{what}</b>
      <span className="x">
        <bdi>{check.name ?? "A check that this page cannot explain"}</bdi>: <Told words={check.says} called={called} />
      </span>
    </li>
  );
  return (
    <Part name="Also different from the approved one">
      <ul>
        {gone.map((check, at) => line("No longer checked", check, at))}
        {come.map((check, at) => line("New check", check, at))}
        {hasOtherText && (
          <li>
            <b>Other words</b>
            <span className="x">The approved ones stand further down.</span>
          </li>
        )}
      </ul>
    </Part>
  );
}

function WouldHave({ tried: { changes, accepted, decided, mistakes, mistakes_total: total, looks, around = [] } }: { tried: Tried }) {
  const { value } = useAnswer<Called>(calledOf([...mistakes.map(({ key }) => key), ...around]));
  if (!changes) return <p>There was no change that it is about, so nobody can say how it would do.</p>;
  return (
    <>
      <p>
        <b>{`${accepted.toLocaleString("en-GB")} of ${changes.toLocaleString("en-GB")}`}</b> {changes === 1 ? "change" : "changes"} taken over.{" "}
        {total ? `A person refused or corrected ${total === 1 ? "one" : total.toLocaleString("en-GB")} of these:` : decided ? "No person refused or corrected one of these." : "No person decided about any of them."}
      </p>
      {mistakes.length > 0 && (
        <ul aria-label="What a person refused or corrected">
          {mistakes.map((one) => (
            <li key={`${one.key}@${one.version}`}>
              <Tile look={lookOf(one.key, looks[one.key] ?? {})} />
              <b>
                <Way to={exactly(one)}>
                  <bdi>{value?.names[one.key] ?? placeName(one.key)}</bdi>
                </Way>
              </b>
              <span className="x">{one.refused ? "A person refused it" : "A person corrected it"}</span>
            </li>
          ))}
        </ul>
      )}
      {total > mistakes.length && <p className="soft">{`${mistakes.length} of ${total} are shown.`}</p>}
      {around.length > 0 && <p className="soft">{`${around.map((key) => mandateName(key, value?.names[key])).join(" and ")} around it had to say yes too.`}</p>}
      {changes > accepted && <p className="soft">{`The other ${(changes - accepted).toLocaleString("en-GB")} would have been left to you.`}</p>}
    </>
  );
}

function Given({ one, now, decides, ...own }: { one: MandateStory; now: NonNullable<MandateStory["now"]>; decides: boolean } & Drafting) {
  const space = useSpace();
  const { me } = space;
  const { say, tell } = useTelling();
  const [isTried, setTried] = useState(false);
  const [isBack, setBack] = useState(false);
  const change = async (to: "pause" | "resume") => {
    try {
      await space.act(`/v1/do/mandate.${to}`, { mandate: one.mandate }, [MANDATES, mandateOf(one.mandate), TODAY]);
      say({ says: to === "pause" ? "It is paused. Every change waits for a person." : "It goes on." });
    } catch (error) {
      tell(whyOf(error));
    }
  };
  // Its newest version needs another yes. A version that is newer has its own button above.
  const again = one.waits !== undefined && one.waits === one.approved && !one.over && !one.next && now.says;
  const yes = async () => {
    try {
      await space.act("/v1/do/page.decide", { key: one.mandate, saw: now.version, act: "approve", shown: one.shown }, [MANDATES, mandateOf(one.mandate), TODAY]);
      say({ says: one.paused ? "You gave this mandate. It is still paused." : "You gave this mandate. It goes on." });
    } catch (error) {
      tell(whyOf(error));
    }
  };
  return (
    <>
      {one.without_giver && (
        <div className="banner">
          <p>{`It stopped. ${noGiver(one, me.name)}. Every change is left to a person${one.waits === undefined || one.over ? "" : " until somebody says yes again"}.`}</p>
          {decides && again && <Button onClick={() => void yes()}>{`Yes, until ${dayWords(again.until)}`}</Button>}
        </div>
      )}
      {one.paused && (
        <div className="banner">
          <p>
            {`Paused ${pausedBy(one.paused, me.name, Date.now())}. Every change is left to a person.`}
            {one.paused.corrected?.length ? <PausedFor why={one.paused.why} pages={one.paused.corrected} /> : null}
          </p>
          {decides && <Button onClick={() => void change("resume")}>Let it go on</Button>}
        </div>
      )}
      {one.over && <p className="yellow">Its last day is over. Every change is left to a person.{decides && " To go on with it, set a later day below, and say yes to that."}</p>}
      {one.held?.length ? (
        <p className="yellow">
          <span>
            <Told words={one.held} called={one.called} />
          </span>
        </p>
      ) : null}
      <p className="says">
        <Told words={now.words} called={one.called} />
      </p>
      {now.problem && <p className="yellow">{large(now.problem)}</p>}
      <div className="acts">
        {decides && !one.paused && !one.over && <Button onClick={() => void change("pause")}>Pause</Button>}
        {now.says && (
          <Button aria-expanded={isTried} onClick={() => setTried(!isTried)}>
            {`See what it would have done in the last ${DAYS} days`}
          </Button>
        )}
        {decides && (
          <Button aria-expanded={isBack} onClick={() => setBack(!isBack)}>
            Take back what it accepted
          </Button>
        )}
      </div>
      {isTried && now.says && <Try mandate={one.mandate} says={now.says} onClose={() => setTried(false)} />}
      {isBack && <TakeBack one={one} onClose={() => setBack(false)} />}
      <Terms one={one} version={now} blocks={one.now_words} writes={me.role !== "read" && !one.next} {...(!one.next && own)} />
      <Checks all={now.checks} called={one.called} />
      <Nested one={one} />
      <Part name="How it went">
        <p>{howItWent(one)}</p>
      </Part>
      <LeftToYou mandate={one.mandate} />
      <Policies one={one} />
      <AcceptedSoFar mandate={one.mandate} />
    </>
  );
}

function PausedFor({ why, pages }: { why: string; pages: readonly PageAt[] }) {
  return (
    <>
      {` ${large(why)}: `}
      <Several pages={pages} />.
    </>
  );
}

/** Some pages by name, with how many more there are. */
function Several({ pages }: { pages: readonly PageAt[] }) {
  const shown = pages.slice(0, NAMED);
  const { value } = useAnswer<Called>(calledOf(shown.map(({ key }) => key)));
  return (
    <>
      {shown.map((one, at) => (
        <span key={`${one.key}@${one.version}`}>
          {at > 0 && ", "}
          <Way to={exactly(one)}>
            <bdi>{value?.names[one.key] ?? placeName(one.key)}</bdi>
          </Way>
        </span>
      ))}
      {pages.length > NAMED && ` and ${(pages.length - NAMED).toLocaleString("en-GB")} more`}
    </>
  );
}

function Try({ mandate, says, onClose }: { mandate: string; says: unknown; onClose: () => void }) {
  const { value, why } = useAnswer<Tried>(triedOf(says, DAYS, mandate));
  return (
    <section className="join" aria-label="A try">
      <h3 aria-level={2}>{`In the last ${DAYS} days`}</h3>
      {value ? <WouldHave tried={value} /> : <Waiting why={why} />}
      <p className="soft">This only looks. It changed nothing.</p>
      <div className="acts">
        <Button onClick={onClose}>Close</Button>
      </div>
    </section>
  );
}

/** Two steps: the first says what would happen since a day, and the second does exactly that. */
function TakeBack({ one, onClose }: { one: MandateStory; onClose: () => void }) {
  const space = useSpace();
  const days = daysToPick(one.given_at, Date.now());
  const [from, setFrom] = useState<Since>(() => days.find((_, at) => at === 2) ?? (days.at(-1) as Since));
  const [shown, setShown] = useState<{ from: Since; said: Undone }>();
  const [done, setDone] = useState<Undone>();
  const [why, setWhy] = useState("");
  const [isAgain, setAgain] = useState(false);
  const [isTyping, setTyping] = useState(false);
  const [isBusy, setBusy] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    let isOver = false;
    setAgain(false);
    setWhy("");
    space.act<Undone>("/v1/do/mandate.undo", undoAsk(one.mandate, from), []).then(
      (said) => !isOver && setShown({ from, said }),
      (error: unknown) => !isOver && setWhy(whyOf(error)),
    );
    return () => {
      isOver = true;
    };
  }, [space, one.mandate, from]);
  // Numbers of another day never stand beside the button.
  const said = shown?.from === from ? shown.said : undefined;
  const take = async () => {
    if (!said) return;
    setBusy(true);
    try {
      const next = await space.act<Undone>("/v1/do/mandate.undo", undoAsk(one.mandate, from, said.upto), [MANDATES, mandateOf(one.mandate), acceptedBy(one.mandate), TODAY]);
      if (resultOf(next).is === "done") setDone(next);
      else {
        setShown({ from, said: next });
        setAgain(true);
      }
    } catch (error) {
      setWhy(whyOf(error));
    }
    setBusy(false);
  };
  if (done) {
    return (
      <section className="join" role="status" aria-label="Taken back">
        <h3 aria-level={2}>
          <Sign name="check" /> {`${changesInWords(done.back.length)} ${done.back.length === 1 ? "is" : "are"} back to the value from before`}
        </h3>
        <p className="soft">
          By you, today.{" "}
          {done.kept.length > 0 && (
            <>
              These stayed, because someone changed or refused them since: <Several pages={done.kept} />.{" "}
            </>
          )}
          {done.later?.length ? (
            <>
              It accepted these after you looked, and they stay: <Several pages={done.later} />.
            </>
          ) : null}
        </p>
      </section>
    );
  }
  const all = said ? said.back.length + said.kept.length : 0;
  return (
    <section className="join" aria-label="Take back">
      <h3 aria-level={2}>
        <span>
          Take back since{" "}
          <Menu
            trigger={
              <button ref={button} type="button" className="men">
                {from.name}
              </button>
            }
            groups={[
              { items: days.map(({ id, name }) => ({ id, name: `Since ${name}`, isChosen: id === from.id })) },
              { items: [{ id: "", name: "Another day", sign: "calendar", isLeading: true }] },
            ]}
            onChoose={(id) => {
              const day = days.find((day) => day.id === id);
              if (day) setFrom(day);
              else setTyping(true);
            }}
          />
          ?
        </span>
      </h3>
      <OneLine
        name="Since which day?"
        hint={`Such as ${exampleDay(Date.now())}`}
        at={() => button.current}
        isOpen={isTyping}
        onClose={() => setTyping(false)}
        onSend={(words) => {
          const day = dayTyped(words, Date.now());
          if (!day) return Promise.reject(new Error(`Write a day that is not to come, such as ${exampleDay(Date.now())}.`));
          setFrom(day);
          setTyping(false);
          return Promise.resolve();
        }}
      />
      {isAgain && <p role="alert">Something changed since you looked, so nothing is taken back. This is how it stands now:</p>}
      {why && <p role="alert">{why}</p>}
      {!said && !why && <p className="soft">Counting…</p>}
      {said && !all && <p>It accepted nothing since then that still stands.</p>}
      {said && all > 0 && (
        <>
          <p>
            {changesInWords(all)}. <b>{`${said.back.length.toLocaleString("en-GB")} ${said.back.length === 1 ? "goes" : "go"} back`}</b> to the value from before.
            {said.kept.length > 0 && (
              <>
                {` ${said.kept.length === 1 ? "One stays, because someone changed or refused it" : `${said.kept.length} stay, because someone changed or refused them`} since: `}
                <Several pages={said.kept} />.
              </>
            )}
          </p>
          <p>
            {said.rests.length ? (
              <>
                {said.rests.length === 1 ? "One page uses them. You will be asked to look at it again: " : `${said.rests.length} pages use them. You will be asked to look at them again: `}
                <Several pages={said.rests} />.
              </>
            ) : (
              "No page uses them."
            )}
          </p>
          <p className="soft">Nothing is deleted. Each gets a new version, with your name.</p>
        </>
      )}
      <div className="acts">
        {said && said.back.length > 0 && (
          <Button kind="main" disabled={isBusy} onClick={() => void take()}>
            {`Take ${said.back.length.toLocaleString("en-GB")} back`}
          </Button>
        )}
        <Button onClick={onClose}>Leave it</Button>
      </div>
    </section>
  );
}

/** A fact without a title has the last part of its key. */
const nameIn = ({ key, title }: MandateChange): string => (title === lastPart(key) ? placeName(title) : title);

function LeftToYou({ mandate }: { mandate: string }) {
  const { value, why } = useAnswer<LeftOver>(leftBy(mandate));
  return (
    <Part name="Left to you now">
      {!value ? (
        <Waiting why={why} />
      ) : value.total ? (
        <ul aria-label="Left to you now">
          {value.left.map((one) => (
            <li key={one.key}>
              <Tile look={lookOf(one.key, one.looks?.[one.key] ?? {})} />
              <b>
                <Way to={pageAddress(one.key)}>
                  <bdi>{nameIn(one)}</bdi>
                </Way>
              </b>
              <span className="x">
                {whatMoved(one).map((line) => (
                  <span key={line} className="under">
                    <bdi>{line}</bdi>
                  </span>
                ))}
                <span className="soft under">{large(one.stopped.why)}</span>
              </span>
              <span className="soft r" title={wholeTime(Date.parse(one.at))}>
                {daysAgo(Date.parse(one.at), Date.now())}
              </span>
            </li>
          ))}
        </ul>
      ) : (
        <p>Nothing waits because of it.</p>
      )}
      {value && value.total > value.left.length && <p className="soft">{`${value.left.length} of ${value.total.toLocaleString("en-GB")} are shown.`}</p>}
    </Part>
  );
}

function AcceptedSoFar({ mandate }: { mandate: string }) {
  const { value, why } = useAnswer<Accepted>(acceptedBy(mandate));
  const [isWhole, setWhole] = useState(false);
  const shown = value?.accepted.slice(0, isWhole ? undefined : FIRST) ?? [];
  const left = (value?.accepted.length ?? 0) - shown.length;
  return (
    <Part name="What it accepted">
      {!value && <Waiting why={why} />}
      {value && !value.total && <p>Nothing that it accepted stands now.</p>}
      {shown.map((one) => (
        <OneAccepted key={`${one.key}@${one.version}`} one={one} />
      ))}
      {left > 0 && (
        <button type="button" className="more" onClick={() => setWhole(true)}>
          {`Show ${left} more`}
        </button>
      )}
      {value && !left && value.total > value.accepted.length && <p className="soft">{`${value.accepted.length} of ${value.total.toLocaleString("en-GB")} are shown.`}</p>}
    </Part>
  );
}

function OneAccepted({ one }: { one: MandateChange }) {
  const [isOpen, setOpen] = useState(false);
  const at = Date.parse(one.at);
  return (
    <details className="opens" onToggle={({ currentTarget }) => setOpen(currentTarget.open)}>
      <summary>
        <b>
          <bdi>{nameIn(one)}</bdi>
        </b>
        {whatMoved(one).map((line) => (
          <bdi key={line}>{`, ${line}`}</bdi>
        ))}{" "}
        <span className="soft" title={wholeTime(at)}>{timeFrom(at, Date.now())}</span>
      </summary>
      {isOpen && <Trail one={one} />}
    </details>
  );
}

/** Its whole way: the source, who wrote it, the checks, the mandate, and the person who gave that. */
function Trail({ one }: { one: PageAt }) {
  const { value, why } = useAnswer<AcceptedWay>(`/v1/way?${new URLSearchParams({ key: one.key, version: String(one.version) })}`);
  const { value: called } = useAnswer<Called>(calledOf((value?.around ?? []).map(({ key }) => key)));
  if (!value) return <Waiting why={why} />;
  return (
    <div className="trail">
      {value.sources.length ? (
        value.sources.map(({ source, quote }, at) => (
          <div key={at}>
            <b>
              <bdi title={source}>{source.includes(" ") ? source : placeName(source)}</bdi>
            </b>
            {quote ? (
              <>
                {" "}
                wrote: “<bdi>{quote}</bdi>”
              </>
            ) : (
              " is named as its source"
            )}
          </div>
        ))
      ) : (
        <div>It names no source</div>
      )}
      <div>
        <b>{nameOf(value.by.agent ?? value.by.person ?? "Someone")}</b> wrote it, {dayFrom(Date.parse(value.at), Date.now())}
      </div>
      {value.checks.map(({ check, why: said }, at) => (
        <div key={at}>
          <b>{checkName(check)}:</b> <bdi>{whyInWords(said)}</bdi>
        </div>
      ))}
      <div>
        <b>This mandate</b> accepted it, at its version {value.mandate.version}
      </div>
      {value.around?.map((outer) => (
        <div key={outer.key}>
          <b>
            <bdi>{mandateName(outer.key, called?.names[outer.key])}</bdi>
          </b> around it said yes too, at its version {outer.version}
        </div>
      ))}
      <div>{givenBy(value, Date.now())}</div>
      <div className="soft">
        No person approved it. <Way to={exactly(one)}>Look at this version</Way>
      </div>
    </div>
  );
}
