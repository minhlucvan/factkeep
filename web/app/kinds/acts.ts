import { useRef } from "react";

import type { ChangedCollection, ChangedKind, KindDoes, KindShown } from "../../client/shapes.ts";
import { belowOf, KINDS, pageOf, TODAY } from "../questions.ts";
import { useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { forARule } from "./words.ts";

type Act = <Value>(path: string, body: unknown, touches?: readonly string[]) => Promise<Value | undefined>;

/** Does one thing after the other, and says if one did not work. */
export function useAct(): Act {
  const space = useSpace();
  const { tell } = useTelling();
  const isBusy = useRef(false);
  return async <Value,>(path: string, body: unknown, touches: readonly string[] = []) => {
    if (isBusy.current) return undefined;
    isBusy.current = true;
    try {
      return await space.act<Value>(path, body, [KINDS, ...touches]);
    } catch (error) {
      tell(whyOf(error));
      return undefined;
    } finally {
      isBusy.current = false;
    }
  };
}

/** What one can change of a kind. `saw` is that of now, or the one that an answer gave, for the way back. */
export function useKindActs({ key, saw: now, version }: KindShown) {
  const act = useAct();
  const touches = [pageOf(key), belowOf(key)];
  const seen = (saw: number | null | undefined) => (saw == null ? {} : { saw });
  return {
    /** What it has. */
    has: (what: unknown, saw = now) => act<ChangedCollection>("/v1/do/collection.change", { in: key, ...seen(saw), what }, touches),
    /** What it does, and who works with it. */
    does: (what: unknown, saw = now) => act<ChangedKind>("/v1/do/kind.change", { key, ...seen(saw), what }, [...touches, TODAY]),
    /** A yes to the rule of one sentence, as it stands there. */
    approve: (id: string) => act<ChangedKind>("/v1/do/kind.approve_rule", { key, ...seen(now), id }, touches),
    /** A yes to one check, as it stands there. From then on it keeps out what does not fit. */
    approveCheck: (id: string) => act<ChangedKind>("/v1/do/kind.approve_check", { key, ...seen(now), id }, [...touches, TODAY]),
    /** Asks an agent to make a rule of one sentence. The question stands under the page of the kind. */
    ask: (agent: string, one: KindDoes) => (version == null ? Promise.resolve(undefined) : act<{ question: string }>("/v1/do/question.ask", { page: { key, version }, for: agent, question: forARule(key, one) }, touches)),
  };
}
export type KindActs = ReturnType<typeof useKindActs>;
