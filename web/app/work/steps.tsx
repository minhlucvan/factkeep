import { useState } from "react";

import type { PageSteps, StepsAt, StepsRead } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { FOLLOWABLE, runsOf, stepsOf, triedSteps } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { isAgent, nameOf, sentence, whyOf } from "../words.ts";
import { useDoing } from "./doing.ts";
import { StepMap, WorkMap } from "./map.tsx";
import { RunBox } from "./run.tsx";
import { Start } from "./start.tsx";

type Own = { page: string; title: string };
/** What is old as soon as someone read the steps of a page or decided about them. */
const touched = (page: string): string[] => [stepsOf(page), triedSteps(page), runsOf(page), FOLLOWABLE];

/** Whether nobody made steps of this page yet, so that its menu offers that. */
export const hasNoSteps = (said: PageSteps | undefined): boolean => !!said && !said.approved && !said.waits && !said.run && !said.is_list;

/** Reads the steps of a page from its words. They count after a yes. */
export function useReading(page: string): () => Promise<boolean> {
  const { act } = useDoing(touched(page));
  const { say, tell } = useTelling();
  return async () => {
    try {
      newOrSame(await act<"steps.read", StepsRead>("steps.read", { key: page }), (says) => say({ says }));
      return true;
    } catch (error) {
      tell(whyOf(error));
      return false;
    }
  };
}
/** The server writes nothing if the words are those of before, also after a no. Without a word the button would seem dead. */
export const newOrSame = ({ is_new: isNew }: Pick<StepsRead, "is_new">, say: (words: string) => void): void => {
  if (!isNew) say("The text says the same as before. Change it, and read it again.");
};
/** Reads them, as soon as what was just typed is saved. */
type Reads = () => void;

/** Between the title of a page and its text: how work follows it, or how far this one work is. */
export function Way({ page, title, said, onRead }: Own & { said: PageSteps | undefined; onRead: Reads }) {
  const waits = said?.waits?.version;
  // Whoever cannot see the box hears that it came, and not what stood there when the page opened.
  const [first, setFirst] = useState<number | "none">();
  if (said && first === undefined) setFirst(waits ?? "none");
  if (!said) return null;
  const isNew = waits !== undefined && first !== undefined && waits !== first;
  return (
    <div id="way">
      <p className="unseen" role="status">
        {isNew && "The steps were read. They stand above the text and wait for a yes."}
      </p>
      {said.run ? <RunBox run={said.run} /> : <HowItRuns page={page} title={title} said={said} onRead={onRead} />}
    </div>
  );
}

function HowItRuns({ page, title, said, onRead }: Own & { said: PageSteps; onRead: Reads }) {
  const { me } = useSpace();
  const mayWrite = me.role !== "read";
  const { approved, waits } = said;
  if (!approved && !waits) return null;
  const lead = approved?.steps.lead;
  return (
    <div className="join">
      {approved && (
        <>
          <div className="wh">
            <span>
              <b>How it runs</b>
              {lead && (
                <>
                  {" "}
                  <span className="soft">
                    <bdi>{nameOf(lead)}</bdi> leads
                  </span>
                </>
              )}
            </span>
            {mayWrite && <Start page={page} title={title} />}
          </div>
          <WorkMap page={page} title={title} said={said} />
        </>
      )}
      {approved && said.is_older && !waits && (
        <>
          <p>The text changed. New work still follows the steps above.</p>
          {mayWrite && (
            <div className="acts">
              <button type="button" className="line" onClick={onRead}>
                Read the steps again
              </button>
            </div>
          )}
        </>
      )}
      {waits && <AreTheyRight key={waits.version} page={page} title={title} waits={waits} onRead={onRead} />}
    </div>
  );
}

/** The text of now has no steps at all, or none that can be read. */
const isRefused = (why: unknown): boolean => why instanceof Refusal && why.status === 400;

function AreTheyRight({ page, title, waits, onRead }: Own & { waits: StepsAt; onRead: Reads }) {
  const { me } = useSpace();
  const { does } = useDoing(touched(page));
  const mayWrite = me.role !== "read";
  const decides = (me.role === "approve" || me.role === "manage") && !isAgent(me.name);
  // What was not understood is stored nowhere, so the same rule is asked again. It says too whether the text is still the
  // one that these steps were read from: nobody is asked about steps beside a text that says something else.
  const { value: tried, why } = useAnswer<StepsRead>(mayWrite ? triedSteps(page) : null);
  const fits = tried ? !tried.is_new && tried.version === waits.version : isRefused(why) ? false : undefined;
  const unsure = fits && tried ? tried.unsure : [];
  const by = waits.steps.read_by;
  const again = (kind: "main" | "line") =>
    mayWrite && (
      <button type="button" className={kind} onClick={onRead}>
        Read again
      </button>
    );
  return (
    <>
      <p>
        {fits === false ? (
          <b>The text changed after these steps were read.</b>
        ) : fits === undefined && mayWrite ? (
          <b>These steps were read from the text.</b>
        ) : (
          <b>{by === me.name ? "These steps were read" : <><bdi>{nameOf(by)}</bdi> read these steps</>} from the text. Are they right?</b>
        )}
      </p>
      <StepMap of={title} steps={waits.steps.steps} />
      {unsure.map(({ step, why }, at) => (
        <p key={at}>
          Step {step}: {sentence(why)}
        </p>
      ))}
      {waits.nobody_signs && <p>{sentence(waits.nobody_signs)}</p>}
      {!tried && fits === undefined && why !== undefined && <p role="alert">{whyOf(why)}</p>}
      <div className="acts">
        {fits === false && again("main")}
        {decides && (
          <button type="button" className={fits === false ? "line" : "main"} disabled={fits === undefined} onClick={() => void does("steps.decide", { key: page, saw: waits.version, what: "approve" }, "New work follows these steps. Work that has begun keeps its own.")}>
            Yes, work like this
          </button>
        )}
        {fits !== false && again("line")}
        {decides && (
          <button type="button" className="more" onClick={() => void does("steps.decide", { key: page, saw: waits.version, what: "refuse" })}>
            No
          </button>
        )}
      </div>
      <p className="soft">Something wrong? Change the text, and read it again.</p>
    </>
  );
}
