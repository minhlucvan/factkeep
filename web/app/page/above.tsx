import { Fragment, useEffect, useRef, useState, type ReactNode, type Ref } from "react";

import type { Held, Page, Policy, Reviewed } from "../../client/shapes.ts";
import { Compared } from "../comparing/index.tsx";
import { said } from "../folder/index.tsx";
import { addressOf } from "../frame/index.tsx";
import { mandateAddress, mandateName, many, nameInWords, nameOf, placeName, sentence } from "../words.ts";
import type { Covered } from "./covers.ts";
import { CoversBox } from "./covers-box.tsx";
import { isPolicy, StillHolds } from "./holding.tsx";
import { To, When } from "./parts.tsx";
import { sinceYes, standsNow, type Differs } from "./says.ts";
import { Made, Warnings } from "./warnings.tsx";

/** The yellow box of the design. */
export const Banner = ({ children, label, ref }: { children: ReactNode; label?: string; ref?: Ref<HTMLDivElement> }) => (
  <div ref={ref} className="banner" role="note" aria-label={label} tabIndex={ref ? -1 : undefined}>
    {children}
  </div>
);
export const Press = ({ children, kind = "line", ...own }: { children: ReactNode; kind?: "line" | "solid"; onClick: () => void; "aria-expanded"?: boolean; disabled?: boolean }) => (
  <button type="button" className={kind} {...own}>
    {children}
  </button>
);

/** What came while the page was open. It has a line of its own, between what changed and the answers. */
const Late = ({ children }: { children: ReactNode }) => <div className="late">{children}</div>;

type Own = {
  page: Page;
  review: Reviewed | undefined;
  me: string;
  /** The approved version, if the page is a policy. */
  policy?: Policy | undefined;
  /** What people call these, by key. */
  called?: Readonly<Record<string, string>> | undefined;
  covers: readonly Covered[];
  /** Whether this person decides here. */
  decides: boolean;
  /** Whether this person wants to say yes, though nobody asks them. */
  isWanted?: boolean;
  /** Goes to the reason of a no, below the text. */
  onRead: () => void;
  onStill: () => void;
  /** Whether this person read all of it since they opened the page. */
  isSeen: boolean;
  onSeen: () => void;
  /** Whether the version on the screen is the one that the server has, with nothing that waits. */
  isCurrent: boolean;
  onRefuse: () => void;
} & Pick<AsksOwn, "isReady" | "hasRead" | "news" | "onYes">;

/** What a person has to know before they trust a page: what changed since its yes, and whether it waits for one. That a
 * person approved exactly this stands in the line below the title. */
export function Above({ page, review, me, policy, called = {}, covers, decides, isWanted = false, isReady, hasRead, news, isCurrent, isSeen, onSeen, onYes, onRead, onStill, onRefuse }: Own) {
  const { approved: yes } = page;
  const known = review && !review.unreadable ? review : undefined;
  const whom = (name: string | null | undefined) => (name === me ? "You" : name ? nameOf(name) : "Someone");
  const stands = standsNow(page, known);
  const still = policy && policy.version < page.version && <StillHolds policy={policy} me={me} after={stands === "refused" ? "no" : "nothing"} />;
  const asks = (says: ReactNode, mayRefuse = true) => known && <Asks says={says} review={known} covers={covers} decides={decides} isLed={isWanted} isReady={isReady} hasRead={hasRead} news={news} onSeen={onSeen} onYes={onYes} onRefuse={mayRefuse ? onRefuse : undefined} />;
  if (page.trashed && page.waits) return asks("Someone moved this page to the trash. Yes means that it can stay there. All its versions stay, and anyone who writes can bring it back.");
  if (isWanted && stands !== "look again" && stands !== "approved" && stands !== "own") return asks("Yes means that people and agents can rely on this text as it stands now. When someone changes it, the new version needs its own yes.");
  // What is wrong with it is said also where nobody asks for a yes.
  const warned = known && decides && <Warnings review={known} />;
  switch (stands) {
    case "look again":
      return (
        <>
          <LookAgain page={page} still={still} review={known} covers={covers} isCurrent={isCurrent} isSeen={isSeen} onSeen={onSeen} onStill={onStill} onRefuse={onRefuse} />
          {/* That something moved stands in that line already. */}
          {known && decides && <Warnings review={{ ...known, moved: [] }} />}
        </>
      );
    case "accepted":
      return (
        <>
          <p className="soft small approved">
            Accepted under <To to={mandateAddress(page.accepted!.mandate.key)}><bdi>{mandateName(page.accepted!.mandate.key, called[page.accepted!.mandate.key])}</bdi></To>, and approved by nobody
          </p>
          {warned}
        </>
      );
    case "own":
      return asks(
        <>
          You changed this after your yes, and nobody approved this version yet.{" "}
          {isPolicy(page.key) ? still : yes!.agents_get === yes!.version ? `Agents still work by version ${yes!.version}, which you approved.` : "Agents that open the page already read the new version."}
        </>,
        false,
      );
    case "refused":
      return (
        <>
          <Banner>
            <p>{whom(known?.decision?.by)} said no to this version. {still}</p>
            <Press onClick={onRead}>Read why</Press>
          </Banner>
          {warned}
        </>
      );
    case "waits":
      return asks(
        <>
          <bdi>{whom(page.by.agent ?? page.by.person)}</bdi> {page.version === 1 ? "wrote" : "changed"} it, and it waits for {decides ? "your yes" : "the yes of a person"}. {still}
        </>,
      );
    default:
      return warned;
  }
}

