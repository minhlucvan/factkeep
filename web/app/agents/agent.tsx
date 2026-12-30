import { useRef, useState, type ReactNode } from "react";

import type { Agents, AtWork, Journal, PageSteps, PageStepsRead, RunLine, RunList, Stands, StartText, TaskStory, TextFile, Tips } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import type { MenuItem } from "../../design/menu.tsx";
import { Note } from "../../design/note.tsx";
import { Paste } from "../../design/paste.tsx";
import { Properties } from "../../design/properties.tsx";
import { Sign, type SignName } from "../../design/signs.tsx";
import { Tile, type Look } from "../../design/tile.tsx";
import { inOneLine } from "../apart.tsx";
import { Page, PageMenu, Star, Versions, Waiting } from "../frame/index.tsx";
import { rowsOf, taskAddress, TONES } from "../journal/index.tsx";
import { LOOKS, lookOf, programOf } from "../looks.ts";
import { Standing, useEveryone, type One } from "../people/index.tsx";
import { AGENTS, AT_WORK, fileOf, GOING_ON, journalOf, keptSteps, startOf, stepsWith, taskOf, tipsOf, TODAY } from "../questions.ts";
import { Reading } from "../reading/index.tsx";
import { toPage } from "../heights.ts";
import { useNewWork } from "../new-work.ts";
import { followed } from "../starting.tsx";
import { useAnswer, useGoing, useSpace, useTelling, useWatching } from "../using.tsx";
import { ago, nameOf, plainTitle, whyOf } from "../words.ts";
import { Away, Back } from "./back.tsx";
import { DeepAgent } from "./deep.tsx";
import { propertiesOf, useFace } from "./face.tsx";
import { SetUp } from "./set-up.tsx";
import { useHarnessed, type BroughtPage, type Harnessed } from "../harness/index.ts";
import { ItsSpace } from "./its-space.tsx";
import { madeIn, withoutWho } from "./made.ts";
import { worksFor } from "./turn.ts";
import "./agents.css";

type Line = Agents["agents"][number];

const WORK: Look = { sign: "list", tone: "blue" };
/** So many results a person reads before they decide. */
const RESULTS = 5;
/** So many of its last acts and of the pages that it made stand here. All of them are in the journal. */
const SHOWN = 5;
/** So many of its acts are asked for, to find these pages. */
const ACTS = 50;

/** One agent, in the order of the approved design: how it stands, its handbook, and below that how it works here. */
export function Agent({ name, query }: { name: string; query: URLSearchParams }) {
  const setup = query.get("setup");
  return setup === null ? <OneAgent name={name} query={query} /> : <SetUp key={name} agent={name} part={setup} />;
}

function OneAgent({ name, query }: { name: string; query: URLSearchParams }) {
  const { all, hasAdmin, why } = useEveryone();
  const { agents, isKnown } = useHarnessed();
  const one = all?.find((it) => it.name === name);
  const title = one?.works?.title || nameOf(name);
  const run = agents.find(({ line }) => line.agent === name);
  // One that a plugin runs has pages of its own. It has them too while its computer is off.
  if (run && one?.line) return <Run key={name} one={one} line={one.line} run={run} title={title} query={query} />;
  if (isKnown && one?.line) return <InWindow key={name} one={one} line={one.line} title={title} hasAdmin={hasAdmin} isBack={query.has("back")} />;
  return (
    <Page look={LOOKS.agent} title={title} way={[{ name: "Members", to: "/people" }]}>
      {!all || !isKnown ? <Waiting why={why} /> : <p role="alert">{`There is no agent with the name ${nameOf(name)}.`}</p>}
    </Page>
  );
}

function InWindow({ line, title, ...own }: { one: One; line: Line; title: string; hasAdmin: boolean; isBack: boolean }) {
  return (
    <Page {...useFace(line)} title={title} way={[{ name: "Members", to: "/people" }]} tools={<Tools line={line} title={title} />}>
      <About {...own} line={line} title={title} />
    </Page>
  );
}

