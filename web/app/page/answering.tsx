import { useId, useRef, useState, type KeyboardEvent } from "react";

import type { Sent } from "../../client/handed.ts";
import type { PageAt } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { useAtNames } from "../at-names.tsx";
import { useSpace, useTelling, useWords } from "../using.tsx";
import { many, nameOf, whyOf } from "../words.ts";
import { mentionsIn, threadsOf } from "./threads.ts";
import { useWhom } from "./whom.ts";

export type OneQuestion = { text: string; choices?: readonly string[] | undefined };
export type Answered = { question: string; answer: string };
type Talk = { question: string; words: string; mentions: string[] };
/** Where the words lie that nobody sent yet. */
const boxOf = (text: string): string => `answer to ${text}`;

/** What is an answer, and what goes to somebody else: words that name a person are a comment for that one. What is empty
 * stays open. */
export function sortedOut(all: readonly OneQuestion[], at: (text: string) => string, people: readonly string[]): { answers: Answered[]; talk: Talk[] } {
  const [answers, talk]: [Answered[], Talk[]] = [[], []];
  for (const { text: question, choices = [] } of all) {
    const words = at(question).trim();
    const mentions = choices.includes(words) ? [] : mentionsIn(words, people);
    if (mentions.length) talk.push({ question, words, mentions });
    else if (words) answers.push({ question, answer: words });
  }
  return { answers, talk };
}

type Own = {
  /** The page on which they stand. */
  page: PageAt;
  all: readonly OneQuestion[];
  touched: readonly string[];
  /** What is sent for these answers. */
  onAnswer: (answers: readonly Answered[]) => readonly Sent[];
  /** Lets the agent begin with what is there. */
  without?: Sent;
  /** Hears that answers were sent. Whoever goes through what waits says so in their own way. */
  onSent?: (words: string) => void;
};

/** What agents want to know, all of it together: for each question the answers to choose from and a line for another one. One
 * press sends what is there, and what is left out stays open. */
export function Answering({ page, all, touched, onAnswer, without, onSent }: Own) {
  const space = useSpace();
  const { say, tell } = useTelling();
  const { people } = useWhom();
  const [isSending, setSending] = useState(false);
  const isBusy = useRef(false);
  const form = useRef<HTMLFormElement>(null);
  const { role } = space.me;
  if (!all.length) return null;
  const decides = role === "approve" || role === "manage";
  const isOver = (says: string, answers: readonly Answered[] = []): string => {
    if (!onSent) return says;
    onSent(answers.map(({ answer }) => answer).join(", ") || says);
    return "";
  };
  const act = async (what: () => Promise<string>) => {
    if (isBusy.current) return;
    isBusy.current = true;
    setSending(true);
    try {
      const says = await what();
      if (says) say({ says });
    } catch (error) {
      tell(whyOf(error));
    }
    isBusy.current = false;
    setSending(false);
  };
  const again = [...touched, threadsOf(page.key)];
  const send = () => {
    const { answers, talk } = sortedOut(all, (text) => space.words.at(page.key, boxOf(text)), people);
    if (answers.length && !decides) return tell("Only a person who may approve can answer. With @ you can ask one.");
    if (!answers.length && !talk.length) return form.current?.querySelector<HTMLElement>("input, textarea")?.focus();
    const whom = [...new Set(talk.flatMap(({ mentions }) => mentions))].map(nameOf).join(" and ");
    // Answers let the agent go on, and it would not wait for whoever was asked.
    const waits = without !== undefined && talk.length > 0 && answers.length > 0;
    void act(async () => {
      // What is sent is gone, and what did not arrive stays in its line.
      for (const { question, words, mentions } of talk) {
        await space.act("/v1/do/thread.begin", { key: page.key, saw: page.version, text: `${words}\n“${question}”`, mentions }, again);
        space.words.type(page.key, boxOf(question), "");
      }
      if (waits) return `${whom} will see it in Today. Your answers wait here.`;
      for (const { path, body } of answers.length ? onAnswer(answers) : []) await space.act(path, body, again);
      for (const { question } of answers) space.words.type(page.key, boxOf(question), "");
      return answers.length ? isOver(`You answered ${answers.length === all.length ? "all of it" : many(answers.length, "question")}.`, answers) : `${whom} will see it in Today.`;
    });
  };
  /** Enter goes on to the next question, and never sends the ones below unseen. */
  const onEnter = (event: KeyboardEvent<HTMLElement>) => {
    event.preventDefault();
    if (event.metaKey || event.ctrlKey || all.length === 1) return send();
    const groups = [...(form.current?.querySelectorAll<HTMLElement>("[role=group]") ?? [])];
    const next = groups[groups.findIndex((one) => one.contains(event.currentTarget)) + 1];
    (next?.querySelector<HTMLElement>("input:checked") ?? next?.querySelector<HTMLElement>("input, textarea") ?? form.current?.querySelector<HTMLElement>("button[type=submit]"))?.focus();
  };
  return (
    <form
      ref={form}
      className="answering"
      aria-label="Questions for you"
      onSubmit={(event) => {
        event.preventDefault();
        send();
      }}
    >
      <h2>{all.length === 1 ? "One question for you" : `${many(all.length, "question")} for you`}</h2>
      {all.map((one) => (
        <One key={one.text} page={page.key} one={one} role={role === "read" ? "reads" : decides ? "answers" : "asks"} people={people} onEnter={onEnter} />
      ))}
      {role !== "read" && (
        <div className="choices">
          <Button kind="main" isSubmit disabled={isSending}>
            {!decides ? "Send" : all.length === 1 ? "Send answer" : "Send answers"}
          </Button>
          {decides && without && (
            <Button kind="quiet" disabled={isSending} onClick={() => void act(async () => (await space.act(without.path, without.body, again), isOver("It begins without the answers.")))}>
              Begin without answers
            </Button>
          )}
        </div>
      )}
    </form>
  );
}

