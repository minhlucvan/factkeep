import { Fragment, type ReactNode } from "react";

import type { MandateLine } from "../../client/shapes.ts";
import { SignButton } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Menu } from "../../design/menu.tsx";
import { Tile } from "../../design/tile.tsx";
import { Waiting } from "../frame/index.tsx";
import { LOOKS } from "../looks.ts";
import { MANDATES, TODAY } from "../questions.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { daysAgo, mandateAddress, mandateName, nameOf, whyOf, wholeTime } from "../words.ts";
import { didSoFar, pausedBy, untilWords } from "./telling.ts";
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
      <Tile look={LOOKS.mandate} />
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

/** The three dots of the page: all of them stop, or those go on that stopped. */
export function MandatesMenu({ all }: { all: readonly MandateLine[] }) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const given = all.filter(({ approved }) => approved !== undefined);
  const canPause = given.some(({ paused, over }) => !paused && !over);
  // One that paused itself after corrections needs a look of its own.
  const stopped = given.filter(({ paused, over }) => paused?.by && !over);
  if ((space.me.role !== "approve" && space.me.role !== "manage") || (!canPause && !stopped.length)) return null;
  const pause = async () => {
    await space.act("/v1/do/mandate.pause", {}, [MANDATES, TODAY]);
    say({ says: "All are paused. Every change waits for a person." });
  };
  const goOn = async () => {
    for (const { mandate } of stopped) await space.act("/v1/do/mandate.resume", { mandate }, [MANDATES, TODAY]);
    say({ says: stopped.length === 1 ? "It goes on." : "They go on." });
  };
  return (
    <Menu
      trigger={<SignButton sign="more" name="More" />}
      groups={[{ items: [canPause ? { id: "pause", name: "Pause all" } : { id: "go-on", name: "Let them go on" }] }]}
      onChoose={() => void (canPause ? pause() : goOn()).catch((error: unknown) => tell(whyOf(error)))}
    />
  );
}

/** What a person approved ahead of time, one line for each. */
export function WithoutAsking({ all, why }: { all: readonly MandateLine[] | undefined; why: unknown }) {
  const { me } = useSpace();
  const { link } = useGoing();
  const given = all?.filter(({ approved }) => approved !== undefined) ?? [];
  const begin = link("/trust?new");
  return (
    <section aria-label="Mandates">
      {me.role !== "read" && (
        <div className="trust-new">
          <a className="button main" href={begin.href} onClick={begin.onOpen}>
            New mandate
          </a>
        </div>
      )}
      {!all && <Waiting why={why} />}
      {all && !given.length && <p>Nothing yet. Every change waits for a person.</p>}
      {given.length > 0 && (
        <Tree name="Mandates" all={given}>
          {(one, inner) => (
            <li key={one.mandate}>
              {inner}
              <Tile look={LOOKS.mandate} />
              <Name one={one} />
              <span className="x">
                {one.without_giver ? (
                  <>
                    <Label tone="yellow">Stopped</Label> {one.without_giver}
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
    </section>
  );
}
