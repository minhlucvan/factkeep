import type { ReactNode } from "react";

import { Button } from "../../design/button.tsx";
import { Properties, type Property } from "../../design/properties.tsx";
import type { SignName } from "../../design/signs.tsx";
import { ModelAccess } from "../access/index.ts";
import { limitsOf, pageAddressOf, type BroughtPage, type Harnessed } from "../harness/index.ts";
import type { One } from "../people/index.tsx";
import { To } from "../link.tsx";
import { nameOf, sentence } from "../words.ts";
import { whenAsks } from "../when-asks.ts";
import type { Asked } from "./asked.ts";
import { Tokens } from "./state.tsx";

const LEAVE: Record<string, string> = { no: "no", asks: "asks first", alone: "alone" };

/** What a person decided about an agent. Its model and access are set here; its limits are set at its computer, and can
 * only be read here. `builtin` says that it is or will be Built-in, admin before its yes included. */
export function ItsSettings({ one: { line, works }, run, runs, asked, onTrial, builtin = false }: { one: One; run: Harnessed | undefined; runs: BroughtPage | undefined; asked: readonly Asked[]; onTrial: (() => void) | undefined; builtin?: boolean }) {
  if (!line) return null;
  const { seat, trial, stands } = line;
  const uses = run?.work.uses;
  // The tokens of a day stand beside those of today.
  const [first, others] = limitsShown(uses ? limitsOf(uses).slice(1) : []);
  const takes = seat.place === "writes";
  const all: (Property | false)[] = [
    row("starts", "Starts", "sun", [
      ...asked.flatMap(({ starts }) => starts).map(({ how, stopped }) => (stopped ? `${whenAsks(how)}: stopped. ${sentence(stopped.why)}` : whenAsks(how))),
      ...(line.agent === "agents/admin" && asked.every((one) => one.starts.length === 0) ? ["At once, then each morning at 06:00 UTC"] : []),
      run !== undefined || builtin ? (takes ? "When a task or a message for it comes, while its computer is on" : "When a message comes, while its computer is on") : seat.window ? `When ${takes ? "a task" : "a question"} for it comes, while its window is open` : "When admin needs it",
    ]),
    row("may", "May", "shield", [takes ? "Read everything here, and write" : "Read everything here, and write nothing", ...Object.entries(seat.tools).map(([tool, leave]) => <><bdi>{tool}</bdi>: {LEAVE[leave] ?? leave}</>)]),
    runs !== undefined && row("computer", "Computer", "window", [<>{run?.work.computer && <><bdi>{run.work.computer}</bdi> </>}<To to={pageAddressOf(runs)}>All computers of {runs.title}</To></>]),
    uses !== undefined && row("limit", "Limit", "chip", [<>Used today: <Tokens key="now" line={run!} /></>, ...first, <details className="its-more"><summary>All limits</summary><ul className="its-lines">{others.map((one) => <li key={one}>{one}</li>)}</ul></details>]),
    works?.owner != null && row("owner", "Looked after by", "person", [<bdi>{nameOf(works.owner)}</bdi>]),
    line.approved !== undefined && stands !== "out" && row("trial", "On trial", "clock", [trial ? `${trial.good} of ${trial.results} good` : <>No {onTrial && <Button kind="quiet" onClick={onTrial}>Put it on trial</Button>}</>]),
  ];
  return (
    <>
      <ModelAccess agent={line.agent} />
      <Properties all={all.filter((one) => one !== false)} />
      {!run && Object.keys(seat.tools).length > 0 && (
        <p className="soft small">For the agent this is an instruction and no lock. With our plugin, Claude Code also refuses what is set to no.</p>
      )}
    </>
  );
}

/** The two limits that stop its work most often stand there, and a press shows the others. */
function limitsShown(all: ReturnType<typeof limitsOf>): [string[], string[]] {
  const words = all.map(({ name, value }) => `${name}: ${value}`);
  return [words.slice(0, 2), words.slice(2)];
}

const row = (id: string, name: string, sign: SignName, lines: readonly ReactNode[]): Property => ({
  id,
  name,
  sign,
  value: lines.length === 1 ? lines[0] : <ul className="its-lines">{lines.map((one, at) => <li key={at}>{one}</li>)}</ul>,
});
