import { Page, Waiting } from "../frame/index.tsx";
import { isItsPage, shownAt, useHarnessed } from "../harness/index.ts";
import { LOOKS } from "../looks.ts";
import { useEveryone } from "../people/index.tsx";
import { nameOf } from "../words.ts";
import { InWindow, Run } from "./front.tsx";
import { ItsPage } from "./own-pages.tsx";
import { SetUp } from "./set-up.tsx";

/** One agent: its front page, one of its own pages, or its setup. */
export function Agent({ name, query }: { name: string; query: URLSearchParams }) {
  const setup = query.get("setup");
  return setup === null ? <OneAgent key={name} name={name} query={query} /> : <SetUp key={name} agent={name} part={setup} />;
}

function OneAgent({ name, query }: { name: string; query: URLSearchParams }) {
  const { all, hasAdmin, why } = useEveryone();
  const { agents, isKnown } = useHarnessed();
  const one = all?.find((it) => it.name === name);
  const title = one?.works?.title || nameOf(name);
  const at = shownAt(query);
  const run = agents.find(({ line }) => line.agent === name);
  if (one?.line && isItsPage(at)) return <ItsPage line={one.line} title={title} at={at} query={query} />;
  if (one?.line && (run || isKnown) && !isItsPage(at)) {
    const own = { one, line: one.line, title, tab: at, query, hasAdmin };
    // One that a plugin runs has its talk here too while its computer is off.
    return run ? <Run {...own} page={run.page} harnessed={run.line} /> : <InWindow {...own} />;
  }
  return (
    <Page look={LOOKS.agent} title={title} way={[{ name: "Members", to: "/people" }]}>
      {!all || !isKnown ? <Waiting why={why} /> : <p role="alert">{`There is no agent with the name ${nameOf(name)}.`}</p>}
    </Page>
  );
}
