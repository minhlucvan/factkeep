import { useEffect, useReducer, useState, type ReactNode } from "react";

import { Button } from "../design/button.tsx";
import { toPage } from "./heights.ts";

/** Files of the app that come after the first load, because few people begin there. */
export class Part<All> {
  #all: All | undefined;
  #coming: Promise<All> | undefined;
  readonly #load: () => Promise<All>;

  constructor(load: () => Promise<All>) {
    this.#load = load;
  }

  /** What is here already. */
  get here(): All | undefined {
    return this.#all;
  }

  /** One that failed is asked for again. */
  get(): Promise<All> {
    this.#coming ??= this.#load().then(
      (all) => (this.#all = all),
      (error: unknown) => {
        this.#coming = undefined;
        throw error;
      },
    );
    return this.#coming;
  }
}

/** Draws with a part of the app. Nearly always it is here before anybody presses, and then nothing waits. */
export function Later<All>({ part, children }: { part: Part<All>; children: (all: All) => ReactNode }) {
  const [, draw] = useReducer((turn: number) => turn + 1, 0);
  const [isLost, setLost] = useState(false);
  const { here } = part;
  useEffect(() => {
    if (here) return;
    let isOver = false;
    part.get().then(
      () => {
        if (isOver) return;
        draw();
        // The page took the place of the words that stood here, and the keyboard goes with it.
        requestAnimationFrame(() => {
          if (document.activeElement === document.body) toPage();
        });
      },
      () => !isOver && setLost(true),
    );
    return () => {
      isOver = true;
    };
  }, [here, part]);
  if (here) return children(here);
  return (
    <main id="main" className="alone">
      {isLost ? (
        <>
          <p role="alert">This page did not come. Perhaps there is a newer Factkeep since you opened it.</p>
          <Button kind="main" onClick={() => location.reload()}>
            Load it again
          </Button>
        </>
      ) : (
        <p className="soft opening">Opening…</p>
      )}
    </main>
  );
}
