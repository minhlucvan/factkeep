import { useRef, useState } from "react";

import type { Agents, Messages, Saying, Work } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import type { MenuItem } from "../../design/menu.tsx";
import { Note } from "../../design/note.tsx";
import { Properties } from "../../design/properties.tsx";
import { Sign } from "../../design/signs.tsx";
import { Page, PageMenu, Star, Versions } from "../frame/index.tsx";
import { To } from "../link.tsx";
import type { One } from "../people/index.tsx";
import { harnessOf, messagesOf, workOf } from "../questions.ts";
import { useNewWork } from "../new-work.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { nameOf, sentence, setupAddress } from "../words.ts";
import { isHalted, isOff, isPlace, limitsOf, notYet, pageAddressOf, placeAddress, standOf, TABS, tokensOf, unreadIn, useAskingAgain, useJob, whyStopped, type BroughtPage, type Harnessed, type Stand, type TabId } from "../harness/index.ts";
import { whenAsks } from "../when-asks.ts";
import { propertiesOf, useFace } from "./face.tsx";
import { LastAnswers, useAsked } from "./found.tsx";
import { AgentSpace, InItsSpace, ItsJournal } from "./space.tsx";
import { State, Tokens } from "./state.tsx";
import { Inbox, Outbox, useSaying } from "./talking.tsx";
import "./harness.css";

type Line = Agents["agents"][number];
/** What an agent does right now is asked again so often, in milliseconds. */
const LOOKS_AGAIN = 4_000;

/** On a phone the tabs are wider than the page, and the open one has to be in sight. */
const intoView = (tab: HTMLElement | null) => tab?.scrollIntoView({ block: "nearest", inline: "nearest" });

type Own = { one: One; line: Line; harnessed: Harnessed; page: BroughtPage; decides: boolean; placing: readonly (MenuItem & { does: () => void })[] };

/** An agent that a plugin runs. Its own page says how it is, and its space is the folder that it works with. */
export function DeepAgent({ query, ...own }: Own & { query: URLSearchParams }) {
  const at = query.get("at");
  const agent = own.line.agent;
  if (isPlace(at)) return <AgentSpace key={at} {...own} agent={agent} at={at} query={query} />;
  return <Its key={agent} {...own} tab={TABS.find(({ id }) => id === at)?.id ?? "inbox"} />;
}

