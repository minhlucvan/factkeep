import { useEffect, useRef, type RefObject } from "react";

import type { Comment, PlaceIn, Reviewed, Ruled } from "../../client/shapes.ts";
import { Compared } from "../comparing/index.tsx";
import { addressOf } from "../frame/index.tsx";
import { useWords } from "../using.tsx";
import { mandateName, many, nameOf, sentence, wayName, whyOf } from "../words.ts";
import { Press } from "./above.tsx";
import type { Covered } from "./covers.ts";
import { CoversBox } from "./covers-box.tsx";
import { storedAddress, To, When } from "./parts.tsx";
import { wordsOf } from "./says.ts";

/** What the person writes in the part below the text. A comment can be about chosen words. */
export type Writes = { what: "no" } | { what: "comment"; at: PlaceIn | undefined; quote: string } | undefined;

type Own = {
  pageKey: string;
  /** What people call these, by key. */
  called?: Readonly<Record<string, string>> | undefined;
  me: string;
  review: Reviewed | undefined;
  /** Why there is no review. */
  why: unknown;
  /** Whether this person decides here. */
  decides: boolean;
  /** Whether a yes is wanted of them now. */
  isAsked: boolean;
  /** The page asks to look again, and then the yes stands above the text. */
  isAbove: boolean;
  /** Whether they can say yes to exactly what is on the screen. */
  isReady: boolean;
  /** What someone else changed while the page was open, if they did not read that yet. */
  news: Reviewed | "comes" | undefined;
  onRead: () => void;
  covers: readonly Covered[];
  writes: Writes;
  onWrites: (writes: Writes) => void;
  /** The words of the page that are chosen now. */
  chosen: () => { at: PlaceIn | undefined; quote: string } | undefined;
  /** Each says whether it worked. */
  onDecide: (act: "approve" | "refuse", words: string) => Promise<boolean>;
  onComment: (at: PlaceIn | undefined, words: string) => Promise<boolean>;
  onSettle: (key: string) => Promise<boolean>;
  isTrashed: boolean;
  part: RefObject<HTMLElement | null>;
};

/** The yes and the no, and the comments. All that a yes covers stands here or in the text above it. */
export function Yes(own: Own) {
  const { pageKey, called, me, review, why, decides, isAsked, isAbove, isReady, news, onRead, covers, writes, onWrites, chosen, onDecide, onComment, onSettle, isTrashed, part } = own;
  const stored = (
    <p className="soft small">
      <To to={storedAddress(pageKey, review?.version)}>Versions, sources and how it is stored</To>
    </p>
  );
  if (!review) return why === undefined ? null : <section id="yes" ref={part} aria-label="Your yes" tabIndex={-1}><p role="alert">{whyOf(why)}</p>{stored}</section>;
  const { standing, decision, version, moved, unchecked } = review;
  const isOpen = standing !== "approved" && !isAbove;
  const said = decision && (
    <div>
      <p className={decision.version === version ? undefined : "soft small"}>
        <b>
          {decision.by === me ? "You" : decision.by ? nameOf(decision.by) : "A person"} said {decision.act === "approve" ? "yes" : "no"}
        </b>
        {decision.version !== version && ` to version ${decision.version}`}, <When at={decision.recorded_at} />
      </p>
      {wordsOf(decision) && (
        <p>
          <bdi>{wordsOf(decision)}</bdi>
        </p>
      )}
    </div>
  );
  const ruled = review.ruling && <ByMandate ruling={review.ruling} called={called} />;
  const comments = <Comments review={review} me={me} decides={decides} onSettle={onSettle} />;
  if (!decides) {
    return (
      <section id="yes" ref={part} aria-label="The yes" tabIndex={-1}>
        {said}
        {!said && isAsked && <p className="soft">It waits for the yes of a person.</p>}
        {ruled}
        {comments}
        {stored}
      </section>
    );
  }
  return (
    <section id="yes" ref={part} aria-label="Your yes" tabIndex={-1}>
      {isAsked && isOpen && <h2>Is this right?</h2>}
      {said}
      {isOpen && (
        <p>
          {isTrashed
            ? "Someone moved this page to the trash. Yes means that it can stay there. All its versions stay, and anyone who writes can bring it back."
            : "Yes means that people and agents can rely on this text as it stands now. When someone changes it, the new version needs its own yes."}
        </p>
      )}
      {isOpen && covers.length > 0 && <CoversBox all={covers} />}
      {ruled}
      <Warnings review={review} />
      <Made review={review} />
      {isOpen && news && (
        <div className="banner" role="note" aria-label="Changed while you read">
          <p>Someone else changed this page while you had it open. Read what is new before you say yes.</p>
          {news !== "comes" && <Press onClick={onRead}>I read it</Press>}
          <div className="diff">{news === "comes" ? <p>The comparison is not here yet.</p> : <Compared told={news} />}</div>
        </div>
      )}
      {writes?.what === "no" ? (
        <Words
          name="What is wrong?"
          says="Whoever wrote it reads this, and can mend it."
          empty="Say what is wrong first, so that someone can mend it."
          act="Say no"
          box="no"
          pageKey={pageKey}
          onSend={(words) => onDecide("refuse", words)}
          onEnd={() => onWrites(undefined)}
        />
      ) : writes?.what === "comment" ? (
        <Words
          name={writes.at ? "Comment on these words" : "Comment on all of it"}
          quote={writes.at ? writes.quote : undefined}
          empty="Write your comment first."
          act="Save the comment"
          box="comment"
          pageKey={pageKey}
          onSend={(words) => onComment(writes.at, words)}
          onEnd={() => onWrites(undefined)}
        />
      ) : (
        <p className="acts">
          {isOpen && (
            <Press kind="solid" disabled={!isReady} onClick={() => void onDecide("approve", "")}>
              Yes, this is right
            </Press>
          )}
          {standing !== "refused" && <Press onClick={() => onWrites({ what: "no" })}>No</Press>}
          <Press onClick={() => onWrites({ what: "comment", ...(chosen() ?? { at: undefined, quote: "" }) })}>Comment</Press>
        </p>
      )}
      {isOpen && unchecked && <p className="soft small">It can be approved when everything under it can be read.</p>}
      {isOpen && !unchecked && moved.length > 0 && <p className="soft small">It can be approved when it is brought up to date with what it rests on.</p>}
      {comments}
      {stored}
    </section>
  );
}

