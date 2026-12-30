import type { MovedPlace, PageAt } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
import { movedSays, putInto } from "../frame/index.tsx";
import type { Change } from "../keys.ts";
import { touchedBy, valueOf } from "../questions.ts";
import { many, parents } from "../words.ts";

/** Some pages by their keys, each with its name. */
export type Pages = ReadonlyMap<string, string>;
/** What came of it. `why` says what stopped it on the way, and then `undo` takes back what was done until there. */
export type Outcome = { count: number; says: string; undo?: () => Promise<void>; why?: unknown };
type Doing = {
  space: Pick<Space, "act" | "asStored">;
  /** Goes along if this page is read now. */
  follow: (from: string, to: string) => void;
};

/** Does a change on all these pages, one after the other. */
export async function changeAll({ space, follow }: Doing, change: Change, pages: Pages): Promise<Outcome> {
  const back: (() => Promise<unknown>)[] = [];
  const got: MovedPlace[] = [];
  const move = async (from: string, to: string) => {
    const moved = await space.act<MovedPlace>("/v1/do/place.move", { key: from, to }, [...touchedBy(from), ...touchedBy(to)]);
    follow(from, to);
    return moved;
  };
  let why: unknown;
  try {
    // Each can change what may lie there, or what the next one is counted from.
    for (const key of pages.keys()) {
      if (change.is === "move") {
        // It is there already.
        if ((parents(key).at(-1) ?? "") === change.to) continue;
        const { goal, got: moved } = await putInto(key, change.to, (goal) => move(key, goal));
        got.push(moved);
        back.push(() => move(goal, key));
        continue;
      }
      const { name, held } = change;
      const page = await space.asStored(key).catch((why: unknown) => {
        // A folder that nobody wrote a page for has nothing to put it in.
        throw why instanceof Refusal && why.status === 404 ? new Error(`${pages.get(key)} is a folder without a page of its own, so it has no properties`) : why;
      });
      const was = page.properties.list.find((one) => one.name === name)?.held ?? null;
      if (JSON.stringify(was) === JSON.stringify(held)) continue;
      const place = parents(key).at(-1);
      const set = (from: unknown, now: unknown) => space.act<PageAt>("/v1/do/page.set", { key, ...(place && { in: place }), name, was: from, now }, [...touchedBy(key), valueOf(key, name)]);
      await set(was, held);
      back.push(() => set(held, was));
    }
  } catch (error) {
    why = error;
  }
  const undo = async () => {
    for (const one of back.reverse()) await one();
  };
  const one = pages.size === 1 ? [...pages.values()][0]! : undefined;
  const says = !back.length ? `${one ?? "All of them"} ${one ? "has" : "have"} this already.` : change.is === "move" ? movedSays(one ?? many(got.length, "page"), togetherOf(got)) : `${change.called} of ${one ?? many(back.length, "page")} is ${change.words || "empty"} now.`;
  return { count: back.length, says, ...(back.length && { undo }), ...(why !== undefined && { why }) };
}

const togetherOf = (all: readonly MovedPlace[]): MovedPlace => {
  const together = <Name extends "needs_yes" | "tasks" | "mandates_new" | "mandates_gone" | "stayed">(name: Name) => all.flatMap((one) => (one[name] ?? []) as readonly unknown[]);
  return { ...all[0]!, needs_yes: together("needs_yes"), tasks: together("tasks"), mandates_new: together("mandates_new"), mandates_gone: together("mandates_gone"), stayed: together("stayed") } as MovedPlace;
};
