import { Fragment, useEffect, useRef, useState, type ReactNode } from "react";

import { Refusal } from "../../client/wire.ts";
import type { Called, Page as PageShown, Reviewed, Role, TextFile } from "../../client/shapes.ts";
import { Button } from "../../design/button.tsx";
import { CanvasRead } from "../canvas/index.ts";
import { Compared } from "../comparing/index.tsx";
import { PenBox, useDeciding, whatIsShown } from "../deciding.tsx";
import { Doubt } from "../doubt.tsx";
import { Page, Star, Versions, Waiting, type Step } from "../frame/index.tsx";
import { toPage } from "../heights.ts";
import { isFolder } from "../journal/index.tsx";
import { Leaving } from "../keyboard.tsx";
import { To, When } from "../link.tsx";
import { Nothing } from "../nothing.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { useBesideYes, useCanvasProperties, type BesideYes } from "../page/index.tsx";
import { AGENTS, allOf, calledOf, fileOf, folderAddress, pageOf, reviewOf, TODAY, touchedBy, TRUST } from "../questions.ts";
import { TipWords, tipIn } from "../tip-words.tsx";
import { Unsearched } from "../unsearched.tsx";
import { useAnswer, useGoing, useSpace } from "../using.tsx";
import { isMandate, mandateAddress, nameOf, parents, placeName, sentence } from "../words.ts";
import { Comments } from "./comments.tsx";
import { FileMenu, FileTitle, useStoredFile } from "./file.tsx";
import { FolderWords } from "./folder.tsx";
import { About, Inside, kindOf, MadeFile, MadePage, Picture, shownBy } from "./made.tsx";
import { MayDo } from "./may.tsx";
import { askedOf, besideFile, changesOf, tipsBeside, filesOf, isDraft, isHandbook, mayDecide, isMine, meansOf, nameOfThing, ownLine, ruleIn, strangeIn, withoutTitle, type Aim, type Asked, type FileAt } from "./rules.ts";
import "./thing.css";

export { filesOf, MadeFile, MadePage, withoutTitle };

/** Anything that is stored and has no page of text: a handbook, the rule of a folder, a value, a draft, and each older
 * version. Here a person reads all of it, compares it, and says yes or no. */
export function Thing({ name, query }: { name: string; query: URLSearchParams }) {
  const { go } = useGoing();
  const { me } = useSpace();
  const asked = askedOf(query);
  const question = newestOf(name, asked);
  const { value: newest, why } = useAnswer<Reviewed>(question);
  const [seen, setSeen] = useState<{ question: string; review: Reviewed }>();
  // A canvas with words that are not saved yet must not be swapped for a newer version, even one of this same person.
  const [canvasDirty, setCanvasDirty] = useState(false);
  // What this person did with a file or a canvas themself is no news to them. A canvas that was just saved is shown at once,
  // so the next change goes on top of the version that was just written.
  if ((newest?.file || (newest?.kind === "canvas" && !canvasDirty)) && seen?.question === question && seen.review.version < newest.version && isMine(newest, me.name)) setSeen({ question, review: newest });
  const { shown: value, isOlder } = whatIsShown(seen?.question === question ? seen.review : undefined, newest);
  if (value && (value !== seen?.review || question !== seen.question)) setSeen({ question, review: value });
  const { part, why: whyNoPart } = useBesideYes(true);
  // What is a page of text is read there. Only the server knows, so it is asked, and a page that it cannot open stays here.
  const mayBePage = value?.kind === "document" && !name.startsWith("sys/") && asked.since === undefined && !asked.isStored;
  const { value: page, why: whyNoPage } = useAnswer<PageShown>(mayBePage ? pageOf(name, asked.version) : null);
  useEffect(() => {
    if (page) go(folderAddress(name, asked.version ? [["v", String(asked.version)]] : []), "instead");
  }, [page, go, name, asked.version]);
  // The frame is drawn anew when the content comes. A keyboard that was on it goes on there, and no other.
  const wasHere = useRef(false);
  const isDrawn = Boolean(value && part && (!mayBePage || whyNoPage));
  useEffect(() => {
    if (isDrawn && wasHere.current && document.activeElement === document.body) toPage();
    wasHere.current = false;
  }, [isDrawn]);
  if (isMissing(why)) return <Nothing />;
  if (!value || !part || (mayBePage && !whyNoPage)) {
    return (
      <Page look={lookOf(name, {})} title={placeName(name)}>
        <Leaving onLeave={(isHere) => (wasHere.current = isHere)} />
        <Waiting why={why ?? (whyNoPart && "This part of the app did not come. Load the page again.")} />
      </Page>
    );
  }
  return <One key={`${name}@${value.version}`} name={name} review={value} asked={asked} question={question} parts={part} onNewer={isOlder && newest ? () => setSeen({ question, review: newest }) : undefined} onCanvasDirty={setCanvasDirty} />;
}

