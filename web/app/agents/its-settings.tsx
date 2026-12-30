import type { ReactNode } from "react";

import { Button } from "../../design/button.tsx";
import { Properties, type Property } from "../../design/properties.tsx";
import type { SignName } from "../../design/signs.tsx";
import { limitsOf, type Harnessed } from "../harness/index.ts";
import type { One } from "../people/index.tsx";
import { nameOf, sentence } from "../words.ts";
import { whenAsks } from "../when-asks.ts";
import type { Asked } from "./asked.ts";
import { Tokens } from "./state.tsx";

const LEAVE: Record<string, string> = { no: "no", asks: "asks first", alone: "alone" };

/** What a person decided about an agent. Its limits are set at its computer, and can only be read here. */
export function ItsSettings({ one: { line, works }, run, asked, onTrial }: { one: One; run: Harnessed | undefined; asked: readonly Asked[]; onTrial: (() => void) | undefined }) {
  if (!line) return null;
  const { seat, trial, stands } = line;
  const uses = run?.work.uses;
  const takes = seat.place === "writes";
  const all: (Property | false)[] = [
    row("starts", "Starts", "sun", [
      ...asked.flatMap(({ starts }) => starts).map(({ how, stopped }) => (stopped ? `${whenAsks(how)}: stopped. ${sentence(stopped.why)}` : whenAsks(how))),
      run ? (takes ? "When a task or a message for it comes, while its computer is on" : "When a message comes, while its computer is on") : seat.window ? `When ${takes ? "a task" : "a question"} for it comes, while its window is open` : "When admin needs it",
    ]),
    row("may", "May", "shield", [takes ? "Read everything here, and write" : "Read everything here, and write nothing", ...Object.entries(seat.tools).map(([tool, leave]) => <><bdi>{tool}</bdi>: {LEAVE[leave] ?? leave}</>)]),
    uses !== undefined && row("limit", "Limit", "chip", [<>Used today: <Tokens key="now" line={run!} /></>, ...limitsOf(uses).map(({ name, value }) => `${name}: ${value}`)]),
    works?.owner != null && row("owner", "Looked after by", "person", [<bdi>{nameOf(works.owner)}</bdi>]),
    line.approved !== undefined && stands !== "out" && row("trial", "On trial", "clock", [trial ? `${trial.good} of ${trial.results} good` : <>No {onTrial && <Button kind="quiet" onClick={onTrial}>Put it on trial</Button>}</>]),
  ];
  return (
    <>
      <Properties all={all.filter((one) => one !== false)} />
      {!run && Object.keys(seat.tools).length > 0 && (
        <p className="soft small">For the agent this is an instruction and no lock. With our plugin, Claude Code also refuses what is set to no.</p>
      )}
    </>
  );
}

const row = (id: string, name: string, sign: SignName, lines: readonly ReactNode[]): Property => ({
  id,
  name,
  sign,
  value: lines.length === 1 ? lines[0] : <ul className="its-lines">{lines.map((one, at) => <li key={at}>{one}</li>)}</ul>,
});
