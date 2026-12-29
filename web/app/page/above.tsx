import { Fragment, useEffect, useRef, useState, type ReactNode, type Ref } from "react";

import type { Held, Page, Policy, Reviewed } from "../../client/shapes.ts";
import { Below, Closed, showsAll, staysAsItIs, toRead, type Told } from "../below.tsx";
import { Compared } from "../comparing/index.tsx";
import { said } from "../folder/index.tsx";
import { addressOf } from "../frame/index.tsx";
import { isAgent, many, nameInWords, nameOf, placeName, sentence } from "../words.ts";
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

const Who = ({ by, me }: { by: Page["by"]; me?: string }) => {
  const who = by.agent ?? by.person;
  if (!who) return <>Someone</>;
  return isAgent(who) ? <To to={`/${who}`}><bdi>{nameOf(who)}</bdi></To> : <bdi>{who === me ? "You" : nameOf(who)}</bdi>;
};

/** Something that waits for an answer, as one quiet line: what it is and since when, and the answers at its end. What
 * has to be read first stands between the two, and the answers go below it. */
export const Box = ({ title, more, at, label, children, ref }: { title: ReactNode; more?: ReactNode; at?: string | undefined; label: string; children?: ReactNode; ref?: Ref<HTMLElement> }) => (
  <section ref={ref} className="asks" role="note" aria-label={label} tabIndex={ref ? -1 : undefined}>
    <header>
      <p>
        {title}
        {at && <span className="soft"> <When at={at} /></span>}
      </p>
      {more && <p className="soft">{more}</p>}
    </header>
    {children}
  </section>
);
const Acts = ({ children }: { children: ReactNode }) => <div className="acts">{children}</div>;

/** What came while the page was open. It has a line of its own, between what changed and the answers. */
const Late = ({ children }: { children: ReactNode }) => <div className="late">{children}</div>;

type Own = {
  page: Page;
  review: Reviewed | undefined;
  me: string;
  /** The approved version, if the page is a policy. */
  policy?: Policy | undefined;
  covers: readonly Covered[];
  /** The titles of the pages that it rests on. */
  called?: Readonly<Record<string, string>> | undefined;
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
  /** Both versions of each page that moved below this one, as far as they are here. */
  told?: Told;
  /** Whether all that moved below it stands here. */
  hasBelow?: boolean;
  onRefuse: () => void;
  /** Where this person writes what is wrong, if they said no. */
  note?: ReactNode;
} & Pick<AsksOwn, "isReady" | "hasRead" | "news" | "onYes">;

/** What a person has to know before they trust a page: what changed since its yes, and whether it waits for one.
 * How it stands is said in the line below the title. */
export function Above({ page, review, me, policy, covers, called, decides, isWanted = false, isReady, hasRead, news, isCurrent, isSeen, told = {}, hasBelow = showsAll(page, told), onSeen, onYes, onRead, onStill, onRefuse, note }: Own) {
  const { approved: yes } = page;
  const known = review && !review.unreadable ? review : undefined;
  const whom = (name: string | null | undefined) => (name === me ? "You" : name ? nameOf(name) : "Someone");
  const stands = standsNow(page, known);
  const still = policy && policy.version < page.version && <StillHolds policy={policy} me={me} after={stands === "refused" ? "no" : "nothing"} />;
  const asks = (says: ReactNode, mayRefuse = true) => known && <Asks page={page} note={note} says={says} review={known} covers={covers} decides={decides} isLed={isWanted} isReady={isReady && (!page.moved?.length || (hasBelow && isSeen))} isSeen={isSeen} told={told} called={called} hasRead={hasRead} news={news} onSeen={onSeen} onYes={onYes} onRefuse={mayRefuse ? onRefuse : undefined} />;
  if (page.trashed && page.waits) return asks("Someone moved this page to the trash. Yes means that it can stay there. All its versions stay, and anyone who writes can bring it back.");
  if (isWanted && stands !== "look again" && stands !== "approved" && stands !== "own") return asks("Yes means that people and agents can rely on this text as it stands now. When someone changes it, the new version needs its own yes.");
  // What is wrong with it is said also where nobody asks for a yes.
  const warned = (
    <>
      {note && <Box label="What is wrong?" title={<b>What is wrong?</b>}>{note}</Box>}
      {known && decides && <Warnings review={known} />}
    </>
  );
  switch (stands) {
    case "look again":
      return (
        <>
          <LookAgain page={page} me={me} note={note} still={still} review={known} covers={covers} called={called} isCurrent={isCurrent} isSeen={isSeen} told={told} hasBelow={hasBelow} onSeen={onSeen} onStill={onStill} onRefuse={onRefuse} />
          {/* That something moved stands in that line already. */}
          {known && decides && <Warnings review={{ ...known, moved: [] }} />}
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
          <Box label="A no" title={<><b>{whom(known?.decision?.by)}</b> said no to this version.</>} more={still || undefined}>
            <Acts>
              <Press onClick={onRead}>Read why</Press>
            </Acts>
          </Box>
          {warned}
        </>
      );
    case "waits":
      return asks(
        <>
          <b><Who by={page.by} me={me} /></b> {page.version === 1 ? "wrote" : "changed"} it, and it waits for {decides ? "your yes" : "the yes of a person"}. {still}
        </>,
      );
    default:
      return warned;
  }
}

