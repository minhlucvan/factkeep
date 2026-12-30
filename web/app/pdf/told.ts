/** Why nothing of a PDF can be shown. */
export type Why = "locked" | "damaged" | "not come";
/** What of a page is not in its drawing. */
export type Lack = "letters" | "pictures";
/** All that the closed frame says to the app. */
export type Told = { is: "open"; pages: number } | { is: "drawn" } | { is: "high"; by: number } | { is: "lacks"; what: Lack } | { /** The name of a part that this file needs. */ is: "wants"; what: string } | { is: "not"; why: Why };
/** What the app gives into the frame, once. */
export type Given = { /** What draws, as a script. */ draws: string; /** What reads the file, as a script. */ reads: string; file: ArrayBuffer };
/** What the app gives when the frame wants a part. Without `bytes` there is none, or it did not come. */
export type Part = { what: string; bytes?: ArrayBuffer };

const WHY: Record<Why, string> = {
  locked: "This PDF has a password, so it cannot be shown here.",
  damaged: "This PDF is damaged, so it cannot be shown here.",
  "not come": "What shows a PDF did not come. Load the page again.",
};
const LACKS: readonly Lack[] = ["letters", "pictures"];
/** No browser draws a page higher than about this. */
const MOST_HIGH = 30_000_000;

export const whyNot = (why: Why): string => WHY[why];

export function lacks(all: ReadonlySet<Lack>): string | undefined {
  const named = LACKS.filter((one) => all.has(one));
  return named.length ? `Some ${named.join(" and ")} of this PDF are not shown here.` : undefined;
}

/** A file of a stranger was read in there. So its words are never shown, and what we do not know is as if it was not said. */
export function told(said: unknown): Told | undefined {
  if (typeof said !== "object" || said === null) return undefined;
  const { is, pages, by, what, why } = said as Record<string, unknown>;
  if (is === "drawn") return { is };
  if (is === "open" && typeof pages === "number" && Number.isSafeInteger(pages) && pages > 0) return { is, pages };
  if (is === "high" && typeof by === "number" && by > 0 && by <= MOST_HIGH) return { is, by: Math.ceil(by) };
  if (is === "lacks") {
    const known = LACKS.find((one) => one === what);
    return known && { is, what: known };
  }
  if (is === "wants" && typeof what === "string") return { is, what };
  if (is === "not" && typeof why === "string" && Object.hasOwn(WHY, why)) return { is, why: why as Why };
  return undefined;
}
