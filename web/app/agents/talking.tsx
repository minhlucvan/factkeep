import { useState, type KeyboardEvent } from "react";

import type { Messages, Saying, Uses, Work } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { Sign } from "../../design/signs.tsx";
import { Waiting } from "../frame/index.tsx";
import { messagesOf } from "../questions.ts";
import { until } from "../tasks/index.tsx";
import { useGoing, useSpace, useTelling, useWords } from "../using.tsx";
import { isAgent, nameOf, sentence, wholeTime, whyOf } from "../words.ts";
import { inboxOf, isHalted, isOff, outboxOf, placeAddress, tokensOf, type Harnessed, type Reader, type Received } from "../harness/index.ts";

const When = ({ at }: { at: string }) => (
  <time className="soft" dateTime={at} title={wholeTime(Date.parse(at))}>
    {until(Date.parse(at), Date.now())}
  </time>
);
const Who = ({ name }: { name: string }) => (
  <span className={isAgent(name) ? "who-sign agent" : "who-sign"} aria-hidden="true">
    {isAgent(name) ? <Sign name="agent" /> : nameOf(name).slice(0, 1).toUpperCase()}
  </span>
);

/** Says something to an agent. What did not work stands above the page. */
export function useSaying(agent: string, touches: readonly string[]): { isSending: boolean; say: (says: Saying) => Promise<boolean> } {
  const space = useSpace();
  const { tell } = useTelling();
  const [isSending, setSending] = useState(false);
  const say = async (says: Saying) => {
    if (isSending) return false;
    setSending(true);
    try {
      await space.act("/v1/do/message.write", { agent, says }, [messagesOf(agent), ...touches]);
      tell("");
      return true;
    } catch (error) {
      tell(whyOf(error));
      return false;
    } finally {
      setSending(false);
    }
  };
  return { isSending, say };
}

/** What becomes of words that the agent has not read. */
function waitsFor({ is }: Reader): string {
  if (is === "closed") return "Waits until its window opens";
  // Nobody knows whether it is told of the message, so this says only what is sure.
  if (is === "open") return "Not read yet";
  if (is === "work") return "Waits until its turn is over";
  if (is === "away" || is === "never") return "Waits until its computer is on";
  return is === "off" || is === "stopped" || is === "itself" || is === "closing" ? "Waits until it may go on" : "On its way";
}

type Own = { agent: string; stand: Reader; talk: Messages | undefined; why: unknown };

/** What people wrote to it, and what became of each. Tasks stand elsewhere: these are only words. */
export function Inbox({ agent, stand, talk, why, line, work, mayWrite = true, onSay, isSending }: Own & { line?: Harnessed; work?: { name: string; task: string | undefined } | undefined; mayWrite?: boolean; onSay: (says: Saying) => Promise<boolean>; isSending: boolean }) {
  const { me } = useSpace();
  const writes = mayWrite && me.role !== "read";
  if (!talk) return <Waiting why={why} />;
  const all = inboxOf(talk.messages, agent);
  return (
    <>
      {talk.more && <p className="soft small">The newest hundred stand here.</p>}
      {all.length ? (
        <ol className="talk" aria-label="Inbox">
          {all.map((one) => (
            <Got key={one.key} one={one} agent={agent} stand={stand} mayWrite={writes && !isOff(stand)} isSending={isSending} onAgain={() => void onSay({ words: { text: one.text ?? "" } })} />
          ))}
        </ol>
      ) : (
        <p className="soft">Nobody wrote to it yet.</p>
      )}
      {writes && <Write agent={agent} stand={stand} uses={line?.work.uses} onSay={onSay} isSending={isSending} />}
      {work && line && <Live work={line.work} name={work.name} />}
    </>
  );
}

function Got({ one: { by, at, text, order, isNow, stands, since, why }, agent, stand, mayWrite, isSending, onAgain }: { one: Received; agent: string; stand: Reader; mayWrite: boolean; isSending: boolean; onAgain: () => void }) {
  const { me } = useSpace();
  const { href, onOpen } = useGoing().link(placeAddress(agent, "outbox"), "beside");
  const name = by === me.name ? "You" : nameOf(by);
  if (order)
    return (
      <li className="order">
        <Sign name={order === "let it go on" || order === "turned it on" ? "start" : "stop"} />
        <span>
          <bdi>{name}</bdi> {order}. <When at={at} />
          {stands === "waits" && <small> {stand.is === "away" ? "Waits until its computer is on" : "On its way"}</small>}
        </span>
      </li>
    );
  return (
    <li>
      <Who name={by} />
      <div className="w">
        <b>
          <bdi>{name}</bdi>
        </b>{" "}
        <When at={at} />
        {isNow && <span className="soft small">, interrupted it</span>}
        <p>
          <bdi>{text}</bdi>
        </p>
        {stands === "waits" && <small>{waitsFor(stand)}</small>}
        {stands === "reads" && <small>{since && (stand.is === "open" || stand.is === "closed") ? <>Read <When at={since} /></> : "It is reading this"}</small>}
        {stands === "answered" && since && (
          <small>
            Answered <When at={since} />{" "}
            <a href={href} onClick={onOpen}>
              Read the answer
            </a>
          </small>
        )}
        {stands === "lost" && (
          <small className="lost">
            <bdi>{sentence(why ?? "nobody knows whether it read this")}</bdi>{" "}
            {mayWrite && (
              <button type="button" disabled={isSending} onClick={onAgain}>
                Send again
              </button>
            )}
          </small>
        )}
      </div>
    </li>
  );
}

