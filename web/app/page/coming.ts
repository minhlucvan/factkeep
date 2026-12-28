import { useEffect, useState } from "react";

/** A part of the app that is loaded only when someone needs it. If it did not come, the next page asks again. */
export function coming<Part>(load: () => Promise<Part>): (isWanted: boolean) => { part?: Part; why?: unknown } {
  let asked: Promise<Part> | undefined;
  return function useComing(isWanted) {
    const [now, setNow] = useState<{ part?: Part; why?: unknown }>({});
    useEffect(() => {
      if (!isWanted) return;
      let isOver = false;
      asked ??= load();
      asked.then(
        (part) => {
          if (!isOver) setNow({ part });
        },
        (why: unknown) => {
          asked = undefined;
          if (!isOver) setNow({ why });
        },
      );
      return () => {
        isOver = true;
      };
    }, [isWanted]);
    // What is here stays, for whoever needs it once more.
    return isWanted || now.part ? now : {};
  };
}