const isMissing = (why: unknown): boolean => why instanceof Refusal && why.status === 404;

/** Without a version it is the newest, and the server says which one that is. */
const newestOf = (key: string, { version, since }: Asked): string =>
  version ? reviewOf(key, version, since) : `/api/artifact?${new URLSearchParams({ key, ...(since && { since: String(since) }) })}`;

const looksLike = (key: string, kind?: string) => (kind === "canvas" ? { sign: "board", tone: "grey" } as const : isHandbook(key) ? LOOKS.agent : isFolder(key) ? { sign: "folder", tone: "grey" } as const : lookOf(key, {}));
const wayTo = (key: string, space: string, called: Called["names"] = {}): Step[] =>
  isHandbook(key) ? [{ name: "Members", to: "/people" }, { name: nameOf(key), to: `/${key}` }]
  : isMandate(key) ? [{ name: "Mandates", to: "/trust?mandates" }]
  : isDraft(key) ? [{ name: "Today", to: "/today" }]
  : key.startsWith("sys/") ? [{ name: space, to: "/pages" }]
  : tipsBeside(key) !== undefined ? [{ name: "Tips", to: tipsBeside(key)! }]
  : parents(key).map((one) => ({ name: called[one] ?? placeName(one), to: folderAddress(one) }));

function One({ name, review, asked, question, parts, onNewer, onCanvasDirty }: { name: string; review: Reviewed; asked: Asked; question: string; parts: BesideYes; /** Shows the newer version, if one came while this one was read. */ onNewer: (() => void) | undefined; /** Tells whether this canvas holds words that are not saved yet. */ onCanvasDirty: (dirty: boolean) => void }) {
  const { me } = useSpace();
  const { version, latest, before, standing, decision, unreadable } = review;
  const title = nameOfThing(review);
  const { value: called } = useAnswer<Called>(calledOf(name.startsWith("sys/") ? [] : parents(name)));
  const way = wayTo(name, me.title, called?.names);
  const { part: canvasProperties } = useCanvasProperties(review.kind === "canvas" && unreadable === undefined && !asked.isStored);
  const CanvasProperties = canvasProperties?.CanvasProperties;
  const address = (version: number, more = "") => `/w/${name}?v=${version}${more}`;
  const since = asked.since ?? undefined;
  // A canvas has no words to mark, so it offers no comparison of its versions here.
  const older = review.kind === "canvas" ? null : (since ?? before ?? (version > 1 ? version - 1 : null));
  const isOld = version !== latest;
  const isFile = review.file !== undefined && !name.startsWith("sys/");
  const stored = useStoredFile(isFile && !isOld ? name : null, version);
  const isAway = stored?.trashed === true;
  const mayWrite = me.role !== "read" && !isOld && !isAway;
  return (
    <Page
      look={looksLike(name, review.kind)}
      title={title}
      {...(isFile && mayWrite && { heading: <FileTitle review={review} title={title} stored={stored} question={question} /> })}
      way={way}
      tools={
        <>
          {isFile && <Star key={name} place={name} />}
          <Versions place={name} now={version} addressOf={(one) => address(one)} />
          {isFile && <FileMenu review={review} title={title} mayWrite={mayWrite} />}
        </>
      }
      isWide={asked.isBeside || review.kind === "canvas" || (review.file !== undefined && ["Excel", "CSV"].includes(kindOf(review.file.name)))}
    >
      <div className="told">
      <p className="soft">
        Version {version}, <When at={review.recorded_at} />
        {decision?.version === version && decision.act !== "refuse" && standing === "approved" && <>. {decision.by === me.name ? "You" : nameOf(decision.by ?? "A person")} said yes</>}
        {standing === "accepted" && ". Accepted under a mandate, and approved by nobody"}
        {older !== null && older < version && (
          <>
            {" · "}
            {since === undefined ? <To to={address(version, `&since=${older}`)}>What changed since version {older}</To> : <To to={address(version)}>Read it without marks</To>}
            {since !== undefined && <> · {asked.isBeside ? <To to={address(version, `&since=${since}`)}>One text with marks</To> : <To to={address(version, `&since=${since}&side=1`)}>Side by side</To>}</>}
          </>
        )}
      </p>
      {onNewer && (
        <p className="yellow" role="alert">
          A newer version came while you read. This is the one before it. <Button onClick={onNewer}>Show the newer one</Button>
        </p>
      )}
      {isAway && (
        <p className="yellow" role="note">
          It is in the trash.
        </p>
      )}
      {isOld && (
        <p className="yellow" role="note">
          This is version {version}. The newest one is <To to={address(latest)}>version {latest}</To>.
        </p>
      )}
      {unreadable === undefined && <parts.Marked review={review} />}
      <parts.Warnings review={review} />
      <Doubt name={name} title={title} version={version} review={unreadable === undefined ? review : undefined} />
      {/* A canvas is a page variant: its properties stand under the title like those of a page. */}
      {review.kind === "canvas" && unreadable === undefined && !asked.isStored && CanvasProperties && <CanvasProperties name={name} version={version} way={way} />}
      {unreadable !== undefined ? <p role="alert">{sentence(unreadable)}</p> : asked.isStored ? <Stored name={name} version={version} /> : <Read review={review} asked={asked} question={question} parts={parts} isOlder={onNewer !== undefined} onCanvasDirty={onCanvasDirty} />}
      {!asked.isStored && (
        <p className="soft small">
          <To to={address(version, "&stored=1")}>How it is stored</To>
        </p>
      )}
      </div>
    </Page>
  );
}