/** What is not right with what the page rests on, or with the decisions about it. */
function Warnings({ review }: { review: Reviewed }) {
  const { gone, moved, unchecked, weak, ignored, problems = [], cites_hidden = 0, cannot_read, cannot_read_total } = review;
  const links = (keys: readonly string[]) => keys.map((key, at) => <span key={key}>{at > 0 && ", "}<To to={addressOf(key, { opens: true })}><bdi>{wayName(key)}</bdi></To></span>);
  const all = [
    gone && <>This is no longer in the store. You are reading its last version.</>,
    cannot_read_total > 0 && (
      <>
        {many(cannot_read_total, "thing")} under it cannot be read. {unchecked ? "So nobody can say how this page stands." : "It may be a comment on this page."}{" "}
        {cannot_read.map(({ key, problem }) => <span key={key}><bdi>{key}</bdi>: <bdi>{sentence(problem)}</bdi> </span>)}
      </>
    ),
    moved.length > 0 && !unchecked && <>It no longer holds. What it rests on changed or is gone: {links(moved)}</>,
    weak.length > 0 && <>It rests on something that is wrong or in dispute: {links(weak)}</>,
    ignored > 0 && <>{many(ignored, "decision was", "decisions were")} not made by a person, or not for what is stored now, and {ignored === 1 ? "does" : "do"} not count.</>,
    ...problems.slice(0, 5).map((problem) => <bdi key={problem}>{sentence(problem)}</bdi>),
    problems.length > 5 && <>{problems.length - 5} more links to its sources are broken.</>,
    cites_hidden > 0 && <>{many(cites_hidden, "more place")} with a source {cites_hidden === 1 ? "is" : "are"} not shown.</>,
  ].filter(Boolean);
  return all.map((one, at) => (
    <p key={at} className="yellow" role="note">
      {one}
    </p>
  ));
}

/** What a mandate said about this version. A source can bring the words, so they are only text. */
export function ByMandate({ ruling: { mandate, given_by, stopped, checks = [], also = [] }, called = {} }: { ruling: Ruled; called?: Readonly<Record<string, string>> | undefined }) {
  const link = ({ key, version }: Ruled["mandate"]) => <To to={`/w/${key}?v=${version}`}><bdi>{mandateName(key, called[key])}</bdi></To>;
  return (
    <div className="soft small">
      <p>
        {!stopped && "Accepted under "}
        {link(mandate)}, version {mandate.version}, given by {nameOf(given_by)}
        {stopped ? <>, covers this and left it to a person: <bdi>{stopped.why}</bdi></> : "."}
      </p>
      {checks.length > 0 && (
        <ul>
          {checks.map(({ check, says, why }, at) => (
            <li key={at}>
              {check}: {says.replace("_", " ")}, <bdi>{why}</bdi>
            </li>
          ))}
        </ul>
      )}
      {also.map((one) => (
        <p key={one.mandate.key}>
          {link(one.mandate)} left it to a person too: <bdi>{one.stopped.why}</bdi>
        </p>
      ))}
    </div>
  );
}

