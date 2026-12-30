import { useEffect, useMemo, useRef, useState, type RefObject } from "react";

import { change, isPlanned, jobOf, planOf } from "../../client/jobs.ts";
import type { Agents, AtWork, Called, Doc, Page as PageShown, PlaceIn, Reviewed, Thread, ThreadSaid, Threads } from "../../client/shapes.ts";
import { SignButton } from "../../design/button.tsx";
import { Menu } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { Small } from "../../design/small.tsx";
import { joined, offer } from "../asking.ts";
import { wordFor } from "../at-names.tsx";
import { Text, partsOf } from "../folder/index.tsx";
import { AGENTS, AT_WORK, calledOf, folderAddress, pageOf, taskOf, TODAY, versionAddress } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { isAgent, nameOf, placeName, isUnknown, whyOf } from "../words.ts";
import { begunAt, letterKey } from "./begun.ts";
import { aimOf, LONGEST, OWN, reach, wasReached } from "./aim.ts";
import { Give, TaskName, Waiting } from "./answer.tsx";
import { answerers, mayPut } from "./asked.ts";
import { useDoes } from "./doing.ts";
import { showNow, useChosen, useMarks, type Chosen } from "./marks.ts";
import { To, When } from "./parts.tsx";
import { Face, Say } from "./say.tsx";
import { passageOf } from "./says.ts";
import type { Suggesting } from "./editor/suggested.tsx";
import { mayAsk, askFor, suggestionOf } from "./suggested.ts";
import { useWhom } from "../whom.ts";
import { says } from "../key-names.ts";
import { apartIn, passageIn, sorted, threadsOf } from "../threads.ts";

/** What stands in the small window at words: a thread, or the words that a person begins one on. */
type AtWords = { place: Range; takes: boolean } & ({ thread: string } | { at: PlaceIn });

export type Comments = {
  page: string;
  version: number;
  me: string;
  /** How many are open, and how many are resolved. */
  open: number;
  resolved: number;
  /** Open threads about the page, and those about words that stand in its text. */
  here: Thread[];
  atWords: Thread[];
  why: unknown;
  isThere: boolean;
  /** Whether the server knows comments at all. If not, nothing here has a place for them. */
  isKnown: boolean;
  /** Whether this person may say something, and whether they may write in the page, which can be locked. */
  speaks: boolean;
  writes: boolean;
  frame: PageShown["frame"];
  /** Whom one can name. */
  who: string[];
  agents: Agents | undefined;
  answerers: ReturnType<typeof answerers>;
  names: Readonly<Record<string, string>>;
  /** Does it, says so, and gives whether it worked. */
  does: (path: string, body: unknown, says?: string, undo?: { path: string; body: unknown }) => Promise<boolean>;
  /** Whether words about it change it, because it is a plan that nobody approved yet. */
  isPlan: boolean;
  begin: (words: string, mentions: string[], at?: PlaceIn) => Promise<boolean>;
  /** Says more in a thread. `does` is another way to send it, such as away from the page. */
  reply: (thread: string, words: string, mentions: string[], does?: Comments["does"]) => Promise<boolean>;
  /** Goes to the words of a thread. */
  show: (thread: string) => boolean;
  /** Begins a thread on the words that are chosen in the text. */
  onChosen: () => void;
  chosen: () => Chosen | undefined;
  window: AtWords | undefined;
  onWindow: (now: AtWords | undefined) => void;
  placeOf: (thread: string) => Range | undefined;
  box: RefObject<HTMLInputElement | null>;
  /** Other words for parts of the page, for whoever may write in it. A comment on a plan changes the plan, so there it is not. */
  suggesting: Suggesting | undefined;
};

/** What was said about a page, and what this person can do with it. `blocks` are the words of the version as it is stored,
 * and without `isMarked` no words are marked, so all threads stand together. */
