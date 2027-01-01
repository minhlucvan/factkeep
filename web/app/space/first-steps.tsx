import { useEffect, useRef, useState, type ReactNode } from "react";

import { areStepsHidden, hideSteps } from "../../client/kept.ts";
import type { Agents, AgentSetup, Beginning } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Sign } from "../../design/signs.tsx";
import { Steps, type Step } from "../../design/steps.tsx";
import { Standing, useEveryone, type One } from "../people/index.tsx";
import { AGENTS, AT_WORK, BEGINNING, setupOf } from "../questions.ts";
import { Handing } from "../handing.tsx";
import { toPage } from "../heights.ts";
import { To } from "../link.tsx";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { lastPart, many, nameOf, setupAddress } from "../words.ts";
import { usePersonalSpace } from "../frame/index.tsx";

const ADMIN = "agents/admin";
/** That an agent came in is no change of a page, so nobody tells it. As long as the steps are there, they are asked again. */
const LOOK_AGAIN = 4_000;
/** So many agents stand in the last step. All of them have a page of their own. */
const MOST = 8;

type Agent = Agents["agents"][number];

/** What is done in a new space, and what comes next. An older space, and someone who may not say yes, gets nothing. */
export function FirstSteps() {
  const { me } = useSpace();
  const { place } = useGoing();
  const [isHidden, setHidden] = useState(() => areStepsHidden(place.before));
  const personal = usePersonalSpace();
  if (me.role !== "approve" && me.role !== "manage") return null;
  // A personal space has no setup to do. The full steps stay for a team or an agent space.
  if (personal !== false) return null;
  const hide = () => {
    hideSteps(place.before);
    setHidden(true);
    toPage();
  };
  return <Asked isHidden={isHidden} onHide={hide} />;
}

function Asked({ isHidden, onHide }: { isHidden: boolean; onHide: () => void }) {
  const { answers, me } = useSpace();
  const beginning = useAnswer<Beginning>(BEGINNING).value;
  const known = useAnswer<Agents>(AGENTS).value;
  const isNew = beginning?.is_new === true;
  const folders = beginning?.folders ?? [];
  const all = (known?.agents ?? []).filter((one) => one.stands !== "out" && (one.approved || one.waits));
  const admin = all.find((one) => one.agent === ADMIN);
  const agents = all.filter((one) => one.agent !== ADMIN);
  const isAlone = Boolean(admin?.seat.runs);
  const pages = folders.reduce((sum, one) => sum + one.pages, 0);
  const setup = useAnswer<AgentSetup>(isNew ? setupOf(ADMIN) : null).value;
  // A Mac that is ready was heard already, and still waits for the yes.
  const waitsForYes = setup !== undefined && setup.uses !== null && !setup.runs;
  const done = [!admin || (Boolean(admin.heard_at) && !waitsForYes) || folders.length > 0, folders.some((one) => one.approved), pages > 0, agents.length > 0 && agents.every((one) => needOf(one) === 2)];
  const isKnown = isNew && known !== undefined;
  const isLeft = isKnown && !isHidden && !done.every(Boolean);

  useEffect(() => {
    if (!isLeft) return;
    const timer = setInterval(() => {
      if (document.hidden) return;
      for (const question of [BEGINNING, AGENTS, AT_WORK, setupOf(ADMIN)]) answers.again(question);
    }, LOOK_AGAIN);
    return () => clearInterval(timer);
  }, [isLeft, answers]);
  // The tick comes while a person looks at something else.
  const { say } = useTelling();
  const isIn = known && done[0];
  const wasIn = useRef(isIn);
  useEffect(() => {
    if (wasIn.current === false && isIn) say({ says: "admin is in." });
    wasIn.current = isIn;
  }, [isIn, say]);
  if (!isKnown) return null;

  const next = done.indexOf(false);
  const waits = folders.find((one) => !one.approved);
  const state = (at: number): Step["state"] => (done[at] ? "done" : at === next ? "now" : "later");
  const own = agents.filter((one) => one.seat.window).length;
  const steps: Step[] = [
    {
      id: "admin",
      name: "Start admin",
      says: done[0]
        ? admin?.seat.runs
          ? "admin works by itself on your Mac."
          : "admin is in. It works in the folder of your project."
        : "admin keeps this space in order. It works by itself on a Mac of yours, and suggests. You say yes or no.",
      children: !done[0] && (
        <>
          <p>
            <b>The pages that it reads are sent to DeepSeek and worked on there.</b>
          </p>
          <Handing className="acts">
            <Way to={setupAddress(ADMIN)} name="Set up admin" looks="main" />
            <Way to={setupAddress(ADMIN, "window")} name="Let it work in a window of my own" />
          </Handing>
        </>
      ),
    },
    {
      id: "choose",
      name: "Choose what comes in",
      says: done[1]
        ? "You said yes to what admin suggested."
        : waits
          ? "admin looked through your folder and suggests what comes in. Nothing has moved yet."
          : isAlone
            ? "admin works by itself now, and in this way it does not see your folder. To bring one in, let it work in a window of your own. Afterwards you can let it work by itself again."
            : "admin looks through your folder and suggests what comes in.",
      children: !done[1] && (waits ? <Way to={`/w/${waits.key}`} name="Read what comes in" looks="main" /> : isAlone && <Way to={setupAddress(ADMIN, "window")} name="Let it work in a window of my own" />),
    },
    {
      id: "pages",
      name: "The pages come in",
      says: done[2] ? `${many(pages, "page")}. The folder stays where it is, and the two stay in step.` : "The folder stays where it is. From then on, a change on one side comes to the other.",
    },
    {
      id: "agents",
      name: "Meet your agents",
      says: agents.length
        ? `There is a handbook for ${agents.length === 1 ? "one agent" : `each of ${agents.length} agents`}. ${["None needs", "One needs", "Two need", "Three need"][own] ?? `${own} need`} a window of ${own > 1 ? "their" : "its"} own.`
        : <>A researcher, a writer and a builder wait in the <To to="/marketplace">marketplace</To>.</>,
      children: agents.length > 0 && <Mates agents={agents} />,
    },
  ].map((step, at) => ({ ...step, state: state(at), children: state(at) === "later" ? null : step.children }));
  if (next < 0) return <SetUp title={me.title} steps={steps} folder={folders[0]?.key ?? ""} pages={pages} />;
  if (isHidden) return null;
  return (
    <Steps name={`Set up ${me.title}`} all={steps}>
      <p className="hide">
        <Button kind="quiet" onClick={onHide}>
          Hide these steps
        </Button>
      </p>
    </Steps>
  );
}

