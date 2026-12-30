import { useState, type ReactElement } from "react";

import type { Agents, Members, Places, TaskLine } from "../../client/shapes.ts";
import { Menu, type MenuItem } from "../../design/menu.tsx";
import { AGENTS, MEMBERS, placesIn } from "../questions.ts";
import { useAnswer, useSpace } from "../using.tsx";
import { isAgent, nameOf, placeName } from "../words.ts";
import { movesOf, STANDS, type Standing } from "./people.ts";

/** Whoever can do it: the people first, then the agents, and nobody in particular. */
export function WhoMenu({ trigger, at, onChoose }: { trigger: ReactElement; at: string | null; onChoose: (who: string | null) => void }) {
  const { me } = useSpace();
  const [isOpen, setOpen] = useState(false);
  const { value } = useAnswer<Members>(isOpen ? MEMBERS : null);
  // An agent can have a handbook and no login yet. The task waits until it comes.
  const { value: seats } = useAnswer<Agents>(isOpen ? AGENTS : null);
  const item = (name: string): MenuItem => ({ id: name, name: name === me.name ? "You" : nameOf(name), sign: isAgent(name) ? "agent" : "person", isChosen: name === at });
  const prepared = (seats?.agents ?? []).filter(({ approved, seat, stands }) => approved !== undefined && seat.place === "writes" && stands !== "out").map(({ agent }) => agent);
  const all = [...new Set([...(value?.members ?? []).filter(({ role }) => role !== "read").map(({ name }) => name), ...prepared])].toSorted((one, other) => Number(other === me.name) - Number(one === me.name) || Number(isAgent(one)) - Number(isAgent(other)) || one.localeCompare(other, "en-GB"));
  const items = value ? all.map(item) : [{ id: "wait", name: "Opening…", isOff: true }];
  return <Menu trigger={trigger} onOpen={setOpen} groups={[{ items: [{ id: "", name: "Whoever fits", sign: "people", isChosen: at === null }] }, { items }]} onChoose={(id) => onChoose(id || null)} />;
}

/** The page where it stands: one of the first places, or none. */
export function PageOfMenu({ trigger, at, onChoose }: { trigger: ReactElement; at: string | null; onChoose: (page: string | null, name: string) => void }) {
  const [isOpen, setOpen] = useState(false);
  const { value } = useAnswer<Places>(isOpen ? placesIn("") : null);
  const all = value?.places.map(({ key, page, written }) => ({ id: key, name: page?.title ?? placeName(key, written), sign: "doc" as const, isChosen: key === at })) ?? [{ id: "wait", name: "Opening…", isOff: true }];
  return <Menu trigger={trigger} onOpen={setOpen} groups={[{ items: [{ id: "", name: "No page", sign: "close", isChosen: at === null }] }, { items: all }]} onChoose={(id) => onChoose(id || null, all.find((one) => one.id === id)?.name ?? "")} />;
}

/** Where it goes. What nobody can do by hand is not offered. */
export function StateMenu({ trigger, line, onChoose }: { trigger: ReactElement; line: TaskLine; onChoose: (to: Standing) => void }) {
  const { me } = useSpace();
  const moves = movesOf(line, me);
  if (!moves.length) return trigger;
  return <Menu trigger={trigger} groups={[{ items: moves.map((to) => ({ id: to, name: to === "dropped" ? "Drop it" : to === "writing" ? "Take it back" : STANDS[to].words, sign: to === "done" ? "check" : to === "dropped" ? "close" : to === "writing" ? "back" : "forward", isBad: to === "dropped" })) }]} onChoose={(id) => onChoose(id as Standing)} />;
}
