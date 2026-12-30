import type { ShownView } from "../../client/views.ts";
import { Refusal } from "../../client/wire.ts";
import { useAnswer } from "../using.tsx";

/** A server that is away or busy took nothing from anybody. Every other no did. */
const isTaken = (why: unknown): boolean => why instanceof Refusal && !why.isPassing;

/** What stays there while the next answer is on its way, or the page would jump at each turn. After a refusal nothing stays:
 * the next turn would show again what this person may no longer see. */
export const lastOf = (last: ShownView | undefined, { value, why }: { value: ShownView | undefined; why: unknown }): ShownView | undefined => (isTaken(why) ? undefined : (value ?? last));

/** What a view shows. The answers keep the one from before beside a refusal, and here it is gone. */
export function useShown(question: string | null): { value: ShownView | undefined; why: unknown } {
  const { value, why } = useAnswer<ShownView>(question);
  return { value: isTaken(why) ? undefined : value, why };
}