function Run({ one, line, run: { page, line: harnessed }, title, query }: { one: One; line: Line; run: { page: BroughtPage; line: Harnessed }; title: string; query: URLSearchParams }) {
  const { me } = useSpace();
  const decides = me.role === "approve" || me.role === "manage";
  const placing = usePlacingItems(line, title, decides);
  return <DeepAgent one={one} line={line} harnessed={harnessed} page={page} decides={decides && isInTeam(line)} placing={placing} query={query} />;
}

const isInTeam = (line: Line): boolean => line.approved !== undefined && line.stands !== "out";
/** One that only sees gets no tasks, and before a yes there is nobody to do one. */
const takesWork = (line: Line): boolean => isInTeam(line) && line.seat.place === "writes";

const ON_TRIAL: Stands = { trial: { results: RESULTS } };

/** How a person puts an agent into the team or out of it. */
function usePlacingItems(line: Line, title: string, decides: boolean): (MenuItem & { does: () => void })[] {
  const { place } = usePlacing(line, title);
  if (!decides || line.approved === undefined) return [];
  if (line.stands === "out") return [{ id: "back", name: "Take it back into the team", sign: "tick", does: () => place("team") }];
  return [
    ...(line.trial ? [] : [{ id: "trial", name: "Put it on trial", says: "Its next five results wait for a yes", sign: "clock" as const, does: () => place(ON_TRIAL) }]),
    { id: "out", name: "Let it go", says: "It gets no work and reads nothing here. All that it wrote stays", sign: "close", does: () => place("out") },
  ];
}

/** What one seldom does with an agent is in "···", as in the design. */
function Tools({ line, title }: { line: Line; title: string }) {
  const { me } = useSpace();
  const button = useRef<HTMLButtonElement>(null);
  const begin = useNewWork();
  const decides = me.role === "approve" || me.role === "manage";
  const placing = usePlacingItems(line, title, decides);
  const work: MenuItem & { does: () => void } = { id: "work", name: "Give work", says: `To ${nameOf(line.agent)}`, sign: "people", isLeading: true, does: () => begin({ who: line.agent }) };
  const { go } = useGoing();
  const isStarted = isInTeam(line) && line.heard_at !== undefined && line.seat.window && me.role !== "read";
  const back: MenuItem & { does: () => void } = { id: "return", name: "Bring it back", says: "In a new window, with the work that it began", sign: "window", does: () => go(`/${line.agent}?back`) };
  const more = [...(decides && takesWork(line) ? [work] : []), ...(isStarted ? [back] : []), ...placing];
  return (
    <>
      <Star place={line.agent} />
      <Versions place={line.agent} addressOf={(version) => `/w/${line.agent}?v=${version}`} />
      {more.length ? <PageMenu button={button} more={more.map(({ does: _, ...item }) => item)} onMore={(id) => more.find((one) => one.id === id)?.does()} /> : <span className="ib" />}
    </>
  );
}

