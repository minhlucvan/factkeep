import { Fragment } from "react";

import type { Covered } from "./covers.ts";

/** What a yes covers and the text does not show. It stands beside the yes, always open. */
export const CoversBox = ({ all }: { all: readonly Covered[] }) => (
  <section aria-label="Your yes also covers">
    <p>
      <b>Your yes also covers</b>
    </p>
    <ul>
      {all.map(({ says, names = [] }, at) => (
        <li key={at}>
          <bdi>{says}</bdi>{" "}
          {names.map(({ name, words }, at) => (
            <Fragment key={at}>
              {at > 0 && ", "}
              <bdi>{name}</bdi>
              {words && <> (<bdi>{words}</bdi>)</>}
            </Fragment>
          ))}
        </li>
      ))}
    </ul>
  </section>
);
