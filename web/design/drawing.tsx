import { Sign, type SignName } from "./signs.tsx";
import "./drawing.css";

/** Six colours for places, one for all others, and one for each way that a thing can stand. */
export const PLACE_DOTS = ["green", "blue", "orange", "pink", "yellow", "teal"] as const;
export const DOTS = [...PLACE_DOTS, "other", "approved", "nobody", "waits", "old"] as const;
export type DotColor = (typeof DOTS)[number];

/** The sign that someone gave a page: one of ours, or one of their own such as an emoji. */
export type Mark = { sign: SignName } | { own: string };

/** A small round mark in the colour that something has in a drawing, or its own sign in this colour. A name always stands beside it. */
export const Dot = ({ color, mark }: { color: DotColor; mark?: Mark | undefined }) =>
  mark ? (
    <span className={`dot-sign dot-${color}`} aria-hidden="true">
      {"own" in mark ? mark.own : <Sign name={mark.sign} />}
    </span>
  ) : (
    <i className={`drawn-dot dot-${color}`} aria-hidden="true" />
  );

/** Words on the ground that says how something stands. */
export const StandingTag = ({ color, children }: { color: DotColor; children: string }) => <span className={`tag stands-${color}`}>{children}</span>;

const SIGNS = { closer: "M10 4v12M4 10h12", further: "M4 10h12", all: "M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4", close: "M5 5l10 10M15 5L5 15" } as const;
/** A button with one sign, on a box above a drawing. */
export function DrawingButton({ sign, name, onClick, isClose = false }: { sign: keyof typeof SIGNS; name: string; onClick: () => void; isClose?: boolean }) {
  return (
    <button type="button" className={isClose ? "drawing-button closes" : "drawing-button"} aria-label={name} title={name} onClick={onClick}>
      <svg className="i" viewBox="0 0 20 20" aria-hidden="true">
        <path d={SIGNS[sign]} />
      </svg>
    </button>
  );
}

/** How a line of this kind looks in the drawing. */
export const LineSample = ({ kind }: { kind: "rests" | "links" | "made" | "approved" }) => (
  <svg className={`line-sample is-${kind}`} viewBox="0 0 26 10" aria-hidden="true">
    <path d="M0 5h26" />
  </svg>
);