/** How a version was made, as its writer says. The text does not show that. */
function Made({ review: { made } }: { review: Reviewed }) {
  if (!made) return null;
  const { how, words, at, commit, file, by } = made;
  const which = by && <><To to={addressOf(by.key, { opens: true })}><bdi>{wayName(by.key)}</bdi></To>, version {by.version}</>;
  return (
    <p className="small">
      {how === "formula" && <>It was worked out: <code>{words}</code></>}
      {how === "query" && <>It answers a query{at ? <> that ran <When at={at} /></> : commit ? ` that saw this space up to its change ${commit}` : ""}: <code>{words}</code></>}
      {how === "script" && <>It was made by the script {which ?? <bdi>{file}</bdi>}</>}
      {how === "step" && <>It was made in the step “<bdi>{words}</bdi>” of the playbook {which}</>}
      {by?.newer && <> There is a newer version of this {how === "step" ? "playbook" : "script"}. The text still says what the older one made.</>}
    </p>
  );
}

type WordsOwn = { name: string; says?: string; quote?: string | undefined; empty: string; act: string; box: string; pageKey: string; onSend: (words: string) => Promise<boolean>; onEnd: () => void };
/** A box for a few words. What stands in it stays until it is sent, also on another page. */
function Words({ name, says, quote, empty, act, box, pageKey, onSend, onEnd }: WordsOwn) {
  const [words, type] = useWords(pageKey, box);
  const own = useRef<HTMLTextAreaElement>(null);
  const told = useRef<HTMLParagraphElement>(null);
  const isBusy = useRef(false);
  useEffect(() => own.current?.focus(), []);
  const send = async () => {
    if (isBusy.current) return;
    if (!words.trim()) {
      if (told.current) told.current.textContent = empty;
      return own.current?.focus();
    }
    isBusy.current = true;
    if (await onSend(words)) {
      type("");
      onEnd();
    }
    isBusy.current = false;
  };
  return (
    <div className="says" role="group" aria-label={name}>
      <h2>{name}</h2>
      {says && <p className="soft">{says}</p>}
      {quote && (
        <blockquote>
          <bdi>{quote}</bdi>
        </blockquote>
      )}
      <textarea ref={own} rows={3} aria-label={name} value={words} onChange={(event) => type(event.target.value)} />
      <p ref={told} role="alert" />
      <p className="acts">
        <Press kind="solid" onClick={() => void send()}>
          {act}
        </Press>
        <Press onClick={onEnd}>Cancel</Press>
      </p>
    </div>
  );
}

function Comments({ review: { comments, comments_hidden }, me, decides, onSettle }: { review: Reviewed; me: string; decides: boolean; onSettle: Own["onSettle"] }) {
  const [open, done] = [comments.filter((one) => one.open), comments.filter((one) => !one.open)];
  if (!comments.length && !comments_hidden) return null;
  const list = (all: readonly Comment[]) => (
    <ul>
      {all.map((one) => (
        <li key={one.key}>
          <OneComment one={one} me={me} />
          {one.open && decides && <Press onClick={() => void onSettle(one.key)}>Settle</Press>}
        </li>
      ))}
    </ul>
  );
  return (
    <section aria-label="Comments">
      <h2>{open.length ? many(open.length, "open comment") : "Comments"}</h2>
      {open.length > 0 && list(open)}
      {comments_hidden > 0 && <p className="soft small">{`${many(comments_hidden, "older comment")} that no person wrote ${comments_hidden === 1 ? "is" : "are"} not shown.`}</p>}
      {done.length > 0 && (
        <details>
          <summary className="soft small">{done.length} settled</summary>
          {list(done)}
        </details>
      )}
    </section>
  );
}

const MOST = 300;
function OneComment({ one: { at, then, lost, words, yours, by, recorded_at }, me }: { one: Comment; me: string }) {
  const about = at && ("cell" in at ? `${at.cell.row}, ${at.cell.column}` : "element" in at ? `Part ${at.element}` : (then ?? at.passage.quote));
  return (
    <>
      {about && (
        <blockquote>
          <bdi>{about.length > MOST ? `${about.slice(0, MOST)}…` : about}</bdi>
          {lost && <span className="soft"> (no longer in the text)</span>}
        </blockquote>
      )}
      <p>
        <bdi>{words}</bdi>
      </p>
      <p className="soft small">
        {!yours && <b>Not confirmed: </b>}
        {by === me ? "You" : by ? nameOf(by) : "An agent"}, <When at={recorded_at} />
      </p>
    </>
  );
}
