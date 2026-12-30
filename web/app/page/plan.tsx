import { useState } from "react";

import { answer, isPlanned, jobOf, type JobIs, type PageJob, type PlanQuestion, type PlanShown } from "../../client/jobs.ts";
import type { PageAt, Reviewed } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Compared, forReaders } from "../comparing/index.tsx";
import { planSays, whyNotStart } from "../plans.ts";
import { reviewOf, taskOf, TODAY } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { nameOf } from "../words.ts";
import { Box, Press } from "./above.tsx";
import { Answering } from "./answering.tsx";

type LineOwn = { /** What the yes would do, and all that is unclear. */ says: readonly string[]; notes: readonly string[]; told?: readonly string[] | undefined; is: JobIs; version: number; approved?: PageJob["approved"] | undefined; plan: PlanShown | undefined; isCurrent: boolean; hasRead: boolean; news: Reviewed | undefined; isSending: boolean; onSeen: () => void; onStart: () => void; onLater: () => void };

/** The quiet line on top of a plan. `told` is what the yes would have done when the server refused one. It takes the place of the ordinary yes of a page, which would start nothing. What should
 * be different is said below the plan. */
export function PlanLine({ says, notes, told, is, version, approved, plan, isCurrent, hasRead, news, isSending, onSeen, onStart, onLater }: LineOwn) {
  if (!isPlanned({ is })) return <Box label="The plan" title={approved ? `${nameOf(approved.by)} approved version ${approved.version}` : `Version ${version}`} />;
  if (is !== "plan_waits") return <Box label="The plan" title={<><b>Version {version}</b>. Your agents are changing it.</>} />;
  const whyNot = plan && whyNotStart(plan);
  const isElse = plan !== undefined && told !== undefined && says.join() !== told.join();
  return (
    <Box label="Is this plan right?" title={<b>Version {version}</b>}>
      {notes.length > 0 && <p className="soft">{notes.join(" ")}</p>}
      {!hasRead && (
        <>
          <div className="late">
            <p>Someone else changed this plan while you had it open. Read what is new before you say yes.</p>
            {news && <Press onClick={onSeen}>I read it</Press>}
          </div>
          <div className="diff">{news ? <Compared told={forReaders(news)} /> : <p>The comparison is not here yet.</p>}</div>
        </>
      )}
      {isElse && (
        <p>
          Your yes would now do something else: <b>{says.filter((one) => !told.includes(one)).join(" ") || says.join(" ")}</b>
        </p>
      )}
      <div className="acts">
        <Press kind="solid" disabled={!plan || !!whyNot || !isCurrent || !hasRead || isSending} onClick={onStart}>
          Approve and start
        </Press>
        <Press onClick={onLater}>Later</Press>
      </div>
      {whyNot && <p>{whyNot}</p>}
    </Box>
  );
}

/** Below the words of a plan that waits: what is asked, and what the yes does. `told` is what stood there when the server
 * refused a yes, so that what is new since then can be marked. */
export function PlanRest({ task, plan, me, told }: { task: string; plan: PlanShown; me: string; told: readonly string[] | undefined }) {
  const [isShown, setShown] = useState(false);
  const { agents = [], before, page, questions } = plan;
  const { value: compared } = useAnswer<Reviewed>(isShown && before !== undefined ? reviewOf(page.key, page.version, before) : null);
  const says = planSays(plan, me);
  return (
    <section className="plan-rest" aria-label="Before you approve">
      <Questions task={task} page={page} all={questions} />
      {(says.length > 0 || agents.length > 0) && <h2>What happens with your yes</h2>}
      <ul>
        {says.map((one) => (
          <li key={one} className={told && !told.includes(one) ? "new" : undefined}>
            {one}
          </li>
        ))}
      </ul>
      {agents.length > 0 && (
        <details>
          <summary>{agents.length === 1 ? "One new agent helps with this" : `${agents.length} new agents help with this`}</summary>
          <p>{agents.map(({ key }) => nameOf(key)).join(", ")}</p>
        </details>
      )}
      {before !== undefined && (
        <Button kind="quiet" aria-expanded={isShown} onClick={() => setShown(!isShown)}>
          {isShown ? "Hide what changed" : `See what changed since version ${before}`}
        </Button>
      )}
      {isShown && <div className="diff">{compared ? <Compared told={compared} /> : <p>The comparison is not here yet.</p>}</div>}
    </section>
  );
}

/** What the agents need to know. Only the steps that need an answer wait for it. */
export function Questions({ task, page, all }: { task: string; page: PageAt; all: readonly PlanQuestion[] }) {
  const open = all.filter(({ answer }) => !answer);
  return (
    <>
      {all.flatMap(({ text, answer }) =>
        answer ? (
          <div key={text} className="plan-question" role="group" aria-label={text}>
            <p>{text}</p>
            <p>
              <b>{answer.answer}</b> <span className="soft">{nameOf(answer.by)}</span>
            </p>
          </div>
        ) : (
          []
        ),
      )}
      <Answering page={page} all={open} touched={[jobOf(task), taskOf(task), TODAY]} onAnswer={(answers) => answers.map((one) => answer(task, one.question, one.answer))} />
    </>
  );
}