/** Its content for people, and below it the yes. That comes only when all that it is about could be read. */
function Read({ review, asked, question, parts, isOlder, onCanvasDirty }: { review: Reviewed; asked: Asked; question: string; parts: BesideYes; isOlder: boolean; /** Tells whether this canvas holds words that are not saved yet. */ onCanvasDirty: (dirty: boolean) => void }) {
  const { me } = useSpace();
  const { key, kind, version } = review;
  // Nobody compares what only they wrote with their own version before it, unless they ask for that.
  const isOwn = review.file !== undefined && asked.since === undefined && ownLine(review, me.name) !== undefined;
  const since = asked.since ?? review.since ?? null;
  const isRule = isFolder(key) && kind === "fact";
  const isTip = tipsBeside(key) !== undefined && kind === "fact";
  const { value: stored, why } = useAnswer<unknown>(isRule || isTip ? allOf(key, version) : null);
  const { value: before, why: whyNotBefore } = useAnswer<unknown>((isRule || isTip) && since !== null ? allOf(key, since) : null);
  const [files] = useState(() => filesOf(review));
  const [read, setRead] = useState<ReadonlySet<string>>(new Set());
  const [isTold, setTold] = useState(false);
  /** The files of which nothing can be shown. An empty name is the page itself. */
  const [hidden, setHidden] = useState<readonly string[]>([]);
  const hide = (path: string) => setHidden((now) => (now.includes(path) ? now : [...now, path]));
  const seen = () => setRead((now) => new Set([...now, ""]));
  const rule = ruleIn(stored);
  const strange = rule ? strangeIn(rule) : [];
  const isReady = isRule || isTip ? stored !== undefined && (since === null || before !== undefined || whyNotBefore !== undefined) : kind === "canvas" ? review.canvas !== undefined : review.frame || review.file ? read.has("") : kind !== "folder" || files.all.slice(0, OPEN).every(({ path }) => read.has(path));
  if ((isRule || isTip) && !isReady) return <Waiting why={why} />;
  const was = ruleIn(before);
  const tip = isTip ? tipIn(stored) : undefined;
  const older = tipIn(before);
  const content: ReactNode =
    isRule && rule ? (
      <>
        {since !== null && <Changed all={was && changesOf(was, rule)} since={since} />}
        <FolderWords rule={rule} />
        {strange.length > 0 && <p role="alert">This rule says more than this page knows: {strange.join(", ")}. Read how it is stored before you decide.</p>}
      </>
    ) : tip && (since === null || older) ? (
      <>
        <h2>
          <bdi>{tip.title}</bdi>
        </h2>
        {since !== null && older && older.title !== tip.title && (
          <p className="soft">
            It was called <bdi>{older.title}</bdi>.
          </p>
        )}
        <TipWords tip={tip} {...(since !== null && older && { older })} />
      </>
    ) : kind === "canvas" ? (
      <CanvasRead review={review} onDirty={onCanvasDirty} />
    ) : kind === "folder" && files.all.length ? (
      <Files review={review} since={since} all={files} aim={asked.aim} onRead={(path) => setRead((now) => new Set([...now, path]))} onHidden={hide} />
    ) : (
      <>
        {!asked.isBeside && <Value review={review} />}
        {review.file ? <MadeFile at={{ name: key, version }} file={review.file} since={since ?? review.before} aim={asked.aim?.at} title={nameOfThing(review)} who={review.by} onRead={seen} onTold={() => setTold(true)} onHidden={() => hide("")} /> : review.frame && <MadePage at={{ name: key, version }} kind="page" onRead={seen} />}
        {asked.isBeside && since !== null ? <Beside review={review} since={since} /> : !isOwn && (since !== null || !isInHeading(review)) && <Compared told={besideFile(withoutTitle(review), isTold)} isWhole />}
      </>
    );
  return (
    <Decide review={review} hidden={hidden} rule={rule} isReady={isReady && !isOlder} question={question} parts={parts} isLine={!asked.isBeside && Boolean(review.file ?? review.frame)}>
      <div className="thing told">{content}</div>
    </Decide>
  );
}

