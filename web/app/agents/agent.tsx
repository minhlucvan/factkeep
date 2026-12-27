import { useId, useRef, useState, type ReactNode } from "react";

import type { Agents, AtWork, Journal, Stands, StartText, TextFile } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Label } from "../../design/label.tsx";
import { Lines } from "../../design/line.tsx";
import { Note } from "../../design/note.tsx";
import { Paste } from "../../design/paste.tsx";
import { Properties, type Property } from "../../design/properties.tsx";
import { Page, PageMenu, Star, Versions, Waiting } from "../frame/index.tsx";
import { Act, rowsOf } from "../journal/index.tsx";
import { LOOKS } from "../looks.ts";
import { Standing, useEveryone, type One } from "../people/index.tsx";
import { AGENTS, AT_WORK, fileOf, journalOf, startOf, TODAY } from "../questions.ts";
import { Reading } from "../reading/index.tsx";
import { toPage } from "../heights.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { nameOf, whyOf } from "../words.ts";
import "./agents.css";

type Line = Agents["agents"][number];

/** So many results a person reads before they decide. */
const RESULTS = 5;
/** So many of its last acts stand here. All of them are in the journal. */
const ACTS = 5;

/** One agent. What stands first is what a person has to do with it next. */
export function Agent({ name }: { name: string }) {
  const { all, hasAdmin, why } = useEveryone();
  const one = all?.find((it) => it.name === name);
  const title = one?.works?.title || nameOf(name);
  return (
    <Page look={LOOKS.agent} title={title} way={[{ name: "People and agents", to: "/people" }]} tools={one?.line && <Tools line={one.line} />}>
      {!all ? (
        <Waiting why={why} />
      ) : one?.line ? (
        <About key={name} one={one} line={one.line} title={title} hasAdmin={hasAdmin} />
      ) : (
        <p role="alert">{`There is no agent with the name ${nameOf(name)}.`}</p>
      )}
    </Page>
  );
}

const isInTeam = (line: Line): boolean => line.approved !== undefined && line.stands !== "out";

function Tools({ line }: { line: Line }) {
  const { me } = useSpace();
  const { href, onOpen } = useGoing().link(`/new?${new URLSearchParams({ for: line.agent })}`);
  // One that only sees gets no tasks, and before a yes there is nobody to do one.
  const takesWork = (me.role === "approve" || me.role === "manage") && isInTeam(line) && line.seat.place === "writes";
  return (
    <>
      <Star place={line.agent} />
      <Versions place={line.agent} addressOf={(version) => `/w/${line.agent}?v=${version}`} />
      {takesWork ? <PageMenu more={[{ id: "work", name: "Give work", says: `To ${nameOf(line.agent)}`, sign: "people", href }]} onMore={(_, event) => onOpen(event)} /> : <span className="ib" />}
    </>
  );
}

function About({ one, line, title, hasAdmin }: { one: One; line: Line; title: string; hasAdmin: boolean }) {
  const { me } = useSpace();
  const decides = me.role === "approve" || me.role === "manage";
  const isIn = isInTeam(line);
  const wasHere = line.heard_at !== undefined;
  const { value: start, why } = useAnswer<StartText>(isIn && me.role !== "read" ? startOf(line.agent) : null);
  const starting = isIn && me.role !== "read" && <Starting line={line} text={start?.text} why={why} />;
  const isQuiet = isIn && wasHere && line.quiet && line.seat.window && me.role !== "read";
  const owner = one.works?.owner;
  const { works, ...rest } = one;
  // Whoever holds a task and was not heard for long does not work now.
  const isBusy = works !== undefined && works.works.length > 0 && !line.quiet && line.stands !== "out";
  const properties: Property[] = [
    { id: "kind", name: "Kind", sign: "choice", value: <Label tone="teal">Agent</Label> },
    ...(owner ? [{ id: "owner", name: "Let in by", sign: "person" as const, value: <bdi>{nameOf(owner)}</bdi> }] : []),
  ];
  return (
    <div className="one-agent beside">
      <div className="stands">
        <p>
          {/* What it works on has a part of its own below. */}
          {isBusy ? <span className="running soft">works now</span> : <Standing one={rest} hasAdmin={hasAdmin} />}
          {isQuiet && <span className="soft">Start it again. The text for it is below, and it goes on with the work that waits for it.</span>}
        </p>
      </div>
      {line.trial && line.stands !== "out" && <Trial name={line.agent} title={title} trial={line.trial} decides={decides} />}
      <Waits line={line} decides={decides} />
      <Properties all={properties} />
      {!wasHere && starting}
      <Handbook line={line} title={title} />
      <WorksOn works={one.works} isOut={line.stands === "out"} />
      <Did name={line.agent} />
      <May seat={line.seat} />
      {wasHere && starting}
      {decides && line.approved !== undefined && !line.trial && <Place name={line.agent} title={title} isOut={line.stands === "out"} />}
    </div>
  );
}

