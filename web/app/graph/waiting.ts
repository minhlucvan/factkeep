import type { Today } from "../../client/shapes.ts";
import { waitsForMe } from "../waits.ts";

/** The number of Today, also with what is not on a map, such as a question. */
export const waitsIn = (day: Today | undefined, decides: boolean): number => (day && decides ? waitsForMe(day, decides) : 0);
