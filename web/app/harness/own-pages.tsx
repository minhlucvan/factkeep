import { useState } from "react";

import type { Agents } from "../../client/shapes.ts";
import { Row } from "../../design/row.tsx";
import { useGoing } from "../using.tsx";
import { isItsPage, PAGES, placeAddress, shownAt, skillAddress } from "./places.ts";
import { skillsIn, useFolder } from "./skills.ts";

type Line = Agents["agents"][number];

/** The handbook of an agent in the list at the side, with its skills and what it learned below it. */
export function ItsHandbook({ line, depth }: { line: Line; depth: number }) {
  const { agent } = line;
  const { place, link } = useGoing();
  const at = shownAt(place.query);
  const isWithin = place.path === `/${agent}` && !place.query.has("setup") && isItsPage(at);
  const [isTurned, setTurned] = useState(false);
  // Whoever is at one of these pages sees where that is.
  const isShown = isWithin !== isTurned;
  const { value } = useFolder(isShown ? line : undefined);
  const skill = isWithin && at === "skill" ? place.query.get("skill") : null;
  return (
    <li>
      <Row {...PAGES.handbook} {...link(placeAddress(agent, "handbook"))} isHere={isWithin && at === "handbook"} depth={depth} inside={{ isShown, onTurn: () => setTurned(!isTurned) }} />
      {isShown && (
        <ul>
          {skillsIn(value).map(({ id, name }) => (
            <li key={id}>
              <Row look={PAGES.skill.look} name={name} {...link(skillAddress(agent, id))} isHere={skill === id} depth={depth + 1} />
            </li>
          ))}
          <li>
            <Row {...PAGES.learned} {...link(placeAddress(agent, "learned"))} isHere={isWithin && at === "learned"} depth={depth + 1} />
          </li>
        </ul>
      )}
    </li>
  );
}
