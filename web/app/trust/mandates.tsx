import { Fragment, type ReactNode } from "react";

import type { MandateLine } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Tile } from "../../design/tile.tsx";
import { Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { MANDATES, TODAY } from "../questions.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { daysAgo, mandateAddress, mandateName, nameOf, whyOf, wholeTime } from "../words.ts";
import { Part } from "./part.tsx";
import { didSoFar, noGiver, pausedBy, untilWords } from "./telling.ts";
import { inGroups, originOf, pluginName } from "./terms.ts";

function Name({ one }: { one: MandateLine }) {
  const { href, onOpen } = useGoing().link(mandateAddress(one.mandate));
  return (
    <b>
      <a href={href} onClick={onOpen}>
        <bdi>{mandateName(one.mandate, one.title)}</bdi>
      </a>
    </b>
  );
}

/** Some mandates as a tree. Those of a plugin stand under its name. */
export function Tree({ name, all, children }: { name: string; all: readonly MandateLine[]; children: (one: MandateLine, inner: ReactNode) => ReactNode }) {
  return inGroups(all).map(({ plugin, list }) => {
    const title = plugin ? `${name}, from the plugin ${pluginName(plugin)}` : name;
    return (
      <Fragment key={plugin?.key ?? ""}>
        {plugin && (
          <h4 className="soft" aria-level={3}>{`From the plugin ${pluginName(plugin)}`}</h4>
        )}
        <ul aria-label={title}>
          {list.map(({ one, deep }) => children(one, deep > 0 && Array.from({ length: deep }, (_, at) => <span key={at} className="deep" aria-hidden="true" />)))}
        </ul>
      </Fragment>
    );
  });
}

/** One that waits for a yes. `inner` is the space before one that stands inside another. */
export function WaitingMandate({ one, inner }: { one: MandateLine; inner: ReactNode }) {
  const { me } = useSpace();
  const who = one.suggested_by === me.name ? "You" : one.suggested_by ? nameOf(one.suggested_by) : "Someone";
  const at = Date.parse(one.suggested_at ?? "");
  const from = one.suggested_asked?.by === me.name ? " from your sentence" : "";
  return (
    <li>
      {inner}
      <Tile look={LOOKS.trust} />
      <Name one={one} />
      <span className="x">{one.approved === one.waits ? "It stopped, and needs a new yes" : one.approved === undefined ? `${who} made this mandate${from}` : `${who} changed this mandate${from}`}</span>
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
  const decides = me.role === "approve" || me.role === "manage";
  const canPause = decides && given.some(({ paused, over }) => !paused && !over);
  const pause = async () => {
    try {
      await space.act("/v1/do/mandate.pause", {}, [MANDATES, TODAY]);
      say({ says: "All are paused. Every change waits for a person." });
    } catch (error) {
      tell(whyOf(error));
    }
  };
  // One that paused itself after corrections needs a look of its own.
  const stopped = decides ? given.filter(({ paused, over }) => paused?.by && !over) : [];
  const goOn = async () => {
    try {
      for (const { mandate } of stopped) await space.act("/v1/do/mandate.resume", { mandate }, [MANDATES, TODAY]);
      say({ says: stopped.length === 1 ? "It goes on." : "They go on." });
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
        <Tree name="What agents may do without asking" all={given}>
          {(one, inner) => (
            <li key={one.mandate}>
              {inner}
              <Tile look={LOOKS.trust} />
              <Name one={one} />
              <span className="x">
                {one.without_giver ? (
                  <>
                    <Label tone="yellow">Stopped</Label> {noGiver(one, me.name)}
                  </>
                ) : one.paused ? (
                  <>
                    <Label tone="yellow">Paused</Label> {pausedBy(one.paused, me.name, Date.now())}
                  </>
                ) : (
                  didSoFar(one)
                )}
                {originOf(one, me.name) && <span className="soft">{`, ${originOf(one, me.name)}`}</span>}
              </span>
              <span className="soft r">{untilWords(one)}</span>
            </li>
          )}
        </Tree>
      )}
      <div className="acts">
        {me.role !== "read" && (
          <a className="button line" href={begin.href} onClick={begin.onOpen}>
            Let something happen without asking
          </a>
        )}
        {canPause && <Button onClick={() => void pause()}>Pause all</Button>}
        {!canPause && stopped.length > 0 && <Button onClick={() => void goOn()}>Let them go on</Button>}
      </div>
    </Part>
  );
}
