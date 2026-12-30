import { useEffect, useRef } from "react";

import type { Commit } from "../../client/shapes.ts";
import { besidesOf, belowOf, pageOf, TODAY, TRUST, versionsOf } from "../questions.ts";
import { useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { actOn } from "./begun.ts";
import { isPolicy } from "./holding.tsx";

export type Does = <Value>(path: string, body: unknown, also?: readonly string[]) => Promise<Value | undefined>;

/** What is old when this page changed. */
export const touchedIn = (key: string): string[] => [...(isPolicy(key) ? [TRUST, TODAY] : []), pageOf(key), versionsOf(key), besidesOf(key), belowOf(key)];

/** Does one thing, once, and says if it did not work. `page` is the one that it is about, if that can be new. */
export function useDoes(touched: readonly string[], page = ""): Does {
  const space = useSpace();
  const { tell } = useTelling();
  const isBusy = useRef(false);
  return async <Value,>(path: string, body: unknown, also: readonly string[] = []): Promise<Value | undefined> => {
    if (isBusy.current) return undefined;
    isBusy.current = true;
    try {
      return await actOn<Value>(space, page, path, body, [...touched, ...also]);
    } catch (error) {
      tell(whyOf(error));
      return undefined;
    } finally {
      isBusy.current = false;
    }
  };
}

/** Tells the server once for each version that this person has it before them. */
export function useLooked(place: string, version: number | undefined, at: Commit | undefined): void {
  const space = useSpace();
  const told = useRef("");
  useEffect(() => {
    const which = `${version} ${place}`;
    if (version === undefined || at === undefined || told.current === which) return;
    told.current = which;
    void space.looked(place, at, [TODAY]);
  }, [space, place, version, at]);
}
