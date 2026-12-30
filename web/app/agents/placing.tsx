import { useState } from "react";

import type { Agents, Stands } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Button } from "../../design/button.tsx";
import type { MenuItem } from "../../design/menu.tsx";
import { toPage } from "../heights.ts";
import { AGENTS, AT_WORK, TODAY } from "../questions.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";

type Line = Agents["agents"][number];
/** So many results a person reads before they decide. */
const RESULTS = 5;
export const ON_TRIAL: Stands = { trial: { results: RESULTS } };

/** How a person puts an agent into the team or out of it. */
export function usePlacingItems(line: Line, title: string, decides: boolean): (MenuItem & { does: () => void })[] {
  const { place } = usePlacing(line, title);
  if (!decides || line.approved === undefined || line.stands === "out") return [];
  return [
    ...(line.trial ? [] : [{ id: "trial", name: "Put it on trial", says: "Its next five results wait for a yes", sign: "clock" as const, does: () => place(ON_TRIAL) }]),
    { id: "out", name: "Let it go", says: "It gets no work and reads nothing here. All that it wrote stays", sign: "close", does: () => place("out") },
  ];
}

/** Says how an agent stands from now on. That happens at once, and the sentence about it has the way back. */
export function usePlacing({ agent }: Line, title: string): { isSending: boolean; place: (stands: Stands) => void } {
  const space = useSpace();
  const { say, tell } = useTelling();
  const { go } = useGoing();
  const [isSending, setSending] = useState(false);
  const old = [AGENTS, AT_WORK, TODAY];
  const words = (stands: Stands): string => (stands === "out" ? `${title} is not in the team. It gets no work and reads nothing here.` : stands === "team" ? `${title} is in the team. Its results need no yes of their own.` : `${title} is on trial. Its next ${stands.trial.results} results wait for a yes.`);
  /** Someone may have decided otherwise before the way back is pressed, and then nothing is undone. */
  const back = async (done: number | undefined, wasOut: boolean) => {
    const meanwhile = () => {
      for (const question of old) space.answers.again(question);
      tell(`Someone decided about ${title} meanwhile. Nothing was undone.`);
    };
    try {
      // The server puts back what was decided before, and the good results of a trial count on.
      const { stands } = await space.act<Line>("/v1/do/member.place", { agent, undo: done }, old);
      // It has no way back of its own: the undo is the newest decision now, and to undo that would bring the first one back.
      say({ says: words(stands) });
      if (wasOut) go(`/${agent}`);
    } catch (error) {
      if (error instanceof Refusal && error.code === "conflict") return meanwhile();
      tell(whyOf(error));
    }
  };
  const place = async (stands: Stands) => {
    if (isSending) return;
    setSending(true);
    try {
      const { decided } = await space.act<Line>("/v1/do/member.place", { agent, stands }, old);
      say({ says: words(stands), undo: () => void back(decided, stands === "out") });
      // What was pressed is gone now, and the keyboard would go with it.
      if (stands === "out") go("/people");
      else toPage();
    } catch (error) {
      tell(whyOf(error));
    }
    setSending(false);
  };
  return { isSending, place: (stands) => void place(stands) };
}

export function Trial({ line, title, trial: { good, results, sent_back: back = 0, decide = false }, decides }: { line: Line; title: string; trial: NonNullable<Line["trial"]>; decides: boolean }) {
  const { isSending, place } = usePlacing(line, title);
  const isAsked = decide && decides;
  return (
    // It opens by itself when a person has to decide. Before that, a press opens it.
    <div id="try">
      <details key={String(isAsked)} className="join" open={isAsked}>
        <summary>
          <bdi>{title}</bdi> is on trial <span className="soft">{`${good} of ${results} good`}</span>
        </summary>
        <p className="soft">
          {isAsked ? "You have read enough to decide." : "Each of its results waits for a yes."}
          {back > 0 && ` ${back} went back to it.`}
        </p>
        {decides && (
          <div className="acts">
            <Button kind={decide ? "main" : "line"} disabled={isSending} onClick={() => place("team")}>
              Take it into the team
            </Button>
            {decide && (
              <Button disabled={isSending} onClick={() => place(ON_TRIAL)}>
                Read five more
              </Button>
            )}
            <Button kind="quiet" disabled={isSending} onClick={() => place("out")}>
              Do not take it in
            </Button>
          </div>
        )}
      </details>
    </div>
  );
}

