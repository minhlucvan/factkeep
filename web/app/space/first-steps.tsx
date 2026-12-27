import { useEffect, useRef, useState, type ReactNode } from "react";

import { areStepsHidden, hideSteps } from "../../client/kept.ts";
import type { Agents, Beginning, StartText } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Steps, type Step } from "../../design/steps.tsx";
import { AGENTS, BEGINNING } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { many, nameOf } from "../words.ts";
import { LetIn } from "./let-in.tsx";

const ADMIN = "agents/admin";
const START = `/v1/start ${JSON.stringify({ agent: ADMIN })}`;
/** That an agent came in is no change of a page, so nobody tells it. As long as the steps are there, they are asked again. */
const LOOK_AGAIN = 4_000;

type Agent = Agents["agents"][number];

/** What is done in a new space, and what comes next. An older space, and someone who may not say yes, gets nothing. */
export function FirstSteps() {
  const { me } = useSpace();
  const { place } = useGoing();
  const [isHidden, setHidden] = useState(() => areStepsHidden(place.before));
  if (isHidden || (me.role !== "approve" && me.role !== "manage")) return null;
  const hide = () => {
    hideSteps(place.before);
    setHidden(true);
    document.getElementById("main")?.focus();
  };
  return <Asked onHide={hide} />;
}

function Asked({ onHide }: { onHide: () => void }) {
  const { answers, me } = useSpace();
  const beginning = useAnswer<Beginning>(BEGINNING).value;
  const known = useAnswer<Agents>(AGENTS).value;
  const isNew = beginning?.is_new === true;
  const folders = beginning?.folders ?? [];
  const all = (known?.agents ?? []).filter((one) => one.stands !== "out" && (one.approved || one.waits));
  const admin = all.find((one) => one.agent === ADMIN);
  const agents = all.filter((one) => one.agent !== ADMIN);
  const own = agents.filter((one) => one.approved && one.seat.window);
  const helpers = agents.filter((one) => one.approved && !one.seat.window);
  const pages = folders.reduce((sum, one) => sum + one.pages, 0);
  const isMet = agents.length > 0 && agents.every((one) => one.approved);
  const done = [!admin || Boolean(admin.heard_at) || folders.length > 0, folders.some((one) => one.approved), pages > 0, isMet, isMet && own.every((one) => one.heard_at)];
  const isLeft = isNew && known !== undefined && !done.every(Boolean);
  const { value: start } = useAnswer<StartText>(isLeft && !done[0] ? START : null);

  useEffect(() => {
    if (!isLeft) return;
    const timer = setInterval(() => {
      if (document.hidden) return;
      answers.again(BEGINNING);
      answers.again(AGENTS);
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
  if (!isLeft) return null;

  const next = done.indexOf(false);
  const waits = folders.find((one) => !one.approved);
  const state = (at: number): Step["state"] => (done[at] ? "done" : at === next ? "now" : "later");
  const steps: Step[] = [
    {
      id: "admin",
      name: "Start admin",
      says: done[0] ? "admin is in. It works in the folder of your project." : "admin came with the space. Open Claude Code in the folder of your project, and paste this. There is no key in it.",
      children: !done[0] && start && <StartAdmin text={start.text} />,
    },
    {
      id: "choose",
      name: "Choose what comes in",
      says: done[1]
        ? "You said yes to what admin suggested."
        : waits
          ? "admin looked through your folder and suggests what comes in. Nothing has moved yet."
          : "admin looks through your folder and suggests what comes in.",
      children: !done[1] && waits && <Way to={`/w/${waits.key}`} name="Read what comes in" isMain />,
    },
    {
      id: "pages",
      name: "The pages come in",
      says: done[2] ? `${many(pages, "page")}. The folder stays where it is, and the two stay in step.` : "The folder stays where it is. From then on, a change on one side comes to the other.",
    },
    {
      id: "agents",
      name: "Meet your agents",
      says: agents.length ? "admin wrote a handbook for each agent that it found in your folder." : "admin writes a handbook for each agent that it finds in your folder.",
      children: <Mates all={agents} state={(one) => (one.approved ? "You said yes" : <Way to={`/w/${one.agent}`} name="Read its handbook" />)} />,
    },
    {
      id: "start",
      name: "Start them",
      says: "Each of these works in a window of its own.",
      children: (
        <>
          <Mates all={own} state={(one) => (one.heard_at ? "Started" : <Way to={`/${one.agent}`} name="Start it" />)} />
          {helpers.length > 0 && (
            <p className="soft">
              {`${new Intl.ListFormat("en-GB").format(helpers.map(({ agent }) => nameOf(agent)))} ${helpers.length === 1 ? "needs" : "need"} no window: admin starts ${helpers.length === 1 ? "it" : "them"} when there is a question.`}
            </p>
          )}
        </>
      ),
    },
  ].map((step, at) => ({ ...step, state: state(at), children: state(at) === "later" ? null : step.children }));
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

function Way({ to, name, isMain = false }: { to: string; name: string; isMain?: boolean }) {
  const { href, onOpen } = useGoing().link(to);
  return (
    <a className={isMain ? "button main" : undefined} href={href} onClick={onOpen}>
      {name}
    </a>
  );
}

function Mates({ all, state }: { all: readonly Agent[]; state: (one: Agent) => ReactNode }) {
  if (!all.length) return null;
  return (
    <ul className="mates">
      {all.map((one) => (
        <li key={one.agent}>
          <span>
            <strong>
              <Way to={`/${one.agent}`} name={nameOf(one.agent)} />
            </strong>{" "}
            {one.job && <bdi className="soft">{one.job}</bdi>}
          </span>
          <span className="soft">{state(one)}</span>
        </li>
      ))}
    </ul>
  );
}

/** The text to paste, and the code that comes back. While a computer asks, only that is there. */
function StartAdmin({ text }: { text: string }) {
  const [isAsked, setAsked] = useState(false);
  return (
    <>
      {!isAsked && <Paste text={text} />}
      <LetIn onAsked={setAsked} />
    </>
  );
}

function Paste({ text }: { text: string }) {
  const words = useRef<HTMLParagraphElement>(null);
  const [said, setSaid] = useState("");
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setSaid("It is copied. Paste it into Claude Code.");
    } catch {
      if (words.current) getSelection()?.selectAllChildren(words.current);
      setSaid("The browser did not allow it. The text is selected: copy it yourself.");
    }
  };
  return (
    <>
      <p ref={words} className="paste" tabIndex={0} role="group" aria-label="The text for admin">
        {text}
      </p>
      <div className="acts">
        <Button kind="main" onClick={() => void copy()}>
          Copy the text
        </Button>
      </div>
      <p role="status" className="soft">
        {said}
      </p>
    </>
  );
}