/** Whether the heading says all the words of it already. */
const isInHeading = (review: Reviewed): boolean => {
  const [only, more] = review.blocks ?? [];
  return review.kind === "fact" && !more && only !== undefined && "text" in only && only.text === nameOfThing(review);
};

/** So many files stand open. Each of the others opens with a press. */
export const OPEN = 2;

export function Files({ review: { key, version }, since, all: { all, gone }, aim, onRead, onHidden }: { review: Reviewed; since: number | null; all: ReturnType<typeof filesOf>; /** Hears of a file of which nothing can be shown. */ onHidden?: ((path: string) => void) | undefined; aim?: Aim | undefined; onRead: (path: string) => void }) {
  return (
    <>
      {all.map((file, at) => (
        <Fragment key={file.path}>
          <OneFile at={{ name: key, version, path: file.path }} file={file} question={fileOf(key, version, file.path, since)} since={since} isFirst={at < OPEN} aim={aim?.path === file.path ? aim.at : undefined} onRead={onRead} onHidden={onHidden} />
          {/* First the words by which it works, then what it may do. */}
          {at === 0 && isHandbook(key) && <MayDo review={{ key, version }} files={all} />}
        </Fragment>
      ))}
      {gone.map((path) => (
        <p key={path}>
          <del>
            <bdi>{path}</bdi>
          </del>{" "}
          is gone
        </p>
      ))}
    </>
  );
}

