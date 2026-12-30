import { useEffect, useReducer, useRef, useState, type MouseEvent, type ReactNode } from "react";

import type { AgentAsks, Alike, BriefShown, DecidedPage, Mentioned, Page as PageShown, PageAt, Reviewed, TaskLine, TaskStory, WaitingOne } from "../../client/shapes.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Menu, type MenuItem } from "../../design/menu.tsx";
import { Sign, type SignName } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, Waiting } from "../frame/index.tsx";
import { pageAddress, taskAddress, whoDid } from "../journal/index.tsx";
import { holding } from "../holding.ts";
import { says as keysOf } from "../key-names.ts";
import { useCommands } from "../keys.ts";
import { LOOKS } from "../looks.ts";
import { ALIKE, minutesAhead, oneWaiting, pageOf, reviewOf, taskOf, TODAY, touchedBy } from "../questions.ts";
import { whatIsShown } from "../deciding.tsx";
import { useNewPage } from "../new-page.tsx";
import { threadsOf, useTalk } from "../page/index.tsx";
import { useNames, Written } from "../tasks/index.tsx";
import { UnsearchedIn } from "../unsearched.tsx";
import { useAnswer, useGoing, useSpace, useMedia, useTelling, useWords } from "../using.tsx";
import { calledAs, daysAgo, missesIn, parents, whyOf, wholeTime } from "../words.ts";
import { besideWork, allIsNew, countOf, DID, fromElse, isElsewhere, laterDays, nextOf, oldAlready, reasonOnce, valueRead, yesesOf, type Choice, type OneThing, trashAsked } from "./going.ts";
import { useRowOf } from "./thing.ts";
import { Decided, type Decision, type Done, type Undo } from "./decided.ts";
import { Whole, type Moved } from "./whole.tsx";

const END = "";
const SIGNS: Record<Choice, SignName> = { yes: "check", no: "close", back: "back", restored: "back", said: "check", closed: "check", later: "clock" };
const SAID: Partial<Record<Choice, string>> = { yes: "Yes to", no: "No to", back: "Sent back:", later: "Later:" };
const toldOf = ({ choice, isOnItsWay }: Done): string => (isOnItsWay ? "On its way" : DID[choice]);

/** Goes through all that waits, one after the other. What was there at the beginning stays in the list, with what was said
 * to it, and what comes in the meantime joins it. */
