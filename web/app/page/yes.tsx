import type { RefObject } from "react";

import type { Reviewed, Ruled } from "../../client/shapes.ts";
import { mandateName, nameOf, whyOf } from "../words.ts";
import { To, When } from "./parts.tsx";
import { wordsOf } from "./says.ts";

type Own = {
  /** What people call these, by key. */
  called?: Readonly<Record<string, string>> | undefined;
  me: string;
  review: Reviewed | undefined;
  /** Why there is no review. */
  why: unknown;
  part: RefObject<HTMLElement | null>;
};

/** What was said about this version: a no with its reason, and what a mandate found. The yes itself stands
 * above the text, and only where somebody has to say one. If there is nothing to tell, nothing stands here. */
export function Said({ called, me, review, why, part }: Own) {
  if (!review) return why === undefined ? null : <section id="yes" ref={part} aria-label="What was said" tabIndex={-1}><p role="alert">{whyOf(why)}</p></section>;
  const { decision, version, ruling } = review;
  // The line below the title says who said yes, and when.
  const said = decision && (decision.act === "refuse" || wordsOf(decision)) ? decision : undefined;
  if (!said && !ruling) return null;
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
