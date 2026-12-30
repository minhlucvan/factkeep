import { useEffect, useRef, useState, type ReactNode } from "react";

import type { DidScriptTrustShown, ScriptKind, ScriptTrustShown, TrustFor } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Button } from "../../design/button.tsx";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { isUnknown, nameOf, sentence, whyOf } from "../words.ts";
import { TrustQuestion, type QuestionAt } from "./question.tsx";
import {
  frameSandbox,
  hasReads,
  lineStatus,
  makerStart,
  pastNote,
  stoppedAfter,
  trustLines,
  trustQuestion,
  trustSet,
} from "./trust.ts";
import "./trusted.css";

export type HtmlAt = QuestionAt;

type Own = {
  at: HtmlAt;
  kind: ScriptKind;
  /** Who put this file in, if somebody did. */
  by?: string;
  /** What the frame is called for a screen reader. */
  title?: string;
  /** Whether this is a view of a past day, where scripts stay off unless the viewer trusted them for themselves. */
  past?: boolean;
  /** What stands there if the server does not open it in the frame. */
  instead?: ReactNode;
  /** What stands below the frame. */
  children?: ReactNode;
  /** Says that a person could look at it. */
  onRead?: (() => void) | undefined;
  /** Shows the view's reads as a table. */
  onTable?: (() => void) | undefined;
};

/** One page in HTML, or one view in HTML, in a frame with its trust line, question and the way to stop it. */
export function HtmlFrame({ at, kind, by, title, past = false, instead, children, onRead, onTable }: Own) {
  const space = useSpace();
  const { me } = space;
  const { before } = useGoing().place;
  const { say, tell } = useTelling();
  const question = trustQuestion(at.name, at.version, past);
  const { value: state, why } = useAnswer<ScriptTrustShown>(question);
  const runs = state?.runs === true;
  const [stopped, setStopped] = useState(false);
  const [wasRunning, setWasRunning] = useState(false);
  const halted = stopped || (!runs && wasRunning);
  const [opens, setOpens] = useState(false);
  const runButton = useRef<HTMLButtonElement>(null);
  const frame = useRef<HTMLIFrameElement>(null);
  const isOurs = useRef(false);
  const [address, setAddress] = useState<string>();
  const [loads, setLoads] = useState(0);
  const [left, setLeft] = useState(false);
  const [isClosed, setClosed] = useState(false);
  const [whyNot, setWhyNot] = useState("");
  const [tryAgain, setTryAgain] = useState(0);
  useEffect(() => {
    setStopped((now) => stoppedAfter(wasRunning, runs, now));
    setWasRunning(runs);
  }, [runs, wasRunning]);
  // While it runs, ask again whether it may still run: a take-back, a view switched off or the server switch stops it.
  useEffect(() => {
    if (!runs || halted) return;
    const timer = setInterval(() => space.answers.again(question), 1_500);
    return () => clearInterval(timer);
  }, [space, question, runs, halted]);
  useEffect(() => {
    if (halted) {
      setAddress(undefined);
      return;
    }
    let isOver = false;
    setLeft(false);
    space.framed(at.name, at.version, at.path, past).then(
      (where) => {
        if (isOver) return;
        isOurs.current = true;
        setAddress(before + where);
        setLoads((now) => now + 1);
      },
      (error: unknown) => {
        if (isOver) return;
        if (instead && error instanceof Refusal && error.status === 400) setClosed(true);
        else setWhyNot(whyOf(error));
      },
    );
    return () => {
      isOver = true;
    };
  }, [space, before, at.name, at.version, at.path, past, halted, runs, tryAgain]);
  const takeBack = async () => {
    if (!state) return;
    const audience: TrustFor = state.mine_for_everybody ? "everybody" : "me";
    try {
      await space.act<DidScriptTrustShown>("/v1/do/trust.set", trustSet(at.name, at.version, audience, false), [question]);
      say({ says: audience === "everybody" ? "Your trust for everybody is taken back." : "Your trust is taken back." });
    } catch (error) {
      tell(whyOf(error));
    }
  };
  const loaded = () => {
    if (!address) return;
    if (isOurs.current) {
      isOurs.current = false;
      onRead?.();
    } else setLeft(true);
  };
  if (isClosed) return instead;
  if (whyNot) return <p role="alert">{sentence(whyNot)}</p>;
  const kindNow = state?.kind ?? kind;
  const put = by === undefined ? undefined : `${by === me.name ? "You" : nameOf(by)} put this ${kindNow} in.`;
  const lead = state ? (put ?? `${makerStart(state.made_by, me.name)} made this ${kindNow}.`) : (put ?? (kindNow === "view" ? "An agent made this view." : "An agent made this page."));
  const lines = state ? trustLines(state, me.name) : [];
  const note = state ? pastNote(state, past) : undefined;
  return (
    <>
      {state ? (
        <p className="soft small trusted-line">
          <span>{lead} {lineStatus(state, halted)}</span>
          {lines.map((line) => <span key={line}>{" "}{line}</span>)}
          {note && <span>{" "}{note}</span>}
          <span className="trusted-acts">
            {state.runs && !halted && <Button kind="quiet" onClick={() => setStopped(true)}>Stop</Button>}
            {state.runs && halted && <Button kind="quiet" onClick={() => setStopped(false)}>Run it</Button>}
            {!state.runs && !state.scripts_off && (state.can.me || state.can.everybody) && (
              <Button ref={runButton} aria-haspopup="dialog" aria-expanded={opens} onClick={() => setOpens(true)}>Run it</Button>
            )}
            {state.mine && <Button kind="quiet" onClick={() => void takeBack()}>Take it back</Button>}
            {onTable && hasReads(state) && <Button kind="quiet" onClick={onTable}>Show as a table</Button>}
          </span>
        </p>
      ) : why && isUnknown(why) ? (
        <p className="soft small">{lead} It is shown without scripts, forms or network.</p>
      ) : (
        <p className="soft small">Opening…</p>
      )}
      {left && (
        <p role="status">
          Links do not open in here. <Button onClick={() => { setLeft(false); setTryAgain((now) => now + 1); }}>Show the page again</Button>
        </p>
      )}
      {!halted && address !== undefined && (
        <iframe
          key={`${address}-${loads}`}
          ref={frame}
          className="made-page"
          sandbox={frameSandbox(runs, halted)}
          title={title ?? (kindNow === "view" ? "The view" : by ? "The page" : "The page that an agent made")}
          referrerPolicy="no-referrer"
          src={address}
          onLoad={loaded}
        />
      )}
      {state && (
        <TrustQuestion
          state={state}
          at={at}
          kind={kindNow}
          me={me.name}
          past={past}
          question={question}
          isOpen={opens}
          onOpen={setOpens}
          back={runButton}
        />
      )}
      {children}
    </>
  );
}
