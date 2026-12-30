import { Fragment } from "react";

import { pageAddress, taskAddress } from "../journal/index.tsx";
import type { Covered } from "./covers.ts";
import { To } from "./parts.tsx";

const leadsTo = (key: string): string => (key.startsWith("sys/tasks/") ? taskAddress(key) : key.startsWith("agents/") ? `/${key}` : pageAddress(key));

/** What a yes covers and the text does not show. It stands beside the yes, always open. */
export const CoversBox = ({ all }: { all: readonly Covered[] }) => (
  <section className="yes-covers" aria-label="Your yes also covers">
    <p>
      <b>Your yes also covers</b>
    </p>
    <ul>
      {all.map(({ says, names = [] }, at) => (
        <li key={at}>
          <bdi>{says}</bdi>{" "}
          {names.map(({ name, words, key }, at) => (
            <Fragment key={at}>
              {at > 0 && ", "}
              {key ? <To to={leadsTo(key)}><bdi>{name}</bdi></To> : <bdi>{name}</bdi>}
              {words && <> (<bdi>{words}</bdi>)</>}
            </Fragment>
          ))}
        </li>
      ))}
    </ul>
  </section>
);
