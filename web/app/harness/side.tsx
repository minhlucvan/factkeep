import { useState } from "react";

import type { AtWork } from "../../client/shapes.ts";
import { Row } from "../../design/row.tsx";
import { LOOKS } from "../looks.ts";
import { AT_WORK } from "../questions.ts";
import { useAnswer, useGoing } from "../using.tsx";
import { nameOf, plainTitle } from "../words.ts";
import { pageAddressOf, useHarnessed } from "./harnessed.ts";
import { PLACES, placeAddress } from "./places.ts";

/** The pages that plugins bring, each with its agents, and in each agent what lies in its folder. */
export function SideAgents() {
  const { place, link } = useGoing();
  const { pages, agents } = useHarnessed();
  const [open, setOpen] = useState<ReadonlySet<string>>(new Set());
  const turn = (id: string) => () => setOpen((was) => new Set(was.has(id) ? [...was].filter((one) => one !== id) : [...was, id]));
  const { value: atWork } = useAnswer<AtWork>(agents.length ? AT_WORK : null);
  const worksOn = (agent: string): string | undefined => {
    const [first] = atWork?.agents.find(({ key }) => key === agent)?.works ?? [];
    return first && `works on “${plainTitle(first.title)}”`;
  };
  const at = place.query.get("at");
  return pages.map((page) => {
    const to = pageAddressOf(page);
    const own = agents.filter((one) => one.page === page);
    const isWithin = own.some(({ line }) => place.path === `/${line.agent}`);
    // Whoever is at one of the agents sees where that is. Until then a press opens it.
    const isShown = isWithin !== open.has(to);
    return (
      <div key={to}>
        <Row look={LOOKS.agent} name={page.title} {...link(to)} isHere={place.path === to} works={isShown ? undefined : own.map(({ line }) => worksOn(line.agent)).find(Boolean) && "agents work"} inside={own.length ? { isShown, onTurn: turn(to) } : undefined} />
        {isShown && (
          <ul>
            {own.map(({ line: { agent } }) => {
              const isHere = place.path === `/${agent}`;
              const isInside = isHere && PLACES.some(({ id }) => id === at);
              const isOpen = isInside !== open.has(agent);
              return (
                <li key={agent}>
                  <Row look={LOOKS.agent} name={nameOf(agent)} {...link(`/${agent}`)} isHere={isHere && (!isInside || !isOpen)} depth={1} works={worksOn(agent)} inside={{ isShown: isOpen, onTurn: turn(agent) }} />
                  {isOpen && (
                    <ul>
                      {PLACES.map(({ id, name, look }) => (
                        <li key={id}>
                          <Row look={look} name={name} {...link(placeAddress(agent, id))} isHere={isHere && at === id} depth={2} />
                        </li>
                      ))}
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
