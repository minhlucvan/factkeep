import { Tile } from "../../design/tile.tsx";
import { LOOKS } from "../looks.ts";
import { useGoing } from "../using.tsx";
import { ago, nameOf, wholeTime } from "../words.ts";
import { useHarnessed } from "./harnessed.ts";
import { whyStopped, type Harnessed } from "./talk.ts";

/** The agents that stopped by themselves, for example at a limit. */
export const useStopped = (): Harnessed[] => useHarnessed().agents.flatMap(({ line }) => (whyStopped(line, Date.now()) ? [line] : []));

/** Nobody else says to a person that an agent stopped, so Today does. */
export function StoppedThemselves({ all }: { all: readonly Harnessed[] }) {
  const { link } = useGoing();
  if (!all.length) return null;
  return (
    <section aria-label="Stopped by itself">
      <h3 aria-level={2}>Stopped by itself</h3>
      <ul aria-label="Stopped by itself">
        {all.map((line) => {
          const { agent, halted, work } = line;
          const at = halted && Date.parse(halted.at);
          const { href, onOpen } = link(`/${agent}`);
          return (
            <li key={agent}>
              <Tile look={LOOKS.agent} />
              <b>
                <a href={href} onClick={onOpen}>
                  <bdi>{nameOf(agent)}</bdi>
                </a>
              </b>
              <span className="x">
                <bdi>{whyStopped(line, Date.now())}</bdi>
                {work.computer && (
                  <>
                    <br />
                    On “<bdi>{work.computer}</bdi>”
                  </>
                )}
              </span>
              {at !== undefined && (
                <span className="soft r" title={wholeTime(at)}>
                  {ago(at, Date.now())}
                </span>
              )}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