export function Review({ things, total, start, canWait }: { things: readonly OneThing[]; total: number; start: string; canWait: boolean }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [at, setAt] = useState(start);
  const [, draw] = useReducer((turn: number) => turn + 1, 0);
  const [known, setKnown] = useState(things);
  /** While several of one kind get their answers one by one, the rest of them is no news. */
  const [sending, setSending] = useState<readonly string[]>([]);
  /** What was taken back waits again, also before Today knows it. */
  const [taken, setTaken] = useState<readonly string[]>([]);
  const news = !sending.length ? things.filter(({ id }) => !known.some((one) => one.id === id)) : [];
  if (news.length) setKnown([...known, ...news]);
  const sends = (id: string, isOn: boolean) => setSending((now) => (isOn ? [...now, id] : now.filter((one) => one !== id)));
  const about = {
    changed: draw,
    left: (id: string, choice: Choice) => {
      setTaken((now) => now.filter((one) => one !== id));
      goOn(id, new Map(chosen).set(id, choice));
    },
    done: (id: string, what: Done, name: string) => {
      const undo = what.undo && { undo: () => void takeBack(id), isOwnUndo: true };
      // Whoever pressed heard already what they said. That it is approved stands in the list, as soon as it is so.
      if (told.current.delete(id)) return;
      say({ says: `${name}: ${DID[what.choice].toLowerCase()}.`, ...undo });
    },
    back: (id: string) => setAt(id),
    // Whoever reads the next one goes on with it, and finds this one in the list.
    refused: (id: string, name: string, why: unknown) => {
      setAt((now) => (now === END ? id : now));
      tell(`${name} still waits. ${whyOf(why)}`);
    },
    takeBack: async (id: string, undo: readonly Undo[]) => {
      for (const one of undo) {
        if ("thread" in one) await space.act("/v1/do/thread.open_again", { thread: one.thread }, [TODAY, threadsOf(one.page), threadsOf(one.page, true)]);
        else if ("gone" in one) await space.act("/v1/do/page.restore", { key: one.gone, saw: one.saw }, [...touchedBy(one.gone), TODAY]);
        else await space.act("decision" in one ? "/v1/do/page.take_back" : LATER, one, [TODAY, ALIKE, oneWaiting(one.key)]);
      }
      // A page that comes out of the trash again asks nothing any more.
      if (undo.some((one) => "gone" in one)) {
        say({ says: "The page is back." });
        if (at === id) goOn(id, chosen);
        return;
      }
      setTaken((now) => [...now, id]);
      setAt(id);
    },
  };
  // What was decided goes on while this draws again and again, and it asks the last drawing.
  const told = useRef(new Set<string>());
  const last = useRef(about);
  useEffect(() => {
    last.current = about;
  });
  const [decided] = useState(
    () =>
      new Decided(holding, {
        changed: () => last.current.changed(),
        left: (...given) => last.current.left(...given),
        done: (...given) => last.current.done(...given),
        back: (...given) => last.current.back(...given),
        refused: (...given) => last.current.refused(...given),
        takeBack: (...given) => last.current.takeBack(...given),
      }),
  );
  // Whoever goes to another page meant what they decided.
  useEffect(() => () => holding.settle(), []);
  const done = decided.all;
  const all = known.filter(({ id }) => id === at || done.has(id) || taken.includes(id) || things.some((one) => one.id === id));
  const ids = all.map(({ id }) => id);
  const chosen = new Map([...done].map(([id, { choice }]) => [id, choice]));
  const thing = all.find(({ id }) => id === at);
  const place = ids.indexOf(at);
  /** Whether somebody else has decided it in the meantime. */
  const isGone = thing !== undefined && !sending.includes(at) && !done.has(at) && !taken.includes(at) && !things.some(({ id }) => id === at);
  const goOn = (from: string, now: ReadonlyMap<string, Choice>) => setAt(nextOf(ids, from, now) ?? END);
  const takeBack = (id: string) => decided.takeBack(id).catch((error: unknown) => tell(whyOf(error)));
  useCommands(decided.canTakeBack ? { undo: () => void decided.takeBackLast().catch((error: unknown) => tell(whyOf(error))) } : {});
  const move = (by: number) => setAt(ids[(place + by + ids.length) % ids.length] ?? END);
  const decide = (id: string, name: string, what: Decision) => {
    decided.decide(id, name, what);
    told.current.add(id);
    say({ says: `${SAID[what.choice] ?? "Done with"} ${name}`, undo: () => void decided.takeBackLast().catch((error: unknown) => tell(whyOf(error))), isOwnUndo: true });
  };
  const list = useRef<HTMLUListElement>(null);
  /** The arrows go through what waits from wherever one is, and at an end they stay. */
  const step = (by: 1 | -1) => () => {
    if (document.activeElement?.closest("#side, #beside")) return false;
    const next = ids[place + by];
    if (next === undefined) return false;
    setAt(next);
    return undefined;
  };
  useCommands({ down: step(1), up: step(-1) });
  // Whoever goes through the list stays in it.
  useEffect(() => {
    if (list.current?.contains(document.activeElement)) list.current.querySelector<HTMLElement>("[aria-current]")?.focus();
  }, [at]);
  const now = done.get(at);
  return (
    <Page look={LOOKS.today} title="What waits for you" short="What waits" way={[{ name: "Today", to: "/today" }]} isBare>
      <div className="review">
        <nav aria-label="What waits">
          <ul ref={list} data-list="">
            {all.map((one) => (
              <SideRow key={one.id} thing={one} done={done.get(one.id)} isHere={one.id === at} onOpen={() => {
                // Whoever opens one goes to it, and whoever moves stays in the list.
                (document.activeElement as HTMLElement | null)?.blur();
                setAt(one.id);
              }} />
            ))}
          </ul>
        </nav>
        {thing ? (
          <section className="review-main" data-open="" key={at} aria-label={`${place + 1} of ${ids.length}`}>
            <div className="review-bar">
              <span className="soft">{`${place + 1} of ${ids.length}`}</span>
              <SignButton sign="back" name="The one before" onClick={() => move(-1)} />
              <SignButton sign="forward" name="The next one" onClick={() => move(1)} />
            </div>
            <One
              thing={thing}
              canWait={canWait}
              done={now}
              isGone={isGone}
              onDecide={(what, name) => decide(at, name, what)}
              onDone={(what, name) => {
                sends(at, false);
                about.left(at, what.choice);
                decided.settled(at, name, what);
              }}
              onSending={(isOn) => sends(at, isOn)}
              onBack={() => void takeBack(at)}
              onNext={() => goOn(at, chosen)}
              next={nextOf(ids, at, chosen)}
            />
          </section>
        ) : (
          <End done={[...done.values()]} left={countOf(things.filter(({ id }) => !done.has(id)))} more={total - countOf(things)} />
        )}
      </div>
    </Page>
  );
}

function SideRow({ thing, done, isHere, onOpen }: { thing: OneThing; done: Done | undefined; isHere: boolean; onOpen: () => void }) {
  const { name, look, says } = useRowOf(thing);
  return (
    <li>
      <button type="button" aria-current={isHere || undefined} className={done && "past"} onClick={onOpen}>
        {done ? <Sign name={SIGNS[done.choice]} /> : <Tile look={look} />}
        <span>
          <b>
            <bdi>{name}</bdi>
          </b>
          <small>{done ? toldOf(done) : says}</small>
        </span>
      </button>
    </li>
  );
}