function OneFile({ at, file: { path, change }, question, since, isFirst, aim, onRead, onHidden }: { onHidden: ((path: string) => void) | undefined; at: { name: string; version: number; path: string }; file: FileAt; question: string; since: number | null; isFirst: boolean; /** Where in this file a search leads. */ aim: string | undefined; onRead: (path: string) => void }) {
  const [isOpen, setOpen] = useState(isFirst || aim !== undefined);
  const all = useRef<HTMLDetailsElement>(null);
  useEffect(() => {
    if (aim !== undefined) all.current?.scrollIntoView();
  }, [aim]);
  const { value, why } = useAnswer<TextFile>(isOpen ? question : null);
  const byName = shownBy({ name: path, media: "application/octet-stream" });
  // The server looked whether it is a text, and one in older letters is still one by its name.
  const by = value && value.show !== "none" ? undefined : byName === "any" || byName === "page" ? undefined : byName;
  const isHidden = value?.show === "none" && !by;
  useEffect(() => {
    // What the server shows in words, or the frame of a PDF, says itself when it is there.
    if (value && !by) onRead(path);
    if (isHidden) onHidden?.(path);
    // It is told once, and `onRead` is a new one with each drawing.
  }, [value, path]);
  return (
    <details ref={all} open={isOpen} onToggle={(event) => setOpen(event.currentTarget.open)}>
      <summary>
        <bdi>{path}</bdi>
        {change && <span className="soft">, {change === "new" ? "new" : "changed"}</span>}
      </summary>
      {!isOpen ? null : !value ? <Waiting why={why} /> : value.show === "text" ? <Compared told={value} isWhole /> : value.show === "image" ? <Picture at={at} title={path} /> : value.show === "frame" ? <MadePage at={at} {...(byName === "page" ? { kind: "page" as const } : {})} /> : by ? (
        <>
          <About at={at} name={path.slice(path.lastIndexOf("/") + 1)} isNamed kind={kindOf(path)} size={value.size} />
          <Inside at={at} by={by} since={value.change ? since : null} aim={aim} title={path} size={value.size} isOther={value.change === "changed"} onRead={() => onRead(path)} onHidden={() => onHidden?.(path)} />
        </>
      ) : <p role="alert">This file cannot be shown here.</p>}
    </details>
  );
}

const Changed = ({ all, since }: { all: string[] | undefined; since: number }) => (
  <section aria-label="What changed">
    <h2>What changed</h2>
    {all === undefined ? <p role="alert">Nobody can read version {since}, so nobody can tell what changed.</p> : all.length ? <ul>{all.map((one) => <li key={one}>{sentence(one)}</li>)}</ul> : <p>It says the same as version {since}.</p>}
  </section>
);

/** What a value says, before the words about it. */
export const Value = ({ review }: { review: Reviewed | undefined }) =>
  review?.value === undefined ? null : (
    <p className="thing-value">
      <bdi>{review.value}</bdi>
      {review.value_cut && "…"}
    </p>
  );

/** Both versions, each whole. What is new has its mark at the right. */
function Beside({ review, since }: { review: Reviewed; since: number }) {
  const { value, why } = useAnswer<Reviewed>(reviewOf(review.key, since));
  return (
    <div className="thing-beside">
      <section aria-label={`Version ${since}`}>
        <h2>Version {since}</h2>
        <Value review={value} />
        {value ? <Compared told={{ blocks: (value.blocks ?? []).filter(({ change }) => change !== "gone").map(({ change: _, ...block }) => block) as NonNullable<Reviewed["blocks"]>, since: null }} isWhole /> : <Waiting why={why} />}
      </section>
      <section aria-label={`Version ${review.version}`}>
        <h2>Version {review.version}</h2>
        <Value review={review} />
        <Compared told={review} isWhole />
      </section>
    </div>
  );
}

/** All of it, for whoever wants to be sure. */
function Stored({ name, version }: { name: string; version: number }) {
  const { value, why } = useAnswer<unknown>(allOf(name, version));
  if (value === undefined) return <Waiting why={why} />;
  return (
    <pre tabIndex={0} aria-label="What is stored">
      <code>{typeof value === "string" ? value : JSON.stringify(value, null, 2)}</code>
    </pre>
  );
}

