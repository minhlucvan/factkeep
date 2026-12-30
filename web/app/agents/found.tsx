import { useState } from "react";

import type { PluginList, ToolAnswer } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Waiting } from "../frame/index.tsx";
import { To, When } from "../link.tsx";
import { Plain } from "../plain.tsx";
import { answerOf, AT_WORK, PLUGINS } from "../questions.ts";
import { useAskingAgain } from "../harness/index.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { sentence, whyOf } from "../words.ts";
import { askedOf, type Asked } from "./asked.ts";

/** So often this asks whether an answer has come, in milliseconds. */
const LOOKS_AGAIN = 4_000;

/** What plugins ask this agent, such as the round of admin. */
export const useAsked = (agent: string): Asked[] => askedOf(useAnswer<PluginList>(PLUGINS).value?.plugins ?? [], agent);

/** What it answered last, and a way to ask again. Without a plugin that asks it, nothing stands here. */
export function LastAnswers({ agent, mayAsk }: { agent: string; mayAsk: boolean }) {
  const all = useAsked(agent);
  useAskingAgain(all.some(({ open }) => open) ? [PLUGINS] : [], LOOKS_AGAIN);
  return all.map((one) => <LastAnswer key={one.tool} one={one} mayAsk={mayAsk} />);
}

function LastAnswer({ one, mayAsk }: { one: Asked; mayAsk: boolean }) {
  const { value, why } = useAnswer<ToolAnswer>(one.done ? answerOf(one.done.task) : null);
  return <Found one={one} answer={value} why={why} mayAsk={mayAsk} />;
}

export function Found({ one: { tool, about, question, open, done, failed }, answer, why, mayAsk }: { one: Asked; answer: ToolAnswer | undefined; why?: unknown; mayAsk: boolean }) {
  const space = useSpace();
  const { tell } = useTelling();
  const [isSending, setSending] = useState(false);
  const ask = async () => {
    setSending(true);
    try {
      await space.act("/v1/do/tool.ask", { tool, question }, [PLUGINS, AT_WORK]);
    } catch (error) {
      tell(whyOf(error));
    }
    setSending(false);
  };
  return (
    <section className="found-last" aria-label="What it found">
      <div className="found-head">
        <h2>What it found</h2>
        {done && (
          <span className="soft">
            <When at={done.asked_at} />
          </span>
        )}
        {mayAsk && question && !open && (
          <Button disabled={isSending} onClick={() => void ask()}>
            Look again now
          </Button>
        )}
      </div>
      {open && <p role="status">{open.stage === "claimed" ? "It looks now. The answer comes here." : open.stage === "waiting" ? "It waits for a person." : "It is asked, and looks as soon as its computer is free."}</p>}
      {failed && !open && (
        <p role="note">
          The last time it did not work. <bdi>{sentence(failed.why ?? "")}</bdi>
        </p>
      )}
      {!done ? (
        !open && <p className="soft">{about}. It has not looked yet.</p>
      ) : answer?.answer ? (
        <>
          <Plain text={answer.answer.report} />
          <p>
            <To to={`/w/${answer.answer.key}`}>Open this page</To>
          </p>
        </>
      ) : (
        <Waiting why={why} />
      )}
    </section>
  );
}
