import { Sign, type PageSign } from "./signs.tsx";

/** Quiet colours. Red is missing: it would look like a warning. */
export const TONES = ["grey", "orange", "yellow", "green", "teal", "blue", "pink"] as const;
export type Tone = (typeof TONES)[number];

/** What a page looks like, wherever its name stands. `own` is one sign of a font that someone chose, such as an emoji. */
export type Look = { sign: PageSign; tone: Tone; own?: string };

/** The picture part of a card: the sign of the page on its colour. */
export function Cover({ look: { sign, tone, own } }: { look: Look }) {
  return (
    <span className={`cover tone-${tone}`} aria-hidden="true">
      {own ?? <Sign name={sign} />}
    </span>
  );
}

/** The coloured tile before a name, or the large one above a title. */
export function Tile({ look: { sign, tone, own }, isLarge = false }: { look: Look; isLarge?: boolean }) {
  return (
    <span className={`tile tone-${tone}${isLarge ? " large" : ""}`} aria-hidden="true">
      {own ?? <Sign name={sign} />}
    </span>
  );
}
