import type { MandateLine } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Tile } from "../../design/tile.tsx";
import { Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { MANDATES, TODAY } from "../questions.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { daysAgo, large, mandateAddress, mandateName, nameOf, whyOf, wholeTime } from "../words.ts";
import { Part } from "./part.tsx";
import { didSoFar, pausedBy, untilWords } from "./telling.ts";

function Name({ one }: { one: MandateLine }) {
  const { href, onOpen } = useGoing().link(mandateAddress(one.mandate));
  return (
    <b>
      <a href={href} onClick={onOpen}>
        <bdi>{mandateName(one.mandate)}</bdi>
      </a>
    </b>
  );
}

/** One that waits for a yes. */
export function WaitingMandate({ one }: { one: MandateLine }) {
  const { me } = useSpace();
  const who = one.suggested_by === me.name ? "You" : one.suggested_by ? large(nameOf(one.suggested_by)) : "Someone";
  const at = Date.parse(one.suggested_at ?? "");
  const from = one.asked?.by === me.name ? " from your sentence" : "";
  return (
    <li>
      <Tile look={LOOKS.trust} />
      <Name one={one} />
      <span className="x">{one.approved === undefined ? `${who} made this mandate${from}` : `${who} changed this mandate${from}`}</span>
      {at > 0 && (
        <span className="soft r" title={wholeTime(at)}>
          {daysAgo(at, Date.now())}
        </span>
      )}
    </li>
  );
}

/** What a person approved ahead of time, one line for each. */
export function WithoutAsking({ all, why }: { all: readonly MandateLine[] | undefined; why: unknown }) {
  const space = useSpace();
  const { me } = space;
  const { link } = useGoing();
  const { say, tell } = useTelling();
  const given = all?.filter(({ approved }) => approved !== undefined) ?? [];
  const canPause = (me.role === "approve" || me.role === "manage") && given.some(({ paused, over }) => !paused && !over);
  const pause = async () => {
    try {
      await space.act("/v1/do/mandate.pause", {}, [MANDATES, TODAY]);
      say({ says: "All are paused. Every change waits for a person." });
    } catch (error) {
      tell(whyOf(error));
    }
  };
  const begin = link("/trust?new");
  return (
    <Part name="What agents may do without asking">
      {!all && <Waiting why={why} />}
      {all && !given.length && <p>Nothing yet. Every change waits for a person.</p>}
      {given.length > 0 && (
        <ul aria-label="What agents may do without asking">
          {given.map((one) => (
            <li key={one.mandate}>
              <Tile look={LOOKS.trust} />
              <Name one={one} />
              <span className="x">
                {one.paused ? (
                  <>
                    <Label tone="yellow">Paused</Label> {pausedBy(one.paused, me.name, Date.now())}
                  </>
                ) : (
                  didSoFar(one)
                )}
              </span>
              <span className="soft r">{untilWords(one)}</span>
            </li>
          ))}
        </ul>
      )}
      <div className="acts">
        {me.role !== "read" && (
          <a className="button line" href={begin.href} onClick={begin.onOpen}>
            Let something happen without asking
          </a>
        )}
        {canPause && <Button onClick={() => void pause()}>Pause all</Button>}
      </div>
    </Part>
  );
}
