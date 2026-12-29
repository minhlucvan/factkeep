import { useState, type ReactNode } from "react";

import type { TaskStory } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Sign } from "../../design/signs.tsx";
import { Waiting } from "../frame/index.tsx";
import { pageAddress, taskAddress } from "../journal/index.tsx";
import { taskOf } from "../questions.ts";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { askedIn, plainTitle } from "../words.ts";
import { PageOfMenu, StateMenu, WhoMenu } from "./choosing.tsx";
import { ticked, type TaskActs } from "./moving.ts";
import { dayName, doerName, doerOf, isHeld, mayMove, STANDS, whereIs } from "./people.ts";
import { textOf } from "./says.ts";
import { Written } from "./words.tsx";

type Own = { name: string; acts: TaskActs; called: (key: string) => string; onClose: () => void };

/** One task in a small window: who does it, until when, where it stands, how far it is, and what came out of it. */
export function TaskWindow({ name, acts, called, onClose }: Own) {
  const { value, why } = useAnswer<TaskStory>(taskOf(name));
  return (
    <Dialog name={value ? plainTitle(value.line.title) : "Task"} isOpen onOpen={onClose}>
      {value ? <Inside key={value.line.version} story={value} acts={acts} called={called} onClose={onClose} /> : <Waiting why={why} />}
    </Dialog>
  );
}

const Fact = ({ name, children }: { name: string; children: ReactNode }) => (
  <div>
    <small>{name}</small>
    {children}
  </div>
);

function Inside({ story: { line, task }, acts, called, onClose }: Omit<Own, "name"> & { story: TaskStory }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const [goal, setGoal] = useState(task.goal);
  const now = whereIs(line);
  const stands = STANDS[now];
  const may = mayMove(line, me);
  const text = textOf(task);
  const who = doerOf(line);
  const whole = link(taskAddress(line.key));
  const asks = askedIn(line);
  const button = (words: string) => (
    <button type="button" disabled={!may}>
      <bdi>{words}</bdi>
    </button>
  );
  return (
    <div className="one-task">
      <div className="facts">
        <Fact name="Who">{may && !isHeld(line) ? <WhoMenu trigger={button(doerName(who, me.name))} at={line.for ?? null} onChoose={(to) => void acts.change(line, { for: to }, `It is for ${doerName(to, me.name) === "You" ? "you" : to === null ? "whoever fits" : doerName(to, me.name)} now.`)} /> : <span>{doerName(who, me.name)}</span>}</Fact>
        <Fact name="Until">
          {may ? <input type="date" aria-label="Until" value={line.until ?? ""} onChange={({ target }) => void acts.change(line, { until: target.value || null }, target.value ? `It ends on ${dayName(target.value)}.` : "It has no last day now.")} /> : <span>{line.until ? dayName(line.until) : "No date"}</span>}
        </Fact>
        <Fact name="Page">{may ? <PageOfMenu trigger={button(line.page ? called(line.page) : "No page")} at={line.page ?? null} onChoose={(page, name) => void acts.change(line, { page }, page ? `It stands on ${name} now.` : "It stands on no page now.")} /> : <span>{line.page ? called(line.page) : "No page"}</span>}</Fact>
        <Fact name="State">
          <StateMenu
            line={line}
            onChoose={(to) => void acts.move(line, to)}
            trigger={
              <button type="button" className={`tag tone-${stands.tone}`}>
                {stands.words}
              </button>
            }
          />
        </Fact>
      </div>
      {asks !== undefined && (
        <div className="yellow" role="note" aria-label="A question">
          <p>
            <Written words={asks} />
          </p>
        </div>
      )}
      {may ? (
        <>
          <textarea className="say" rows={Math.min(8, Math.max(2, goal.split("\n").length + 1))} aria-label="What to do" placeholder="Add a description" value={goal} onChange={({ target }) => setGoal(target.value)} />
          {goal !== task.goal && (
            <div className="acts">
              <Button kind="main" disabled={!goal.trim()} onClick={() => void acts.change(line, { goal }, "Its words are changed.")}>
                Save the words
              </Button>
              <Button onClick={() => setGoal(task.goal)}>Cancel</Button>
            </div>
          )}
        </>
      ) : (
        text && (
          <p>
            <Written words={text} />
          </p>
        )
      )}
      <h3>What came out of it</h3>
      {line.made?.length ? (
        <ul>
          {line.made.map(({ key }) => {
            const { href, onOpen } = link(pageAddress(key));
            return (
              <li key={key}>
                <a className="came" href={href} onClick={onOpen}>
                  <Sign name="doc" />
                  <bdi>{called(key)}</bdi>
                </a>
              </li>
            );
          })}
        </ul>
      ) : (
        <p className="soft">Nothing yet. A page that comes out of it stands here.</p>
      )}
      <div className="acts">
        {may && !isHeld(line) && now !== "waits" && now !== "dropped" && (
          <Button kind="main" onClick={() => void acts.move(line, ticked(line))}>
            {now === "done" ? "Open again" : "Mark as done"}
          </Button>
        )}
        <a
          className={asks === undefined ? "button line" : "button main"}
          href={whole.href}
          onClick={(event) => {
            whole.onOpen(event);
            if (event.defaultPrevented) onClose();
          }}
        >
          {asks === undefined ? "All that happened" : "Answer it"}
        </a>
        {may && (
          <Button onClick={() => void acts.open(line)}>
            <Sign name="doc" />
            Open as a page
          </Button>
        )}
      </div>
    </div>
  );
}