/** What is left when all is done: one line, and the steps behind it. */
function SetUp({ title, steps, folder, pages }: { title: string; steps: readonly Step[]; folder: string; pages: number }) {
  const [isShown, setShown] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  // Each of the two buttons takes the place of the other, and the keyboard goes with it.
  const wasShown = useRef(isShown);
  useEffect(() => {
    if (wasShown.current !== isShown) button.current?.focus();
    wasShown.current = isShown;
  }, [isShown]);
  return isShown ? (
    <Steps name={`Set up ${title}`} all={steps}>
      <p className="hide">
        <Button ref={button} kind="quiet" onClick={() => setShown(false)}>
          Hide this
        </Button>
      </p>
    </Steps>
  ) : (
    <p className="soft set-up">
      <span>
        <Sign name="folder" />
        In step with the folder{" "}
        <strong>
          <bdi>{lastPart(folder)}</bdi>
        </strong>
        , {many(pages, "page")}. A change on one side comes to the other.
      </span>
      <button ref={button} type="button" onClick={() => setShown(true)}>
        How it was set up
      </button>
    </p>
  );
}

function Way({ to, name, of, looks }: { to: string; name: string; of?: string; looks?: "main" | "line" }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a className={looks && `button ${looks}`} href={href} onClick={onOpen} aria-label={of && `${name}, ${of}`}>
      {name}
    </a>
  );
}

/** What an agent needs from a person: 0 is a yes, 1 is a start, 2 is nothing. */
const needOf = (one: Agent): 0 | 1 | 2 => (!one.approved ? 0 : one.seat.window && !one.heard_at ? 1 : 2);

/** Each agent once. Its row goes on: read it, start it, and then what it does. Whoever needs a person stands first. */
function Mates({ agents }: { agents: readonly Agent[] }) {
  const { all, hasAdmin } = useEveryone();
  if (!all) return null;
  const about = new Map(all.map((one) => [one.name, one]));
  const shown = [...agents].sort((one, two) => needOf(one) - needOf(two)).slice(0, MOST);
  const helpers = agents.filter((one) => one.approved && !one.seat.window);
  return (
    <>
      <ul className="mates">
        {shown.map((one) => (
          <li key={one.agent}>
            <strong>
              <Way to={`/${one.agent}`} name={nameOf(one.agent)} />
            </strong>
            <bdi className="soft">{one.job}</bdi>
            <span>
              <Next one={one} about={about.get(one.agent)} hasAdmin={hasAdmin} />
            </span>
          </li>
        ))}
      </ul>
      {agents.length > shown.length && (
        <p className="more-mates">
          <Way to="/people" name={`All ${agents.length}`} />
        </p>
      )}
      {helpers.length > 0 && <p className="soft">{`${helpers.length > 3 ? helpers.length : new Intl.ListFormat("en-GB").format(helpers.map(({ agent }) => nameOf(agent)))} ${helpers.length === 1 ? "needs" : "need"} no window: admin starts ${helpers.length === 1 ? "it" : "them"} when there is a question.`}</p>}
    </>
  );
}

function Next({ one, about, hasAdmin }: { one: Agent; about: One | undefined; hasAdmin: boolean }): ReactNode {
  const need = needOf(one);
  if (need === 0) return <Way to={`/w/${one.agent}`} name="Read its handbook" of={nameOf(one.agent)} looks="main" />;
  if (need === 1) return <Way to={`/${one.agent}`} name="Start it" of={nameOf(one.agent)} looks="line" />;
  return about && <Standing one={about} hasAdmin={hasAdmin} />;
}
