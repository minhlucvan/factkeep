import type { ComponentProps } from "react";

import { Sign, type SignName } from "./signs.tsx";

/** The colours that a page gets by a rule. Red is missing: it would look like a warning. */
export const TONES = ["grey", "orange", "yellow", "green", "teal", "blue", "pink"] as const;
export type Tone = (typeof TONES)[number];
/** The colours that a person can choose. */
export type Color = Tone | "red";
export const isColor = (word: string): word is Color => word === "red" || TONES.some((one) => one === word);

/** What a page looks like, wherever its name stands. `own` is one sign of a font that someone chose, such as an emoji. */
export type Look = { sign: SignName; tone: Color; own?: string; /** What an agent runs with, small in the corner. */ mark?: SignName };

const Mark = ({ sign }: { sign: SignName | undefined }) =>
  sign && (
    <i className="corner" aria-hidden="true">
      <Sign name={sign} />
    </i>
  );

/** The picture part of a card: the sign of the page on its colour. */
export function Cover({ look: { sign, tone, own } }: { look: Look }) {
  return (
    <span className={`g tone-${tone}`} aria-hidden="true">
      {own ?? <Sign name={sign} />}
    </span>
  );
}

/** The coloured tile before a name, or the large one above a title. With `says` it is a button. */
export function Tile({ look: { sign, tone, own, mark }, isLarge = false, says, ...button }: { look: Look; isLarge?: boolean; says?: string } & Omit<ComponentProps<"button">, "className">) {
  if (says)
    return (
      <button {...button} type="button" className={`pic tone-${tone}`} aria-label={says}>
        {own ? <span aria-hidden="true">{own}</span> : <Sign name={sign} />}
        <Mark sign={mark} />
      </button>
    );
  return (
    <span className={`${isLarge ? "pic" : "glyph"} tone-${tone}`} aria-hidden="true">
      {own ?? <Sign name={sign} />}
      <Mark sign={mark} />
    </span>
  );
}