type AsksOwn = {
  says: ReactNode;
  review: Reviewed;
  covers: readonly Covered[];
  decides: boolean;
  /** Whether this person came here to say yes, so that the keyboard goes along. */
  isLed: boolean;
  /** Whether a yes counts for exactly what stands on the screen. */
  isReady: boolean;
  /** Whether this person read what others wrote while the page was open, and what that is, as soon as it is here. */
  hasRead: boolean;
  news: Reviewed | undefined;
  onSeen: () => void;
  onYes: () => void;
  onRefuse: (() => void) | undefined;
};

/** The yellow line of a page that waits for a yes, with the yes in it. What the yes covers and the text does not show
 * stands beside it, always open. */
function Asks({ says, review, covers, decides, isLed, isReady, hasRead, news, onSeen, onYes, onRefuse }: AsksOwn) {
  const [isShown, setShown] = useState(false);
  const own = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!isLed) return;
    own.current?.focus({ preventScroll: true });
    own.current?.scrollIntoView({ block: "center" });
  }, [isLed]);
  const { since, unchecked, moved, made } = review;
  if (!decides)
    return (
      <Banner>
        <p>{says}</p>
      </Banner>
    );
  return (
    <>
      <Banner ref={own} label="Is this right?">
        <p>{says}</p>
        {since != null && (
          <Press aria-expanded={isShown} onClick={() => setShown(!isShown)}>
            {isShown ? "Hide the text" : "See the text"}
          </Press>
        )}
        {!hasRead && (
          <Late>
            <p>Someone else changed this page while you had it open. Read what is new before you say yes.</p>
            {news && <Press onClick={onSeen}>I read it</Press>}
          </Late>
        )}
        <Press disabled={!isReady} onClick={onYes}>
          Yes, this is right
        </Press>
        {onRefuse && <Press onClick={onRefuse}>No</Press>}
        {unchecked && <p className="diff">It can be approved when everything under it can be read.</p>}
        {!unchecked && moved.length > 0 && <p className="diff">It can be approved when it is brought up to date with what it rests on.</p>}
        {!hasRead && <div className="diff">{news ? <Compared told={news} /> : <p>The comparison is not here yet.</p>}</div>}
        {isShown && since != null && (
          <div className="diff">
            <Compared told={review} />
          </div>
        )}
        {(covers.length > 0 || made) && (
          <div className="diff">
            {covers.length > 0 && <CoversBox all={covers} />}
            <Made review={review} />
          </div>
        )}
      </Banner>
      <Warnings review={review} />
    </>
  );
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
        {name !== undefined && <>, <bdi title={name}>{nameInWords(name)}</bdi></>}
        {rests ? ", which it rests on" : now !== undefined && <> <bdi>{words(was)}</bdi> to <b><bdi>{words(now)}</bdi></b></>}
      </>
    );
  }
  return (
    <>
      <bdi title={one.name}>{nameInWords(one.name)}</bdi> <bdi>{words(one.was)}</bdi> to <b><bdi>{words(one.now)}</bdi></b>
    </>
  );
}

/** Whether nobody can tell what some of its words say now. */
const isLost = ({ values = [], moved = [] }: Page): boolean => values.some((one) => one.now === null) || moved.some((one) => one.version === null);

function LookAgain({ page, still, review, covers, isCurrent, isSeen, onSeen, onStill, onRefuse }: Pick<Own, "page" | "review" | "covers" | "isCurrent" | "isSeen" | "onSeen" | "onStill" | "onRefuse"> & { still: ReactNode }) {
  const [isShown, setShown] = useState(false);
  /** The version whose changes this person opened. */
  const [opened, setOpened] = useState<number>();
  const { approved: yes, may_approve: decides } = page;
  if (!yes) return null;
  const all = sinceYes(page);
  const isSure = decides && !isLost(page);
  const isNew = yes.version !== page.version;
  const hasMore = isNew && covers.length > 0;
  const isOpened = !hasMore || isShown || opened === page.version;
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
      {still && <p>{still}</p>}
      {hasMore && <p>Your yes also covers something that the text does not show.</p>}
      {isNew && (
        <Press
          aria-expanded={isShown}
          onClick={() => {
            setShown(!isShown);
            setOpened(page.version);
          }}
        >
          {isShown ? "Hide the text" : isOpened ? "See the text" : `Look at ${many(all.length + covers.length, "change")}`}
        </Press>
      )}
      {isSure && !isSeen && (
        <Late>
          <p>This changed while you had it open. Read what is new before you say yes.</p>
          <Press onClick={onSeen}>I read it</Press>
        </Late>
      )}
      {isSure && isOpened && <Press disabled={!isSeen || !isCurrent || !review} onClick={onStill}>Still right</Press>}
      {decides && review && <Press onClick={onRefuse}>No, something is wrong</Press>}
      {isNew && <To to={`/w/${page.key}?since=${yes.version}&side=1`}>Both versions side by side</To>}
      {isLost(page) && <p className="diff">Nobody can tell what some of its words say now. Bring the page up to date first, or ask an agent to.</p>}
      {isNew && isShown && (
        <div className="diff">
          {isCompared ? <Compared told={review} /> : <p>{review ? sentence("the version that was approved cannot be compared with this one: read all of it") : "The comparison is not here yet."}</p>}
        </div>
      )}
      {hasMore && isShown && (
        <div className="diff">
          <CoversBox all={covers} />
        </div>
      )}
    </Banner>
  );
}
