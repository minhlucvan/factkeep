import { useRef, useState, type ReactNode } from "react";

import { agentModelWords, OpenWithAgent } from "../access/index.ts";

import type { AgentAccessView, Agents, Journal, Messages, Work } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import type { MenuItem } from "../../design/menu.tsx";
import { Note } from "../../design/note.tsx";
import { Properties } from "../../design/properties.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, PageMenu, Star, Versions } from "../frame/index.tsx";
import { accessOf, harnessOf, journalOf, messagesOf, workOf } from "../questions.ts";
import { isHalted, isOff, notYet, PAGES, placeAddress, standOf, unreadIn, useAskingAgain, useJob, whyStopped, type BroughtPage, type Harnessed, type Reader, type TabId } from "../harness/index.ts";
import { taskAddress } from "../journal/index.tsx";
import { To } from "../link.tsx";
import { lookOf, programOf } from "../looks.ts";
import { useNewWork } from "../new-work.ts";
import { Standing, type One } from "../people/index.tsx";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { nameOf, setupAddress } from "../words.ts";
import { Back, Start } from "./back.tsx";
import { propertiesOf, useFace } from "./face.tsx";
import { LastAnswers, useAsked } from "./found.tsx";
import { Halting, TurnOff } from "./halting.tsx";
import { ItsJournal } from "./its-journal.tsx";
import { ItsSettings } from "./its-settings.tsx";
import { ItsSpace } from "./its-space.tsx";
import { ItsTasks, useTasks } from "./its-tasks.tsx";
import { madeIn } from "./made.ts";
import { asksOf, nextFor, openTab, readsHere, sorted, tabsOf } from "./next.ts";
import { Now, Part, Row } from "./now.tsx";
import { Handbook, Newer } from "./own-pages.tsx";
import { ON_TRIAL, Trial, usePlacing, usePlacingItems } from "./placing.tsx";
import { State } from "./state.tsx";
import { Inbox, Outbox, useSaying, Write } from "./talking.tsx";
import "./agents.css";
import "./harness.css";

type Line = Agents["agents"][number];
/** What an agent does right now is asked again so often, in milliseconds. */
const LOOKS_AGAIN = 4_000;
/** So many of its results stand on the overview. The journal has all of them. */
const LATELY = 3;
/** So many of its next tasks stand there too. */
const NEXT = 3;
/** So many of its acts are asked for, to find what it made. */
const ACTS = 50;

/** On a phone the tabs are wider than the page, and the open one has to be in sight. */
const intoView = (tab: HTMLElement | null) => tab?.scrollIntoView({ block: "nearest", inline: "nearest" });

type Item = MenuItem & { does: () => void };
type Own = { one: One; line: Line; title: string; tab: TabId; query: URLSearchParams; hasAdmin: boolean };

/** One agent that works in a window, which a person opens. */
export function InWindow({ hasAdmin, ...own }: Own) {
  const { line } = own;
  const { agent } = line;
  const { me } = useSpace();
  const reads = readsHere(line);
  const talk = useAnswer<Messages>(reads ? messagesOf(agent) : null);
  const { isSending, say } = useSaying(agent, []);
  const stand: Reader = line.heard_at !== undefined && !line.quiet ? { is: "open", words: "Here" } : { is: "closed", words: "Away" };
  const isIn = line.stands !== "out";
  return (
    <Front
      {...own}
      state={<Standing one={own.one} hasAdmin={hasAdmin} />}
      {...(reads && {
        unread: unreadIn(talk.value?.messages ?? [], agent),
        inbox: <Inbox agent={agent} stand={stand} talk={talk.value} why={talk.why} mayWrite={isIn} onSay={say} isSending={isSending} />,
        outbox: <Outbox agent={agent} talk={talk.value} why={talk.why} />,
        write: isIn && me.role !== "read" && <Write agent={agent} stand={stand} uses={undefined} onSay={say} isSending={isSending} />,
      })}
    />
  );
}