/** What to know right before a yes, as long as one is open for this version and this person may give it. */
export function BeforeYes({ review, hidden, rule, role }: { review: Reviewed; hidden?: readonly string[] | undefined; rule: ReturnType<typeof ruleIn>; role: Role }) {
  if (!mayDecide(review, role) || review.standing === "approved") return null;
  return (
    <>
      <Unsearched files={review.unseen} hidden={hidden} />
      <p>{meansOf(review, rule)}</p>
    </>
  );
}

/** The content, and the yes to it. A file can be long, so its yes is one quiet line above it, as on every page. */
function Decide({ review, hidden, rule, isReady, question, parts: { CoversBox, coversOf, Made, Said, sourcesOf }, isLine, children }: { review: Reviewed; hidden: readonly string[]; rule: ReturnType<typeof ruleIn>; isReady: boolean; question: string; parts: BesideYes; isLine: boolean; children: ReactNode }) {
  const { me } = useSpace();
  const { key, standing, version, latest, moved, unchecked } = review;
  const { value: called } = useAnswer<Called>(calledOf(sourcesOf(review)));
  const { act, approve, refuse, begin, pen } = useDeciding(key, review, [...touchedBy(key), question, TODAY, AGENTS, TRUST]);
  const part = useRef<HTMLElement>(null);
  const may = mayDecide(review, me.role);
  const covers = may && standing !== "approved" ? coversOf(review, undefined, {}, called?.names) : [];
  const decides = me.role === "approve" || me.role === "manage";
  const isOpen = version === latest && standing !== "approved" && decides;
  const waits = may && standing !== "approved";
  const own = ownLine(review, me.name);
  // A canvas is a sketch on its page: a person's yes is for a plan or a task, which a canvas no longer carries.
  const yes = version === latest && me.role !== "read" && review.kind !== "canvas" && (
    <section className={isLine ? "thing-line" : "thing-yes"} aria-label="Your yes">
      {isLine ? (own || waits) && <p>{own ?? (standing === "accepted" ? "A mandate accepted it already." : "It waits for your yes.")}</p> : <BeforeYes review={review} hidden={hidden} rule={rule} role={me.role} />}
      {covers.length > 0 && <CoversBox all={covers} />}
      <Made review={review} />
      {pen ? (
        <PenBox pageKey={key} pen={pen} />
      ) : (
        <p className="acts">
          {waits && (
            <Button kind={isLine ? "quiet" : "main"} disabled={!isReady || unchecked || moved.length > 0} onClick={() => void approve()}>
              {isLine && own ? "Approve" : "Yes"}
            </Button>
          )}
          {/* Nobody says no to what only they wrote. */}
          {may && standing !== "refused" && !(isLine && own) && (
            <Button kind={isLine ? "quiet" : "line"} onClick={refuse}>
              {standing === "approved" ? "Take back the yes" : "No"}
            </Button>
          )}
          <Button kind="quiet" onClick={() => begin("comment", {}, "/api/comment", { at: null }, "Your comment is saved.")}>
            Comment
          </Button>
        </p>
      )}
      {isLine && waits && <Unsearched files={review.unseen} hidden={hidden} isSmall />}
      {waits && (unchecked || moved.length > 0) && <p className="soft small">{unchecked ? "You can say yes when everything below it can be read." : "You can say yes when it is up to date with what it rests on."}</p>}
    </section>
  );
  return (
    <>
      {isLine && yes}
      {children}
      <Said called={called?.names} me={me.name} review={review} why={undefined} part={part} />
      {/* A canvas keeps its comments on the page itself, anchored to its elements, like every page keeps them in its text. */}
      {review.kind !== "canvas" && <Comments review={review} me={me.name} decides={may} onSettle={(comment) => act("/api/settle", { key: comment }, "The comment is settled.")} />}
      {isOpen && isDraft(key) && <p className="soft">The yes to a draft stands in <To to="/today">Today</To>, with the place where it goes.</p>}
      {isOpen && isMandate(key) && <p className="soft">The yes to a mandate stands on <To to={mandateAddress(key)}>its page</To>, with what it would have done.</p>}
      {!isLine && yes}
    </>
  );
}
