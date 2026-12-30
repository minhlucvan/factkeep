import { useState, type ReactNode } from "react";

import { answerAll, answerWords, type WorkPage } from "../../client/handed.ts";
import { jobOf, type JobShown } from "../../client/jobs.ts";
import type { Column, Held, Page, Reviewed, TaskStory } from "../../client/shapes.ts";
import { Sign, type SignName } from "../../design/signs.tsx";
import { Compared, forReaders } from "../comparing/index.tsx";
import { OneValue } from "../folder/index.tsx";
import { asked, wants } from "../handed.ts";
import { folderAddress, reviewOf, taskOf, versionAddress } from "../questions.ts";
import { doerName, doerOf, dayName, isHeld, mayMove, PageOfMenu, STANDS, StateMenu, standsOf, useNames, useTaskActs, WhoMenu } from "../tasks/index.tsx";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { askedIn, many, nameOf } from "../words.ts";
import { Press } from "./above.tsx";
import { Answering } from "./answering.tsx";
import { isBlank } from "./blank.ts";
import { To } from "./parts.tsx";
import { Untrue } from "./untrue.tsx";

type LineOwn = { page: Page; work: WorkPage; hasRead: boolean; news: Reviewed | undefined; isSending: boolean; onSeen: () => void; onGive: () => void; touched: readonly string[] };

/** The one quiet line above the text of work, and only while something is to be done. */
export function WorkLine({ page, work, hasRead, news, isSending, onSeen, onGive, touched }: LineOwn) {
  const { me } = useSpace();
  const acts = useTaskActs(touched);
  const [isShown, setShown] = useState(false);
  const { order, changed, task } = work;
  const { value: since } = useAnswer<Reviewed>(isShown && order ? reviewOf(page.key, page.version, order.version) : null);
  const results = task.decide ?? [];
  const called = useNames(results.map(({ key }) => key));
  const what = wants(work, me, isBlank(page));
  if (!what) return null;
  const whose = me.role === "approve" || me.role === "manage" ? "your yes" : "the yes of a person";
  if (what === "mine")
    return (
      <Line label="Your work">
        <div className="acts">
          <Press kind="solid" disabled={isSending} onClick={() => void acts.move(task, "done")}>
            Mark as done
          </Press>
        </div>
      </Line>
    );
  if (what === "plan") return <ItsPlan task={task.key} whose={whose} />;
  if (what === "result") {
    return (
      <Line label="What came out of it">
        <Untrue work={work} />
        {results.length > 0 && (
          <p>
            {`It waits for ${whose}: `}
            {results.map(({ key }, at) => (
              <span key={key}>
                {at > 0 && ", "}
                <To to={folderAddress(key)}>
                  <bdi>{called(key)}</bdi>
                </To>
              </span>
            ))}
          </p>
        )}
      </Line>
    );
  }
  return (
    <Line label="Hand over">
      {hasRead && what === "again" && changed && order && (
        <header>
          <p>{`Changed since ${order.by === me.name ? "you" : nameOf(order.by)} handed it over, by ${nameOf(changed.by)}.`}</p>
        </header>
      )}
      {!hasRead && (
        <>
          <div className="late">
            <p>{`${changed ? nameOf(changed.by) : "Someone else"} changed this page while you had it open. Read what is new before you hand it over.`}</p>
            {news && <Press onClick={onSeen}>I read it</Press>}
          </div>
          <div className="diff">{news ? <Compared told={forReaders(news)} /> : <p>The comparison is not here yet.</p>}</div>
        </>
      )}
      <div className="acts">
        <Press kind="solid" disabled={!hasRead || isSending} onClick={onGive}>
          {what === "again" ? "Hand over again" : "Hand over"}
        </Press>
        {what === "again" && hasRead && (
          <Press aria-expanded={isShown} onClick={() => setShown(!isShown)}>
            {isShown ? "Hide what changed" : "See what changed"}
          </Press>
        )}
      </div>
      {isShown && hasRead && <div className="diff">{since ? <Compared told={forReaders(since)} /> : <p>The comparison is not here yet.</p>}</div>}
    </Line>
  );
}

/** The plan is read and started on its own page. */
function ItsPlan({ task, whose }: { task: string; whose: string }) {
  const { value: job } = useAnswer<JobShown>(jobOf(task));
  const key = job?.plan?.page.key;
  return key ? (
    <Line label="Its plan">
      <p>
        <To to={folderAddress(key)}>Its plan</To> {`waits for ${whose}.`}
      </p>
    </Line>
  ) : null;
}

const Line = ({ label, children }: { label: string; children: ReactNode }) => (
  <section className="asks" role="note" aria-label={label}>
    {children}
  </section>
);

/** What an agent wants to know before it goes on. */
export function WorkQuestions({ page, work, touched, onSent }: { page: Page; work: WorkPage; touched: readonly string[]; onSent?: (words: string) => void }) {
  const { task } = work;
  // Words without a list can be asked in the middle of the work, and going on without an answer is no answer to them.
  const isList = !!work.questions?.length;
  if (!isList && askedIn(task) === undefined) return null;
  return <Answering page={page} all={asked(work)} touched={touched} {...(onSent && { onSent })} onAnswer={(answers) => [isList ? answerAll(task, answers) : answerWords(task, answers[0]!.answer)]} {...(isList && { without: answerAll(task, []) })} />;
}

