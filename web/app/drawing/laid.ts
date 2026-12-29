import { useEffect, useRef, useState } from "react";

import type { Graph } from "../../client/shapes.ts";
import { settle } from "./layout.ts";
import { build, type GraphPlace, type Thing } from "./things.ts";

export type Laid = { things: Thing[]; places: GraphPlace[] };

/** The answer with a place for each thing. A large one takes some moments, and until then the last one stays. */
export function useLaid(value: Pick<Graph, "things" | "lines"> | undefined, names: readonly { key: string; name: string }[]): Laid | undefined {
  const [laid, setLaid] = useState<Laid>();
  const last = useRef<Laid>(undefined);
  useEffect(() => {
    if (!value) return;
    const next = build(value, names, last.current?.things);
    const steps = settle(next.things);
    let timer = 0;
    const go = () => {
      const until = performance.now() + 40;
      while (performance.now() < until) {
        if (!steps.next().done) continue;
        last.current = next;
        return setLaid(next);
      }
      timer = window.setTimeout(go);
    };
    go();
    return () => clearTimeout(timer);
  }, [value, names]);
  return laid;
}