function One({ page, one: { text, choices = [] }, role, people, onEnter }: { page: string; one: OneQuestion; role: "answers" | "asks" | "reads"; people: readonly string[]; onEnter: (event: KeyboardEvent<HTMLElement>) => void }) {
  const [words, setWords] = useWords(page, boxOf(text));
  const input = useRef<HTMLTextAreaElement>(null);
  const names = useAtNames({ words, setWords, who: people, input });
  const group = useId();
  const offers = role === "answers" ? choices : [];
  const hint = role === "asks" ? "@ asks somebody" : `${offers.length ? "Another" : "Your"} answer, or @ to ask somebody`;
  return (
    <div className="plan-question" role="group" aria-label={text}>
      <p>{text}</p>
      {offers.length > 0 && (
        <div className="choices" role="radiogroup" aria-label={text}>
          {offers.map((choice) => (
            <label key={choice} className="button line">
              {/* A second press takes it back, so that a question can stay open. */}
              <input
                type="radio"
                name={group}
                value={choice}
                checked={words === choice}
                onChange={() => setWords(choice)}
                onClick={() => words === choice && setWords("")}
                onKeyDown={(event) => {
                  // By itself the browser would send all of them now.
                  if (event.key === "Enter") return onEnter(event);
                  if (event.key !== " " || words !== choice) return;
                  event.preventDefault();
                  setWords("");
                }}
              />
              <span>{choice}</span>
            </label>
          ))}
        </div>
      )}
      {role !== "reads" && (
        <div className="cw">
          {/* Shift and Enter begin a new line, and a list that somebody pastes stays one. */}
          <textarea ref={input} rows={1} aria-label={`Answer: ${text}`} placeholder={hint} maxLength={10000} autoComplete="off" {...names.field} value={offers.includes(words) ? "" : words} onChange={({ target }) => names.onType(target)} onKeyDown={(event) => !names.onKeyDown(event) && event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing && onEnter(event)} />
          {names.shown}
        </div>
      )}
    </div>
  );
}