/** One agent that a plugin runs. It also has a talk, limits, and a button that stops it. */
export function Run({ page, harnessed: listed, ...own }: Own & { page: BroughtPage; harnessed: Harnessed }) {
  const { agent } = own.line;
  const { me } = useSpace();
  const button = useRef<HTMLButtonElement>(null);
  const [isAsking, setAsking] = useState(false);
  useAskingAgain([workOf(agent), harnessOf(page.bundle)], LOOKS_AGAIN);
  const talk = useAnswer<Messages>(messagesOf(agent));
  const work = useAnswer<Work>(workOf(agent));
  // The newest of the two answers counts, and a message says at once that an agent is halted.
  const { halted: _, ...rest } = listed;
  const halted = talk.value ? talk.value.halted : listed.halted;
  const run: Harnessed = { ...rest, ...(halted && { halted }), work: work.value ?? listed.work };
  const now = Date.now();
  const stand = standOf(run, me.name, now);
  const job = useJob(run, stand);
  const open = notYet(run, now);
  const { isSending, say } = useSaying(agent, [harnessOf(page.bundle), workOf(agent)]);
  const mayWork = me.role !== "read";
  const decides = me.role === "approve" || me.role === "manage";
  const name = nameOf(agent);
  const off: Item = { id: "off", name: "Turn off", says: "Only somebody at its computer turns it on again", sign: "stop", isLeading: true, does: () => setAsking(true) };
  return (
    <Front
      {...own}
      run={run}
      runs={page}
      state={
        <>
          <State stand={stand} />
          {run.work.computer && <bdi>{run.work.computer}</bdi>}
        </>
      }
      halting={mayWork && own.line.stands !== "out" && <Halting stand={stand} needsWord={halted !== undefined} isSending={isSending} onSay={say} />}
      isQuiet={open !== undefined || isHalted(stand)}
      menu={decides && own.line.stands !== "out" && !isOff(stand) ? [off] : []}
      button={button}
      unread={unreadIn(talk.value?.messages ?? [], agent)}
      inbox={<Inbox agent={agent} stand={stand} talk={talk.value} why={talk.why} line={run} work={job} onSay={say} isSending={isSending} />}
      outbox={<Outbox agent={agent} talk={talk.value} why={talk.why} />}
      write={mayWork && <Write agent={agent} stand={stand} uses={run.work.uses} onSay={say} isSending={isSending} />}
    >
      {open && (
        <Note>
          <b>{name} has not stopped yet.</b> {open}.
        </Note>
      )}
      {stand.is === "itself" && (
        <Note>
          <b>{name} stopped by itself.</b> <bdi>{whyStopped(run, now)}</bdi>
        </Note>
      )}
      {stand.is === "never" && mayWork && (
        <Note>
          <b>{name} needs a Mac that is on.</b> What you give it waits until then.{" "}
          {decides && (
            <span className="ways">
              <To to={setupAddress(agent)}>Set up its Mac</To> <To to={setupAddress(agent, "window")}>Let it work in a window of my own</To>
            </span>
          )}
        </Note>
      )}
      <TurnOff back={button} agent={agent} computer={run.work.computer} isOpen={isAsking} onOpen={setAsking} onSay={say} />
    </Front>
  );
}

type Rest = {
  run?: Harnessed;
  /** The page of the plugin that runs it, with its computers. */
  runs?: BroughtPage;
  state: ReactNode;
  halting?: ReactNode;
  /** It was told to stop, so to give it work is not the first thing to do. */
  isQuiet?: boolean;
  menu?: readonly Item[];
  button?: React.RefObject<HTMLButtonElement | null>;
  unread?: number;
  inbox?: ReactNode;
  outbox?: ReactNode;
  write?: ReactNode;
  children?: ReactNode;
};