function About({ one, line, title, hasAdmin, isBack }: { one: One; line: Line; title: string; hasAdmin: boolean; isBack: boolean }) {
  const { me } = useSpace();
  const decides = me.role === "approve" || me.role === "manage";
  const isIn = isInTeam(line);
  const wasHere = line.heard_at !== undefined;
  const mayStart = isIn && me.role !== "read";
  const { value: start, why } = useAnswer<StartText>(mayStart ? startOf(line.agent) : null);
  const journal = useAnswer<Journal>(journalOf(line.agent, null, ACTS));
  const isQuiet = mayStart && wasHere && line.quiet && line.seat.window;
  const owner = one.works?.owner;
  const { works, ...rest } = one;
  // Whoever holds a task and was not heard for long does not work now.
  const isBusy = works !== undefined && works.works.length > 0 && !line.quiet && isIn;
  return (
    <div className="one-agent">
      <div id="strip">
        <p className="soft">
          {/* What it works on has a part of its own below. */}
          {isBusy ? (
            <span className="run">
              <i />
              works now
            </span>
          ) : (
            <Standing one={rest} hasAdmin={hasAdmin} />
          )}
        </p>
      </div>
      {isBack && mayStart && line.seat.window ? <Back agent={line.agent} program={programOf(line)?.name} /> : isQuiet && <Away agent={line.agent} />}
      {line.trial && line.stands !== "out" && <Trial line={line} title={title} trial={line.trial} decides={decides} />}
      <Waits line={line} decides={decides} />
      <Properties all={propertiesOf(line, owner)} />
      {!wasHere && mayStart && (
        <Part name="Start it">
          {!line.seat.window && <p className="soft">It needs no window of its own. Another agent at work, such as admin, lets it answer beside itself.</p>}
          {start ? (
            <>
              <p className="soft">Paste this into a new window of your program for agents, on any computer. There is no key in it.</p>
              <Paste text={start.text} name={`The text for ${nameOf(line.agent)}`} />
            </>
          ) : (
            <Waiting why={why} />
          )}
        </Part>
      )}
      <div className="tiptap">
        <Handbook line={line} title={title} />
        <div className="panel">
          <WorksOn agent={line.agent} works={works} isOut={line.stands === "out"} />
          <Part name={`Where ${title} works`}>
            <Row look={LOOKS.space} name={me.title} to="/pages" says={line.seat.place} />
          </Part>
          <ItsSpace agent={line.agent} />
          <Wrote journal={journal.value} />
          <ItsFolder line={line} title={title} />
          {wasHere && mayStart && (
            <Part name={decides && takesWork(line) ? "Give it work, or start it" : "Start it"}>
              {decides && takesWork(line) && <Give agent={line.agent} />}
              <details>
                <summary>Start it on a computer</summary>
                {start ? (
                  <p className="code" tabIndex={0} role="group" aria-label={`The text for ${nameOf(line.agent)}`}>
                    {start.text}
                  </p>
                ) : (
                  <Waiting why={why} />
                )}
                <p className="soft">Paste it into Claude Code, or another agent program. The whole folder comes along. It can run on more than one computer, and all of them share the folder.</p>
              </details>
            </Part>
          )}
        </div>
        <Did name={line.agent} journal={journal.value} why={journal.why} />
      </div>
    </div>
  );
}

/** One of several things in a part. All of it can be pressed. */
function Row({ look, name, to, says, at, beside }: { look: Look; name: string; to: string; says?: string; at?: string; beside?: string }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a className="ln" href={href} onClick={onOpen}>
      <Tile look={look} />
      <b>
        <bdi>{name}</bdi>
      </b>
      <span className="x">{says}</span>
      {at && <When at={at} />}
      {beside && <span className="soft r">{beside}</span>}
    </a>
  );
}

const When = ({ at, place }: { at: string; place?: string }) => (
  <span className="soft r">
    <time dateTime={at}>{`${place ? `${place}, ` : ""}${ago(Date.parse(at), Date.now())}`}</time>
  </span>
);

function Give({ agent }: { agent: string }) {
  const begin = useNewWork();
  return (
    <div className="acts">
      <button type="button" className="line" onClick={() => begin({ who: agent })}>
        Give it work
      </button>
    </div>
  );
}

function Part({ name, children }: { name: string; children: ReactNode }) {
  return (
    <section aria-label={name}>
      <h2>{name}</h2>
      {children}
    </section>
  );
}

/** A handbook that waits for a yes. Until then the one before it counts. */
function Waits({ line: { agent, approved, waits, stands }, decides }: { line: Line; decides: boolean }) {
  const { href, onOpen } = useGoing().link(`/w/${agent}`);
  if (waits === undefined || stands === "out") return null;
  return (
    <Note
      action={
        <a className="button line" href={href} onClick={onOpen}>
          {decides ? "Read it and decide" : "Read it"}
        </a>
      }
    >
      {approved === undefined ? "Nobody said yes to this agent yet. Is its handbook right?" : "A new version of its handbook waits for a yes. Until then the old one counts."}
    </Note>
  );
}

