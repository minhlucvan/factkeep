import { Refusal } from "../../client/wire.ts";
import type { Telling } from "../using.tsx";
import { whyOf } from "../words.ts";

/** What one value told the person. It goes when it is not true any more, and nothing else goes with it. */
export type Told = { tell: (words: string) => void; over: () => void };
export function toldBy({ tell, untell }: Telling): Told {
  let last: string | undefined;
  return {
    tell: (words) => {
      last = words;
      tell(words);
    },
    over: () => {
      if (last !== undefined) untell?.(last);
      last = undefined;
    },
  };
}

/** `nothing` is for a value that was not sent. */
export type Saved = "saved" | "refused" | "nothing";

/** Saves what stands in a box. Leaving the box saves it too, but a value that was refused goes out again only when somebody
 * asks for it, or it would be refused with each press elsewhere, also with the one that closes the words about it. */
export function leaving(told: Told): { save: (words: string, how: "asked" | "left", send: () => Promise<void>) => Promise<Saved>; leaves: () => boolean } {
  let isBusy = false;
  let refused: string | undefined;
  return {
    save: async (words, how, send) => {
      if (isBusy || (how === "left" && words === refused)) return "nothing";
      isBusy = true;
      try {
        await send();
        // The box goes away now, and with that the keyboard leaves it once more.
        told.over();
        return "saved";
      } catch (error) {
        isBusy = false;
        refused = words;
        told.tell(error instanceof Refusal && error.fits.length ? `${whyOf(error)} Change it, or press Escape.` : whyOf(error));
        return "refused";
      }
    },
    /** Nothing is saved any more. Says whether that is new. */
    leaves: () => {
      const isNew = !isBusy;
      isBusy = true;
      told.over();
      return isNew;
    },
  };
}
