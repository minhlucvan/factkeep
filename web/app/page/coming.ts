import { useEffect, useState } from "react";

/** A part of the app that is loaded only when someone needs it. If it did not come, the next page asks again. */
export function coming<Part>(load: () => Promise<Part>): (isWanted: boolean) => { part?: Part; why?: unknown } {
  let asked: Promise<Part> | undefined;
  /** What came once is in the first drawing of the next page, which takes the keyboard only if it is there at once. */
  let here: { part?: Part } = {};
  return function useComing(isWanted) {
    const [now, setNow] = useState<{ part?: Part; why?: unknown }>(here);
    useEffect(() => {
      if (!isWanted) return;
      let isOver = false;
      asked ??= load();
      asked.then(
        (part) => {
          if (here.part !== part) here = { part };
          if (!isOver) setNow(here);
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
