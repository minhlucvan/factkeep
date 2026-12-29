import { Fragment, useEffect, useRef, useState, type ReactNode, type Ref } from "react";

import type { Held, Page, PlanShown, Policy, Reviewed } from "../../client/shapes.ts";
import { Below, Closed, FEW, showsAll, staysAsItIs, toRead, whatMoved, type Moved, type Told } from "../below.tsx";
import { Compared, FromTo, valueWords, type Change } from "../comparing/index.tsx";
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
/** A kind that somebody moved to a place of ordinary pages. Whoever approved its rules must hear that they stopped. */
export const RulesRest = ({ page }: { page: Page }) =>
  page.rules_rest && <Box label="Its rules rest" title="The rules of this kind rest, because it does not stand below Kinds." more="Move it back there, and they go on." />;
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
  /** The plan on this page, as the server understood it. */
  plan?: PlanShown | undefined;
  /** Leaves a plan for later. It waits on in Today. */
  onLater?: () => void;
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
export function Above({ page, review, me, policy, covers, called, decides, isWanted = false, isReady, hasRead, news, isCurrent, isSeen, told = {}, hasBelow = showsAll(page, told), onSeen, onYes, plan, onLater, onRead, onStill, onRefuse, note }: Own) {
  const { approved: yes } = page;
  const known = review && !review.unreadable ? review : undefined;
  const whom = (name: string | null | undefined) => (name === me ? "You" : name ? nameOf(name) : "Someone");
  const stands = standsNow(page, known);
  const still = policy && policy.version < page.version && <StillHolds policy={policy} me={me} after={stands === "refused" ? "no" : "nothing"} />;
  const isPlan = page.plan !== undefined;
  const asks = (says: ReactNode, mayRefuse = true) => known && <Asks isPlan={isPlan} plan={isPlan ? plan : undefined} onLater={isPlan ? onLater : undefined} page={page} note={note} says={says} review={known} covers={covers} decides={decides} isLed={isWanted} isReady={isReady && (!page.moved?.length || (hasBelow && isSeen))} isSeen={isSeen} told={told} called={called} hasRead={hasRead} news={news} onSeen={onSeen} onYes={onYes} onRefuse={mayRefuse ? onRefuse : undefined} />;
  if (page.trashed && page.waits) return asks("Someone moved this page to the trash. Yes means that it can stay there. All its versions stay, and anyone who writes can bring it back.");
  // A plan has one line, whoever wrote the newest version of it. What should be different is said in a comment.
  if (isPlan && page.waits && !page.trashed && stands !== "refused" && yes?.version !== page.version) {
    return asks(
      <>
        {yes && `Version ${yes.version} is approved. `}<b><Who by={page.by} me={me} /></b> {page.by.agent || page.version === 1 ? "wrote" : "changed"} it, version {page.version}{!decides && ", and it waits for the yes of a person"}
      </>,
      false,
    );
  }
  if (isWanted && stands !== "look again" && stands !== "approved" && stands !== "own") return asks("Yes means that people and agents can rely on this text as it stands now. When someone changes it, the new version needs its own yes.");
  // What is wrong with it is said also where nobody asks for a yes.
  const warned = (
    <>
      {note && <Box label="What is wrong?" title={<b>What is wrong?</b>}>{note}</Box>}
      {known && decides && <Warnings review={known} />}
    </>
  );
  // That nobody can tell what changed says nothing here.
  const changed = stands === "own" ? sinceYes(page, called).filter((one) => !("text" in one) || one.text) : [];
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
          You changed this after your yes{changed.length > 0 && <>: <Changes all={changed} page={page} called={called ?? {}} /></>}.{" "}
          {isPolicy(page.key) ? still : yes!.agents_get === yes!.version && `Agents still work by version ${yes!.version}.`}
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
  isPlan: boolean;
  plan: PlanShown | undefined;
  onLater: (() => void) | undefined;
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

/** What the yes to a plan does besides the steps in the text, and what nobody understood of them. */
const AlsoDoes = ({ plan: { agents = [], goes = [], unsure } }: { plan: PlanShown }) => (
  <>
    {agents.length > 0 && <p>Your yes also adds {agents.map(({ key }) => nameOf(key)).join(", ")} to the team.</p>}
    {goes.length > 0 && <p>It takes away: {goes.map(({ title }) => title).join(", ")}.</p>}
    {unsure.map(({ step, why }, at) => (
      <p key={at}>{`Step ${step}: ${why}`}</p>
    ))}
  </>
);

/** The yellow line of a page that waits for a yes, with the yes in it. What the yes covers and the text does not show
 * stands beside it, always open. */
function Asks({ page, isPlan, plan, onLater, note, says, review, covers, decides, isLed, isReady, isSeen, told, called, hasRead, news, onSeen, onYes, onRefuse }: AsksOwn) {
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
            <p>Someone else changed this {isPlan ? "plan" : "page"} while you had it open. Read what is new before you say yes.</p>
            {news && <Press onClick={onSeen}>I read it</Press>}
          </Late>
        )}
        {!hasRead && <div className="diff">{news ? <Compared told={news} /> : <p>The comparison is not here yet.</p>}</div>}
        {unchecked && <p>It can be approved when everything under it can be read.</p>}
        <Closed page={page} />
        {plan && <AlsoDoes plan={plan} />}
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
              {isPlan ? "Approve and start" : "Yes, take it"}
            </Press>
            {onLater && <Press onClick={onLater}>Later</Press>}
            {onRefuse && <Press onClick={onRefuse}>No</Press>}
            {since != null && (
              <Press aria-expanded={isShown} onClick={() => setShown(!isShown)}>
                {isShown ? HIDE : SEE}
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

type Called = Readonly<Record<string, string>>;

/** Whether nobody can tell what some of its words say now. */
const isLost = ({ values = [], moved = [] }: Page): boolean => values.some((one) => one.now === null) || moved.some((one) => one.version === null);

type Again = Pick<Own, "page" | "me" | "review" | "covers" | "called" | "isCurrent" | "isSeen" | "onSeen" | "onStill" | "onRefuse"> & { still: ReactNode; note: ReactNode; told: Told; hasBelow: boolean };

/** The page is as it was approved, and something below it is not. */
function OutOfDate({ page, note, still, review, called, isCurrent, isSeen, told, hasBelow, onSeen, onStill, onRefuse }: Again) {
  const [isShown, setShown] = useState(false);
  const { may_approve: decides } = page;
  const { pages, isAll } = whatMoved(page, told, called);
  const isSure = decides && !isLost(page);
  const read = toRead(page);
  return (
    <Box
      label="Look again"
      title={<><b>Out of date:</b> {pages.length ? pages.map((one, at) => <Fragment key={one.key}>{at > 0 && " "}<MovedOne one={one} /></Fragment>) : "what it rests on changed."}</>}
      more={still || undefined}
    >
      {decides && <Closed page={page} />}
      {isLost(page) && <p>{LOST}</p>}
      {isSure && !isSeen && <Late><p>{MEANWHILE}</p><Press onClick={onSeen}>I read it</Press></Late>}
      {isShown && decides && read.length > 0 && (
        <div className="diff">
          <Below all={read} told={told} called={called} />
        </div>
      )}
      {note || (decides && (
        <Acts>
          {!isAll && read.length > 0 && (
            <Press aria-expanded={isShown} onClick={() => setShown(!isShown)}>
              {isShown ? HIDE : SEE}
            </Press>
          )}
          {isSure && <Press disabled={!hasBelow || !isSeen || !isCurrent || !review || !(isAll || isShown || !read.length)} onClick={onStill}>Still right</Press>}
          {review && <Press onClick={onRefuse}>Something is wrong</Press>}
        </Acts>
      ))}
    </Box>
  );
}

function LookAgain(own: Again) {
  const { page, me, note, still, review, covers, called = {}, isCurrent, isSeen, told, hasBelow, onSeen, onStill, onRefuse } = own;
  const [isShown, setShown] = useState(false);
  /** The version whose changes this person opened. */
  const [opened, setOpened] = useState<number>();
  const { approved: yes, may_approve: decides } = page;
  if (!yes) return null;
  if (yes.version === page.version) return <OutOfDate {...own} />;
  const all = sinceYes(page, called);
  const isSure = decides && !isLost(page);
  const hasMore = covers.length > 0 || all.length > FEW;
  const isOpened = !hasMore || isShown || opened === page.version;
  // Without a comparison with exactly the version that was approved, nobody may read it as one.
  const isCompared = review?.since === yes.version;
  return (
    <Box
      label="Look again"
      title={<><b><Who by={page.by} me={me} /></b> changed <Changes all={all} page={page} called={called} />, after {yes.by === me ? "you" : yes.by ? <bdi>{nameOf(yes.by)}</bdi> : "a person"} approved it</>}
      at={page.at}
      more={still || undefined}
    >
      {decides && <Below all={toRead(page)} told={told} called={called} />}
      {decides && <Closed page={page} />}
      {covers.length > 0 && <p>Your yes also covers something that the text does not show.</p>}
      {isLost(page) && <p>{LOST}</p>}
      {isShown && covers.length > 0 && (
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
            {isShown ? HIDE : SEE}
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

const SEE = "See what changed";
const HIDE = "Hide what changed";
const LOST = "Nobody can tell what some of its words say now. Bring the page up to date first, or ask an agent to.";
const MEANWHILE = "This changed while you had it open. Read what is new before you say yes.";

/** A value of this page, or of one below it, that was one thing and is another now. */
const fromTo = (one: Differs, page: Page, called: Called): Change | undefined => {
  if (!("now" in one) || one.now === undefined) return undefined;
  const isOwn = !("key" in one);
  const own = isOwn ? page.properties.list.find(({ name }) => name === one.name) : undefined;
  const titles = { ...called, ...Object.fromEntries(Object.values(page.links).flatMap((link) => (link.to !== null ? [[link.to, link.title]] : []))) };
  const value = (held: Held | undefined) => valueWords(held, own?.has?.type, titles);
  const name = one.name === undefined ? undefined : own?.called && own.called !== one.name ? own.called : nameInWords(one.name);
  return { ...(name !== undefined && { name }), was: value(one.was), now: value(one.now) };
};

/** One thing that is not as it was approved, with the values of then and now. */
function One({ one, page, called }: { one: Differs; page: Page; called: Called }) {
  if ("text" in one) return one.text ? <b>the text</b> : <b>what it rests on</b>;
  const change = fromTo(one, page, called);
  if (!("key" in one)) return change ? <FromTo one={change} /> : null;
  const title = <To to={addressOf(one.key, { opens: true })}><bdi>{one.of ?? placeName(one.key)}</bdi></To>;
  if (!change) return <>{one.name !== undefined && <><bdi>{nameInWords(one.name)}</bdi> of </>}{title}{one.rests && ", which it rests on"}</>;
  return <>{change.name && <><bdi>{change.name}</bdi> of </>}{title} <FromTo one={{ was: change.was, now: change.now }} /></>;
}

/** All that is not as it was approved, as long as a line can hold it. */
const Changes = ({ all, page, called }: { all: readonly Differs[]; page: Page; called: Called }) => (
  <>
    {all.slice(0, FEW).map((one, at) => (
      <Fragment key={at}>
        {at > 0 && ", "}
        <One one={one} page={page} called={called} />
      </Fragment>
    ))}
    {all.length > FEW && ` and ${many(all.length - FEW, "more thing")}`}
  </>
);

/** What moved below a page, by the names and the values that its own page shows. */
const MovedOne = ({ one: { key, title, changes, hasMore, isGone } }: { one: Moved }) => (
  <>
    <To to={addressOf(key, { opens: true })}><bdi>{title}</bdi></To>
    {isGone ? " is not there any more" : " changed"}
    {changes.map((one, at) => <Fragment key={at}>, <FromTo one={one} /></Fragment>)}
    {hasMore && !isGone && changes.length > 0 && " and more"}.
  </>
);