type Own = { thing: OneThing; canWait: boolean; done: Done | undefined; isGone: boolean; next: string | undefined; onDone: (what: Done, name: string) => void; onDecide: (what: Decision, name: string) => void; onSending: (isOn: boolean) => void; onBack: () => void; onNext: () => void };

/** One of them: what it is, who made it and when, what changes, why, what it touches, and the answers. */
function One(own: Own) {
  const { me } = useSpace();
  const { link, go } = useGoing();
  const { thing, done, isGone, next, onNext, onBack } = own;
  const row = useRowOf(thing);
  const at = Date.parse(thing.at);
  const whole = row.to === undefined ? undefined : link(row.to);
  const title = useRef<HTMLHeadingElement>(null);
  // The keyboard goes with whoever goes on, and a screen reader says the name of the next one.
  useEffect(() => {
    if (!document.activeElement?.closest("[data-list]")) title.current?.focus({ preventScroll: true });
  }, []);
  const head = (
    <>
      <div className="review-title">
        <Tile look={row.look} />
        <h1 ref={title} tabIndex={-1}>
          <bdi>{row.name}</bdi>
        </h1>
      </div>
      {thing.is !== "brief" && (
        <p className="soft">
          {row.did && !isOnItsPage(thing) ? <bdi>{`${row.did.replace(/\.$/, "")}, `}</bdi> : row.who && `${whoDid(row.who, me.name)}, `}
          <time dateTime={thing.at} title={wholeTime(at)}>
            {daysAgo(at, Date.now())}
          </time>
          {thing.tag && (
            <>
              {" "}
              <Label tone="orange">{thing.tag}</Label>
            </>
          )}
        </p>
      )}
    </>
  );
  /** Whoever decides on its page comes back to the next one. */
  const leave = (event: MouseEvent) => {
    if (isOnItsPage(thing) && next !== undefined && !(event.metaKey || event.ctrlKey || event.shiftKey)) go(`/today?go=${encodeURIComponent(next)}`, "instead");
    whole?.onOpen(event);
  };
  const open = whole && (
    <a className={isOnItsPage(thing) ? "button main" : "button line"} href={whole.href} onClick={leave}>
      {isOnItsPage(thing) ? "Open" : thing.is === "talk" ? "Open its page" : "Open all of it"}
    </a>
  );
  if (done || isGone) {
    return (
      <>
        <div className="review-text">
          {head}
          <p className="review-said" role="status">
            <Sign name={done ? SIGNS[done.choice] : "check"} />
            <b>{done ? toldOf(done) : "This waits no more"}</b>
            {done?.words && <bdi>“{done.words}”</bdi>}
            {(done?.undo || done?.isOnItsWay) && (
              <button type="button" className="as-link" onClick={onBack}>
                Take back
              </button>
            )}
          </p>
        </div>
        <Answers>
          <Button kind="main" onClick={onNext}>
            {next === undefined ? "Finish" : "Next one"}
          </Button>
          {open}
        </Answers>
      </>
    );
  }
  if (thing.is === "alike") return <Together {...own} group={thing.one} head={head} name={row.name} open={open} who={whoDid(row.who, me.name)} />;
  if (thing.is === "ask" && thing.one.thrown_away) return <ThrownAway {...own} one={thing.one} head={head} name={row.name} open={open} />;
  if (thing.is === "ask" && !thing.one.nobody_took && thing.one.own_page && (thing.one.asks ?? 0) > 0) return <AskedOnPage {...own} head={head} name={row.name} open={open} page={thing.one.own_page} />;
  if (thing.is === "ask" && !thing.one.nobody_took) return <Asked {...own} head={head} name={row.name} open={open} />;
  if (thing.is === "talk") return <Talked {...own} one={thing.one} head={head} name={row.name} open={open} />;
  if (thing.is === "brief") return <Suggested one={thing.one} head={head} says={row.says} />;
  if (thing.is === "mine" || thing.is === "ask" || isElsewhere(thing.one)) {
    return (
      <>
        <div className="review-text">
          {head}
          <p className="review-ask">{row.says}</p>
          {thing.is === "mine" && thing.one.why && <p>{thing.one.why}</p>}
        </div>
        <Later {...own} name={row.name}>
          {open}
        </Later>
      </>
    );
  }
  return <Wanted {...own} head={head} name={row.name} open={open} says={row.says} who={whoDid(row.who, me.name)} />;
}
const isOnItsPage = (thing: OneThing): boolean => thing.is === "mine" || (thing.is === "yes" && isElsewhere(thing.one));

/** The answers stand below the text, and letters do the same. Whoever writes only writes. A click on the one before may have
 * been a double one, and its second half belongs to no button that came in its place. */
