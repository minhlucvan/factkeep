import { Fragment, useState, type ReactNode } from "react";

import type { Held, Page, Reviewed } from "../../client/shapes.ts";
import { Compared } from "../comparing/index.tsx";
import { said } from "../folder/index.tsx";
import { addressOf } from "../frame/index.tsx";
import { mandateName, nameOf, placeName, sentence } from "../words.ts";
import type { Covered } from "./covers.ts";
import { CoversBox } from "./covers-box.tsx";
import { To, When } from "./parts.tsx";
import { hasSeen, seenOf, sinceYes, standsNow, type Differs } from "./says.ts";

/** The yellow box of the design. */
export const Banner = ({ children, label }: { children: ReactNode; label?: string }) => (
  <div className="banner" role="note" aria-label={label}>
    {children}
  </div>
);
export const Press = ({ children, kind = "line", ...own }: { children: ReactNode; kind?: "line" | "solid"; onClick: () => void; "aria-expanded"?: boolean; disabled?: boolean }) => (
  <button type="button" className={kind} {...own}>
    {children}
  </button>
);

type Own = {
  page: Page;
  review: Reviewed | undefined;
  me: string;
  covers: readonly Covered[];
  /** Goes to the yes below the text. */
  onGo: () => void;
  onStill: () => void;
  /** Whether the version on the screen is the one that the server has, with nothing that waits. */
  isCurrent: boolean;
  onRefuse: () => void;
};

/** What a person has to know before they trust a page: who approved it, and what changed since. */
export function Above({ page, review, me, covers, isCurrent, onGo, onStill, onRefuse }: Own) {
  const { approved: yes, may_approve: decides = false } = page;
  const known = review && !review.unreadable ? review : undefined;
  const whom = (name: string | null | undefined) => (name === me ? "You" : name ? nameOf(name) : "Someone");
  switch (standsNow(page, known)) {
    case "look again":
      return <LookAgain page={page} review={known} me={me} covers={covers} isCurrent={isCurrent} onStill={onStill} onRefuse={onRefuse} />;
    case "approved":
      return (
        <p className="soft small approved">
          Approved by {yes!.by ? nameOf(yes!.by) : "a person"}, <When at={yes!.at} />
        </p>
      );
    case "accepted":
      return (
        <p className="soft small approved">
          Accepted under <To to={`/w/${page.accepted!.mandate.key}`}>{mandateName(page.accepted!.mandate.key)}</To>, and approved by nobody
        </p>
      );
    case "own":
      return (
        <Banner>
          <p>
            You changed this after your yes, and nobody approved this version yet.{" "}
            {yes!.agents_get === yes!.version ? `Agents still work by version ${yes!.version}, which you approved.` : "Agents that open the page already read the new version."}
          </p>
          {decides && <Press onClick={onGo}>Say yes to it</Press>}
        </Banner>
      );
    case "refused":
      return (
        <Banner>
          <p>{whom(known?.decision?.by)} said no to this version.</p>
          <Press onClick={onGo}>Read why</Press>
        </Banner>
      );
    case "waits":
      return (
        <Banner>
          <p>{decides ? "This waits for your yes. Read it first." : "This waits for the yes of a person."}</p>
          {decides && <Press onClick={onGo}>Go to the yes</Press>}
        </Banner>
      );
    default:
      return null;
  }
}

const words = (value: Held | undefined): string => said(value, "words") || "nothing";

function One({ one }: { one: Differs }) {
  if ("text" in one) return one.text ? <b>the text</b> : <b>what it rests on</b>;
  if ("key" in one) {
    const { of, key, name, was, now, rests } = one;
    return (
      <>
        <To to={addressOf(key, { opens: true })}>
          <bdi>{of ?? placeName(key)}</bdi>
        </To>
        {name !== undefined && <>, <bdi>{name}</bdi></>}
        {rests ? ", which it rests on" : now !== undefined && <> <bdi>{words(was)}</bdi> to <b><bdi>{words(now)}</bdi></b></>}
      </>
    );
  }
  return (
    <>
      <bdi>{one.name}</bdi> <bdi>{words(one.was)}</bdi> to <b><bdi>{words(one.now)}</bdi></b>
    </>
  );
}

/** Whether nobody can tell what some of its words say now. */
const isLost = ({ values = [], moved = [] }: Page): boolean => values.some((one) => one.now === null) || moved.some((one) => one.version === null);

function LookAgain({ page, review, me, covers, isCurrent, onStill, onRefuse }: Pick<Own, "page" | "review" | "me" | "covers" | "isCurrent" | "onStill" | "onRefuse">) {
  const [isShown, setShown] = useState(false);
  /** What stood here when the box came, or when the person said that they read it. */
  const [seen, setSeen] = useState(() => seenOf(page));
  const { approved: yes, may_approve: decides } = page;
  if (!yes) return null;
  const all = sinceYes(page);
  const isSeen = hasSeen(page, seen, me);
  const isSure = decides && !isLost(page);
  const isNew = yes.version !== page.version;
  // Without a comparison with exactly the version that was approved, nobody may read it as one.
  const isCompared = review?.since === yes.version;
  return (
    <Banner label="Look again">
      <p>
        Changed since {yes.by ? nameOf(yes.by) : "a person"} approved it, <When at={yes.at} />:{" "}
        {all.map((one, at) => (
          <Fragment key={at}>
            {at > 0 && "; "}
            <One one={one} />
          </Fragment>
        ))}
      </p>
      {isNew && (
        <Press aria-expanded={isShown} onClick={() => setShown(!isShown)}>
          {isShown ? "Hide the text" : "See the text"}
        </Press>
      )}
      {isSure && !isSeen && (
        <>
          <p>This changed again while you had it open. Read what is new before you say yes.</p>
          <Press onClick={() => setSeen(seenOf(page))}>I read it</Press>
        </>
      )}
      {isSure && <Press disabled={!isSeen || !isCurrent || !review} onClick={onStill}>Still right</Press>}
      {decides && review && <Press onClick={onRefuse}>No, something is wrong</Press>}
      {isNew && <To to={`/w/${page.key}?since=${yes.version}&side=1`}>Both versions side by side</To>}
      {isLost(page) && <p className="diff">Nobody can tell what some of its words say now. Bring the page up to date first, or ask an agent to.</p>}
      {isNew && isShown && (
        <div className="diff">
          {isCompared ? <Compared told={review} /> : <p>{review ? sentence("the version that was approved cannot be compared with this one: read all of it") : "The comparison is not here yet."}</p>}
        </div>
      )}
      {isNew && covers.length > 0 && (
        <div className="diff">
          <CoversBox all={covers} />
        </div>
      )}
    </Banner>
  );
}