export function useComments({ page, parts, blocks, isMarked = true, isOff = false }: { page: PageShown; parts: readonly Doc[]; blocks: Reviewed["blocks"] | undefined; isMarked?: boolean; isOff?: boolean }): Comments {
  const space = useSpace();
  const { say, tell } = useTelling();
  const { key, version } = page;
  const me = space.me.name;
  const { value: found, why } = useAnswer<Threads>(isOff || version === 0 ? null : threadsOf(key));
  const speaks = !isOff && !page.trashed && space.me.role !== "read";
  const { value: agents } = useAnswer<Agents>(isOff ? null : AGENTS);
  const { value: atWork } = useAnswer<AtWork>(speaks ? AT_WORK : null);
  const { people } = useWhom(speaks);
  const all = useMemo(() => found?.threads ?? [], [found]);
  const { page: here, words: atWords } = useMemo(() => (isMarked ? sorted(all, parts) : { page: all, words: NONE }), [all, parts, isMarked]);
  const { value: called } = useAnswer<Called>(calledOf(restsOf(all)));
  const [window, setWindow] = useState<AtWords>();
  const onWindow = (now: AtWords | undefined) => {
    setWindow(now);
    showNow(now?.place);
  };
  const { placeOf, show } = useMarks(atWords, (thread, takes) => {
    const place = placeOf(thread);
    if (place) onWindow({ thread, takes, place });
  });
  const plan = planOf(page);
  const changes = plan && isPlanned(plan) ? plan : undefined;
  const send = useDoes([threadsOf(key), threadsOf(key, true), pageOf(key), TODAY, ...(plan ? [jobOf(plan.task), taskOf(plan.task)] : [])], key);
  const does: Comments["does"] = async (path, body, says, undo) => {
    const isDone = (await send<object>(path, body)) !== undefined;
    if (isDone && says) say({ says, ...(undo && { undo: () => void does(undo.path, undo.body) }) });
    return isDone;
  };
  const reply: Comments["reply"] = (thread, text, mentions, by = does) => {
    // Whoever names a person asks that one. All else is for whoever writes the plan.
    if (changes && mentions.every(isAgent)) {
      const { path, body } = change(changes.task, version, text, { thread });
      return by(path, body, CHANGED);
    }
    return by("/v1/do/thread.reply", { thread, text, ...(mentions.length && { mentions }) }, mentions.length ? saidTo(mentions) : undefined);
  };
  const begin: Comments["begin"] = async (words, mentions, at) => {
    if (changes && mentions.every(isAgent)) {
      const { path, body } = change(changes.task, version, words, { at });
      if (!(await does(path, body, CHANGED))) return false;
      if (at) onWindow(undefined);
      return true;
    }
    const done = await send<{ thread: string }>("/v1/do/thread.begin", { key, saw: version, text: words, ...(at && { at }), ...(mentions.length && { mentions }) });
    if (!done) return false;
    say({ says: saidTo(mentions) });
    if (at && window) setWindow({ ...window, takes: false, thread: done.thread });
    return true;
  };
  const chosen = useChosen();
  const box = useRef<HTMLInputElement>(null);
  const onChosen = () => {
    const words = chosen();
    if (!words) return tell("Choose words inside one paragraph.");
    const at = passageOf(blocks ?? [], words.quote, words.before);
    if (at) return onWindow({ at, takes: true, place: words.range });
    // The stored text does not have them once and in one piece, so the comment is about the page and says them itself.
    space.words.type(letterKey(key), "comment", joined(space.words.at(letterKey(key), "comment"), `“${words.quote}” `));
    box.current?.focus();
    box.current?.scrollIntoView({ block: "center" });
  };
  const [places, setPlaces] = useState<ReadonlySet<string>>();
  const suggested = useMemo(() => all.flatMap((one) => { const found = suggestionOf(one); return found ? [{ ...found, asked: one.asked ?? [] }] : []; }), [all]);
  const able = answerers(agents ?? { agents: [] }, atWork?.agents ?? []);
  // An address can name something that was said on words, and the page itself has no element for that. Its window opens there.
  const { place: address, go } = useGoing();
  useEffect(() => {
    const aim = aimOf(location.hash);
    const thread = aim ? atWords.find((one) => one.thread === aim || one.said.some(({ key }) => key === aim))?.thread : undefined;
    if (!thread || wasReached()) return undefined;
    // The words stand there a moment after the threads came, and later still in a text to write in.
    const look = () => {
      if (!show(thread)) return;
      stop();
      reach();
      const place = placeOf(thread);
      // Whoever came here goes on in the thread. On a phone the keys would hide it.
      if (place) onWindow({ thread, takes: matchMedia("(hover: hover)").matches, place });
    };
    // Whoever moves the page themself has the last word.
    const stop = () => {
      clearInterval(again);
      clearTimeout(last);
      for (const name of OWN) removeEventListener(name, stop);
    };
    const again = setInterval(look, 150);
    const last = setTimeout(() => stop(), LONGEST);
    for (const name of OWN) addEventListener(name, stop, { passive: true });
    return stop;
  }, [address, atWords, show, placeOf]);
  const who = isAgent(me) ? people : [...people, ...able.map(({ agent }) => agent)];
  const first = able[0]?.agent;
  const suggesting: Suggesting | undefined =
    !isOff && mayAsk({ role: space.me.role, me, writes: page.writes, isTrashed: Boolean(page.trashed), isLocked: Boolean(page.frame.locked), isPlanChanged: changes !== undefined })
      ? {
          all: suggested, page: key, me, who, agents,
          ask: async (wish, about, mentions) => {
            const named = mentions.some(isAgent) ? mentions : [...mentions, ...(first ? [first] : [])];
            if (!named.some(isAgent)) {
              say({ says: "No agent runs here that could answer", more: { name: "Show the agents", does: () => go("/people") } });
              return false;
            }
            return begin(askFor(wish, about), named);
          },
          end: (thread, isOver = true) => does(`/v1/do/thread.${isOver ? "resolve" : "open_again"}`, { thread }),
          onPlaces: setPlaces,
        }
      : undefined;
  // Until the text is there, nobody knows whether it stands in it, and nothing jumps.
  const isInText = ({ thread }: Thread) => suggesting !== undefined && (places ? places.has(thread) : suggested.some((one) => one.thread === thread));
  return {
    suggesting,
    page: key, version, me, isPlan: changes !== undefined, here: here.filter((one) => !isInText(one)), atWords, why, speaks, does, begin, reply, show, onChosen, chosen, window, onWindow, placeOf, box, agents,
    isThere: found !== undefined || (!isOff && begunAt(key) !== undefined),
    isKnown: !isUnknown(why),
    open: found?.open ?? 0,
    resolved: found?.resolved ?? 0,
    writes: page.writes && !page.trashed,
    frame: page.frame,
    who,
    answerers: able,
    names: called?.names ?? {},
  };
}