type AsksOwn = {
  page: Page;
  note: ReactNode;
  says: ReactNode;
  review: Reviewed;
  covers: readonly Covered[];
  decides: boolean;
  /** Whether this person came here to say yes, so that the keyboard goes along. */
  isLed: boolean;
  /** Whether a yes counts for exactly what stands on the screen. */
  isReady: boolean;
  isSeen: boolean;
  told: Told;
  called: Readonly<Record<string, string>> | undefined;
  /** Whether this person read what others wrote while the page was open, and what that is, as soon as it is here. */
  hasRead: boolean;
  news: Reviewed | undefined;
  onSeen: () => void;
  onYes: () => void;
  onRefuse: (() => void) | undefined;
};

/** The yellow line of a page that waits for a yes, with the yes in it. What the yes covers and the text does not show
 * stands beside it, always open. */
function Asks({ page, note, says, review, covers, decides, isLed, isReady, isSeen, told, called, hasRead, news, onSeen, onYes, onRefuse }: AsksOwn) {
  const [isShown, setShown] = useState(false);
  const own = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!isLed) return;
    own.current?.focus({ preventScroll: true });
    own.current?.scrollIntoView({ block: "center" });
  }, [isLed]);
  const { since, unchecked, moved, made } = review;
  const isOld = moved.length > 0;
  /** Whether a yes can cover what moved. */
  const stays = isOld && staysAsItIs(page);
  if (!decides) return <Box label="It waits for a yes" title={says} at={page.at} />;
  return (
    <>
      <Box ref={own} label="Is this right?" title={says} at={page.at}>
        {!hasRead && (
          <Late>
            <p>Someone else changed this page while you had it open. Read what is new before you say yes.</p>
            {news && <Press onClick={onSeen}>I read it</Press>}
          </Late>
        )}
        {!hasRead && <div className="diff">{news ? <Compared told={news} /> : <p>The comparison is not here yet.</p>}</div>}
        {unchecked && <p>It can be approved when everything under it can be read.</p>}
        <Closed page={page} />
        {!unchecked && isOld && !stays && !page.closed && <p>It can be approved when what it rests on is up to date.</p>}
        {!unchecked && stays && (
          <div className="diff">
            <Below all={page.below ?? []} told={told} called={called} />
            <p>Your yes also says that this page is still right with what changed below it.</p>
          </div>
        )}
        {stays && hasRead && !isSeen && <Late><p>{MEANWHILE}</p><Press onClick={onSeen}>I read it</Press></Late>}
        {(covers.length > 0 || made) && (
          <div className="diff">
            {covers.length > 0 && <CoversBox all={covers} />}
            <Made review={review} />
          </div>
        )}
        {note || (
          <Acts>
            <Press kind="solid" disabled={!isReady} onClick={onYes}>
              Yes, take it
            </Press>
            {onRefuse && <Press onClick={onRefuse}>No</Press>}
            {since != null && (
              <Press aria-expanded={isShown} onClick={() => setShown(!isShown)}>
                {isShown ? "Hide the text" : "See the text"}
              </Press>
            )}
          </Acts>
        )}
        {isShown && since != null && (
          <div className="diff">
            <Compared told={review} />
          </div>
        )}
      </Box>
      <Warnings review={stays ? { ...review, moved: [] } : review} />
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

function LookAgain({ page, me, note, still, review, covers, called, isCurrent, isSeen, told, hasBelow, onSeen, onStill, onRefuse }: Pick<Own, "page" | "me" | "review" | "covers" | "called" | "isCurrent" | "isSeen" | "onSeen" | "onStill" | "onRefuse"> & { still: ReactNode; note: ReactNode; told: Told; hasBelow: boolean }) {
  const [isShown, setShown] = useState(false);
  /** The version whose changes this person opened. */
  const [opened, setOpened] = useState<number>();
  const { approved: yes, may_approve: decides } = page;
  if (!yes) return null;
  const all = sinceYes(page, called);
  const isSure = decides && !isLost(page);
  const isNew = yes.version !== page.version;
  const hasMore = isNew && covers.length > 0;
  const isOpened = !hasMore || isShown || opened === page.version;
  // Without a comparison with exactly the version that was approved, nobody may read it as one.
  const isCompared = review?.since === yes.version;
  if (!isNew) {
    // The page is as it was approved, and something below it is not.
    return (
      <div className="old" role="note" aria-label="Look again">
        <div>
          <p>
            <b>Out of date.</b> {all.map((one, at) => <Fragment key={at}>{at > 0 && " "}<Behind one={one} /></Fragment>)}
          </p>
          {still && <p>{still}</p>}
          {decides && <Below all={toRead(page)} told={told} called={called} />}
          {decides && <Closed page={page} />}
          {isLost(page) && <p>{LOST}</p>}
          {isSure && !isSeen && <Late><p>{MEANWHILE}</p><Press onClick={onSeen}>I read it</Press></Late>}
          {note}
        </div>
        {!note && isSure && <Press disabled={!hasBelow || !isSeen || !isCurrent || !review} onClick={onStill}>Still right</Press>}
        {!note && decides && review && <Press onClick={onRefuse}>No, something is wrong</Press>}
      </div>
    );
  }
  const pairs = all.filter(isPair);
  const others = all.filter((one) => !isPair(one));
  const [first] = pairs;
  const changed = others.map((one, at) => (
    <Fragment key={at}>
      {at > 0 && ", "}
      <One one={one} />
    </Fragment>
  ));
  return (
    <Box
      label="Look again"
      title={<><b><Who by={page.by} me={me} /></b> changed {all.length === 1 && first ? <b><What one={first} title={page.title} /></b> : pairs.length ? many(all.length, "thing") : changed}</>}
      at={page.at}
      more={<>{yes.by ? nameOf(yes.by) : "A person"} approved it before that, <When at={yes.at} />. {still}</>}
    >
      {pairs.slice(0, isShown ? undefined : FEW).map((one) => (
        <Fragment key={`${"key" in one ? one.key : ""} ${one.name}`}>
          {all.length > 1 && (
            <p className="of">
              <What one={one} isLink />
            </p>
          )}
          <NowAndNew now={words(one.was)} next={words(one.now)} />
        </Fragment>
      ))}
      {!isShown && pairs.length > FEW && <p className="soft">And {many(pairs.length - FEW, "more value")}.</p>}
      {pairs.length > 0 && others.length > 0 && <p>Also new: {changed}</p>}
      {decides && <Below all={toRead(page)} told={told} called={called} />}
      {decides && <Closed page={page} />}
      {hasMore && <p>Your yes also covers something that the text does not show.</p>}
      {isLost(page) && <p>{LOST}</p>}
      {isShown && hasMore && (
        <div className="diff">
          <CoversBox all={covers} />
        </div>
      )}
      {isSure && !isSeen && <Late><p>{MEANWHILE}</p><Press onClick={onSeen}>I read it</Press></Late>}
      {note || (
        <Acts>
          {isSure && isOpened && <Press kind="solid" disabled={!hasBelow || !isSeen || !isCurrent || !review} onClick={onStill}>Yes, take it</Press>}
          {decides && review && <Press onClick={onRefuse}>No</Press>}
          <Press
            aria-expanded={isShown}
            onClick={() => {
              setShown(!isShown);
              setOpened(page.version);
            }}
          >
            {isShown ? "Hide the text" : isOpened ? "See the text" : `Look at ${many(all.length + covers.length, "change")}`}
          </Press>
        </Acts>
      )}
      {isShown && (
        <div className="diff">
          {isCompared ? <Compared told={review} /> : <p>{review ? sentence("the version that was approved cannot be compared with this one: read all of it") : "The comparison is not here yet."}</p>}
          <p>
            <To to={`/w/${page.key}?since=${yes.version}&side=1`}>Both versions side by side</To>
          </p>
        </div>
      )}
    </Box>
  );
}

/** So many values stand side by side at once. */
const FEW = 3;
const LOST = "Nobody can tell what some of its words say now. Bring the page up to date first, or ask an agent to.";
const MEANWHILE = "This changed while you had it open. Read what is new before you say yes.";
type Pair = Extract<Differs, { was?: Held; now?: Held }>;
/** A value that was one thing and is another now. Of all else only the name can be told. */
const isPair = (one: Differs): one is Pair & { now: Held } => "now" in one && one.now !== undefined;
/** What has this value: a property of this page or of another, or all of a page. */
const What = ({ one, title, isLink = false }: { one: Pair; title?: string; isLink?: boolean }) => {
  const name = one.name !== undefined && <bdi title={one.name}>{nameInWords(one.name)}</bdi>;
  const words = "key" in one ? <bdi>{one.of ?? placeName(one.key)}</bdi> : title && <bdi>{title}</bdi>;
  const page = "key" in one && isLink ? <To to={addressOf(one.key, { opens: true })}>{words}</To> : words;
  return <>{name}{name && page && " of "}{page}</>;
};

const NowAndNew = ({ now, next }: { now: string; next: string }) => (
  <dl className="pair">
    <div>
      <dt>Now</dt>
      <dd>
        <bdi>{now}</bdi>
      </dd>
    </div>
    <div>
      <dt>New</dt>
      <dd>
        <bdi>{next}</bdi>
      </dd>
    </div>
  </dl>
);

/** What stands below a page and moved on without it. */
function Behind({ one }: { one: Differs }) {
  if (!("key" in one)) return <>It says <One one={one} />.</>;
  if (!isPair(one)) return <><To to={addressOf(one.key, { opens: true })}><bdi>{one.of ?? placeName(one.key)}</bdi></To>, which it rests on, has changed.</>;
  return <>It says <bdi>{words(one.was)}</bdi> for <What one={one} isLink />. The newest is <b><bdi>{words(one.now)}</bdi></b>.</>;
}
