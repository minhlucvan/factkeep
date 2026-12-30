import type { Mentioned, PageAt } from "../../client/shapes.ts";
import type { Look } from "../../design/tile.tsx";
import { pageAddress } from "../journal/index.tsx";
import { agentOf } from "../brief.ts";
import { LOOKS } from "../looks.ts";
import { usePlace } from "../place.ts";
import { stepsWith } from "../questions.ts";
import { useNames } from "../tasks/index.tsx";
import { useAnswer, useSpace } from "../using.tsx";
import { calledAs, many, nameOf } from "../words.ts";
import type { OneThing } from "./going.ts";
import { askRow, handedRow, inSentences, mineRow, pageOfSteps, saysOfAsk, yesRow } from "./rows.ts";

/** One thing that waits, as a row says it: its name, who made it, what happened, and where all of it stands. `did` is what
 * happened alone, if that is no reason. */
export type ThingRow = { name: string; look: Look; who: string | null | undefined; did?: string | undefined; says: string; to: string | undefined };

/** Its page, open at these words. */
export const talkAddress = ({ page, thread }: Pick<Mentioned, "page" | "thread">): string => `${pageAddress(page.key)}#${encodeURIComponent(thread)}`;

/** The server names steps by the id of their page, so where that stands is asked for. */
export function useRowOf(thing: OneThing): ThingRow {
  const { me } = useSpace();
  const steps = thing.is === "yes" ? pageOfSteps(thing.one) : undefined;
  const { value } = useAnswer<{ page: PageAt }>(steps === undefined ? null : stepsWith(steps));
  const key = value?.page.key;
  const { one: listed } = usePlace(key ?? null);
  const called = useNames(thing.is === "talk" ? [thing.one.page.key] : []);
  if (thing.is === "talk") return { name: called(thing.one.page.key), look: { sign: "ask", tone: "blue" }, who: thing.one.by, says: `${nameOf(thing.one.by)} wrote to you`, to: talkAddress(thing.one) };
  if (thing.is === "brief") return { name: thing.one.text, look: LOOKS.agent, who: thing.one.for, says: `${agentOf(thing.one)} would make ${many(thing.one.pages.length, "page")}`, to: undefined };
  if (thing.is === "handed") {
    const { name, look, says } = handedRow(thing.one, me.name);
    return { name, look, who: null, did: thing.one.title, says: inSentences(says), to: undefined };
  }
  if (thing.is === "mine") {
    const { name, look, says, to } = mineRow(thing.one);
    return { name, look, who: null, says: inSentences(says), to };
  }
  if (thing.is === "alike") {
    const { by, properties, of } = thing.one;
    const changes = of.flatMap(({ changes = [] }) => changes);
    const names = properties.map((name) => changes.find(({ property }) => property === name)?.called).map((called, at) => calledAs(properties[at]!, called));
    const list = new Intl.ListFormat("en-GB");
    const titles = of.map(({ title }) => title);
    const says = list.format(titles.length > 3 ? [...titles.slice(0, 2), `${titles.length - 2} more`] : titles);
    return { name: `${many(of.length, "change")} of ${list.format(names)}`, look: { sign: "data", tone: "teal" }, who: by, says, to: undefined };
  }
  if (thing.is === "ask") {
    const { look, to } = askRow(thing.one, me.name);
    return { name: thing.one.title, look, who: thing.one.held_by ?? thing.one.for, says: saysOfAsk(thing.one), to };
  }
  const { name, look, says, to } = yesRow(key && listed?.page ? { ...thing.one, looks: { [key]: listed.page } } : thing.one, me.name, key);
  return { name, look, who: thing.one.by, did: thing.one.kind === "stopped" ? undefined : says[0], says: inSentences(says), to };
}