function Answers({ does = {}, children }: { does?: Parameters<typeof useCommands>[0]; children: ReactNode }) {
  useCommands(does);
  const stop = (event: MouseEvent) => {
    if (!holding.isTooSoon(event.nativeEvent)) return;
    event.preventDefault();
    event.stopPropagation();
  };
  return (
    <div className="review-answers" onClickCapture={stop}>
      {children}
    </div>
  );
}

const LATER = "/v1/do/today.later";
/** One after the other, so that none of them comes in the way of another. When the page closes nobody waits for an answer, so
 * all of them go at once. */
async function each<One, Got>(all: readonly One[], isLeaving: boolean, send: (one: One) => Promise<Got>): Promise<Got[]> {
  if (isLeaving) return Promise.all(all.map(send));
  const got = [];
  for (const one of all) got.push(await send(one));
  return got;
}
/** Puts it aside until a day, for this person alone. Before a server can keep that, the button is not there. */
function PutAside({ thing, canWait, name, onDecide }: Pick<Own, "thing" | "canWait" | "onDecide"> & { name: string }) {
  const space = useSpace();
  const [isOpen, setOpen] = useState(false);
  useCommands(canWait && thing.is !== "mine" ? { later: () => setOpen(true) } : {});
  if (!canWait || thing.is === "mine") return null;
  const all: readonly PageAt[] = thing.is === "ask" ? [thing.one] : yesesOf(thing);
  const put = (until: string) =>
    onDecide(
      {
        choice: "later",
        send: (isLeaving) =>
          each(all, isLeaving, async ({ key, version }) => (await space.act<{ undo: { key: string; version: number } }>(LATER, { key, version, until, offset: minutesAhead(new Date()) }, [TODAY, ALIKE], isLeaving)).undo),
      },
      name,
    );
  const items = laterDays(new Date()).map(({ name, until }): MenuItem => ({ id: until, name, sign: "clock" }));
  return (
    <Menu
      isOpen={isOpen}
      onOpen={setOpen}
      groups={[{ name: "Bring it back", items }]}
      onChoose={put}
      trigger={
        <button type="button" className="button line later" {...keysOf("later")}>
          <Sign name="clock" />
          Later
        </button>
      }
    />
  );
}

/** For what is decided on its own page. */
const Later = ({ children, ...own }: Own & { name: string; children: ReactNode }) => (
  <Answers>
    {children}
    <PutAside {...own} />
  </Answers>
);

type WithHead = Own & { head: ReactNode; name: string; open: ReactNode };

/** A question of an agent, which is answered right here. */
function Asked(own: WithHead) {
  const { thing, head, name, open, onDone } = own;
  const space = useSpace();
  const { tell } = useTelling();
  const [words, type] = useWords(thing.id, "answer");
  const [isSending, setSending] = useState(false);
  // Whoever answers begins to write. On a phone the keys would hide the question.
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
      <Answers>
        <Note label="Your answer" hint="Answer in your own words" words={words} type={type} onSend={() => void send()} isFirst={hasKeys} />
        <Button kind="main" disabled={isSending} onClick={() => void send()}>
          Answer
        </Button>
        <PutAside {...own} name={name} />
      </Answers>
    </>
  );
}

/** Work that lacks a page, which is in the trash. Its own page, its plan, the plan that it comes from or the page that it
 * follows can be that one. */
function ThrownAway({ one, head, name, open, onDone, ...own }: WithHead & { one: AgentAsks }) {
  const space = useSpace();
  const { tell } = useTelling();
  const [isSending, setSending] = useState(false);
  const { value: story } = useAnswer<TaskStory>(taskOf(one.key));
  const { plan, planned, follows } = story?.task ?? {};
  const ask = (key: string | null | undefined) => (key ? pageOf(key) : null);
  const all = [useAnswer<PageShown>(ask(one.own_page)), useAnswer<PageShown>(ask(plan?.page)), useAnswer<PageShown>(ask(planned?.plan.key)), useAnswer<PageShown>(ask(follows?.page))];
  const gone = all.map(({ value }) => value).find((page) => page?.trashed);
  const back = async ({ key, newest }: PageShown) => {
    setSending(true);
    try {
      const { asks } = await space.act<PageShown>("/api/page/back", { key, saw: newest }, [...touchedBy(key), pageOf(key), taskOf(one.key)]);
      // Some pages come back only with a yes, and then that waits here.
      if (asks) tell("It comes back as soon as somebody says yes.");
      onDone({ choice: "restored" }, name);
    } catch (error) {
      tell(whyOf(error));
      setSending(false);
    }
  };
  return (
    <>
      <div className="review-text">
        {head}
        <p className="review-ask">{missesIn(one as Pick<TaskLine, "state" | "thrown_away">)}</p>
      </div>
      <Later {...own} onDone={onDone} name={name}>
        {gone?.writes && !gone.asks && (
          <Button kind="main" disabled={isSending} onClick={() => void back(gone)}>
            Bring it back
          </Button>
        )}
        {open}
      </Later>
    </>
  );
}

