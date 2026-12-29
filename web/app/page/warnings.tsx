import type { Reviewed } from "../../client/shapes.ts";
import { addressOf } from "../frame/index.tsx";
import { many, sentence, wayName } from "../words.ts";
import { To, When } from "./parts.tsx";

/** What its writer can say against a page. */
const AGAINST: Readonly<Record<string, string>> = {
  wrong: "Do not rely on it.",
  superseded: "Something newer took its place.",
  disputed: "Not everyone agrees with it.",
};

/** That its writer marked it as wrong, superseded or disputed. Whoever reads it has to know, also if they decide nothing. */
export function Marked({ review: { terms } }: { review: Pick<Reviewed, "terms"> }) {
  const says = Object.hasOwn(AGAINST, terms.status) ? AGAINST[terms.status] : undefined;
  return says && (
    <p className="yellow" role="note">
      Its writer marked this as <b>{terms.status}</b>. {says}
    </p>
  );
}

/** What is not right with what the page rests on, or with the decisions about it. */
export function Warnings({ review }: { review: Reviewed }) {
  const { gone, moved, unchecked, weak, ignored, problems = [], cites_hidden = 0, unseen = [], cannot_read, cannot_read_total } = review;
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
    unseen.length > 0 && <>Nobody can look for passwords in {unseen.slice(0, 3).map((file, at) => <span key={file}>{at > 0 && ", "}{file ? <bdi>{file}</bdi> : "this file"}</span>)}{unseen.length > 3 && ` and ${many(unseen.length - 3, "more file")}`}, or not in all of it. Open it yourself before you say yes.</>,
    cites_hidden > 0 && <>{many(cites_hidden, "more place")} with a source {cites_hidden === 1 ? "is" : "are"} not shown.</>,
  ].filter(Boolean);
  return all.map((one, at) => (
    <p key={at} className="yellow" role="note">
      {one}
    </p>
  ));
}

/** How a version was made, as its writer says. The text does not show that. */
export function Made({ review: { made } }: { review: Reviewed }) {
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
