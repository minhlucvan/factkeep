import { useRef } from "react";

import type { ChangedCollection, ChangedKind, KindShown } from "../../client/shapes.ts";
import { belowOf, KINDS, pageOf } from "../questions.ts";
import { useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";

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
export function useKindActs({ key, saw: now }: KindShown) {
  const act = useAct();
  const touches = [pageOf(key), belowOf(key)];
  const seen = (saw: number | null | undefined) => (saw == null ? {} : { saw });
  return {
    /** What it has. */
    has: (what: unknown, saw = now) => act<ChangedCollection>("/v1/do/collection.change", { in: key, ...seen(saw), what }, touches),
    /** What it does, and who works with it. */
    does: (what: unknown, saw = now) => act<ChangedKind>("/v1/do/kind.change", { key, ...seen(saw), what }, touches),
  };
}
export type KindActs = ReturnType<typeof useKindActs>;
