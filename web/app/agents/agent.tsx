import { Page, Waiting } from "../frame/index.tsx";
import { isItsPage, shownAt, useHarnessed } from "../harness/index.ts";
import { LOOKS } from "../looks.ts";
import { useEveryone } from "../people/index.tsx";
import { nameOf } from "../words.ts";
import { InWindow, Run } from "./front.tsx";
import { ItsPage } from "./own-pages.tsx";

/** One agent: its one page, or one of its own pages (its handbook, a skill, what it learned). */
export function Agent({ name, query }: { name: string; query: URLSearchParams }) {
  return <OneAgent key={name} name={name} query={query} />;
}

function OneAgent({ name, query }: { name: string; query: URLSearchParams }) {
  const { all, why } = useEveryone();
  const { agents, isKnown } = useHarnessed();
  const one = all?.find((it) => it.name === name);
  const title = one?.works?.title || nameOf(name);
  // An address of the three-step setup of before leads to the page; its handbook part leads to the handbook.
  const at = query.get("setup") === "read" ? "handbook" : shownAt(query);
  const run = agents.find(({ line }) => line.agent === name);
  if (one?.line && isItsPage(at)) return <ItsPage line={one.line} title={title} at={at} query={query} />;
  if (one?.line && (run || isKnown) && !isItsPage(at)) {
    const own = { one, line: one.line, title, tab: at, query };
    // One that a plugin runs has its talk here too while its computer is off.
    return run ? <Run {...own} page={run.page} harnessed={run.line} /> : <InWindow {...own} />;
  }
  return (
    <Page look={LOOKS.agent} title={title} way={[{ name: "Members", to: "/people" }]}>
      {!all || !isKnown ? <Waiting why={why} /> : <p role="alert">{`There is no agent with the name ${nameOf(name)}.`}</p>}
    </Page>
  );
}