const UNTIL: Column = { name: "until", id: "until", called: "Until", kind: "date" };
const FOLLOWS: Column = { name: "follows", id: "follows", called: "Follows", kind: "page" };
const keyIn = (held: Held): string | null => {
  const last = Array.isArray(held) ? held.at(-1) : held;
  return typeof last === "string" ? last.replace(/^\[\[|\]\]$/g, "") : null;
};

/** What is known about work, in the same rows as the properties of a page: who, until when, how far it is, and what it
 * follows. What is empty says nothing, and a press on it changes it. */
export function WorkRows({ page, work, touched }: { page: Page; work: WorkPage; touched: readonly string[] }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const acts = useTaskActs(touched, page.key);
  const { task: line, follows, boxes_to_add: more } = work;
  // What waits for a yes stands in the line above already.
  const made = (line.made ?? []).filter(({ key }) => !line.decide?.some((one) => one.key === key));
  const called = useNames([...(line.page ? [line.page] : []), ...made.map(({ key }) => key)]);
  const may = mayMove(line, me);
  const stage = standsOf(line);
  // The line of a task names whoever works on it now, and the task itself also who did.
  const { value: story } = useAnswer<TaskStory>(stage === "waits" || stage === "done" ? taskOf(line.key) : null);
  const who = (stage === "waits" || stage === "done" ? story?.task.held_by?.at(-1)?.by : undefined) ?? doerOf(line);
  const { words, tone } = STANDS[stage];
  // Work that asks something waits for no yes.
  const stands = { tone, words: line.is === "waits" && asked(work).length > 0 ? "Waits for an answer" : words };
  const button = (name: string, words: string) => (
    <button type="button" className="held" aria-label={`${name}: ${words || "empty"}`}>
      <bdi>{words}</bdi>
    </button>
  );
  const whom = who === null ? "" : doerName(who, me.name);
  const [version, title] = [follows?.works_by, follows?.title ?? ""];
  const followed = follows?.page;
  const to = followed && link(version === undefined ? folderAddress(followed.key) : versionAddress(followed.key, version));
  const led = to && (
    <span className="leads">
      <a href={to.href} onClick={to.onOpen}>
        <bdi>{title || followed.key}</bdi>
      </a>
    </span>
  );
  const about = !follows
    ? undefined
    : follows.missing === "gone"
      ? "It is in the trash"
      : follows.missing === "closed"
        ? "You may not read it"
        : [!follows.approved && "It has no yes yet", version !== undefined && version !== followed?.version && `Version ${version}`].filter(Boolean).join(", ");
  return (
    <section className="props" aria-label="Work">
      <Row name="Who" sign="person">
        {may && !isHeld(line) ? <WhoMenu trigger={button("Who", whom)} at={line.for ?? null} onChoose={(to) => void acts.change(line, { for: to }, to === null ? "It is for whoever fits now." : `It is for ${to === me.name ? "you" : doerName(to, me.name)} now.`)} /> : <span className="told">{whom}</span>}
      </Row>
      <Row name="Until" sign="calendar">
        <OneValue
          title={page.title}
          value={line.until ?? null}
          column={UNTIL}
          writes={may}
          onPut={async (_, now) => {
            const day = typeof now === "string" ? now : null;
            await acts.change(line, { until: day }, day ? `It ends on ${dayName(day)}.` : "It has no last day now.");
          }}
        />
      </Row>
      <Row name="State" sign="choice">
        {/* What the server does not know yet cannot be moved. */}
        {may && line.key ? (
          <StateMenu
            line={line}
            onChoose={(to) => void acts.move(line, to)}
            trigger={
              <button type="button" className={`tag tone-${stands.tone}`}>
                {stands.words}
              </button>
            }
          />
        ) : (
          <span className={`tag tone-${stands.tone}`}>{stands.words}</span>
        )}
      </Row>
      <Row name="Follows" sign="book">
        {may ? (
          <OneValue
            title={page.title}
            value={followed ? `[[${followed.key}]]` : null}
            column={FOLLOWS}
            writes
            itself={page.key}
            isOne
            link={led}
            onPut={async (_, now) => {
              const key = keyIn(now);
              await acts.change(line, { follows: key }, key ? "It is chosen." : "It follows no page now.");
            }}
          />
        ) : (
          led
        )}
        {about && <span className="soft fits">{about}</span>}
        {may && work.writing && follows?.approved && more > 0 && (
          <button type="button" className="as-seen" onClick={() => void acts.change(line, { add_boxes: true }, `${many(more, "box", "boxes")} added.`)}>
            {`Add its ${many(more, "box", "boxes")}`}
          </button>
        )}
      </Row>
      <Row name="Page" sign="doc">
        {may ? <PageOfMenu trigger={button("Page", line.page ? called(line.page) : "")} at={line.page ?? null} onChoose={(page, name) => void acts.change(line, { page }, page ? `It stands on ${name} now.` : "It stands on no page now.")} /> : <span className="told">{line.page && called(line.page)}</span>}
      </Row>
      {made.length > 0 && (
        <Row name="Result" sign="check">
          <span className="leads">
            {made.map(({ key }, at) => {
              const { href, onOpen } = link(folderAddress(key));
              return (
                <span key={key}>
                  <a href={href} onClick={onOpen}>
                    <bdi>{called(key)}</bdi>
                  </a>
                  {at < made.length - 1 && ",\u00a0"}
                </span>
              );
            })}
          </span>
        </Row>
      )}
    </section>
  );
}

const Row = ({ name, sign, children }: { name: string; sign: SignName; children: ReactNode }) => (
  <div className="prop">
    <span className="name">
      <Sign name={sign} />
      {name}
    </span>
    <span className="value">{children}</span>
  </div>
);
