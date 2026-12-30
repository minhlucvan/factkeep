import type { ReactNode } from "react";

import type { Places } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { addressOf } from "../frame/index.tsx";
import { To } from "../link.tsx";
import { lookOf } from "../looks.ts";
import { useNewPage } from "../new-page.tsx";
import { folderAddress, placesIn } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { namesIn } from "../words.ts";
import "./its-space.css";

/** The pages below an agent. They are pages as all others, and everybody in the space can read them. */
export function ItsSpace({ agent, children }: { agent: string; children?: ReactNode }) {
  const { value } = useAnswer<Places>(placesIn(agent));
  const newPage = useNewPage();
  const places = value?.places ?? [];
  const nameOf = namesIn(places);
  const more = (value?.total ?? 0) - places.length;
  return (
    <section aria-label="Its pages">
      <h2>Its pages</h2>
      <ul className="its-space">
        {children}
        {places.map(({ key, page, below }) => (
          <li key={key}>
            <To to={addressOf(key, page)}>
              <Tile look={lookOf(key, page)} />
              <span>{nameOf(key)}</span>
              {below > 0 && <small>{below.toLocaleString("en-GB")}</small>}
            </To>
          </li>
        ))}
        {more > 0 && (
          <li>
            <To to={folderAddress(agent)}>{more.toLocaleString("en-GB")} more</To>
          </li>
        )}
        {newPage && (
          <li>
            <button type="button" className="soft" onClick={({ altKey }) => newPage(agent, { isAtOnce: altKey })}>
              <Sign name="plus" />
              New page
            </button>
          </li>
        )}
      </ul>
    </section>
  );
}
