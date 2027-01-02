import { useEffect, useRef, useState, type ReactNode } from "react";

import { agentModelWords } from "../access/index.ts";

import type { AgentAccessView, AgentPrompt, Agents, AgentSetup, AgentStarted, Journal, Messages, Work } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import type { MenuItem } from "../../design/menu.tsx";
import { Note } from "../../design/note.tsx";
import { Properties } from "../../design/properties.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, PageMenu, Star, Versions } from "../frame/index.tsx";
import { AGENTS, accessOf, AT_WORK, BEGINNING, BROUGHT, harnessOf, journalOf, messagesOf, PLUGINS, setupOf, TODAY, workOf } from "../questions.ts";
import { isHalted, isOff, notYet, PAGES, placeAddress, standOf, unreadIn, useAskingAgain, useJob, whyStopped, type BroughtPage, type Harnessed, type Reader, type TabId } from "../harness/index.ts";
import { taskAddress } from "../journal/index.tsx";
import { To } from "../link.tsx";
import { lookOf } from "../looks.ts";
import { useNewWork } from "../new-work.ts";
import { type One } from "../people/index.tsx";
import { Plain } from "../plain.tsx";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { nameOf, whyOf } from "../words.ts";
import { Back } from "./back.tsx";
import { propertiesOf, useFace } from "./face.tsx";
import { LastAnswers, useAsked } from "./found.tsx";
import { Halting, TurnOff } from "./halting.tsx";
import { ItsJournal } from "./its-journal.tsx";
import { ItsSettings } from "./its-settings.tsx";
import { ItsSpace } from "./its-space.tsx";
import { ItsTasks, useTasks } from "./its-tasks.tsx";
import { KeyDialog } from "./key-dialog.tsx";
import { madeIn } from "./made.ts";
import { asksOf, hasTalkOf, openTab, sorted, tabsOf } from "./next.ts";
import { Now, Part, Row } from "./now.tsx";
import { needsYesOf, oneClickOf, overviewNotes, WITH, type ActionKind } from "./one-click.ts";
import { Handbook, Newer } from "./own-pages.tsx";
import { ON_TRIAL, Trial, usePlacing, usePlacingItems } from "./placing.tsx";
import { PromptDialog, type PromptShown } from "./prompt-dialog.tsx";
import { Inbox, Outbox, useSaying, Write } from "./talking.tsx";
import { Beside } from "./yes.tsx";
import "./agents.css";
import "./harness.css";

type Line = Agents["agents"][number];
/** What an agent does right now is asked again so often, in milliseconds. */
const LOOKS_AGAIN = 4_000;
/** While a start is on its way, the page asks how it stands this often. */
const START_AGAIN = 3_000;
/** So many of its results stand on the overview. The journal has all of them. */
const LATELY = 3;
/** So many of its next tasks stand there too. */
const NEXT = 3;
/** So many of its acts are asked for, to find what it made. */
const ACTS = 50;

/** On a phone the tabs are wider than the page, and the open one has to be in sight. */
const intoView = (tab: HTMLElement | null) => tab?.scrollIntoView({ block: "nearest", inline: "nearest" });

type Item = MenuItem & { does: () => void };
type Own = { one: One; line: Line; title: string; tab: TabId; query: URLSearchParams };

