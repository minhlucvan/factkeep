import { useState } from "react";

import type { ChangedKind, KindList, KindShown, PutSetBack, TookSet } from "../../client/shapes.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Menu } from "../../design/menu.tsx";
import { isSign, Sign } from "../../design/signs.tsx";
import { Tabs } from "../../design/tabs.tsx";
import { Tile } from "../../design/tile.tsx";
import { Page, Star, Waiting } from "../frame/index.tsx";
import { lookOf } from "../looks.ts";
import { willBegin } from "../page/index.tsx";
import { folderAddress, KINDS, placesIn } from "../questions.ts";
import { useAnswer, useGoing, useTelling } from "../using.tsx";
import { many } from "../words.ts";
import { useAct } from "./acts.ts";
import { lookIn } from "./has.tsx";
import { KindMap } from "./map.tsx";
import { fromWords, kindName, pagesOf } from "./words.ts";
import "./kinds.css";

export { KindTabs, type Draws } from "./tabs.tsx";

/** The kinds of pages: what a business is made of, and how it hangs together. */
export function KindsPage() {
  const { value, why } = useAnswer<KindList>(KINDS);
  const [at, setAt] = useState<"map" | "list">("map");
  const act = useAct();
  const heading = (
    <div className="kind-top">
      <h1>Kinds</h1>
      {value?.writes && <Making />}
    </div>
  );
  return (
    <Page
      look={lookOf("types", null)}
      title="Kinds"
      heading={heading}
      isWide
      tools={
        <>
          <Star key="types" place="types" none="There is no kind of your own yet. This page can be kept at hand as soon as there is one." />
          {value?.writes && value.sets.length > 0 && <Sets sets={value.sets} />}
        </>
      }
    >
      {value ? (
        <>
          <Tabs
            name="Kinds"
            all={[
              { id: "map", name: "Map", sign: "graph" },
              { id: "list", name: "List", sign: "list" },
            ]}
            at={at}
            onChoose={setAt}
          />
          {at === "map" ? (
            <>
              <div className="km" role="region" aria-label="Map of the kinds" tabIndex={0}>
                <KindMap kinds={value.kinds} onMove={value.writes ? (key, to) => void act<ChangedKind>("/v1/do/kind.change", { key, what: { at: to } }) : undefined} />
              </div>
              <p className="soft kl">
                <i /> leads to <i className="da" /> makes a task
              </p>
            </>
          ) : (
            <List kinds={value.kinds} />
          )}
        </>
      ) : (
        <Waiting why={why} />
      )}
    </Page>
  );
}

function List({ kinds }: { kinds: readonly KindShown[] }) {
  const { link } = useGoing();
  return (
    <ul className="kind-lines" aria-label="All kinds">
      {kinds.map((kind) => {
        const { href, onOpen } = link(folderAddress(kind.key));
        return (
          <li key={kind.key} className="kr">
            <Tile look={lookIn(kind)} />
            <span className="kind-says">
              <a href={href} onClick={onOpen}>
                <b>
                  <bdi>{kindName(kind.name)}</bdi>
                </b>
              </a>
              <small className="soft">{fromWords(kind.from)}</small>
            </span>
            <span className="soft">{kind.has.slice(0, 3).map(({ name }) => name).join(", ")}</span>
            <span className="soft">{pagesOf(kind)}</span>
          </li>
        );
      })}
    </ul>
  );
}

/** Begins an empty kind. */
function Making() {
  const act = useAct();
  const { go } = useGoing();
  const make = async () => {
    const done = await act<ChangedKind>("/v1/do/kind.make", {}, [placesIn("types")]);
    if (!done?.kind) return;
    // Its name is the first thing that it needs.
    willBegin(done.kind.key);
    go(folderAddress(done.kind.key));
  };
  return (
    <Button kind="main" onClick={() => void make()}>
      <Sign name="plus" />
      New kind
    </Button>
  );
}

/** The sets that others use too. A space takes one at its beginning, and seldom later, so they lie in the menu of the page. */
function Sets({ sets }: { sets: KindList["sets"] }) {
  const act = useAct();
  const { say, tell } = useTelling();
  const touches = [placesIn("types")];
  const back = async (made: string[]) => {
    const done = await act<PutSetBack>("/v1/do/kind.put_back", { made }, touches);
    if (done?.stay?.length) tell(`${many(done.stay.length, "kind stays", "kinds stay")}: ${[...new Set(done.stay.map(({ why }) => why))].join(" ")}`);
  };
  const take = async (name: string) => {
    const done = await act<TookSet>("/v1/do/kind.take_set", { name }, touches);
    if (!done) return;
    if (!done.made.length) return tell("All kinds of this set are here already.");
    say({ says: `${name}: ${many(done.made.length, "kind")}. Change them as you like.`, undo: () => void back(done.made) });
  };
  return (
    <Menu
      trigger={<SignButton sign="more" name="More" />}
      groups={[{ name: "Take a set of kinds", items: sets.map(({ name, icon, kinds }) => ({ id: name, name, says: kinds.join(", "), ...(isSign(icon) && { sign: icon }) })) }]}
      onChoose={(name) => void take(name)}
    />
  );
}