/** The questions about a page of work, with the same answers to press as on the page itself. */
function AskedOnPage({ page, head, name, open, onDone, ...own }: WithHead & { page: string }) {
  const { part, why } = useTalk(true);
  return (
    <>
      <div className="review-text">
        {head}
        {part ? (
          <part.WorkAsks page={page} onSent={(words) => onDone({ choice: "said", words }, name)}>
            <Waiting why={undefined} />
          </part.WorkAsks>
        ) : (
          why !== undefined && <p role="alert">This part of the app did not come. Load the page again.</p>
        )}
      </div>
      <Later {...own} onDone={onDone} name={name}>
        {open}
      </Later>
    </>
  );
}

/** Words that name this person, with all that was said there and the line to reply. */
function Talked({ one, head, name, open, onDone, onSending }: WithHead & { one: Mentioned }) {
  const { part, why } = useTalk(true);
  const { key } = one.page;
  const words = (
    <p className="review-ask">
      <bdi>{one.text}</bdi>
    </p>
  );
  return (
    <>
      <div className="review-text">
        {head}
        {part ? (
          <part.Talk page={key} thread={one.thread} onSending={onSending} onDone={(what) => onDone(what.is === "said" ? { choice: "said", words: what.words } : { choice: "closed", undo: [{ page: key, thread: one.thread }] }, name)}>
            {words}
          </part.Talk>
        ) : (
          <>
            {words}
            {why !== undefined && <p role="alert">This part of the app did not come. Load the page again.</p>}
          </>
        )}
      </div>
      <Answers>{open}</Answers>
    </>
  );
}

/** The pages that an agent would make. The window in which this person says which is the same as everywhere. */
function Suggested({ one, head, says }: { one: BriefShown; head: ReactNode; says: string }) {
  const open = useNewPage();
  return (
    <>
      <div className="review-text">
        {head}
        <p className="review-ask">{says}</p>
      </div>
      <Answers>
        <button type="button" className="button main" aria-haspopup="dialog" onClick={() => open?.(one.place, { brief: one })}>
          Look at them
        </button>
      </Answers>
    </>
  );
}

/** Small changes of one kind, all in sight and each with a tick of its own. Each gets a yes for the version and the change
 * that stand here, so one that changed meanwhile is refused and the others go on. */
