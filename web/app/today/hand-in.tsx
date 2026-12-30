import { Fragment, useState, type ReactNode } from "react";

import type { HandInRead, HandInShown, WillDiffer } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Label } from "../../design/label.tsx";
import { Waiting } from "../frame/index.tsx";
import { whoDid } from "../journal/index.tsx";
import { isMoved } from "../deciding.tsx";
import { HAND_INS, handInOf } from "../questions.ts";
import { useAnswer, useSpace, useTelling, useWords } from "../using.tsx";
import { sentence, whyOf } from "../words.ts";
import { Answers, Change, Note } from "./answers.tsx";

const HOW = { new: "New", changed: "Changed", gone: "Gone" } as const;

/** Whether it is a rule or a check that does something by itself after a yes. The server says only that somebody must look
 * at it closely, so this reads how its sentence begins: not a precedent. A sentence that begins in another way still says
 * "Look closely". */
export const actsAlone = ({ how, says, look }: WillDiffer): boolean => look && how !== "gone" && /^A (new )?(rule|check) of /.test(says) && !says.endsWith("It is switched off.");

const mayYes = (one: HandInShown): boolean => !one.closed && !one.stuck && !one.ended;

/** What a person reads stays there when the space moves, because a yes is for what was shown. Where there is no yes, the new
 * state stands there at once. */
export function readNow(before: HandInRead | undefined, now: HandInRead | undefined): { shown: HandInRead | undefined; isOlder: boolean } {
  if (!before || !now || before.shown === now.shown || !mayYes(now)) return { shown: now ?? before, isOlder: false };
  return { shown: before, isOlder: true };
}

/** Files of a space that somebody handed in: what will be different, in words, and one answer to all of it. */
export function Handed({ one, head, name, onDone }: { one: HandInShown; head: ReactNode; name: string; onDone: (what: { choice: "yes" | "back"; words?: string }, name: string) => void }) {
  const space = useSpace();
  const { tell } = useTelling();
  const question = handInOf(one.key);
  const { value: newest, why, isFresh } = useAnswer<HandInRead>(question);
  const [seen, setSeen] = useState(newest);
  const { shown: value, isOlder } = readNow(seen, newest);
  if (value !== seen) setSeen(value);
  const [isBack, setBack] = useState(false);
  const [words, type] = useWords(one.key, "note");
  const [isSending, setSending] = useState(false);
  const who = whoDid(one.by, space.me.name);
  if (!value) {
    return (
      <div className="review-text">
        {head}
        <Waiting why={why} />
      </div>
    );
  }
  const canSay = isFresh && !isOlder && !isSending && !value.ended;
  const canYes = canSay && mayYes(value);
  const decide = async (isYes: boolean) => {
    if (isYes ? !canYes : !canSay) return;
    if (!isYes && !words.trim()) return tell(`Say what ${who === "You" ? "is wrong" : `${who} should do differently`}.`);
    setSending(true);
    try {
      await space.act("/v1/do/hand_in.decide", { hand_in: value.key, saw: value.version, yes: isYes, ...(isYes ? { shown: value.shown } : { text: words }) }, [HAND_INS, question]);
      type("");
      onDone(isYes ? { choice: "yes" } : { choice: "back", words }, name);
    } catch (error) {
      // If it moved, the line above the text says so, with the way to how it is now.
      if (!isMoved(error)) tell(whyOf(error));
      for (const old of [question, HAND_INS]) space.answers.again(old);
      setSending(false);
    }
  };
  const no = value.closed ?? value.stuck;
  return (
    <>
      <div className="review-text">
        {head}
        {isOlder && (
          <p className="review-newer" role="alert">
            Something changed while you read. This is how it was before.
            <Button onClick={() => setSeen(newest)}>Show how it is now</Button>
          </p>
        )}
        {no && <p className="review-ask">{sentence(no)}</p>}
        <Differs all={value.differs ?? []} />
        {(value.texts ?? []).map(({ what, before, now }, at) => (
          <Change key={at} name={what} was={before} now={now} />
        ))}
      </div>
      {isBack ? (
        <Answers>
          <Note label="What should be different" hint={`What should ${who === "You" ? "be different" : `${who} do differently`}?`} words={words} type={type} onSend={() => void decide(false)} isFirst />
          <Button kind="main" disabled={!canSay} onClick={() => void decide(false)}>
            Send back
          </Button>
          <Button onClick={() => setBack(false)}>Cancel</Button>
        </Answers>
      ) : (
        <Answers does={{ yes: canYes ? () => void decide(true) : undefined, different: () => setBack(true) }}>
          {!no && (
            <Button kind="main" disabled={!canYes} onClick={() => void decide(true)}>
              Yes <kbd>Y</kbd>
            </Button>
          )}
          <Button onClick={() => setBack(true)}>
            No, and say why <kbd>N</kbd>
          </Button>
        </Answers>
      )}
    </>
  );
}

/** What is new, what changes and what goes, each in a sentence of the server and in its order. */
function Differs({ all }: { all: readonly WillDiffer[] }) {
  if (!all.length) return null;
  return (
    <dl className="why differs">
      {(["new", "changed", "gone"] as const).map((how) => {
        const of = all.filter((one) => one.how === how);
        return of.length > 0 && (
          <Fragment key={how}>
            <dt>{HOW[how]}</dt>
            <dd>
              {of.map((one, at) => (
                <Fragment key={at}>
                  <p>
                    {one.look && <Label tone="orange">{actsAlone(one) ? "Acts by itself" : "Look closely"}</Label>} <bdi>{one.says}</bdi>
                  </p>
                  {one.more && (
                    <ul>
                      {one.more.map((says, at) => (
                        <li key={at}>
                          <bdi>{says}</bdi>
                        </li>
                      ))}
                    </ul>
                  )}
                </Fragment>
              ))}
            </dd>
          </Fragment>
        );
      })}
    </dl>
  );
}
