import type { LeadsTo, NewValue } from "../../../client/shapes.ts";
import { toldOf } from "../../folder/index.tsx";
import type { Here } from "./here.ts";
import { Choices, type Line, type Spot } from "./menu.tsx";

/** What a page knows about the values and links in its text. */
export type Known = { links: Readonly<Record<string, LeadsTo>>; values: readonly NewValue[] };
export type Asked = { spot: Spot; value: NewValue } | { spot: Spot; one: LeadsTo & { to: null } };

/** What a menu can say about this. Without anything to say, a link is only followed. */
export function askedBy(here: Here, spot: Spot, { links, values }: Known): Asked | undefined {
  const value = values.find(({ cite }) => cite === here.cite);
  if (value) return { spot, value };
  const one = here.link !== undefined && Object.hasOwn(links, here.link) ? links[here.link] : undefined;
  return one?.to === null && one.one_of?.length ? { spot, one } : undefined;
}

/** What a value was and who changed it, or which pages a link could mean. */
export function Leading({ asked, onGo, onClose }: { asked: Asked; onGo: (page: { key: string; opens: boolean }) => void; onClose: () => void }) {
  if ("value" in asked) {
    const { of, was, open } = toldOf(asked.value, Date.now());
    return <Choices name={of} says={[of, was]} lines={[{ id: "open", name: open, sign: "doc" }]} spot={asked.spot} onClose={onClose} onChoose={() => onGo({ key: asked.value.key, opens: true })} />;
  }
  const pages = asked.one.one_of ?? [];
  const lines: Line[] = pages.map(({ key, title }) => ({ id: key, name: title, says: key, sign: "doc" }));
  return <Choices name="Which page is meant?" says={["Which page is meant?"]} lines={lines} spot={asked.spot} onClose={onClose} onChoose={(id) => onGo(pages.find(({ key }) => key === id)!)} />;
}