function Together(own: WithHead & { group: Alike; who: string }) {
  const { thing, group, head, name, who, onDecide, onSending } = own;
  const space = useSpace();
  const { link } = useGoing();
  const { tell } = useTelling();
  const [off, setOff] = useState<readonly string[]>([]);
  const [isBack, setBack] = useState(false);
  const [words, type] = useWords(thing.id, "note");
  const chosen = group.of.filter(({ key }) => !off.includes(key));
  const canSay = chosen.length > 0;
  /** Those of which all that a yes covers stands here. */
  const [read, setRead] = useState<ReadonlySet<string>>(new Set());
  /** What moved below some of them, as it stands here. */
  const [below, setBelow] = useState<Readonly<Record<string, Moved | undefined>>>({});
  /** For each version its files of which nothing can be shown. */
  const [hidden, setHidden] = useState<Hidden>(new Map());
  const mayYes = canSay && chosen.every(({ key, version }) => read.has(`${key}@${version}`));
  const decide = (act: "approve" | "refuse") => {
    if (!canSay || (act === "approve" && !mayYes)) return;
    if (act === "refuse" && !words.trim()) return tell(`Say what ${who} should do differently.`);
    const send = async (isLeaving: boolean) => {
      onSending(true);
      const undo: Undo[] = [];
      const failed: { title: string; why: unknown }[] = [];
      await each(chosen, isLeaving, async ({ key, version, shown, title }) => {
        try {
          const { decision } = await space.act<DecidedPage>("/v1/do/page.decide", { key, saw: version, act, ...(act === "refuse" ? { text: words } : below[key] && { moved: below[key] }), ...(shown && { shown }) }, [TODAY, ALIKE], isLeaving);
          if (decision) undo.push({ key, decision: decision.version });
        } catch (why) {
          failed.push({ title, why });
        }
      });
      onSending(false);
      const [first] = failed;
      const told = first && `This did not work for ${new Intl.ListFormat("en-GB").format(failed.map(({ title }) => title))}. ${whyOf(first.why)}`;
      if (failed.length === chosen.length) throw new Error(told);
      if (told) tell(told);
      type("");
      return undo;
    };
    onDecide({ choice: act === "approve" ? "yes" : "back", ...(act === "refuse" && { words }), send }, name);
  };
  const reasons = [...new Set(group.of.flatMap(({ reason, why }) => reason || why || []))];
  const from = [...new Map(group.of.flatMap(({ from = [] }) => from).map((one) => [one.key, one])).values()];
  return (
    <>
      <div className="review-text">
        {head}
        <ul className="alike" aria-label={name}>
          {group.of.map((one) => {
            const { key, version, title, changes = [] } = one;
            const { href, onOpen } = link(pageAddress(key));
            const isOn = !off.includes(key);
            return (
              <li key={key} className={isOn ? undefined : "off"}>
                <input type="checkbox" aria-label={title} checked={isOn} onChange={() => setOff(isOn ? [...off, key] : off.filter((one) => one !== key))} />
                <a href={href} onClick={onOpen}>
                  <bdi>{title}</bdi>
                </a>
                <span>
                  {changes.map(({ property, called, before, after, ...is }, at) => (
                    <span key={at}>
                      {property && group.properties.length > 1 && <small>{calledAs(property, called)} </small>}
                      <span className="soft">
                        <bdi>{valueRead(before, is) ?? "Nothing"}</bdi> →{" "}
                      </span>
                      <b>
                        <bdi>{valueRead(after, is) ?? "Nothing"}</bdi>
                      </b>
                    </span>
                  ))}
                </span>
                <div className="alike-more">
                  <Whole key={version} one={one} onRead={(may, moved) => {
                      setRead((before) => withOne(before, `${key}@${version}`, may));
                      setBelow((before) => ({ ...before, [key]: moved }));
                    }} onHidden={(path) => setHidden((now) => withHidden(now, `${key}@${version}`, path))} />
                </div>
              </li>
            );
          })}
        </ul>
        <dl className="why">
          {reasons.length > 0 && (
            <>
              <dt>Why</dt>
              <dd>
                {reasons.map((reason) => (
                  <p key={reason}>
                    <Written words={reason} />
                  </p>
                ))}
              </dd>
            </>
          )}
          <From all={from} />
          <dt>Touches</dt>
          <dd>No other page rests on these.</dd>
        </dl>
        {chosen.map((one) => <UnsearchedIn key={one.key} one={one} hidden={hidden.get(`${one.key}@${one.version}`)} />)}
      </div>
      {isBack ? (
        <Answers>
          <Note label="What should be different" hint={`What should ${who} do differently?`} words={words} type={type} onSend={() => decide("refuse")} onStop={() => setBack(false)} isFirst />
          <Button kind="main" disabled={!canSay} onClick={() => decide("refuse")}>
            {chosen.length === group.of.length ? `Send back all ${chosen.length}` : `Send back ${chosen.length}`}
          </Button>
          <Button onClick={() => setBack(false)}>Cancel</Button>
        </Answers>
      ) : (
        <Answers does={{ yes: mayYes ? () => decide("approve") : undefined, different: () => setBack(true) }}>
          <Button kind="main" disabled={!mayYes} {...keysOf("yes")} onClick={() => decide("approve")}>
            {chosen.length === group.of.length ? `Yes, all ${chosen.length}` : chosen.length === 1 ? "Yes, this one" : `Yes, these ${chosen.length}`}
          </Button>
          <Button {...keysOf("different")} onClick={() => setBack(true)}>
            No, and say why
          </Button>
          <PutAside {...own} name={name} />
        </Answers>
      )}
    </>
  );
}

type Hidden = ReadonlyMap<string, readonly string[]>;
const withHidden = (all: Hidden, of: string, path: string): Hidden => (all.get(of)?.includes(path) ? all : new Map([...all, [of, [...(all.get(of) ?? []), path]]]));
const withOne = (all: ReadonlySet<string>, one: string, isIn: boolean): ReadonlySet<string> => (all.has(one) === isIn ? all : new Set(isIn ? [...all, one] : [...all].filter((it) => it !== one)));