/** What it wrote. Each answer has the words that it is for. */
export function Outbox({ agent, talk, why }: Omit<Own, "stand">) {
  const { me } = useSpace();
  if (!talk) return <Waiting why={why} />;
  const all = outboxOf(talk.messages, agent).toSorted((one, two) => Date.parse(one.at) - Date.parse(two.at));
  if (!all.length) return <p className="soft">It wrote nothing yet. Its answers stand here.</p>;
  return (
    <ol className="talk" aria-label="Outbox">
      {all.map(({ key, at, text, to, isStop }) =>
        isStop ? (
          <li key={key} className="order">
            <Sign name="stop" />
            <span>
              <bdi>{sentence(text)}</bdi> <When at={at} />
            </span>
          </li>
        ) : (
          <li key={key}>
            <Who name={agent} />
            <div className="w">
              <b>To {!to || to.by === me.name ? "you" : <bdi>{nameOf(to.by)}</bdi>}</b> <When at={at} />
              {to && (
                <blockquote>
                  <bdi>{to.text}</bdi>
                </blockquote>
              )}
              <p>
                <bdi>{text}</bdi>
              </p>
            </div>
          </li>
        ),
      )}
    </ol>
  );
}

export function Write({ agent, stand, uses, onSay, isSending }: { agent: string; stand: Reader; uses: Uses | undefined; onSay: (says: Saying) => Promise<boolean>; isSending: boolean }) {
  const [words, type] = useWords(agent, "message");
  const name = nameOf(agent);
  if (isOff(stand))
    return (
      <p className="write soft small">
        {name} {stand.is === "closing" ? "is being turned off." : "is turned off and reads nothing."} Somebody at its computer turns it on again with <code>{`factkeep runner on ${agent}`}</code>.
      </p>
    );
  const send = async (now: boolean) => {
    if (words.trim() && (await onSay({ words: { text: words.trim(), ...(now && { now }) } }))) type("");
  };
  const says = tokensOf(uses).isSpent
    ? "It has no tokens left today, so it reads this tomorrow."
    : stand.is === "closed"
      ? "It reads this when its window opens."
      : stand.is === "open"
        ? "It reads this when it looks into its inbox."
        : stand.is === "work"
      ? "It reads this when its turn is over."
      : stand.is === "away" || stand.is === "never"
        ? "It reads this when its computer is on."
        : isHalted(stand)
          ? "Writing to it lets it go on."
          : stand.is === "stopping"
            ? "It stops first, then reads this and goes on."
            : "It starts and answers.";
  const press = (event: KeyboardEvent) => {
    if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
    event.preventDefault();
    void send(false);
  };
  return (
    <div className="write">
      <textarea rows={2} aria-label={`Write to ${name}`} placeholder={`Write to ${name}`} maxLength={10_000} value={words} onChange={(event) => type(event.target.value)} onKeyDown={press} />
      <div className="acts">
        <small className="soft">{says}</small>
        {stand.is === "work" && (
          <Button disabled={isSending || !words.trim()} title="It stops its turn, reads this now, and keeps its task" onClick={() => void send(true)}>
            Interrupt it
          </Button>
        )}
        <Button kind="main" disabled={isSending || !words.trim()} onClick={() => void send(false)}>
          Send
        </Button>
      </div>
    </div>
  );
}

const STEP = { runs: { sign: "clock", words: "now" }, done: { sign: "check", words: "done" }, failed: { sign: "close", words: "failed" } } as const;

/** What it does right now. The server forgets it, so it can only be seen while it happens. */
function Live({ work: { steps }, name }: { work: Work; name: string }) {
  return (
    <details className="live">
      <summary>
        <i className="light" aria-hidden="true" />
        <b>
          <bdi>{name}</bdi>
        </b>
        <Sign name="open" />
      </summary>
      {steps.length > 0 && (
        <ol>
          {steps.slice(-30).map(({ id, what, is }) => (
            <li key={id}>
              <Sign name={STEP[is].sign} />
              <code>
                <bdi>{what}</bdi>
              </code>
              <span className="soft">{STEP[is].words}</span>
            </li>
          ))}
        </ol>
      )}
      <p className="soft small">Seen only while it happens. Nobody stores this.</p>
    </details>
  );
}
