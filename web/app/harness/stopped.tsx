import { useId } from "react";

import { until } from "../tasks/index.tsx";
import { useGoing } from "../using.tsx";
import { nameOf, wholeTime } from "../words.ts";
import { useHarnessed } from "./harnessed.ts";
import { whyStopped } from "./talk.ts";

/** The agents that stopped by themselves, for example at a limit. Nobody else says so to a person, so Today does. */
export function StoppedThemselves() {
  const { link } = useGoing();
  const title = useId();
  const now = Date.now();
  const all = useHarnessed().agents.flatMap(({ line }) => {
    const why = whyStopped(line, now);
    return why === undefined ? [] : [{ ...line, why }];
  });
  if (!all.length) return null;
  return (
    <section className="part" aria-labelledby={title}>
      <div className="part-head">
        <h2 id={title}>Stopped by itself</h2>
      </div>
      <ul className="stopped" aria-label="Stopped by itself">
        {all.map(({ agent, halted, work: { computer }, why }) => {
          const at = halted && Date.parse(halted.at);
          const { href, onOpen } = link(`/${agent}`);
          return (
            <li key={agent}>
              <b>
                <bdi>{nameOf(agent)}</bdi>
              </b>
              <span className="soft">
                {at !== undefined && (
                  <>
                    , <time title={wholeTime(at)}>{until(at, now)}</time>
                  </>
                )}
                {computer && (
                  <>
                    , on “<bdi>{computer}</bdi>”
                  </>
                )}
              </span>
              <p>
                <bdi>{why}</bdi>
              </p>
              <a className="button line" href={href} onClick={onOpen}>
                <bdi>{`Open ${nameOf(agent)}`}</bdi>
              </a>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
