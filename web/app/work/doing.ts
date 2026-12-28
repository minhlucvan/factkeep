import { useCallback } from "react";

import type { WorkAct } from "../../client/shapes.ts";
import { AT_WORK, TODAY } from "../questions.ts";
import { useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";

/** The answer to what an agent asks at a step, as the page of that task sends it. `saw` is the version that has the question. */
export type Answers = (task: string, saw: number, text: string) => Promise<void>;
/** One action of work. What does not work is thrown in the words of a person, for a box that stays open. */
export type Do = <Name extends keyof WorkAct, Value = unknown>(name: Name, ask: WorkAct[Name]) => Promise<Value>;
export function useDoing(touches: readonly string[]): { act: Do; does: <Name extends keyof WorkAct>(name: Name, ask: WorkAct[Name], says?: string) => Promise<boolean>; answer: Answers } {
  const space = useSpace();
  const { say, tell } = useTelling();
  const old = touches.join("\n");
  const send = useCallback(
    async <Value,>(name: string, ask: unknown): Promise<Value> => {
      try {
        return await space.act(`/v1/do/${name}`, ask, [...old.split("\n"), AT_WORK, TODAY]);
      } catch (error) {
        throw new Error(whyOf(error));
      }
    },
    [space, old],
  );
  const act: Do = send;
  return {
    act,
    answer: (task, saw, text) => send("task.answer", { task, saw, text, drop: false }),
    /** The same for a button, which has no place for a reason. */
    does: async (name, ask, says) => {
      try {
        await act(name, ask);
        if (says) say({ says });
        return true;
      } catch (error) {
        tell(whyOf(error));
        return false;
      }
    },
  };
}