/** Says how an agent stands from now on. That happens at once, and the sentence about it has the way back. */
function usePlacing({ agent }: Line, title: string): { isSending: boolean; place: (stands: Stands) => void } {
  const space = useSpace();
  const { say, tell } = useTelling();
  const { go } = useGoing();
  const [isSending, setSending] = useState(false);
  const old = [AGENTS, AT_WORK, TODAY];
  const words = (stands: Stands): string => (stands === "out" ? `${title} is not in the team. It gets no work and reads nothing here.` : stands === "team" ? `${title} is in the team. Its results need no yes of their own.` : `${title} is on trial. Its next ${stands.trial.results} results wait for a yes.`);
  /** Someone may have decided otherwise before the way back is pressed, and then nothing is undone. */
  const back = async (done: number | undefined, wasOut: boolean) => {
    const meanwhile = () => {
      for (const question of old) space.answers.again(question);
      tell(`Someone decided about ${title} meanwhile. Nothing was undone.`);
    };
    try {
      // The server puts back what was decided before, and the good results of a trial count on.
      const { stands } = await space.act<Line>("/v1/do/member.place", { agent, undo: done }, old);
      // It has no way back of its own: the undo is the newest decision now, and to undo that would bring the first one back.
      say({ says: words(stands) });
      if (wasOut) go(`/${agent}`);
    } catch (error) {
      if (error instanceof Refusal && error.code === "conflict") return meanwhile();
      tell(whyOf(error));
    }
  };
  const place = async (stands: Stands) => {
    if (isSending) return;
    setSending(true);
    try {
      const { decided } = await space.act<Line>("/v1/do/member.place", { agent, stands }, old);
      say({ says: words(stands), undo: () => void back(decided, stands === "out") });
      // What was pressed is gone now, and the keyboard would go with it.
      if (stands === "out") go("/people");
      else toPage();
    } catch (error) {
      tell(whyOf(error));
    }
    setSending(false);
  };
  return { isSending, place: (stands) => void place(stands) };
}

function Trial({ line, title, trial: { good, results, sent_back: back = 0, decide = false }, decides }: { line: Line; title: string; trial: NonNullable<Line["trial"]>; decides: boolean }) {
  const { isSending, place } = usePlacing(line, title);
  const isAsked = decide && decides;
  return (
    // It opens by itself when a person has to decide. Before that, a press opens it.
    <div id="try">
      <details key={String(isAsked)} className="join" open={isAsked}>
        <summary>
          <bdi>{title}</bdi> is on trial <span className="soft">{`${good} of ${results} good`}</span>
        </summary>
        <p className="soft">
          {isAsked ? "You have read enough to decide." : "Each of its results waits for a yes."}
          {back > 0 && ` ${back} went back to it.`}
        </p>
        {decides && (
          <div className="acts">
            <Button kind={decide ? "main" : "line"} disabled={isSending} onClick={() => place("team")}>
              Take it into the team
            </Button>
            {decide && (
              <Button disabled={isSending} onClick={() => place(ON_TRIAL)}>
                Read five more
              </Button>
            )}
            <Button kind="quiet" disabled={isSending} onClick={() => place("out")}>
              Do not take it in
            </Button>
          </div>
        )}
      </details>
    </div>
  );
}

/** What it is for, as the text of the page. What counts is read here, and what waits is read where a person decides on it. */
function Handbook({ line, title }: { line: Line; title: string }) {
  const version = line.approved ?? line.waits;
  const { value, why } = useAnswer<TextFile>(version === undefined ? null : fileOf(line.agent, version, "AGENTS.md"));
  return (
    <section aria-label="Handbook">
      {version === undefined ? (
        <p className="soft">It has no handbook. An agent with a login and no folder was made by hand.</p>
      ) : !value ? (
        <Waiting why={why} />
      ) : (
        <div className="handbook">
          <Reading file={value} without={title} />
        </div>
      )}
    </section>
  );
}