const NONE: Thread[] = [];
const CHANGED = "Your agents change the plan.";
const restsOf = (all: readonly Thread[]): string[] => [...new Set(all.flatMap(({ said }) => said.flatMap(({ rests_on = [] }) => rests_on.map(({ key }) => key))))];
/** What came of a comment, for whoever it names. Nobody can take one back, and that is said too. */
const saidTo = (mentions: readonly string[]): string => {
  const [agents, people] = [mentions.filter(isAgent), mentions.filter((one) => !isAgent(one))].map((some) => some.map(nameOf).join(" and "));
  const says = [agents && `${agents} ${mentions.filter(isAgent).length > 1 ? "are" : "is"} asked.`, people && `${people} will see it in Today.`].filter(Boolean).join(" ");
  return says || "Saved. A comment stays, and can be resolved.";
};

const HINT = "Add a comment";
const DIFFERENT = "What should be different?";

/** The open threads about the page, and the line to begin one, below its properties. */
export function CommentsHere({ comments }: { comments: Comments }) {
  const { here, page, speaks, isThere, why, begin, who, me, box, answerers, isPlan } = comments;
  const space = useSpace();
  const first = answerers[0]?.agent;
  const canAsk = speaks && isThere;
  useEffect(() => {
    if (!canAsk) return undefined;
    /** Whoever searched for something here most often wants an answer, so the first agent is named, and the words can be
     * changed before they are sent. */
    const take = (more: string) => {
      const before = space.words.at(letterKey(page), "comment");
      space.words.type(letterKey(page), "comment", joined(before, more && !before && first && !isPlan ? `@${wordFor(first)} ${more}` : more));
      box.current?.focus();
      box.current?.scrollIntoView({ block: "center" });
    };
    return offer({ title: placeName(page), take });
  }, [canAsk, space, page, first, box, isPlan]);
  if (!isThere) return why === undefined || isUnknown(why) ? null : <section className="cs" aria-label="Comments"><p role="alert">{whyOf(why)}</p></section>;
  if (!speaks && !here.length) return null;
  return (
    <section className="cs" aria-label="Comments">
      {here.map((one) => (
        <OneThread key={one.thread} one={one} comments={comments} where="page" />
      ))}
      {speaks && <Say id={letterKey(page)} box="comment" name={isPlan ? DIFFERENT : "Add a comment"} hint={isPlan ? DIFFERENT : HINT} me={me} who={who} own={box} onSend={begin} />}
    </section>
  );
}

