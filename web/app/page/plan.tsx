import { useState } from "react";

import { answer, isPlanned, jobOf, type JobIs, type PageJob, type PlanQuestion, type PlanShown } from "../../client/jobs.ts";
import type { PageAt, Reviewed } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Compared } from "../comparing/index.tsx";
import { planSays, whyNotStart } from "../plans.ts";
import { reviewOf, taskOf, TODAY } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { many, nameOf, whyOf } from "../words.ts";
import { Box, Press } from "./above.tsx";
import { Say } from "./say.tsx";
import { threadsOf } from "./threads.ts";
import { useWhom } from "./whom.ts";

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
          <div className="diff">{news ? <Compared told={news} /> : <p>The comparison is not here yet.</p>}</div>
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
  if (!all.length) return null;
  return (
    <>
      <h2>{all.length === 1 ? "One question for you" : `${many(all.length, "question")} for you`}</h2>
      {all.map((one) => (
        <div key={one.text} className="plan-question" role="group" aria-label={one.text}>
          <p>{one.text}</p>
          {one.answer ? (
            <p>
              <b>{one.answer.answer}</b> <span className="soft">{nameOf(one.answer.by)}</span>
            </p>
          ) : (
            <AnswerTo task={task} page={page} question={one} />
          )}
        </div>
      ))}
    </>
  );
}

/** Whoever may approve answers. A line that names a person is a comment for that one, and no answer. */
function AnswerTo({ task, page, question: { text, choices = [] } }: { task: string; page: PageAt; question: PlanQuestion }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const { people } = useWhom();
  const [isSending, setSending] = useState(false);
  const { name: me, role } = space.me;
  const decides = role === "approve" || role === "manage";
  if (role === "read") return null;
  const send = async (what: { path: string; body: object }, says: string): Promise<boolean> => {
    if (isSending) return false;
    setSending(true);
    try {
      await space.act(what.path, what.body, [jobOf(task), taskOf(task), TODAY, threadsOf(page.key)]);
      say({ says });
      return true;
    } catch (error) {
      tell(whyOf(error));
      return false;
    } finally {
      setSending(false);
    }
  };
  const onSend = async (words: string, mentions: string[]) => {
    if (mentions.length) return send({ path: "/v1/do/thread.begin", body: { key: page.key, saw: page.version, text: `${words}\n“${text}”`, mentions } }, `${mentions.map(nameOf).join(" and ")} will see it in Today.`);
    if (decides) return send(answer(task, text, words), "You answered it.");
    tell("Only a person who may approve can answer. With @ you can ask one.");
    return false;
  };
  return (
    <>
      {decides && choices.length > 0 && (
        <div className="choices">
          {choices.map((one) => (
            <Button key={one} disabled={isSending} onClick={() => void send(answer(task, text, one), "You answered it.")}>
              {one}
            </Button>
          ))}
        </div>
      )}
      <Say id={page.key} box={`answer to ${text}`} name={`Answer: ${text}`} hint={decides ? `${choices.length ? "Another" : "Your"} answer, or @ to ask somebody` : "@ asks somebody"} me={me} who={people} onSend={onSend} />
    </>
  );
}