/** One that was let go can still hold a task, and then nobody else does it. */
function WorksOn({ agent, works, isOut }: { agent: string; works: AtWork["agents"][number] | undefined; isOut: boolean }) {
  const { answers } = useSpace();
  const { value } = useAnswer<RunList>(GOING_ON);
  const runs = value?.runs ?? [];
  const pages = [...new Set(runs.flatMap((one) => followed(one) ?? []))];
  const stepsNow = (id: string) => answers.read(stepsWith(id)).answer?.value as PageSteps | undefined;
  // Work whose page has newer steps by now goes on with those that it began with.
  const before = ({ key, version }: RunLine["playbook"]) => keptSteps(key, version);
  const older = runs.filter((one) => {
    const page = followed(one);
    const now = page === undefined ? undefined : stepsNow(page);
    return now !== undefined && now.approved?.version !== one.playbook.version;
  });
  useWatching([...new Set([...pages.map(stepsWith), ...older.map(({ playbook }) => before(playbook))])]);
  const keptBy = (playbook: RunLine["playbook"]) => (answers.read(before(playbook)).answer?.value as { value: { _steps?: PageStepsRead } } | undefined)?.value._steps;
  const turns = worksFor(agent, runs, stepsNow, keptBy);
  const tasks = [...(works?.works ?? [])];
  // The task of a step is the same work once more.
  for (const { isOwn, doing } of turns) {
    const at = isOwn ? tasks.findIndex(({ title }) => title === doing) : -1;
    if (at >= 0) tasks.splice(at, 1);
  }
  if (!tasks.length && !turns.length) return null;
  const further = works ? works.works_total - works.works.length : 0;
  return (
    <Part name={isOut ? "Still holds" : "Works on now"}>
      {turns.map(({ run, name, to, says, at }) => (
        <Row key={run} look={WORK} name={name} to={to} says={says} beside={at} />
      ))}
      {tasks.map(({ task, title }) => (
        <TaskRow key={task} task={task} title={title} />
      ))}
      {further > 0 && <p className="soft">{`And ${further} more.`}</p>}
    </Part>
  );
}

/** Work of one step, and of a second one if a person has to say yes to it. */
function TaskRow({ task, title }: { task: string; title: string }) {
  const { value } = useAnswer<TaskStory>(taskOf(task));
  return <Row look={LOOKS.tasks} name={plainTitle(title)} to={taskAddress(task)} {...(value?.task.needs_yes && { beside: "step 1 of 2" })} />;
}

function Wrote({ journal }: { journal: Journal | undefined }) {
  const made = madeIn(journal?.entries ?? []);
  if (!made.length) return null;
  return (
    <Part name="What it made">
      {made.slice(0, SHOWN).map(({ key, name, to, where, at }) => (
        <Row key={key} look={lookOf(key, {})} name={name} to={to} says={where} at={at} />
      ))}
      {/* Of a journal that goes on nobody knows here how many more there are. */}
      {made.length > SHOWN && <p className="soft">{journal?.next ? "There are more in the journal." : `And ${made.length - SHOWN} more.`}</p>}
    </Part>
  );
}

const LEAVE: Record<string, string> = { no: "no", asks: "asks first", alone: "alone" };