/** The page of every agent, however it runs. */
function Front({ one, line, title, tab: wanted, query, run, runs, state, halting, isQuiet = false, menu = [], button, unread = 0, inbox, outbox, write, children }: Omit<Own, "hasAdmin"> & Rest) {
  const { agent } = line;
  const { me } = useSpace();
  const { go, link } = useGoing();
  const { value: access } = useAnswer<AgentAccessView>(accessOf(agent));
  const modelLabel = access ? agentModelWords(access) : undefined;
  const programId = line.seat.runs ?? line.program;
  const windowProgram = programId === "claude-code" ? "claude" : programId === "codex" ? "codex" : undefined;
  const begin = useNewWork();
  const own = useRef<HTMLButtonElement>(null);
  const decides = me.role === "approve" || me.role === "manage";
  const { place } = usePlacing(line, title);
  const placing = usePlacingItems(line, title, decides);
  const asked = useAsked(agent);
  const tasks = useTasks(agent, one.works);
  const isIn = line.approved !== undefined && line.stands !== "out";
  const isWindow = !run && line.seat.window && me.role !== "read" && isIn;
  const joins = !isWindow ? undefined : query.has("start") ? "start" : query.has("back") && line.heard_at !== undefined ? "back" : undefined;
  const next = nextFor(line, me.role, run !== undefined);
  // Before the first yes there is only one thing to read, and one to decide.
  const isNew = line.approved === undefined && line.waits !== undefined;
  const hasTalk = inbox !== undefined;
  const tab = openTab(wanted, hasTalk);
  const items: Item[] = [
    ...(isWindow && line.heard_at !== undefined
      ? [
          ...(next !== "back" ? [{ id: "return", name: "Bring it back", says: "In a new window, with the work that it began", sign: "window" as const, isLeading: true, does: () => go(`/${agent}?back`) }] : []),
          { id: "start", name: "Start one more", says: "Beside the window that it has", sign: "start" as const, does: () => go(`/${agent}?start`) },
        ]
      : []),
    ...placing,
    ...menu,
  ];
  const more = button ?? own;
  return (
    <Page
      {...useFace(line)}
      title={title}
      way={[{ name: "Members", to: "/people" }]}
      tools={
        <>
          <Star place={agent} />
          <Versions place={agent} addressOf={(version) => `/w/${agent}?v=${version}`} />
          {items.length > 0 ? <PageMenu button={more} more={items.map(({ does: _, ...item }) => item)} onMore={(id) => items.find((it) => it.id === id)?.does()} /> : <span className="ib" />}
        </>
      }
      heading={
        <div className="deep-head">
          <h1 id="title">
            <bdi>{title}</bdi>
          </h1>
          {!joins && <div className="deep-state soft">{state}</div>}
          {!joins && (
            <div className="acts">
              {halting}
              {windowProgram && <OpenWithAgent agent={agent} program={windowProgram} kind="line" />}
              {next === "start" && <Button kind="main" onClick={() => go(`/${agent}?start`)}>Start it</Button>}
              {next === "back" && <Button kind="main" onClick={() => go(`/${agent}?back`)}>Bring it back</Button>}
              {next === "in" && <Button kind="main" onClick={() => place("team")}>Take it back</Button>}
              {next === "work" && <Button kind={isQuiet || one.works?.works.length ? "line" : "main"} onClick={() => begin({ who: agent })}>Give work</Button>}
            </div>
          )}
        </div>
      }
    >
      <div className="of-agent one-agent">
        {joins === "back" && <Back agent={agent} program={programOf(line)?.name} />}
        {joins === "start" && <Start line={line} program={programOf(line)?.name} />}
        <Properties all={propertiesOf(line, tab === "settings" ? null : modelLabel)} />
        <Newer line={line} />
        {children}
        {line.trial?.decide && isIn && <Trial line={line} title={title} trial={line.trial} decides={decides} />}
        {isNew ? (
          <Handbook line={line} title={title} />
        ) : (
          <>
            <nav className="deep-tabs" aria-label={`About ${title}`}>
              {tabsOf(hasTalk).map(({ id, name }) => {
                const { href, onOpen } = link(placeAddress(agent, id), "beside");
                return (
                  <a key={id} href={href} onClick={onOpen} aria-current={id === tab || undefined} ref={id === tab ? intoView : undefined}>
                    {name}
                    {id === "inbox" && unread > 0 && (
                      <>
                        {" "}
                        <span className="count">{unread}</span>
                        <span className="unseen"> not read by it yet</span>
                      </>
                    )}
                  </a>
                );
              })}
            </nav>
            {tab === "overview" && <Overview one={one} line={line} tasks={tasks.lines ?? []}>{write}</Overview>}
            {tab === "inbox" && inbox}
            {tab === "outbox" && outbox}
            {tab === "tasks" && <ItsTasks agent={agent} tasks={tasks} />}
            {tab === "journal" && <ItsJournal agent={agent} />}
            {tab === "settings" && (
              <>
                <ItsSettings one={one} run={run} runs={runs} asked={asked} onTrial={decides && isIn ? () => place(ON_TRIAL) : undefined} />
                {line.trial && !line.trial.decide && isIn && <Trial line={line} title={title} trial={line.trial} decides={decides} />}
              </>
            )}
          </>
        )}
      </div>
    </Page>
  );
}

function Overview({ one, line, tasks, children }: { one: One; line: Line; tasks: NonNullable<ReturnType<typeof useTasks>["lines"]>; children: ReactNode }) {
  const { agent, job } = line;
  const { me } = useSpace();
  const { link } = useGoing();
  const { value } = useAnswer<Journal>(journalOf(agent, null, ACTS));
  const made = madeIn(value?.entries ?? []).slice(0, LATELY);
  const [ask] = asksOf(tasks);
  const to = ask && link(taskAddress(ask.line.key));
  const next = sorted(tasks).open.filter(({ state }) => state === "open").slice(0, NEXT);
  return (
    <>
      {job && (
        <p>
          <bdi>{job}</bdi>
        </p>
      )}
      {ask && (
        <div className="its-ask" role="note">
          <span>
            It asks: <b><bdi>{ask.asks}</bdi></b>
          </span>
          <a className={me.role === "read" ? "button line" : "button main"} href={to?.href} onClick={to?.onOpen}>
            {me.role === "read" ? "Read it" : "Answer"}
          </a>
        </div>
      )}
      <Now agent={agent} works={one.works} isOut={line.stands === "out"} isQuiet={line.quiet === true} next={next} />
      <LastAnswers agent={agent} mayAsk={me.role !== "read"} />
      {made.length > 0 && (
        <Part name="Lately">
          {made.map(({ key, name, to, where, at }) => (
            <Row key={key} look={lookOf(key, {})} name={name} to={to} says={where} at={at} />
          ))}
        </Part>
      )}
      <ItsSpace agent={agent}>
        <li>
          <To to={placeAddress(agent, "handbook")}>
            <Tile look={PAGES.handbook.look} />
            <span>{PAGES.handbook.name}</span>
          </To>
        </li>
      </ItsSpace>
      {children}
    </>
  );
}