function Its({ one, line, harnessed: listed, page, decides, placing, tab }: Own & { tab: TabId }) {
  const { agent } = line;
  const name = nameOf(agent);
  const { me } = useSpace();
  const { link } = useGoing();
  useAskingAgain([workOf(agent), harnessOf(page.bundle)], LOOKS_AGAIN);
  const talk = useAnswer<Messages>(messagesOf(agent));
  const work = useAnswer<Work>(workOf(agent));
  // The newest of the two answers counts, and a message says at once that an agent is halted.
  const { halted: _, ...rest } = listed;
  const halted = talk.value ? talk.value.halted : listed.halted;
  const harnessed: Harnessed = { ...rest, ...(halted && { halted }), work: work.value ?? listed.work };
  const stand = standOf(harnessed, me.name, Date.now());
  const job = useJob(harnessed, stand);
  const open = notYet(harnessed, Date.now());
  const { isSending, say } = useSaying(agent, [harnessOf(page.bundle), workOf(agent)]);
  const unread = unreadIn(talk.value?.messages ?? [], agent);
  const mayWork = me.role !== "read";
  const space = link(placeAddress(agent, "space"));
  const face = useFace(line);
  return (
    <Page
      {...face}
      title={name}
      way={[{ name: page.title, to: pageAddressOf(page) }]}
      tools={<Tools agent={agent} stand={stand} computer={harnessed.work.computer} decides={decides} placing={placing} onSay={say} />}
      heading={
        <div className="deep-head">
          <h1 id="title">
            <bdi>{name}</bdi>
          </h1>
          <div className="acts">
            {mayWork && <Halting stand={stand} needsWord={halted !== undefined} isSending={isSending} onSay={say} />}
            {decides && line.seat.place === "writes" && <Give agent={agent} isMain={!open && !isHalted(stand)} />}
            <a className="button line" href={space.href} onClick={space.onOpen}>
              <Sign name="folder" />
              Open its space
            </a>
          </div>
        </div>
      }
    >
      <div className="of-agent">
        <p className="deep-state soft">
          <State stand={stand} />
          {harnessed.work.computer && <bdi>{harnessed.work.computer}</bdi>}
          <span>{harnessed.work.uses ? `${tokensOf(harnessed.work.uses).words} tokens today` : "Tokens of today are not known yet"}</span>
        </p>
        <Properties all={propertiesOf(line, one.works?.owner)} />
        {open && (
          <Note>
            <b>{name} has not stopped yet.</b> {open}.
          </Note>
        )}
        {stand.is === "itself" && (
          <Note>
            <b>{name} stopped by itself.</b> <bdi>{whyStopped(harnessed, Date.now())}</bdi>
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
        <nav className="deep-tabs" aria-label={`About ${name}`}>
          {TABS.map(({ id, name: called }) => {
            const { href, onOpen } = link(placeAddress(agent, id), "beside");
            return (
              <a key={id} href={href} onClick={onOpen} aria-current={id === tab || undefined} ref={id === tab ? intoView : undefined}>
                {called}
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
        {tab === "inbox" && <Inbox agent={agent} stand={stand} talk={talk.value} why={talk.why} line={harnessed} work={job} onSay={say} isSending={isSending} />}
        {tab === "outbox" && <Outbox agent={agent} talk={talk.value} why={talk.why} />}
        {tab === "overview" && <Overview one={one} line={line} harnessed={harnessed} page={page} job={job} />}
        {tab === "starts" && <Starts agent={agent} takes={line.seat.place === "writes"} />}
        {tab === "rights" && <Rights line={line} harnessed={harnessed} />}
      </div>
    </Page>
  );
}

type Says = (says: Saying) => Promise<boolean>;

/** The one button that ends its work, or lets it go on. */
function Halting({ stand, needsWord, isSending, onSay }: { stand: Stand; needsWord: boolean; isSending: boolean; onSay: Says }) {
  if (stand.is === "stopping" || stand.is === "closing")
    return (
      <button type="button" className="button line stops" disabled>
        <Sign name="stop" />
        Stopping
      </button>
    );
  if (stand.is === "stopped" || (stand.is === "itself" && needsWord))
    return (
      <Button kind="main" disabled={isSending} onClick={() => void onSay({ go_on: {} })}>
        Let it go on
      </Button>
    );
  if (stand.is !== "work" && stand.is !== "ready" && stand.is !== "away") return null;
  return (
    <button type="button" className="button line stops" disabled={isSending} title="It ends all that it started, and gives its task back" onClick={() => void onSay({ stop: {} })}>
      <Sign name="stop" />
      Stop
    </button>
  );
}

function Give({ agent, isMain }: { agent: string; isMain: boolean }) {
  const begin = useNewWork();
  return (
    <Button kind={isMain ? "main" : "line"} onClick={() => begin({ who: agent })}>
      Give work
    </Button>
  );
}

function Tools({ agent, stand, computer, decides, placing, onSay }: { agent: string; stand: Stand; computer: string | undefined; decides: boolean; placing: Own["placing"]; onSay: Says }) {
  const button = useRef<HTMLButtonElement>(null);
  const [isAsking, setAsking] = useState(false);
  const name = nameOf(agent);
  const items = [...placing, ...(decides && !isOff(stand) ? [{ id: "off", name: "Turn off", says: "Only somebody at its computer turns it on again", sign: "stop" as const, isLeading: true, does: () => setAsking(true) }] : [])];
  return (
    <>
      <Star place={agent} />
      <Versions place={agent} addressOf={(version) => `/w/${agent}?v=${version}`} />
      {items.length > 0 && <PageMenu button={button} more={items.map(({ does: _, ...item }) => item)} onMore={(id) => items.find((one) => one.id === id)?.does()} />}
      <Dialog back={button} name={`Turn ${name} off?`} isOpen={isAsking} onOpen={setAsking}>
        <p>
          It ends all that it started and gives its task back. You cannot turn it on from here: somebody has to do that at {computer ? <>“<bdi>{computer}</bdi>”</> : "its computer"}.
        </p>
        <div className="acts deep-ask">
          <button type="button" className="button line stops" onClick={() => void onSay({ off: {} }).then(() => setAsking(false))}>
            Turn it off
          </button>
          <Button onClick={() => setAsking(false)}>Leave it on</Button>
        </div>
      </Dialog>
    </>
  );
}

function Overview({ one, line, harnessed, page, job }: Omit<Own, "decides" | "placing"> & { job: ReturnType<typeof useJob> }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const to = job?.task && link(`/t/${job.task.slice("sys/tasks/".length)}`);
  return (
    <>
      <LastAnswers agent={line.agent} mayAsk={me.role !== "read"} />
      {job && (
        <section aria-label="Works on">
          <h2>Works on</h2>
          <p>
            {to ? (
              <a href={to.href} onClick={to.onOpen}>
                <bdi>{job.name}</bdi>
              </a>
            ) : (
              job.name
            )}
          </p>
        </section>
      )}
      <section aria-label="Lately">
        <h2>Lately</h2>
        <ItsJournal agent={line.agent} most={3} />
      </section>
      <section aria-label="What it is">
        <h2>What it is</h2>
        {line.job && (
          <p>
            <bdi>{line.job}</bdi>
          </p>
        )}
        <InItsSpace agent={line.agent} one={one} line={line} harnessed={harnessed} page={page} />
      </section>
    </>
  );
}

function Starts({ agent, takes }: { agent: string; takes: boolean }) {
  const name = nameOf(agent);
  const asked = useAsked(agent).flatMap(({ starts }) => starts);
  return (
    <>
      <p>It starts only while its computer is on. What it does then stands in its handbook.</p>
      <dl className="limits">
        {asked.map(({ name: one, how, stopped }) => (
          <div key={one}>
            <dt>{whenAsks(how)}</dt>
            <dd>
              <bdi>{stopped ? `Stopped. ${sentence(stopped.why)}` : how.question}</bdi>
            </dd>
          </div>
        ))}
        <div>
          <dt>When somebody writes to it</dt>
          <dd>it reads that and answers</dd>
        </div>
        {takes && (
          <div>
            <dt>When a task for it is ready</dt>
            <dd>it takes the task, if its computer allows it to take tasks</dd>
          </div>
        )}
      </dl>
      <p className="soft">After a stop, {name} starts only when somebody writes to it or lets it go on.</p>
    </>
  );
}

const LEAVE: Record<string, string> = { no: "no", asks: "asks first", alone: "alone" };

function Rights({ line: { seat }, harnessed }: { line: Line; harnessed: Harnessed }) {
  const { me } = useSpace();
  const { uses, computer } = harnessed.work;
  return (
    <>
      <dl className="limits">
        <div>
          <dt>
            <bdi>{me.title}</bdi>
          </dt>
          <dd>{seat.place}</dd>
        </div>
        {Object.entries(seat.tools).map(([tool, leave]) => (
          <div key={tool}>
            <dt>
              <bdi>{tool}</bdi>
            </dt>
            <dd>{LEAVE[leave] ?? leave}</dd>
          </div>
        ))}
      </dl>
      <section aria-label="Limits">
        <h2>Limits</h2>
        {uses ? (
          <>
            <p className="soft">Set {computer ? <>on “<bdi>{computer}</bdi>”</> : "at its computer"}. They can only be read here.</p>
            <dl className="limits">
              {limitsOf(uses).map(({ name, value }) => (
                <div key={name}>
                  <dt>{name}</dt>
                  <dd>{value}</dd>
                </div>
              ))}
            </dl>
            <p>
              Used today: <Tokens line={harnessed} />
            </p>
          </>
        ) : (
          <p className="soft">Its computer has not told them yet. They are set there, and can only be read here.</p>
        )}
      </section>
    </>
  );
}