/** What it brings to work. The server does not say yet which skills lie in it, so all of its files are one press away. */
function ItsFolder({ line: { agent, approved, waits, seat }, title }: { line: Line; title: string }) {
  const { link } = useGoing();
  const { value } = useAnswer<Tips>(tipsOf(""));
  const knows = value?.tips.filter(({ by, reach }) => by === agent && reach !== "retired");
  const tools = Object.entries(seat.tools);
  const version = approved ?? waits;
  const files = version === undefined ? undefined : link(`/w/${agent}?v=${version}`);
  return (
    <Part name="Its folder">
      <p className="soft">Goes with it to every computer where it works, and grows with the work.</p>
      <Fold sign="book" name="Handbook" sum="this page" beside={version === undefined ? "none" : `version ${version}`}>
        <p className="soft">
          Its role, how it works, and what it may decide. It stands on this page. Only a person changes what counts.{" "}
          {files && (
            <a href={files.href} onClick={files.onOpen}>
              All files of its folder
            </a>
          )}
        </p>
      </Fold>
      <Fold sign="bulb" name="Knowledge" sum={knows?.map(({ tip }) => tip.title).join(", ") ?? ""} beside={knows ? String(knows.length || "none yet") : ""}>
        {knows?.map(({ key, version, tip }) => (
          <Row key={key} look={LOOKS.tips} name={tip.title} to={`/w/${key}?v=${version}`} says={tip.do} />
        ))}
        <p className="soft">
          <bdi>{title}</bdi> writes this itself while it works. It never counts more than a handbook.
        </p>
      </Fold>
      <Fold sign="key" name="Tools" sum={tools.map(([tool, leave]) => `${tool}: ${LEAVE[leave] ?? leave}`).join(", ")} beside={String(tools.length || "none")}>
        {tools.length > 0 && (
          <ul className="tools" aria-label="Tools">
            {tools.map(([tool, leave]) => (
              <li key={tool}>
                <bdi>{tool}</bdi>: <bdi>{LEAVE[leave] ?? leave}</bdi>
              </li>
            ))}
          </ul>
        )}
        <p className="soft">
          {tools.length
            ? "Only a person gives or takes away a tool. For the agent this is an instruction and no lock. With our plugin, Claude Code also refuses what is set to no. Without the plugin, nothing reminds it."
            : "Its handbook says nothing about tools on its computer."}
        </p>
      </Fold>
    </Part>
  );
}

/** One thing in the folder, which opens on a press. */
function Fold({ sign, name, sum, beside, children }: { sign: SignName; name: string; sum: string; beside: string; children: ReactNode }) {
  const [isOpen, setOpen] = useState(false);
  return (
    <div className="fo">
      <button type="button" className="ln" aria-expanded={isOpen} onClick={() => setOpen(!isOpen)}>
        <Sign name={sign} />
        <b>{name}</b>
        <span className="x soft">{!isOpen && sum}</span>
        <span className="soft r">{beside}</span>
      </button>
      {isOpen && <div className="fi">{children}</div>}
    </div>
  );
}

function Did({ name, journal, why }: { name: string; journal: Journal | undefined; why: unknown }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const rows = rowsOf(journal?.entries ?? [], me.name, !journal?.next);
  const all = link(`/journal?${new URLSearchParams({ by: name })}`);
  return (
    <section aria-label="Working journal">
      <h2 className="size-3">Working journal</h2>
      <div className="panel">
        {!journal && <Waiting why={why} />}
        {journal && rows.length === 0 && <p className="soft">Nothing written yet.</p>}
        {rows.slice(0, SHOWN).map(({ id, kind, sentence, place, at, to, says }) => {
          const { href, onOpen } = link(to);
          return (
            <a key={id} className="ln" href={href} onClick={onOpen}>
              <Label tone={TONES[kind]}>{kind}</Label>
              <span className="x">
                {inOneLine(withoutWho(sentence, name))}
                {says.map((words, turn) => (
                  <span key={turn} className="w soft">
                    <bdi>{words}</bdi>
                  </span>
                ))}
              </span>
              <When at={at} place={place} />
            </a>
          );
        })}
        {(rows.length > SHOWN || journal?.next) && (
          <a className="more" href={all.href} onClick={all.onOpen}>
            Show all in the journal
          </a>
        )}
      </div>
    </section>
  );
}
