import { Fragment, useState, type ReactNode } from "react";

import type { Called, PageNow, PageStep, PageSteps, PageStepsRead, RunLine, RunList } from "../../client/shapes.ts";
import { Label } from "../../design/label.tsx";
import { Sign } from "../../design/signs.tsx";
import { Tile } from "../../design/tile.tsx";
import { calledOf, folderAddress, keptSteps, runsOf, stepsWith } from "../questions.ts";
import { useAnswer, useGoing } from "../using.tsx";
import { nameOf, pageRead, placeName } from "../words.ts";
import { standAt } from "./says.ts";

/** A page by its name, as a link. */
export function PageLink({ page, version, children }: { page: string; version?: number; children: ReactNode }) {
  const { href, onOpen } = useGoing().link(folderAddress(page, version ? [["v", String(version)]] : []));
  return (
    <a className="nm" href={href} onClick={onOpen}>
      <bdi>{children}</bdi>
    </a>
  );
}

/** The page that the words of a step mean, wherever it stands now. */
export function PageWith({ id }: { id: string }) {
  const { value, why } = useAnswer<PageSteps>(stepsWith(id));
  const key = value?.page.key;
  const { value: called } = useAnswer<Called>(calledOf(key ? [key] : []));
  if (!key) return why === undefined ? <span className="soft">…</span> : "a page you cannot see";
  return <PageLink page={key}>{called?.names[key] ?? placeName(key)}</PageLink>;
}

/** What a step says, and where its links lead. */
export function StepWords({ step }: { step: PageStep }) {
  return (
    <p className="soft">
      In the text: “<bdi>{step.says}</bdi>”
      {step.uses && (
        <>
          {" "}
          With <PageWith id={step.uses} />
        </>
      )}
      {step.to && (
        <>
          {" "}
          The result goes to <PageWith id={step.to} />
        </>
      )}
    </p>
  );
}

/** `ok` is done, `out` was left out, and `now` is the one that the work is at. */
type Stands = "ok" | "now" | "yes" | "out" | "";
type Own = {
  steps: readonly PageStep[];
  /** How a step stands. A yes looks like one only on the page that says how it is done. */
  stands?: (place: number) => Stands;
  /** How much work is at a step. */
  count?: readonly number[];
  /** Stands below the words of the chosen step. */
  more?: (place: number) => ReactNode;
  /** Stands there while none is chosen. */
  rest?: ReactNode;
  /** Whether the words of a step are shown. */
  hasWords?: boolean;
  of: string;
};

/** The steps below each other, each in a row. A press on one shows its words right below it, and one more takes them away. */
export function StepMap({ steps, stands = (at) => (steps[at]?.is_yes ? "yes" : ""), count = [], more, rest, hasWords = true, of }: Own) {
  const [chosen, setChosen] = useState<number>();
  return (
    <>
      <div className="map rows" role="group" aria-label={`Steps of ${of}`}>
        {steps.map((one, at) => {
          const is = stands(at);
          const here = count[at] ?? 0;
          return (
            <Fragment key={at}>
              <button type="button" className={`stp ${is === "out" ? "" : is}`.trim()} aria-pressed={chosen === at} aria-current={is === "now" ? "step" : undefined} onClick={() => setChosen(chosen === at ? undefined : at)}>
                <b>
                  <span className="nr">
                    {is === "ok" ? (
                      <Sign name="check" />
                    ) : (
                      <>
                        {at + 1}
                        <i>.</i>
                      </>
                    )}
                  </span>{" "}
                  <bdi>{one.title}</bdi>
                </b>
                <span className="soft">
                  {one.role && is !== "out" && <><bdi>{one.role}</bdi>: </>}
                  {is === "out" ? "left out" : one.who ? <bdi>{nameOf(one.who)}</bdi> : "nobody yet"}
                </span>
                {is === "ok" && <span className="unseen">, done</span>}
                {one.is_yes && <span className="unseen">, a yes</span>}
                {here > 0 && <Label tone={one.is_yes ? "yellow" : "blue"}>{here} here</Label>}
              </button>
              {chosen === at && (hasWords || more) && (
                <div className="says">
                  {hasWords && <StepWords step={one} />}
                  {more?.(at)}
                </div>
              )}
            </Fragment>
          );
        })}
      </div>
      {chosen === undefined && rest}
    </>
  );
}

/** The page of one work, as the design draws it. */
const WORK = { sign: "list", tone: "blue" } as const;

function WorkLine({ line: { work } }: { line: RunLine }) {
  const { link } = useGoing();
  if (!work) return null;
  const { href, onOpen } = link(folderAddress(work.page.key));
  return (
    <a className="ln" href={href} onClick={onOpen}>
      <Tile look={WORK} />
      <b>
        <bdi>{work.title}</bdi>
      </b>
    </a>
  );
}

/** One work, if it stands at this step. What it began with is asked only if the steps are other ones since. */
function OneAt({ line, version, steps, place }: { line: RunLine; version: number; steps: readonly PageStep[]; place: number }) {
  const { playbook } = line;
  const { value } = useAnswer<{ value: { _steps?: PageStepsRead } }>(playbook.version === version ? null : keptSteps(playbook.key, playbook.version));
  const began = playbook.version === version ? steps : value?.value._steps?.steps;
  return began && standAt(line, began, steps) === place ? <WorkLine line={line} /> : null;
}

/** The work that stands at one of the approved steps of a page. The list of runs has also those that only stand below it. */
export function StandingAt({ page, runs, ...own }: { page: PageNow; runs: readonly RunLine[]; version: number; steps: readonly PageStep[]; place: number }) {
  const isOf = ({ playbook, stage }: RunLine) => stage === "going" && pageRead(playbook.key) === page.id;
  return runs.filter(isOf).toSorted((one, other) => Date.parse(one.started_at) - Date.parse(other.started_at)).map((line) => <OneAt key={line.run} line={line} {...own} />);
}

/** How the work of a page runs: its approved steps, and what stands at each one now. */
export function WorkMap({ page, title, said }: { page: string; title: string; said: PageSteps }) {
  const { value } = useAnswer<RunList>(runsOf(page));
  if (!said.approved) return null;
  const { steps, version } = { version: said.approved.version, steps: said.approved.steps.steps };
  const runs = value?.runs ?? [];
  const isDone = ({ work }: RunLine) => work?.stage === "done";
  const done = runs.filter(isDone).length;
  const { beside = 0 } = said;
  return (
    <StepMap
      key={version}
      of={title}
      steps={steps}
      count={said.at ?? []}
      more={(place) => <StandingAt page={said.page} runs={runs} version={version} steps={steps} place={place} />}
      rest={
        <>
          {done > 0 && <p className="soft">{done} done</p>}
          {beside > 0 && <p className="soft">{beside} more {beside === 1 ? "follows" : "follow"} older steps</p>}
        </>
      }
    />
  );
}
