import type { Tip } from "../client/shapes.ts";
import { Label } from "../design/label.tsx";
import "./tip-words.css";

const PARTS = [
  ["when", "When"],
  ["do", "Do"],
  ["why", "Why"],
  ["not_when", "Not when"],
  ["ends_if", "It ends if"],
] as const;

export type TipPart = { name: string; /** `null` was taken out. */ words: string | null; isOther: boolean };

/** What a tip says. Next to an older one, each part knows whether it says something else now. */
export function partsOf(tip: Tip, older?: Tip): TipPart[] {
  return PARTS.flatMap(([part, name]) => {
    const [now, was] = [tip[part], older?.[part]];
    return now || was ? [{ name, words: now ?? null, isOther: older !== undefined && now !== was }] : [];
  });
}

const NAMES = ["title", ...PARTS.map(([part]) => part)];
/** The tip in what is stored, or nothing if it is none, or if it says more than these words show. */
export function tipIn(stored: unknown): Tip | undefined {
  const fact = stored as { fact?: { value?: { _tip?: Tip } }; value?: { _tip?: Tip } } | null;
  const tip = (fact?.fact ?? fact)?.value?._tip;
  if (typeof tip !== "object" || tip === null || !tip.title || !tip.do) return undefined;
  return Object.entries(tip).every(([name, words]) => NAMES.includes(name) && typeof words === "string") ? tip : undefined;
}

/** The words of a tip, part by part. Next to an older one it marks what is different. */
export function TipWords({ tip, older }: { tip: Tip; older?: Tip }) {
  return (
    <dl className="tip-parts">
      {partsOf(tip, older).map(({ name, words, isOther }) => (
        <div key={name}>
          <dt className="soft">{name}</dt>
          <dd className={older && !isOther ? "soft" : undefined}>
            {words === null ? "Taken out" : <bdi>{words}</bdi>} {isOther && <Label tone="blue">changed</Label>}
          </dd>
        </div>
      ))}
    </dl>
  );
}
