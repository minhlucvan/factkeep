import { useCallback } from "react";

import type { WorkAct } from "../../client/shapes.ts";
import { AT_WORK, TODAY } from "../questions.ts";
import { useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";

/** One action of work. What does not work is thrown in the words of a person, for a box that stays open. */
export type Do = <Name extends keyof WorkAct, Value = unknown>(name: Name, ask: WorkAct[Name]) => Promise<Value>;
export function useDoing(touches: readonly string[]): { act: Do; does: <Name extends keyof WorkAct>(name: Name, ask: WorkAct[Name], says?: string) => Promise<boolean> } {
  const space = useSpace();
  const { say, tell } = useTelling();
  const old = touches.join("\n");
  const act: Do = useCallback(
    async (name, ask) => {
      try {
        return await space.act(`/v1/do/${name}`, ask, [...old.split("\n"), AT_WORK, TODAY]);
      } catch (error) {
        throw new Error(whyOf(error));
      }
    },
    [space, old],
  );
  return {
    act,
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
