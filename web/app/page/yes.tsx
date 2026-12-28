import type { RefObject } from "react";

import type { Comment, Reviewed, Ruled } from "../../client/shapes.ts";
import { mandateName, many, nameOf, whyOf } from "../words.ts";
import { Press } from "./above.tsx";
import { To, When } from "./parts.tsx";
import { wordsOf } from "./says.ts";

type Own = {
  /** What people call these, by key. */
  called?: Readonly<Record<string, string>> | undefined;
  me: string;
  review: Reviewed | undefined;
  /** Why there is no review. */
  why: unknown;
  /** Whether this person decides here. */
  decides: boolean;
  onSettle: (key: string) => Promise<boolean>;
  part: RefObject<HTMLElement | null>;
};

/** What was said about this version: a no with its reason, what a mandate found, and the comments. The yes itself stands
 * above the text, and only where somebody has to say one. If there is nothing to tell, nothing stands here. */
export function Said({ called, me, review, why, decides, onSettle, part }: Own) {
  if (!review) return why === undefined ? null : <section id="yes" ref={part} aria-label="What was said" tabIndex={-1}><p role="alert">{whyOf(why)}</p></section>;
  const { decision, version, ruling, comments, comments_hidden: hidden } = review;
  // The line below the title says who said yes, and when.
  const said = decision && (decision.act === "refuse" || wordsOf(decision)) ? decision : undefined;
  if (!said && !ruling && !comments.length && !hidden) return null;
  return (
    <section id="yes" ref={part} aria-label="What was said" tabIndex={-1}>
      {said && (
        <div>
          <p className={said.version === version ? undefined : "soft small"}>
            <b>
              {said.by === me ? "You" : said.by ? nameOf(said.by) : "A person"} said {said.act === "approve" ? "yes" : "no"}
            </b>
            {said.version !== version && ` to version ${said.version}`}, <When at={said.recorded_at} />
          </p>
          {wordsOf(said) && (
            <p>
              <bdi>{wordsOf(said)}</bdi>
            </p>
          )}
        </div>
      )}
      {ruling && <ByMandate ruling={ruling} called={called} />}
      <Comments review={review} me={me} decides={decides} onSettle={onSettle} />
    </section>
  );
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