/** All threads of the page, in the panel. */
export function CommentsTab({ comments, onShown }: { comments: Comments; onShown?: () => void }) {
  const { here, atWords, page, resolved, isThere, why } = comments;
  const { value: done } = useAnswer<Threads>(resolved ? threadsOf(page, true) : null);
  if (!isThere) return why === undefined || isUnknown(why) ? null : <p role="alert">{whyOf(why)}</p>;
  const open = [...here, ...atWords];
  return (
    <>
      {open.length ? open.map((one) => <OneThread key={one.thread} one={one} comments={comments} where="panel" onShown={onShown} />) : <p className="soft">No open comments.</p>}
      {resolved > 0 && (
        <details className="rs">
          <summary>{resolved} resolved</summary>
          {done?.threads.map((one) => <OneThread key={one.thread} one={one} comments={comments} where="panel" />)}
        </details>
      )}
    </>
  );
}

export const CommentsButton = ({ open, isOn, onPress }: { open: number; isOn: boolean; onPress: () => void }) => (
  <button type="button" className="ib cb" aria-label={`Comments, ${open} open`} title="Comments" {...says("comments")} aria-controls="pan" aria-expanded={isOn} onClick={onPress}>
    <Sign name="ask" />
    {open > 0 && <i>{open}</i>}
  </button>
);

/** The small window at marked words, with their thread or with the line to begin one. */
export function CommentWindow({ comments }: { comments: Comments }) {
  const { window: now, atWords, page, me, who, begin, onWindow, isPlan } = comments;
  const kept = useRef<DOMRect>(undefined);
  const inside = useRef<HTMLDivElement>(null);
  const one = now && "thread" in now ? atWords.find(({ thread }) => thread === now.thread) : undefined;
  const isNew = now !== undefined && "at" in now && one !== undefined;
  // The line that it was written in is gone, and whoever wrote it goes on in the thread.
  useEffect(() => {
    if (isNew) inside.current?.querySelector("input")?.focus();
  }, [isNew]);
  if (!now) return null;
  /** Whoever resolved it, or took its words out of the text, is done with it. A new one comes a moment after it was sent. */
  const place = () => {
    const at = ((one && comments.placeOf(one.thread)) ?? now.place).getBoundingClientRect();
    // Words that were just drawn anew have no place for a moment.
    if (at.width || at.height) kept.current = at;
    return kept.current ?? at;
  };
  return (
    <Small name="Comments on these words" at={place} takes={now.takes} isOpen={"at" in now || one !== undefined} onOpen={(isOpen) => !isOpen && onWindow(undefined)}>
      <div ref={inside}>
        {one && <OneThread one={one} comments={comments} where="words" />}
        {!one && "at" in now && <Say id={page} box="comment on words" name="Comment on these words" hint={isPlan ? DIFFERENT : HINT} me={me} who={who} onSend={(words, mentions) => begin(words, mentions, now.at)} />}
      </div>
    </Small>
  );
}