/** What it says that it rests on. */
function From({ all }: { all: readonly { key: string }[] }) {
  const { link } = useGoing();
  const called = useNames(all.map(({ key }) => key));
  if (!all.length) return null;
  return (
    <>
      <dt>From</dt>
      <dd>
        {all.map(({ key }, at) => {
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
      </dd>
    </>
  );
}

/** A page that waits for a yes. Nobody can say yes before all that it changes stands there. */
function Wanted(own: WithHead & { says: string; who: string }) {
  const { thing, head, name, open, says, who, onDecide } = own;
  const space = useSpace();
  const { tell } = useTelling();
  const question = oneWaiting(thing.id);
  // One box that is not true can be why somebody says no.
  const { part: talk } = useTalk(thing.is === "yes" && thing.one.kind === "result");
  const { value: newest, why, isFresh } = useAnswer<WaitingOne>(question);
  const [seen, setSeen] = useState(newest);
  const { value: review } = useAnswer<Reviewed>(seen ? reviewOf(seen.key, seen.version, seen.before) : null);
  /** The version of which all that a yes covers stands here. */
  const [mayBe, setMayBe] = useState<{ version: number; moved?: Moved }>();
  /** For each version its files of which nothing can be shown. */
  const [hidden, setHidden] = useState<Hidden>(new Map());
  const { shown: value, isOlder } = whatIsShown(seen, newest);
  if (value !== seen) setSeen(value);
  const [isBack, setBack] = useState(false);
  const [words, type] = useWords(thing.id, "note");
  const decide = (act: "approve" | "refuse") => {
    if (!value || isOlder) return;
    // Whether a page may go is no question of what is wrong with it.
    if (act === "refuse" && !value.asks && !words.trim()) return tell(`Say what ${who === "You" ? "is wrong" : `${who} should do differently`}.`);
    const send = async (isLeaving: boolean): Promise<Done["undo"]> => {
      try {
        // It names the version that stands here. If a newer one came, the server says so, and that one is shown.
        const { decision, stands } = await space.act<DecidedPage>("/v1/do/page.decide", { key: value.key, saw: value.version, act, ...(act === "refuse" ? { text: value.asks ? "" : words } : mayBe?.moved && { moved: mayBe.moved }), ...(value.shown && { shown: value.shown }) }, [TODAY, ALIKE, question], isLeaving);
        type("");
        if (value.asks) return act === "approve" && value.asks === "trash" && stands ? [{ gone: stands.key, saw: stands.version }] : undefined;
        return decision && [{ key: value.key, decision: decision.version }];
      } catch (error) {
        space.answers.again(question);
        throw error;
      }
    };
    onDecide({ choice: act === "approve" ? "yes" : value.asks ? "no" : "back", ...(act === "refuse" && !value.asks && { words }), send }, name);
  };
  if (!value) {
    return (
      <>
        <div className="review-text">
          {head}
          <p className="review-ask">{says}</p>
          <Waiting why={why} />
        </div>
        <Answers>{open}</Answers>
      </>
    );
  }
  const canSay = isFresh && !isOlder;
  const mayYes = canSay && mayBe?.version === value.version;
  const no = () => (value.asks ? decide("refuse") : setBack(true));
  return (
    <>
      <div className="review-text">
        {head}
        {isOlder && (
          <p className="review-newer" role="alert">
            A newer version came while you read. This is the one before it.
            <Button onClick={() => setSeen(newest)}>Show the newer one</Button>
          </p>
        )}
        <Whole key={value.version} one={value} onRead={(may, moved) => setMayBe(may ? { version: value.version, ...(moved && { moved }) } : undefined)} onHidden={(path) => setHidden((now) => withHidden(now, String(value.version), path))}>
          {/* What changed can be long, and that all of it is new is one line. */}
          {value.before === undefined && <Changes one={value} />}
          {value.kind === "result" && talk && <talk.UntrueOf draft={value.key} />}
          {value.before !== undefined && <Changes one={value} />}
        </Whole>
        <Why one={value} />
        <UnsearchedIn one={value} hidden={hidden.get(String(value.version))} />
        {needsItsPage(value, review) && <p>{open}</p>}
      </div>
      {isBack ? (
        <Answers>
          <Note label="What should be different" hint={`What should ${who === "You" ? "be different" : `${who} do differently`}?`} words={words} type={type} onSend={() => decide("refuse")} onStop={() => setBack(false)} isFirst />
          <Button kind="main" disabled={!canSay} onClick={() => decide("refuse")}>
            Send back
          </Button>
          <Button onClick={() => setBack(false)}>Cancel</Button>
        </Answers>
      ) : (
        <Answers does={{ yes: mayYes ? () => decide("approve") : undefined, different: no }}>
          <Button kind="main" disabled={!mayYes} {...keysOf("yes")} onClick={() => decide("approve")}>
            Yes
          </Button>
          <Button {...keysOf("different")} onClick={no}>
            {value.asks ? "No" : "No, and say why"}
          </Button>
          <PutAside {...own} name={name} />
        </Answers>
      )}
    </>
  );
}

function Note({ label, hint, words, type, onSend, onStop, isFirst = false }: { label: string; hint: string; words: string; type: (words: string) => void; onSend: () => void; /** Leaves the words where they are. */ onStop?: () => void; isFirst?: boolean }) {
  const { say } = useTelling();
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
      data-unsent=""
      onChange={({ target }) => type(target.value)}
      onKeyDown={(event) => {
        if (event.key === "Escape" && onStop && !event.nativeEvent.isComposing) {
          event.preventDefault();
          onStop();
          document.querySelector<HTMLElement>("[data-open] h1")?.focus();
          return words.trim() ? say({ says: "Not sent yet. Your words stay here" }) : undefined;
        }
        if (event.key !== "Enter" || !(event.metaKey || event.ctrlKey) || event.nativeEvent.isComposing) return;
        event.preventDefault();
        onSend();
      }}
    />
  );
}

/** What stands there now, and what would stand there. */
function Changes({ one }: { one: WaitingOne }) {
  const { before, changes = [], more, trashed, asks } = one;
  if (asks) return <p className="review-ask">{trashAsked(one)}</p>;
  if (trashed) return <p className="review-ask">With a yes it stays in the trash.</p>;
  if (before === undefined) return <p className="review-ask">{allIsNew(one)}</p>;
  if (!changes.length) return null;
  return (
    <>
      {changes.map(({ property, called, before: was, after, ...is }, at) => (
        <div key={at} className="change" role="group" aria-label={property ? calledAs(property, called) : "The text"}>
          {property && (
            <h2>
              <bdi>{calledAs(property, called)}</bdi>
            </h2>
          )}
          <div>
            <small>Now</small>
            <bdi className={property && "value"}>{valueRead(was, is) ?? <span className="soft">Nothing</span>}</bdi>
          </div>
          <div>
            <small>New</small>
            <bdi className={property && "value"}>{valueRead(after, is) ?? <span className="soft">It goes away</span>}</bdi>
          </div>
        </div>
      ))}
      {more > 0 && <p className="soft">{`${more} more changes stand below, with these.`}</p>}
    </>
  );
}

/** Whether its own page has more than stands here. If all of it is new, all of it is here. */
export const needsItsPage = ({ before, asks, trashed, more = 0 }: Pick<WaitingOne, "before" | "asks" | "trashed"> & { more?: number }, review: Reviewed | undefined): boolean =>
  before !== undefined || !!asks || !!trashed || more > 0 || (review !== undefined && (review.unreadable !== undefined || review.unchecked || review.moved.length > 0));

export function Why({ one: { key, version, task, before, reason, reaches = [], reaches_total, why, place, from = [], holds_up = [] } }: { one: WaitingOne }) {
  const says = reasonOnce(reason, why);
  const way = place ? [...parents(place), place] : [];
  const { link } = useGoing();
  const called = useNames([...reaches.map(({ key }) => key), ...way]);
  // The text above asked for it already.
  const { value: review } = useAnswer<Reviewed>(reviewOf(key, version, before));
  const { value: story } = useAnswer<TaskStory>(task ? taskOf(task) : null);
  const work = story?.line.own_page;
  return (
    <dl className="why">
      {says && (
        <>
          <dt>Why</dt>
          <dd>
            <Written words={says} />
          </dd>
        </>
      )}
      {place && (
        <>
          <dt>Goes to</dt>
          <dd>
            <bdi>{way.map(called).join(" / ")}</bdi>
          </dd>
        </>
      )}
      <From all={[...(work && !from.some(({ key }) => key === work) ? [{ key: work }] : []), ...fromElse(from, review && besideWork(review, work))]} />
      {(reaches_total > 0 || holds_up.length > 0) && (
        <>
      <dt>Touches</dt>
      <dd>
        {reaches.map(({ key }, at) => {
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
        {reaches_total > 0 && `. ${oldAlready(reaches_total)}`}
        {holds_up.map(({ task, title }, at) => {
          const { href, onOpen } = link(taskAddress(task));
          return (
            <span key={task}>
              {at === 0 ? " It holds up " : ", "}
              <a href={href} onClick={onOpen}>
                <bdi>{title}</bdi>
              </a>
            </span>
          );
        })}
        {holds_up.length > 0 && "."}
      </dd>
        </>
      )}
    </dl>
  );
}

function End({ done, left, more }: { done: readonly Done[]; left: number; more: number }) {
  const { link } = useGoing();
  const day = link("/today");
  const count = (choice: Choice) => done.filter((one) => one.choice === choice && !one.isOnItsWay).length;
  const parts = ([[count("yes"), "yes"], [count("back"), "sent back"], [count("restored"), "brought back"], [count("said"), "answered"], [count("closed"), "resolved"], [count("later"), "put aside"], [done.filter(({ isOnItsWay }) => isOnItsWay).length, "on its way"], [left, "still open"]] as const).filter(([many]) => many > 0).map(([many, words]) => `${many} ${words}`);
  return (
    <section className="review-end">
      <Tile look={{ sign: "check", tone: "green" }} isLarge />
      <h1>{left ? "That is all for now" : "That is all"}</h1>
      <p className="soft">
        {parts.join(", ")}
        {parts.length > 0 && ". "}
        {done.some(({ undo }) => undo) && <span className="beside-list">You can still change your mind: press one in the list.</span>}
        {more > 0 && ` ${more} more wait in Today.`}
      </p>
      <a className="button main" href={day.href} onClick={day.onOpen}>
        Go on with your day
      </a>
    </section>
  );
}
