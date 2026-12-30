import { useEffect, useState } from "react";

import type { AgentCopies, AgentCopy, WayBack } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Paste } from "../../design/paste.tsx";
import { useAskingAgain } from "../harness/index.ts";
import { To } from "../link.tsx";
import { AGENTS, AT_WORK, copiesOf } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { ago, nameOf, plainTitle, whyOf } from "../words.ts";
import "./back.css";

/** How often to look whether the new window came in. */
const LOOK_AGAIN = 3_000;

/** Only one is replaced, so with several a person says which. */
export const needsOne = (copies: readonly AgentCopy[]): boolean => copies.length > 1;

/** Where a window is, as far as one knows. */
export function whereOf({ nameless, computer, owner }: AgentCopy): string {
  const at = computer ?? (owner && `a computer of ${nameOf(owner)}`);
  if (nameless) return at ? `Every window without a name on ${at}` : "Every window without a name";
  return at ? `On ${at}` : "A window";
}

const taskTo = (task: string): string => `/t/${task.replace(/^sys\/tasks\//, "")}`;

/** What a window has begun. */
function InTheMiddle({ holds }: Pick<AgentCopy, "holds">) {
  const [first, ...more] = holds;
  if (!first) return null;
  return (
    <>
      in the middle of <To to={taskTo(first.task)}>{plainTitle(first.title)}</To>
      {more.length > 0 && ` and ${more.length} more`}
    </>
  );
}

export function Choice({ copies, onChoose }: { copies: readonly AgentCopy[]; onChoose: (instance: string) => void }) {
  return (
    <>
      <p>
        <b>Which window does the new one replace?</b>
      </p>
      <ul className="windows">
        {copies.map((copy) => (
          <li key={copy.instance}>
            <span>
              {whereOf(copy)}
              <small>
                {copy.heard_at && <>last heard {ago(Date.parse(copy.heard_at), Date.now())}</>}
                {copy.heard_at && copy.holds.length > 0 && ", "}
                <InTheMiddle holds={copy.holds} />
              </small>
            </span>
            {copy.may_replace && <Button onClick={() => onChoose(copy.instance)}>This one</Button>}
          </li>
        ))}
      </ul>
    </>
  );
}

export function Joining({ way, name, program, isOver, onAgain, onClose }: { way: WayBack; name: string; program: string | undefined; isOver: boolean; onAgain: () => void; onClose: () => void }) {
  const not = (
    <Button kind="quiet" onClick={onClose}>
      Not now
    </Button>
  );
  if (isOver) {
    return (
      <>
        <p>This line no longer works. Nothing changed.</p>
        <div className="acts">
          <Button kind="main" onClick={onAgain}>
            Make a new one
          </Button>
          {not}
        </div>
      </>
    );
  }
  const { holds } = way.copy;
  return (
    <>
      <p>
        <b>{`Paste this into a new ${program ? `${program} window` : "window of your program"}`}</b>
      </p>
      <Paste text={way.text} name={`The text for ${name}`} to={program ?? "your program"} />
      <div className="waits-for">
        <span className="soft">
          <i />
          Waits for it
        </span>
        {not}
      </div>
      <p className="soft">
        It comes with its whole space{holds.length > 0 && ", "}
        <InTheMiddle holds={holds} />. What it did not save here stays in the old window.
      </p>
    </>
  );
}

/** A new window takes the place of one that a person lost. Until it is there, nothing changes. */
export function Back({ agent, program }: { agent: string; program: string | undefined }) {
  const space = useSpace();
  const { go } = useGoing();
  const { say } = useTelling();
  const [way, setWay] = useState<WayBack>();
  const [why, setWhy] = useState<string>();
  const [isOver, setOver] = useState(false);
  const question = copiesOf(agent);
  const { value, why: unread } = useAnswer<AgentCopies>(question);
  useAskingAgain(way && !isOver ? [question] : [], LOOK_AGAIN);
  const name = nameOf(agent);
  const close = () => go(`/${agent}`, "instead");

  const ask = async (copy?: string) => {
    setWhy(undefined);
    try {
      setWay(await space.act<WayBack>("/v1/do/agent.back", { agent, ...(copy !== undefined && { copy }) }, []));
      setOver(false);
    } catch (error) {
      setWhy(whyOf(error));
    }
  };
  const copies = value?.copies;
  const isAlone = copies !== undefined && !needsOne(copies);
  useEffect(() => {
    if (isAlone && !way) void ask();
    // Only once, when it is known that there is nothing to choose.
  }, [isAlone]);

  useEffect(() => {
    if (!way) return;
    const over = setTimeout(() => setOver(true), Date.parse(way.until) - Date.now());
    return () => clearTimeout(over);
  }, [way]);

  // The old window is on the list as long as nobody took its place.
  const isHere = way !== undefined && copies !== undefined && !copies.some(({ instance }) => instance === way.copy.instance);
  useEffect(() => {
    if (!isHere) return;
    for (const one of [AGENTS, AT_WORK]) space.answers.again(one);
    const [work] = way?.copy.holds ?? [];
    say({ says: work ? `${name} goes on with ${plainTitle(work.title)}` : `${name} is here` });
    close();
  }, [isHere]);

  if (isHere) return null;
  return (
    <section className="back" aria-label="Bring it back">
      {why || (unread && !value) ? (
        <>
          <p role="alert">{why ?? whyOf(unread)}</p>
          <Button kind="quiet" onClick={close}>
            Not now
          </Button>
        </>
      ) : way ? (
        <Joining way={way} name={name} program={program} isOver={isOver} onAgain={() => void ask(way.copy.instance)} onClose={close} />
      ) : copies && needsOne(copies) ? (
        <>
          <Choice copies={copies} onChoose={(copy) => void ask(copy)} />
          <Button kind="quiet" onClick={close}>
            Not now
          </Button>
        </>
      ) : null}
    </section>
  );
}

/** What a silent agent had begun, and the way to bring it back. */
export function Away({ agent }: { agent: string }) {
  const { go } = useGoing();
  const { value } = useAnswer<AgentCopies>(copiesOf(agent));
  const copies = value?.copies ?? [];
  if (!copies.some(({ may_replace: may }) => may)) return null;
  const holds = copies.flatMap((copy) => copy.holds);
  return (
    <div className="away">
      <span className="soft">
        <InTheMiddle holds={holds} />
      </span>
      <Button kind="main" onClick={() => go(`/${agent}?back`)}>
        Bring it back
      </Button>
    </div>
  );
}