/** One agent that works in a window, which a person opens. */
export function InWindow(own: Own) {
  const { line } = own;
  const { agent } = line;
  const { me } = useSpace();
  const hasTalk = hasTalkOf(line) && line.approved !== undefined;
  const talk = useAnswer<Messages>(hasTalk ? messagesOf(agent) : null);
  const { isSending, say } = useSaying(agent, []);
  const stand: Reader = line.heard_at !== undefined && !line.quiet ? { is: "open", words: "Here" } : { is: "closed", words: "Away" };
  const isIn = line.stands !== "out";
  const mayWrite = isIn && line.approved !== undefined && me.role !== "read";
  return (
    <Front
      {...own}
      {...(hasTalk && {
        unread: unreadIn(talk.value?.messages ?? [], agent),
        inbox: <Inbox agent={agent} stand={stand} talk={talk.value} why={talk.why} mayWrite={isIn} onSay={say} isSending={isSending} />,
        outbox: <Outbox agent={agent} talk={talk.value} why={talk.why} />,
        ...(mayWrite && { write: <Write agent={agent} stand={stand} uses={undefined} onSay={say} isSending={isSending} /> }),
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
      stand={stand}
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
          <b>{name} needs a Mac that is on.</b> What you give it waits until then.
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
  /** How it stands, when a runner told it. */
  stand?: { is: string; words: string };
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

/** The page of every agent, however it runs: admin, a preset, a custom agent and each window program. */
function Front({ one, line, title, tab: wanted, query, run, runs, stand, halting, menu = [], button, unread = 0, inbox, outbox, write, children }: Own & Rest) {
  const { agent } = line;
  const space = useSpace();
  const { me } = space;
  const { go, link } = useGoing();
  const { value: access } = useAnswer<AgentAccessView>(accessOf(agent));
  const { value: setup } = useAnswer<AgentSetup>(setupOf(agent));
  const modelLabel = access ? agentModelWords(access) : undefined;
  const begin = useNewWork();
  const own = useRef<HTMLButtonElement>(null);
  const decides = me.role === "approve" || me.role === "manage";
  const { place } = usePlacing(line, title);
  const placing = usePlacingItems(line, title, decides);
  const asked = useAsked(agent);
  const tasks = useTasks(agent, one.works);
  const isIn = line.approved !== undefined && line.stands !== "out";
  const joins = !run && line.seat.window && me.role !== "read" && isIn && query.has("back") && line.heard_at !== undefined ? "back" : undefined;
  const [isAsking, setAsking] = useState(false);
  const [justStarted, setJustStarted] = useState(false);
  const [failed, setFailed] = useState<string>();
  const [isKeyOpen, setKeyOpen] = useState(false);
  const [prompt, setPrompt] = useState<PromptShown>();
  const busy = isAsking || justStarted || prompt !== undefined || setup?.start?.state === "queued" || setup?.start?.state === "preparing";
  useAskingAgain(busy ? [setupOf(agent), AGENTS, AT_WORK, workOf(agent)] : [], START_AGAIN);
  // A start that succeeded is done when the runner is heard, or when a plain sentence says why not.
  useEffect(() => {
    if (justStarted && (line.heard_at !== undefined || setup?.start?.state === "failed")) setJustStarted(false);
  }, [justStarted, line.heard_at, setup?.start?.state]);
  // A desktop app that went away meanwhile is told as it is: the page offers Claude instead of Start again.
  useEffect(() => {
    if (failed !== undefined && setup?.desktop === false) setFailed(undefined);
  }, [failed, setup?.desktop]);
  const view = oneClickOf({ line, setup, access, role: me.role, ...(stand !== undefined && { stand: stand.words, standIs: stand.is }), ...(failed !== undefined && { failed }), isAsking: isAsking || justStarted });
  const touched = [setupOf(agent), AGENTS, AT_WORK, BEGINNING, BROUGHT, PLUGINS, TODAY, workOf(agent)];
  const again = () => {
    for (const question of [setupOf(agent), AGENTS, AT_WORK, workOf(agent)]) space.answers.again(question);
  };
  const askStart = async () => {
    setAsking(true);
    setFailed(undefined);
    try {
      await space.act<AgentStarted>("/v1/do/agent.start", { agent }, touched);
      setJustStarted(true);
    } catch (error) {
      setFailed(whyOf(error));
      again();
    } finally {
      setAsking(false);
    }
  };
  const beginHere = async () => {
    if (!setup || setup.version === null) return;
    await space.act("/v1/do/agent.begin", { agent, saw: setup.version }, touched);
  };
  const start = async (keyJustSaved: boolean) => {
    if (!setup || setup.version === null || access === undefined) return;
    if (!keyJustSaved && access.key_ready === false) {
      setKeyOpen(true);
      return;
    }
    setFailed(undefined);
    try {
      if (needsYesOf(line, setup)) await beginHere();
    } catch (error) {
      setFailed(whyOf(error));
      again();
      return;
    }
    await askStart();
  };
  const askPrompt = async () => {
    setFailed(undefined);
    try {
      const said = await space.act<AgentPrompt>("/v1/do/agent.prompt", { agent }, touched);
      setPrompt({ text: said.prompt, program: said.program, desktop: said.desktop, opened: said.opened });
    } catch (error) {
      setFailed(whyOf(error));
      again();
    }
  };
  const open = async () => {
    if (!setup || setup.version === null) return;
    setFailed(undefined);
    try {
      if (needsYesOf(line, setup)) await space.act("/v1/do/agent.window", { agent, saw: setup.version }, touched);
    } catch (error) {
      setFailed(whyOf(error));
      again();
      return;
    }
    await askPrompt();
  };
  /** A built-in agent where no desktop app can start it: let it work in Claude Code instead. */
  const offerClaude = async () => {
    if (!setup || setup.version === null) return;
    setFailed(undefined);
    try {
      await space.act("/v1/do/agent.window", { agent, saw: setup.version }, touched);
      if (view.with !== "claude-code") await space.act("/v1/do/collection.change", { in: agent, what: { page: { program: "claude-code" } } }, touched);
    } catch (error) {
      setFailed(whyOf(error));
      again();
      return;
    }
    await askPrompt();
  };
  const act = (kind: ActionKind) => {
    switch (kind) {
      case "start":
      case "start-it":
      case "start-again":
        void start(false);
        break;
      case "open-yes":
      case "open":
        void open();
        break;
      case "open-here":
        void offerClaude();
        break;
      case "in":
        place("team");
        break;
      case "back":
        go("/" + agent + "?back");
        break;
      case "work":
        begin({ who: agent });
        break;
      default:
        break;
    }
  };
  const hasTalk = inbox !== undefined || hasTalkOf(line);
  const tab = openTab(wanted, hasTalk);
  const isBuiltin = view.with === "built-in";
  const needsKeyCheck = isBuiltin && access === undefined && view.action !== null && ["start", "start-it", "start-again"].includes(view.action.kind);
  const items: Item[] = [...placing, ...menu];
  const more = button ?? own;
  const promptShown: PromptShown | undefined = prompt && { ...prompt, ...(setup?.start?.state === "failed" && setup.start.says ? { failed: setup.start.says } : {}) };
  const programName = view.with === "another" ? undefined : WITH[view.with].name;
  const notes = overviewNotes(line);
  const needsYes = needsYesOf(line, setup);
  const lit = LIGHT[view.state] ?? "";
  return (
    <Page
      {...useFace(line)}
      title={title}
      way={[{ name: "Members", to: "/people" }]}
      tools={
        <>
          <Star place={agent} />
          <Versions place={agent} addressOf={(version) => "/w/" + agent + "?v=" + version} />
          {items.length > 0 ? <PageMenu button={more} more={items.map(({ does: _, ...item }) => item)} onMore={(id) => items.find((it) => it.id === id)?.does()} /> : <span className="ib" />}
        </>
      }
      heading={
        <div className="deep-head">
          <h1 id="title">
            <bdi>{title}</bdi>
          </h1>
          {!joins && (
            <>
              <div className="acts">
                {halting}
                {view.action && (
                  <Button
                    kind={view.action.isMain ? "main" : "line"}
                    disabled={view.action.isDisabled === true || isAsking || needsKeyCheck}
                    onClick={() => act(view.action!.kind)}
                  >
                    {view.action.label}
                  </Button>
                )}
                {view.other && (
                  <Button kind="line" onClick={() => act(view.other!.kind)}>
                    {view.other.label}
                  </Button>
                )}
              </div>
              <div className="deep-state soft">
                <span className="how-it-is">
                  <i className={"light" + lit} aria-hidden="true" />
                  {view.state}
                </span>
                {run?.work.computer && <bdi>{run.work.computer}</bdi>}
              </div>
              {view.note && (
                <p className="soft its-say" role="status">
                  {view.note}
                </p>
              )}
            </>
          )}
        </div>
      }
    >
      <div className="of-agent one-agent">
        {joins === "back" && <Back agent={agent} program={programName} />}
        {!joins && <Properties all={propertiesOf(line, tab === "settings" ? null : modelLabel, setup?.builtin)} />}
        {!joins && <Newer line={line} />}
        {children}
        {line.trial?.decide && isIn && <Trial line={line} title={title} trial={line.trial} decides={decides} />}
        {!joins && (
          <>
            <nav className="deep-tabs" aria-label={"About " + title}>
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
            {tab === "overview" && (
              <Overview one={one} line={line} title={title} tasks={tasks.lines ?? []} setup={setup} notes={notes}>
                {write}
              </Overview>
            )}
            {tab === "inbox" && (inbox ?? <p className="soft">{needsYes ? nameOf(agent) + " reads its messages after your yes." : "No messages yet."}</p>)}
            {tab === "outbox" && (outbox ?? <p className="soft">Nothing yet.</p>)}
            {tab === "tasks" && <ItsTasks agent={agent} tasks={tasks} />}
            {tab === "journal" && <ItsJournal agent={agent} />}
            {tab === "settings" && (
              <>
                <ItsSettings one={one} run={run} runs={runs} asked={asked} onTrial={decides && isIn ? () => place(ON_TRIAL) : undefined} builtin={isBuiltin} />
                {line.trial && !line.trial.decide && isIn && <Trial line={line} title={title} trial={line.trial} decides={decides} />}
              </>
            )}
          </>
        )}
        {isKeyOpen && <KeyDialog agent={agent} name={nameOf(agent)} onClose={() => setKeyOpen(false)} onStart={() => void start(true)} />}
        {promptShown && <PromptDialog shown={promptShown} onAgain={() => void askPrompt()} onClose={() => setPrompt(undefined)} />}
      </div>
    </Page>
  );
}

const LIGHT: Record<string, string> = {
  "Works by itself": "",
  "Starting…": " waits",
  "Needs a DeepSeek key": " waits",
  "Ready to start": "",
  Ready: "",
  Here: "",
  "Cannot run here": " grey",
  "Let go": " grey",
  Away: " grey",
  "Not started": " red",
  "Not opened": " red",
};

function Overview({ one, line, title, tasks, setup, notes, children }: { one: One; line: Line; title: string; tasks: NonNullable<ReturnType<typeof useTasks>["lines"]>; setup: AgentSetup | undefined; notes: { job?: string; round?: string }; children: ReactNode }) {
  const { agent } = line;
  const { me } = useSpace();
  const { link } = useGoing();
  const { value } = useAnswer<Journal>(journalOf(agent, null, ACTS));
  const made = madeIn(value?.entries ?? []).slice(0, LATELY);
  const [ask] = asksOf(tasks);
  const to = ask && link(taskAddress(ask.line.key));
  const next = sorted(tasks).open.filter(({ state }) => state === "open").slice(0, NEXT);
  const needsYes = needsYesOf(line, setup);
  const waitText = setup?.handbook ?? undefined;
  return (
    <>
      {notes.job && (
        <p>
          <bdi>{notes.job}</bdi>
        </p>
      )}
      {notes.round && (
        <p className="soft">
          <b>Round</b> {notes.round}
        </p>
      )}
      {needsYes ? (
        <>
          {setup && <Beside agent={agent} beside={setup.beside} version={setup.version} />}
          {waitText !== undefined ? (
            <section aria-label="Its handbook">
              <h2>Its handbook</h2>
              <div className="handbook">
                <Plain text={waitText} />
              </div>
            </section>
          ) : (
            <Handbook line={line} title={title} />
          )}
        </>
      ) : (
        <>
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
      )}
    </>
  );
}