/** A button at words that were chosen in a text that is only read. A text to write in has a bar for that. */
export function CommentOnChosen({ comments: { speaks, chosen, onChosen, window: open } }: { comments: Comments }) {
  const [spot, setSpot] = useState<{ left: number; top: number }>();
  useEffect(() => {
    if (!speaks) return undefined;
    const look = () => {
      const words = getSelection()?.isCollapsed === false ? chosen() : undefined;
      const isRead = words && !words.range.startContainer.parentElement?.closest("[contenteditable=true]") && getSelection()?.anchorNode && document.getElementById("doc")?.contains(getSelection()!.anchorNode);
      const at = isRead ? words.range.getBoundingClientRect() : undefined;
      setSpot(at && { left: Math.max(8, Math.min(at.left, innerWidth - 130)), top: at.top < 100 ? at.bottom + 8 : at.top - 44 });
    };
    // While the mouse still draws the choice, a button under it would be in the way.
    const later = () => setTimeout(look);
    for (const name of WHEN) document.addEventListener(name, later, true);
    return () => {
      for (const name of WHEN) document.removeEventListener(name, later, true);
    };
  }, [speaks, chosen]);
  if (!spot || open) return null;
  return (
    <button type="button" className="line on-chosen" style={spot} onPointerDown={(event) => event.preventDefault()} onClick={onChosen}>
      Comment
    </button>
  );
}
const WHEN = ["pointerup", "keyup", "scroll"] as const;

const MOST = 300;
/** What a thread is about, if it does not stand at it. */
function aboutOf(one: Thread): string | undefined {
  const { at } = one;
  const asked = suggestionOf(one)?.words;
  if (!at && !asked) return undefined;
  const words = !at ? asked! : "cell" in at ? `${at.cell.row}, ${at.cell.column}` : "element" in at ? `Part ${at.element}` : at.passage.quote;
  return words.length > MOST ? `${words.slice(0, MOST)}…` : words;
}

/** One thread with the line to reply. `alone` says that its page is not here, so its words lead nowhere. */
export function OneThread({ one, comments, where, onShown }: { one: Thread; comments: Comments; where: "page" | "panel" | "words" | "alone"; onShown?: (() => void) | undefined }) {
  const { speaks, does, reply, agents, me, who, atWords, show } = comments;
  const { thread, said, asked = [], resolved, may_resolve } = one;
  const about = where === "words" ? undefined : aboutOf(one);
  const isAtWords = atWords.includes(one);
  const wish = suggestionOf(one)?.wish;
  const isLost = wish !== undefined && !resolved && where === "page" && comments.suggesting !== undefined;
  // An answer can be wrong once the page says something else. Words between people are not.
  const older = one.about !== comments.version && (asked.length > 0 || said.some((line) => line.is_answer)) ? one.about : undefined;
  const turn = (isOpen: boolean) => {
    const [now, then] = isOpen ? ["open_again", "resolve"] : ["resolve", "open_again"];
    // Else the window at the words would ask for the next comment.
    if (where === "words") comments.onWindow(undefined);
    void does(`/v1/do/thread.${now}`, { thread }, isOpen ? "Open again" : "Resolved", { path: `/v1/do/thread.${then}`, body: { thread } });
  };
  return (
    <div className="th" role="group" aria-label={`A thread that ${nameOf(said[0]?.by ?? "")} began`}>
      {about &&
        (isAtWords && where !== "alone" ? (
          <button type="button" className="qt" onClick={() => show(thread) && onShown?.()}>
            <bdi>{about}</bdi>
          </button>
        ) : (
          <p className="qt">
            <bdi>{about}</bdi>
            {!isAtWords && passageIn(one.at) && !resolved && <> (no longer in the text)</>}
            {isLost && <> (these words changed, or stand there twice)</>}
          </p>
        ))}
      {speaks && may_resolve && (
        <div className="thb">
          {resolved ? (
            <button type="button" className="lk" onClick={() => turn(true)}>
              Open again
            </button>
          ) : (
            <SignButton sign="check" name="Resolve" onClick={() => turn(false)} />
          )}
        </div>
      )}
      {said.map((line, nth) => (
        <Line key={line.key} line={nth === 0 && wish !== undefined ? { ...line, text: wish } : line} older={nth ? undefined : older} isAim={where === "page"} comments={comments} />
      ))}
      {asked.map(({ agent, ...is }) => (
        <div key={is.question} className="cl">
          <Face who={agent} />
          <div>{agents && <Waiting one={{ ...is, for: agent }} agents={agents} />}</div>
        </div>
      ))}
      {speaks && !resolved && <Say id={thread} box="reply" name="Reply" hint="Reply" me={me} who={who} onSend={(text, mentions) => reply(thread, text, mentions, does)} />}
    </div>
  );
}