function Part({ name, children }: { name: string; children: ReactNode }) {
  const id = useId();
  return (
    <section aria-labelledby={id}>
      <h2 id={id}>{name}</h2>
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

/** Says how an agent stands from now on. What was pressed is gone afterwards, so the keyboard goes to the page. */
function usePlacing(name: string): { isSending: boolean; place: (stands: Stands, words: string) => Promise<void> } {
  const space = useSpace();
  const { say, tell } = useTelling();
  const [isSending, setSending] = useState(false);
  const place = async (stands: Stands, words: string) => {
    setSending(true);
    try {
      await space.act("/v1/do/member.place", { agent: name, stands }, [AGENTS, AT_WORK, TODAY]);
      say({ says: words });
      toPage();
    } catch (error) {
      tell(whyOf(error));
    }
    setSending(false);
  };
  return { isSending, place };
}

const IN_THE_TEAM = "It is in the team. Its results need no yes of their own.";

function Trial({ name, title, trial: { good, results, sent_back: back = 0, decide = false }, decides }: { name: string; title: string; trial: NonNullable<Line["trial"]>; decides: boolean }) {
  const { isSending, place } = usePlacing(name);
  const isAsked = decide && decides;
  return (
    // It opens by itself when a person has to decide. Before that, a press opens it.
    <details key={String(isAsked)} className="trial" open={isAsked}>
      <summary>
        <bdi>{title}</bdi> is on trial <span className="soft">{`${good} of ${results} good`}</span>
      </summary>
      <p className="soft">
        {isAsked ? "You have read enough to decide." : "Each of its results waits for a yes."}
        {back > 0 && ` ${back} went back to it.`}
      </p>
      {decides && (
        <div className="acts">
          <Button kind={decide ? "main" : "line"} disabled={isSending} onClick={() => void place("team", IN_THE_TEAM)}>
            Take it into the team
          </Button>
          {decide && (
            <Button disabled={isSending} onClick={() => void place({ trial: { results: RESULTS } }, "Its next five results wait for a yes.")}>
              Read five more
            </Button>
          )}
          <LetGo name="Do not take it in" title={title} isSending={isSending} onYes={() => void place("out", "It gets no work any more.")} />
        </div>
      )}
    </details>
  );
}

/** What a person can change besides a trial. It stands last, because nobody needs it each day. */
function Place({ name, title, isOut }: { name: string; title: string; isOut: boolean }) {
  const { isSending, place } = usePlacing(name);
  return (
    <div className="acts last">
      {isOut ? (
        <Button kind="quiet" disabled={isSending} onClick={() => void place("team", IN_THE_TEAM)}>
          Take it back into the team
        </Button>
      ) : (
        <>
          <Button kind="quiet" disabled={isSending} onClick={() => void place({ trial: { results: RESULTS } }, "Its next five results wait for a yes.")}>
            Put it on trial
          </Button>
          <LetGo name="Let it go" title={title} isSending={isSending} onYes={() => void place("out", "It gets no work any more.")} />
        </>
      )}
    </div>
  );
}

function LetGo({ name, title, isSending, onYes }: { name: string; title: string; isSending: boolean; onYes: () => void }) {
  const [isOpen, setOpen] = useState(false);
  const isDone = useRef(false);
  const main = useRef(document.getElementById("scroll"));
  const trigger = (
    <Button kind="quiet" disabled={isSending}>
      {name}
    </Button>
  );
  const close = (isYes: boolean) => {
    isDone.current = isYes;
    setOpen(false);
    if (isYes) onYes();
  };
  return (
    <Dialog
      trigger={trigger}
      {...(isDone.current && { back: main })}
      name={`Let ${title} go?`}
      says="It gets no work any more and writes nothing. All that it wrote stays, and you can take it back here."
      isOpen={isOpen}
      onOpen={setOpen}
    >
      <div className="acts">
        <Button kind="main" onClick={() => close(true)}>
          Let it go
        </Button>
        <Button kind="quiet" onClick={() => close(false)}>
          Keep it
        </Button>
      </div>
    </Dialog>
  );
}

/** The text that starts it. It stands open as long as a person has to do that, and closed while the agent is at work. */
function Starting({ line, text, why }: { line: Line; text: string | undefined; why: unknown }) {
  const wasHere = line.heard_at !== undefined;
  const inside = text ? (
    <>
      <p>Paste this into a new window of your program for agents, on any computer. There is no key in it.</p>
      <Paste text={text} name={`The text for ${nameOf(line.agent)}`} />
    </>
  ) : (
    <Waiting why={why} />
  );
  if (!line.seat.window) {
    return (
      <Part name="Start it">
        <p>It needs no window of its own. Another agent at work, such as admin, lets it answer beside itself.</p>
        <details className="again">
          <summary>Give it a window all the same</summary>
          {inside}
        </details>
      </Part>
    );
  }
  if (!wasHere) return <Part name="Start it">{inside}</Part>;
  return (
    <details key={String(line.quiet)} className="again" open={line.quiet}>
      <summary>{line.quiet ? "Start it again" : "Start it in another window"}</summary>
      {inside}
    </details>
  );
}

/** What it is for, as the text of the page. What counts is read here, and what waits is read where a person decides on it. */
function Handbook({ line, title }: { line: Line; title: string }) {
  const version = line.approved ?? line.waits;
  const { value, why } = useAnswer<TextFile>(version === undefined ? null : fileOf(line.agent, version, "AGENTS.md"));
  const files = useGoing().link(`/w/${line.agent}?v=${version}`);
  return (
    <section aria-label="Handbook">
      {version === undefined ? (
        <p className="soft">It has no handbook. An agent with a login and no folder was made by hand.</p>
      ) : !value ? (
        <Waiting why={why} />
      ) : (
        <div className="handbook">
          <Reading file={value} without={title} />
          <p className="soft small">
            <a href={files.href} onClick={files.onOpen}>
              All files of its folder
            </a>
          </p>
        </div>
      )}
    </section>
  );
}

/** One that was let go can still hold a task, and then nobody else does it. */
function WorksOn({ works, isOut }: { works: AtWork["agents"][number] | undefined; isOut: boolean }) {
  const { link } = useGoing();
  if (!works?.works.length) return null;
  return (
    <Part name={isOut ? "Still holds" : "Works on now"}>
      <ul className="works">
        {works.works.map(({ task, title }) => {
          const { href, onOpen } = link(`/t/${task.replace(/^sys\/tasks\//, "")}`);
          return (
            <li key={task}>
              <a href={href} onClick={onOpen}>
                <bdi>{title}</bdi>
              </a>
            </li>
          );
        })}
      </ul>
      {works.works_total > works.works.length && <p className="soft small">{`${works.works.length} of ${works.works_total} are shown.`}</p>}
    </Part>
  );
}

function Did({ name }: { name: string }) {
  const { me } = useSpace();
  const { value } = useAnswer<Journal>(journalOf(name, null, ACTS));
  const { href, onOpen } = useGoing().link(`/journal?${new URLSearchParams({ by: name })}`);
  const rows = rowsOf(value?.entries ?? [], me.name, !value?.next);
  if (!rows.length) return null;
  return (
    <Part name="What it did last">
      <Lines label="What it did last">
        {rows.map((row) => (
          <Act key={row.id} row={row} />
        ))}
      </Lines>
      <p className="soft small">
        <a href={href} onClick={onOpen}>
          All of it in the journal
        </a>
      </p>
    </Part>
  );
}

const PLACE = {
  sees: "Reads, and answers questions. It writes nothing. The server holds it to this.",
  writes: "Reads, does tasks and writes pages. It can never approve anything. The server holds it to this.",
};
const LEAVE: Record<string, string> = { no: "no", asks: "asks a person first", alone: "by itself" };

function May({ seat: { place, tools } }: { seat: Line["seat"] }) {
  const all = Object.entries(tools);
  return (
    <Part name="What it may do">
      <dl className="may">
        <div>
          <dt>Here</dt>
          <dd>{PLACE[place]}</dd>
        </div>
        {all.map(([tool, leave]) => (
          <div key={tool}>
            <dt>
              <bdi>{tool}</bdi>
            </dt>
            <dd>
              <bdi>{LEAVE[leave] ?? leave}</bdi>
            </dd>
          </div>
        ))}
      </dl>
      <p className="soft small">
        {all.length
          ? "For its tools this is an instruction and no lock. With our plugin, Claude Code also refuses what is set to no. Without the plugin, nothing reminds it."
          : "Its handbook says nothing about tools on its computer."}
      </p>
    </Part>
  );
}
