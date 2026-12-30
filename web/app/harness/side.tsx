import { useState, type ReactNode } from "react";

import type { Agents } from "../../client/shapes.ts";
import { Row } from "../../design/row.tsx";
import { lookOfAgent, LOOKS } from "../looks.ts";
import { AGENTS } from "../questions.ts";
import { useAnswer, useGoing } from "../using.tsx";
import { nameOf } from "../words.ts";
import { pageAddressOf, useHarnessed } from "./harnessed.ts";
import { PLACES, placeAddress } from "./places.ts";

/** The pages that plugins bring, each with its agents, and in each agent what lies in its folder. `within` is the agent that
 * is open, or one of whose pages is, and `pagesOf` draws those pages. */
export function SideAgents({ within, more, pagesOf }: { within: string | undefined; more: (agent: string) => ReactNode; pagesOf: (agent: string, depth: number) => ReactNode }) {
  const { place, link } = useGoing();
  const { pages, agents } = useHarnessed();
  const [open, setOpen] = useState<ReadonlySet<string>>(new Set());
  const turn = (id: string) => () => setOpen((was) => new Set(was.has(id) ? [...was].filter((one) => one !== id) : [...was, id]));
  const at = place.query.get("at");
  const { value } = useAnswer<Agents>(agents.length ? AGENTS : null);
  const lookOf = (agent: string) => {
    const line = value?.agents.find((one) => one.agent === agent);
    return line ? lookOfAgent(line) : LOOKS.agent;
  };
  return pages.map((page) => {
    const to = pageAddressOf(page);
    const own = agents.filter((one) => one.page === page);
    const isWithin = own.some(({ line }) => within === line.agent);
    // Whoever is at one of the agents sees where that is. Until then a press opens it.
    const isShown = isWithin !== open.has(to);
    return (
      <div key={to}>
        <Row look={LOOKS.agent} name={page.title} {...link(to)} isHere={place.path === to} inside={own.length ? { isShown, onTurn: turn(to) } : undefined} />
        {isShown && (
          <ul>
            {own.map(({ line: { agent } }) => {
              const isHere = place.path === `/${agent}`;
              const isInside = within === agent && (!isHere || PLACES.some(({ id }) => id === at));
              const isOpen = isInside !== open.has(agent);
              return (
                <li key={agent}>
                  <Row look={lookOf(agent)} name={nameOf(agent)} {...link(`/${agent}`)} isHere={isHere && (!isInside || !isOpen)} depth={1} inside={{ isShown: isOpen, onTurn: turn(agent) }} more={more(agent)} />
                  {isOpen && (
                    <ul>
                      {PLACES.map(({ id, name, look }) => (
                        <li key={id}>
                          <Row look={look} name={name} {...link(placeAddress(agent, id))} isHere={isHere && at === id} depth={2} />
                        </li>
                      ))}
                      {pagesOf(agent, 2)}
                    </ul>
                  )}
                </li>
              );
            })}
          </ul>
        )}
      </div>
    );
  });
}