function Line({ line, older, isAim, comments }: { line: ThreadSaid; older: number | undefined; isAim: boolean; comments: Comments }) {
  const { page, version, writes, frame, speaks, answerers, names, does } = comments;
  const { key, by, at, text, mentions = [], is_answer: isAnswer, rests_on: rests = [], work = [], doc, links = {}, kept = null } = line;
  const [isGiven, setGiven] = useState(false);
  const canPut = writes && mayPut(frame, { answer: isAnswer, kept });
  const onChoose = (id: string) => {
    if (id === "work") return setGiven(true);
    void does("/api/page/keep", { key: page, page: version, question: key, saw: line.version }, "The answer stands at the end of the page.");
  };
  const items = [...(canPut ? [{ id: "put", name: "Put it in the page", sign: "doc" as const }] : []), { id: "work", name: "Make it work for someone", sign: "list" as const, isLeading: true }];
  return (
    <div className="cl" {...(isAim && { id: key })}>
      <Face who={by} />
      <div>
        <b>
          <bdi>{nameOf(by)}</bdi>
        </b>{" "}
        <span className="soft">
          <When at={at} />
          {older !== undefined && (
            <>
              , about <To to={versionAddress(page, older)}>an older version</To>
            </>
          )}
        </span>
        {isAnswer && speaks && <Menu trigger={<SignButton sign="dots" name="What to do with this answer" />} groups={[{ items }]} onChoose={onChoose} />}
        {doc ? (
          <Text parts={partsOf(doc, "")} links={links} />
        ) : (
          <p className="said" dir="auto">
            {apartIn(text, mentions).map((piece, nth) => (piece.isName ? <b key={nth} className="men">{piece.text}</b> : piece.text))}
          </p>
        )}
        {rests.length > 0 && (
          <p className="soft">
            From{" "}
            {rests.map((source, nth) => (
              <span key={source.key}>
                {nth > 0 && ", "}
                <To to={folderAddress(source.key, [["v", String(source.version)]])}>{names[source.key] ?? placeName(source.key)}</To>
              </span>
            ))}
          </p>
        )}
        {kept !== null && <p className="soft">It stands in the page now.</p>}
        {work.length > 0 && (
          <p className="soft">
            Work that came of it: {work.map((task, nth) => <TaskName key={task} task={task} isFirst={nth === 0} />)}
          </p>
        )}
        {isGiven && <Give one={{ question: key, version: line.version, for: by }} all={answerers} does={does} onDone={() => setGiven(false)} />}
      </div>
    </div>
  );
}
