import { useCallback, useEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";

import { planOf } from "../../client/jobs.ts";
import type { Called, ChangedCollection, Doc, Face, KindList, MandateList, Page as PageShown, PageAt, PageSaved, PageSteps, TaskStory } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Below, besideIn, hasWords, namesAll, OUTSIDE, partsOf, showsPages, Text, whereTo, type PartOf, type Rows } from "../folder/index.tsx";
import { addressOf, Adds, Page, PageMenu, type KindOfProperty, type PageLook, Star, Waiting, wayTo } from "../frame/index.tsx";
import { toPage } from "../heights.ts";
import { Leaving } from "../keyboard.tsx";
import { askable } from "../asking.ts";
import { useCommands } from "../keys.ts";
import { lookOf } from "../looks.ts";
import { linkLines } from "../file-line.ts";
import { hasPlan, standsAtTasks, taskOfDraft } from "../handed.ts";
import { useNewPage } from "../new-page.tsx";
import { usePlace } from "../place.ts";
import { stepsIn } from "../plans.ts";
import { belowOf, calledOf, folderAddress, KINDS, MANDATES, pageOf, placesIn, stepsOf, taskOf, touchedBy } from "../questions.ts";
import { copyName, forPrograms } from "../programs.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { hasNoSteps, lookOfResult, useReading, Way } from "../work/index.tsx";
import { taskAddress } from "../journal/index.tsx";
import { isKind, isMandate, nameOf, parents, placeName, plainTitle, whyOf } from "../words.ts";
import { BEGIN, useAim } from "./aim.ts";
import { begunAt, letterKey, workNow } from "./begun.ts";
import { PageBeside } from "./beside.tsx";
import { Banner, Box, Press } from "./above.tsx";
import { CoverPicture } from "../../design/covers.tsx";
import { Title, UNTITLED } from "../../design/title.tsx";
import { coverOf, imageOf } from "../cover.ts";
import { useCover } from "../cover-menu.tsx";
import { frameChange, lookIn } from "./frame.ts";
import { AllHere, InTheTrash, usePolicy, WasThen } from "./holding.tsx";
import { IconMenu } from "../icon-menu.tsx";
import { lookNow } from "../icon.ts";
import { InsideSpace, isListOf, isSpace, standsInTable, tableAddress } from "./inside.tsx";
import { CommentOnChosen, CommentsButton, CommentsHere, CommentWindow, useComments } from "./comments.tsx";
import { isResult, runIn, useJudged } from "./judged.tsx";
import { itsKind, PagesThatLead } from "./kind.tsx";
import { coming } from "../on-need.ts";
import { touchedIn, useDoes, useLooked } from "./doing.ts";
import { beforeTrash } from "./thrown.ts";
import { noPage, useEditor, useWriting } from "./own-text.ts";
import { isWayOnly, NoPage, ToWhatIsThere, useEmpty } from "./empty.tsx";
import type { TabsNow, Writing } from "./editor/index.tsx";
import { firstKeys, writeKept } from "./first-keys.ts";
import { copyPage, makePage, wasBegun } from "./making.ts";
import { putAt, putsBelow } from "./put-in.ts";
import { PagePanel, PanelButton, panelIn, usePanel, type PanelTab } from "./panel.tsx";
import { AllViews, NewOfKind, PartOfPage, type PartActs, ViewOnTop } from "./part.tsx";
import { storedAddress, To, When } from "./parts.tsx";
import { Strip, useOfWork, type OfWork } from "./of-work.tsx";
import { rowsIn } from "./properties.tsx";
import { tabIn, TabsRow, tabsOf, TextInTabs, withTab } from "./tabs.tsx";
import { useStill } from "./still.ts";
import { WithProperties } from "./with-properties.tsx";
import { WorkRows } from "./work.tsx";
import "./page.css";

const useKinds = coming(() => import("../kinds/index.tsx"));

const seen = (query: URLSearchParams): number | undefined => {
  const version = Number(query.get("v"));
  return Number.isSafeInteger(version) && version > 0 ? version : undefined;
};

/** A page: its title, its properties, whether one can trust it, its text to write in, and what lies in it. Where nobody
 * has written yet, all of that is empty, and the first words make the page. */
export function OnePage({ place, query: asked }: { place: string; query: URLSearchParams }) {
  const { beside, panel, tab, query } = useMemo(() => {
    const { beside, rest } = besideIn(asked);
    const { tab, rest: withoutTab } = tabIn(rest);
    // `?panel=history` opens the panel beside the page; it is not one of the page's own view parameters.
    const { panel, rest: query } = panelIn(withoutTab);
    if (begunAt(place)) for (const name of ["new", "in"]) query.delete(name);
    return { beside, panel, tab, query };
  }, [asked, place]);
  const { me } = useSpace();
  const begun = begunAt(place);
  useMoving(place);
  const version = seen(query);
  const { one: own, isKnown, why: whyNoPlace, isFresh: isBesideFresh, at: besideAt } = usePlace(place);
  // A page in the trash is in no list, but its address still leads to it.
  const isAsked = isKnown && (own ? own.page?.opens === true : true);
  const { value: came, why, isFresh, at } = useAnswer<PageShown>(isAsked && (!begun || begun.key !== place) ? pageOf(place, version) : null);
  const { page: still, waits, show } = useStill(came, version);
  if (begun && still) begun.isThere = true;
  /** New work before the server has told of it. What the person writes there goes on in the same text. */
  const letters = useMemo(() => (begun && !begun.isThere && me.role !== "read" ? { ...noPage(place, UNTITLED), work: workNow(begun, me.name) } : undefined), [begun, begun?.isThere, place, me]);
  const page = still ?? letters;
  // Whoever opens the newest version has seen it. So has whoever opens what the app cannot draw, and is led to it.
  const isLeading = own?.page?.opens === false;
  useLooked(place, isLeading ? own?.page?.version : page && !waits && !page.trashed && page.version > 0 && page.version === page.newest ? page.version : undefined, isLeading ? (isBesideFresh ? besideAt : undefined) : isFresh ? at : undefined);
  const ofWork = useOfWork(place);
  // A result stands with its work, as long as it has no place of its own.
  const above = ofWork ? [...parents(ofWork.work.key), ofWork.work.key] : parents(place);
  const { value: called } = useAnswer<Called>(calledOf(above));
  const title = page?.title ?? own?.page?.title ?? placeName(place, own?.written);
  // Its colour goes by its address, and new work has none yet.
  // The page knows best how it looks, also one of before or in the trash.
  const face = page ? { ...(own?.page?.table && { table: true }), ...page.look } : (own?.page ?? null);
  const look = isResult(place) ? lookOfResult(place, face ?? {}) : begun?.key === place ? { ...lookOf(place, face), tone: "grey" as const } : lookOf(place, face);
  // A plan lies in its task, and that has a page of its own. So does what came out of one, until a yes puts it in its place.
  const plan = page && planOf(page);
  const task = ofWork ? undefined : taskOfDraft(place);
  const { value: story } = useAnswer<TaskStory>(task === undefined ? null : taskOf(task));
  const from = story?.line;
  const way = task !== undefined ? [{ name: "Tasks", to: "/tasks" }, ...(from ? [{ name: plainTitle(from.title), to: from.own_page ? folderAddress(from.own_page) : taskAddress(task) }] : [])] : plan ? [{ name: "Tasks", to: "/tasks" }, { name: plainTitle(plan.title), to: taskAddress(plan.task) }] : page && standsAtTasks(page) ? [{ name: "Tasks", to: "/tasks" }] : above.map((key) => ({ name: key === "types" ? "Kinds" : key === "agents" ? "Members" : (called?.names[key] ?? placeName(key)), to: wayTo(key) }));
  // What lies in it comes with the text above it, so that nothing jumps.
  const isThere = isAsked ? page !== undefined || why !== undefined : isKnown || whyNoPlace !== undefined;
  const isNone = version === undefined && (own?.page === null || isMissing(why));
  // Whoever writes the first words goes on in the same text while the page is made.
  const [hasBegun, setBegun] = useState(false);
  const { empty, why: whyNotKnown } = useEmpty(isNone && !isOurs(place) && !hasBegun ? place : null);
  // Nothing below may be pushed down by the line that comes with this answer.
  const isAsking = isNone && !isOurs(place) && empty === "unknown" && whyNotKnown === undefined;
  const isNew = me.role !== "read" && !isOurs(place) && ((isNone && empty === "free") || hasBegun);
  if (isNew && !hasBegun) setBegun(true);
  // The frame is drawn anew when the text comes. A keyboard that was on it goes on there, and no other.
  const wasHere = useRef(false);
  const isDrawn = page !== undefined || isNew;
  useEffect(() => {
    if (isDrawn && wasHere.current && document.activeElement === document.body) toPage();
    wasHere.current = false;
  }, [isDrawn]);
  if (page) return <Written page={page} isNew={page.version === 0} title={title} look={look} way={way} query={query} tab={tab} beside={beside} panel={panel} {...(ofWork && { ofWork })} {...(waits && { waits, onShow: show })} />;
  if (isNew) return <Written page={noPage(place, title)} title={title} look={look} way={way} query={query} tab={tab} beside={beside} panel={panel} isNew />;
  return (
    <Page look={look} title={title} way={way} isWide tools={<Star key={place} place={place} />} side={beside && <PageBeside key={beside} place={beside} />}>
      <Leaving onLeave={(isHere) => (wasHere.current = isHere)} />
      {own?.page && !own.page.opens && <ToWhatIsThere address={addressOf(place, own.page)} isAtOnce={isWayOnly(own, version) || (isMandate(place) && version === undefined)} />}
      {why !== undefined && !isNone && <p role="alert">{whyOf(why)}</p>}
      {isNone && !isAsking && place !== "views" && <NoPage place={place} empty={isOurs(place) ? "taken" : empty} why={whyNotKnown} />}
      {isThere && !isAsking ? place === "views" ? <AllViews /> : <Below place={place} title={title} query={query} /> : <Waiting why={whyNoPlace} />}
    </Page>
  );
}

/** Goes to the address that the server gave to new work, as soon as there is one. The page stays as it is. */
function useMoving(place: string): void {
  const { go, place: at } = useGoing();
  useEffect(() => {
    const begun = begunAt(place);
    if (begun?.key !== place) return undefined;
    const move = () => {
      const rest = [...at.query].filter(([name]) => name !== "new" && name !== "in");
      if (begun.made) go(folderAddress(begun.made.page.key, rest), "instead");
    };
    move();
    begun.watchers.add(move);
    return () => void begun.watchers.delete(move);
  }, [place, at, go]);
}

/** Where Factkeep keeps what is no page, such as a mandate or the rule of a folder. Nobody can write a page there. */
const isOurs = (place: string): boolean => place === "sys" || place.startsWith("sys/");

const isMissing = (why: unknown): boolean => why instanceof Refusal && why.status === 404;

type Own = { page: PageShown; title: string; look: ReturnType<typeof lookOf>; way: { name: string; to: string }[]; query: URLSearchParams; tab: number; beside?: string | undefined; panel?: PanelTab | undefined; isNew?: boolean; ofWork?: OfWork; waits?: string; onShow?: () => void };

function Written({ page, title, look: lookOfPage, way, query, tab, beside, panel: panelAt, isNew = false, ofWork, waits, onShow }: Own) {
  const space = useSpace();
  const { go, place } = useGoing();
  const newPage = useNewPage();
  const telling = useTelling();
  const { say, tell } = telling;
  const { key, version, newest, trashed } = page;
  const isOld = version !== newest;
  const policy = usePolicy(key);
  // A text is a column that is easy to read, and a list of pages needs the room. That pages lie below a text makes it none.
  const { value: below, why: whyNotBelow } = useAnswer<Rows>(belowOf(key));
  const { value: steps, why: whyNoSteps } = useAnswer<PageSteps>(isNew || trashed || isOld ? null : stepsOf(key));
  const readSteps = useReading(key);
  const { frame } = page;
  const isKindOfPages = isKind(key);
  const { value: kinds } = useAnswer<KindList>(isKindOfPages || page.kind ? KINDS : null);
  // Factkeep finds its own kinds by their names.
  const isNamed = kinds?.kinds.find((one) => one.key === key)?.from === "factkeep";
  const isAList = trashed || isOld || isKindOfPages ? false : isListOf({ value: below, why: whyNotBelow }, { value: steps, why: whyNoSteps });
  const isList = isAList === true;
  // Whoever chose a view, or a part of one, in the address sees the table.
  const isPlace = !isKindOfPages && !isNew && !trashed && !isOld && !isList && below !== undefined && isSpace(key, below, page.work);
  const isTable = isPlace && query.size > 0;
  const mayWrite = page.writes && !isOld && !trashed && page.doc !== undefined;
  const writes = mayWrite && !frame.locked;
  const { part: editor, why: whyNoEditor } = useEditor(writes);
  const { writing, left, why: whyNoText } = useWriting(space, page, writes, editor);
  const touched = [...touchedIn(key), placesIn(way.length ? (parents(key).at(-1) ?? "") : "")];

  const does = useDoes(touched, key);
  /** New work has all that a page has, and the first of it makes the page. */
  const isShut = isNew && !begunAt(key);
  const open = (link: string) => {
    const to = Object.hasOwn(page.links, link) ? page.links[link] : undefined;
    const way = to && whereTo(to);
    if (way) return go(way);
    const put = to ? undefined : putAt(link);
    if (put !== undefined) return go(addressOf(put, { opens: false }));
    if (OUTSIDE.test(link)) return void window.open(link, "_blank", "noopener,noreferrer");
    tell(page.links_unknown || !to ? "Nobody can say yet where this leads. Try it again in a moment." : "There is no page with this name yet.");
  };
  const trash = async () => {
    const done = await does<PageShown>("/api/page/trash", { key, saw: newest }, touchedBy(key));
    if (!done) return;
    if (done.asks) return say({ says: "A person approved this page, so it stays until one says yes in Today." });
    say({ says: "In the trash.", undo: () => void does("/api/page/back", { key, saw: done.newest }, touchedBy(key)) });
  };
  const copy = async () => {
    try {
      const made = await copyPage(space, key);
      go(folderAddress(made.key));
      if (made.isLost) say({ says: "Nobody can tell what some of its words say now. The copy has them as they were written." });
    } catch (error) {
      tell(whyOf(error));
    }
  };
  /** The words of then stand there again, in a new version. */
  const bringBack = async () => {
    if (frame.locked) return tell("This page is locked. Unlock it in the menu with three dots.");
    try {
      const { doc, title } = await space.asStored(key, version);
      const saved = doc && (await does<PageSaved>("/api/page/save", { key, saw: newest, title, left: (doc.content ?? []).map((node) => ({ node })) }));
      if (!saved) return;
      go(folderAddress(key));
      // The kind can allow less than it did then. The words are back, and these values stay as they are now.
      if (saved.not_taken?.length) tell(`${saved.not_taken.map(({ fits }) => `${fits}.`).join(" ")} This stays as it is now.`);
    } catch (error) {
      tell(whyOf(error));
    }
  };
  const makeSteps = async () => {
    if (writing && !(await isStored(writing))) return tell("Your last words are not saved yet. Try it again in a moment.");
    await readSteps();
  };
  const judged = useJudged({ page, policy, isBehind: waits !== undefined, writing, isPlain: isOld || isNew, isList: isList || (isNew && (below?.all ?? 0) > 0), run: isNew || trashed || isOld ? undefined : runIn({ value: steps, why: whyNoSteps }), of: ofWork, touched, does });
  const parts = useMemo(() => (page.doc ? partsOf(page.doc, page.title) : []), [page.doc, page.title]);
  const comments = useComments({ page, parts, blocks: judged.review?.blocks, isOff: isOld || isShut });
  /** What the text has at this moment, while someone writes in it. */
  const [live, setLive] = useState<TabsNow>();
  const [liveParts, setLiveParts] = useState<{ parts: readonly Doc[]; lines: readonly string[] }>();
  const [isNaming, setNaming] = useState(false);
  const acts = writing && editor ? live : undefined;
  const tabs = acts?.names ?? tabsOf(parts);
  const isFirstTab = Math.min(tab, tabs.length) === 0;
  const inText = acts ? (liveParts?.parts ?? []) : parts.filter(({ type }) => type === "part");
  const lines = useMemo(() => (acts ? (liveParts?.lines ?? []) : linkLines(parts)), [acts, liveParts, parts]);
  /** Each page that lies here has its line in the text, so neither a table nor a list says it again. Whoever wants the table gets it by its address. */
  const isAllNamed = !isList && !query.size && lines.length > 0 && (below ? namesAll(lines, page.links, below, putAt) : whyNotBelow === undefined);
  const isWide = frame.wide || isList || isTable || (!trashed && !isOld && !isAllNamed && below !== undefined && standsInTable(key, below));
  const drawPart = (part: PartOf, acts?: PartActs) => <PartOfPage part={part} page={key} links={page.links} acts={acts} />;
  /** Whether there is a place for a text. A list without one has none, until somebody wants to write above it. */
  const [text, setText] = useState<"wanted" | "there" | undefined>(isNew ? "there" : undefined);
  if (text === undefined && (hasWords(parts) || isAList === false)) setText("there");
  const hides = text === undefined && isList;
  const { one: listed } = usePlace(key);
  // Asked only with the menu open, because every page comes here.
  const [isMenuOpen, setMenuOpen] = useState(false);
  const { value: list } = useAnswer<MandateList>(isMenuOpen ? MANDATES : null);
  const more = [
    ...(mayWrite && !page.job && hasNoSteps(steps) ? [{ id: "steps", name: "Make steps out of it", says: "So that work can follow this page", sign: "list" as const }] : []),
    ...(mayWrite && !isNew ? [{ id: "copy", name: "Duplicate", sign: "doc" as const }] : []),
    ...(page.work ? [{ id: "happened", name: "All that happened", sign: "clock" as const }] : []),
    ...judged.menu,
    ...(isPlace ? [isTable ? { id: "space", name: "Show how the work runs", says: "And the pages of this place", sign: "list" as const } : { id: "table", name: "Show all pages in a table", says: "With filters and views", sign: "table" as const }] : isAllNamed && below ? [{ id: "table", name: "Show all pages in a table", says: "With filters and views", sign: "table" as const }] : []),
    ...(hides && writes ? [{ id: "text", name: "Write above the list", says: "What these pages are about", sign: "text" as const, isLeading: true as const }] : []),
    { id: "stored", name: "How it is stored", sign: "clock" as const },
    forPrograms(key),
    ...(mayWrite && !isNew ? [{ id: "trash", name: "Move to the trash", sign: "trash" as const, ...beforeTrash(page, !listed?.below, list?.mandates) }] : []),
  ];
  const plan = planOf(page);
  /** The titles of its steps, for the lines that name them. */
  const titles = plan && stepsIn(parts);
  // Below a plan, because one reads it first and then says what should be different.
  const talk = isFirstTab && !isOld && !isShut && <CommentsHere key={`comments on ${letterKey(key)}`} comments={comments} />;
  const heading = writing && !isNamed ? <WrittenTitle page={key} writing={writing} /> : <Title title={title} writes={false} onTitle={() => undefined} onEnter={() => undefined} />;
  const [adding, setAdding] = useState<KindOfProperty>();
  const kind = itsKind(page, kinds);
  const whyNot = whyNoEditor ?? whyNoText;
  const setFrame = async (now: PageLook) => {
    const change = frameChange(frame, now);
    if (!change) return;
    // What was typed goes out before the text closes.
    if (change.locked) writing?.now();
    await does<ChangedCollection>("/v1/do/collection.change", { in: key, what: { page: change } });
  };
  /** What this person chose, until the page says it too: whoever chooses twice in a moment is nobody else. */
  const [chosen, setChosen] = useState<{ version: number; look: Face }>();
  const ownLook = lookNow(page, chosen);
  const onLook = async (now: Face): Promise<boolean> => {
    const made = await does<PageAt>("/v1/do/page.look", { key, was: ownLook, now });
    if (made) setChosen({ version: made.version, look: now });
    return made !== undefined;
  };
  const face = writes && !isShut ? { look: ownLook, onLook } : undefined;
  const { cover: change, add: addCover, open: openCovers } = useCover(face);
  const panel = usePanel(key, beside !== undefined, panelAt);
  const tools = isNew ? undefined : (
    <>
      <Star key={key} place={key} />
      {comments.isKnown && <CommentsButton open={comments.open} isOn={panel.isOpen && panel.tab === "comments"} onPress={() => panel.to("comments")} />}
      <PanelButton panel={panel} />
      <PageMenu look={lookIn(frame)} {...(mayWrite && { onLook: (now: PageLook) => void setFrame(now) })} more={addCover ? [{ id: "cover", name: "Add a cover", sign: "pic" as const }, ...more] : more} onOpen={setMenuOpen} onMore={(id) => (judged.onMenu(id) ? undefined : id === "happened" ? go(taskAddress(page.work!.task.key)) : id === "cover" ? openCovers() : id === "text" ? setText("wanted") : id === "space" ? go(folderAddress(key)) : id === "table" && below ? go(tableAddress(key, below)) : id === "trash" ? void trash() : id === "copy" ? void copy() : id === "steps" ? void makeSteps() : id === "programs" ? void copyName(key, telling) : go(storedAddress(key, version)))} />
    </>
  );
  useCommands({
    ...(writes && !isShut && {
      edit: writing && editor ? toText : undefined,
      rename: writing && !isNamed ? toTitle : undefined,
      ...(!isKindOfPages && { property: () => setAdding("text") }),
    }),
    ...(comments.speaks && comments.isThere && !isOld && { comment: toComment }),
    ...(!isNew && { versions: () => panel.to("history") }),
    ...(!isNew && comments.isKnown && { comments: () => panel.to("comments") }),
  });
  const look = ownLook === page.look ? lookOfPage : isResult(key) ? lookOfResult(key, ownLook) : lookOf(key, ownLook);
  const shown = coverOf(ownLook);
  const cover = (shown || ownLook.picture) && (
    <>
      {ownLook.picture ? <img className="own" src={`/s/${space.me.workspace}${imageOf(ownLook.picture)}`} alt="" /> : shown && <CoverPicture name={shown} />}
      {change}
    </>
  );
  // With a row below the title there is a place for more of them.
  const adds = writes && !isShut && (
    <>
      {addCover}
      {!adding && !isList && !isKindOfPages && !rowsIn(page, []).rows.length && <Adds says={kind?.writes ? `For all ${kind.all}` : undefined} onProperty={setAdding} />}
    </>
  );
  // Nobody is asked for a yes about words that they do not see.
  const isAsked = page.waits === true || page.approved?.own === true;
  const known = useMemo(() => ({ links: page.links, values: page.values ?? [] }), [page.links, page.values]);
  useEffect(() => {
    // It stands there only after the menu is gone.
    if (text === "wanted" && writing && editor) toText();
  }, [text, writing, editor]);
  useAim(!writes || (writing !== undefined && editor !== undefined) || whyNot !== undefined);
  return (
    <Page look={look} title={title} way={way} tools={tools} side={beside ? <PageBeside key={beside} place={beside} /> : panel.isOpen && !isNew && <PagePanel key={`about ${key}`} panel={panel} page={page} title={title} parts={parts} above={aboveOf(way, key)} comments={comments} />} heading={heading} tile={face && <IconMenu {...face} shown={look} />} cover={cover} adds={adds || undefined} isWide={isWide} isMid={inText.length > 0 || isKindOfPages} font={frame.font} isSmall={frame.small}>
      {judged.state}
      <Strip page={page} of={ofWork} review={judged.review} />
      {/* The steps of a plan get their yes with the plan, and nobody is asked twice. */}
      {!page.job && <Way key={`way of ${key}`} page={key} title={title} said={steps} onRead={() => void makeSteps()} />}
      <div role="status">
        {waits && (
          <Banner>
            <p>{waits}</p>
            <Press
              onClick={() => {
                onShow?.();
                // The button is gone then.
                toPage();
              }}
            >
              Show it
            </Press>
          </Banner>
        )}
      </div>
      {trashed && (
        <Banner>
          <p>
            <InTheTrash policy={policy} /> <b>{nameOf(page.by.agent ?? page.by.person ?? "someone")}</b>
            {page.by.agent && " (agent)"} put it there, <When at={page.at} />. <AllHere policy={policy} />
          </p>
          {page.writes && !page.asks && (
            <Press kind="solid" onClick={() => void does("/api/page/back", { key, saw: newest }, touchedBy(key))}>
              Bring it back
            </Press>
          )}
        </Banner>
      )}
      {isOld && (
        <div className="old then" role="note">
          <p>
            <b>You look at the version of <When at={page.at} /></b>, by {nameOf(page.by.agent ?? page.by.person ?? "someone")}. <WasThen policy={policy} version={version} />
          </p>
          <Press onClick={() => go(folderAddress(key))}>Back to the newest</Press>
          {page.writes && !trashed && <Press onClick={() => void bringBack()}>Bring this one back</Press>}
        </div>
      )}
      {page.job?.part === "task" && (!page.work || (hasPlan(page.job) && page.job.is !== "plan_waits")) && <Box label="The task" title={<>This page belongs to a task. <To to={taskAddress(page.job.task)}>Open the task</To></>} />}
      {judged.above}
      <TabsRow names={tabs} now={tab} acts={acts} isNaming={isNaming} onNaming={setNaming} onGo={(tab) => go(withTab(place, tab), "beside")} />
      {isFirstTab && page.work && !isOld && !trashed && <WorkRows page={page} work={page.work} touched={touched} />}
      {isFirstTab && <WithProperties way={way} page={frame.locked ? { ...page, writes: false } : page} adding={adding} onAdding={setAdding} touched={touched} does={does} />}
      {page.view_on_top && isFirstTab && !isOld && !trashed && <ViewOnTop view={page.view_on_top} page={key} />}
      {!plan && talk}
      {left && editor && !isOld && <editor.Left writing={left} />}
      {!text ? null : writing && editor ? (
        <editor.PageText writing={writing} writes opensAll={isAsked} isPlan={plan !== undefined} beside={judged.beside} seen={judged.seen} known={known} onGo={(one) => go(addressOf(one.key, one))} say={(says) => say({ says })} onOpen={open} onComment={comments.speaks ? comments.onChosen : undefined} onGive={judged.onGive}
          onMake={(title) => makePage(space, title, key)}
          onFile={putsBelow(space, key)}
          tab={tab}
          onTabs={(now) => {
            setLive(now);
            if (now.now !== tab) go(withTab(place, now.now), "instead");
          }}
          onParts={(parts, lines) => setLiveParts({ parts, lines })}
          suggesting={comments.suggesting}
          drawPart={({ part, acts }) => drawPart(part, acts)}
          beyond={{
            onPage: newPage && !isNew ? () => newPage(key) : undefined,
            onProperty: isShut ? undefined : () => (isFirstTab ? undefined : go(withTab(place, 0), "instead"), setAdding("text")),
            onTab: () => setNaming(true),
            onAdded: (undo) => say({ says: "Added to the page.", undo }),
          }}
        />
      ) : (
        <>
          {whyNot !== undefined && <p role="alert">This page can only be read now. {whyNoEditor === undefined ? whyOf(whyNoText) : "What one writes with did not come. Load the page again to write."}</p>}
          {hasWords(parts) && (
            <TextInTabs parts={parts} tab={tab} onTab={(tab) => go(withTab(place, tab), "beside")}>
              {(parts) => <Text parts={parts} steps={titles} beside={judged.beside} seen={judged.seen} links={page.links} values={page.values} opensAll={isAsked || isOld} drawPart={(part) => drawPart(part)} />}
            </TextInTabs>
          )}
        </>
      )}
      {!page.doc && <ToWhatIsThere address={storedAddress(key, version)} />}
      {judged.below}
      {plan && talk && (
        <>
          <h2 className="below-plan">Comments</h2>
          {talk}
        </>
      )}
      {isFirstTab && !isOld && !trashed && <PagesThatLead all={page.led_here ?? []} />}
      {isKindOfPages && !trashed && !isOld && <Kind place={key} />}
      {key === "views" && !trashed && !isOld && isFirstTab && <AllViews />}
      {key !== "views" && !isKindOfPages && !trashed && !isOld && isFirstTab && (isPlace && !isTable ? !inText.length && <InsideSpace place={key} isNamed={isAllNamed} /> : !isAllNamed && !showsPages(inText, key, page.links) && <Below place={key} title={title} query={query} />)}
      {!isOld && !isNew && <><CommentWindow comments={comments} /><CommentOnChosen comments={comments} /></>}
    </Page>
  );
}

/** What a kind of pages has and does, below the text that says what it is for. */
function Kind({ place }: { place: string }) {
  const { part, why } = useKinds(true);
  const [query, setQuery] = useState(() => new URLSearchParams());
  if (why !== undefined) return <p role="alert">What this kind has and does did not come. Load the page again.</p>;
  if (!part) return <Waiting why={undefined} />;
  const turn = (address: string) => {
    const all = new URLSearchParams(address.split("?")[1] ?? "");
    all.delete("in");
    setQuery(all);
  };
  return (
    <part.KindTabs
      place={place}
      draws={{
        begins: (place, name, writes) => <TextOf key={place} place={place} title={`How a new page of the kind ${name} begins`} writes={writes} />,
        pages: ({ key, name }) => <Below place={key} title={name} query={query} inText={{ turn, adds: <NewOfKind kind={key as `types/${string}`} name={name} /> }} />,
      }}
    />
  );
}

const nothing = () => undefined;
/** The text of another page, to read and to write in right here. The first words make that page. */
function TextOf({ place, title, writes: may }: { place: string; title: string; writes: boolean }) {
  const space = useSpace();
  const { go } = useGoing();
  const { tell, say } = useTelling();
  const { value, why } = useAnswer<PageShown>(pageOf(place));
  const none = useMemo(() => noPage(place, title), [place, title]);
  const isNone = !value && isMissing(why);
  const page = value ?? none;
  const writes = may && (isNone || (value !== undefined && value.writes && !value.trashed && value.doc !== undefined));
  const { part: editor, why: whyNoEditor } = useEditor(writes);
  const { writing, why: whyNoText } = useWriting(space, page, writes, editor);
  const known = useMemo(() => ({ links: page.links, values: page.values ?? [] }), [page.links, page.values]);
  const parts = useMemo(() => (page.doc ? partsOf(page.doc, page.title) : []), [page.doc, page.title]);
  const whyNot = why !== undefined && !isNone ? why : (whyNoEditor ?? whyNoText);
  if (whyNot !== undefined) return <p role="alert">{whyOf(whyNot)}</p>;
  if (writing && editor) {
    const open = (link: string) => {
      const to = Object.hasOwn(page.links, link) ? page.links[link] : undefined;
      const way = to && whereTo(to);
      if (way) go(way);
      else tell("There is no page with this name yet.");
    };
    return <editor.PageText writing={writing} writes opensAll known={known} onGo={(one) => go(addressOf(one.key, one))} say={(says) => say({ says })} onOpen={open} onMake={(title) => makePage(space, title, "")} tab={0} onTabs={nothing} onParts={nothing} beyond={{ onPage: undefined, onProperty: undefined, onTab: nothing, onAdded: (undo) => say({ says: "Added to the text.", undo }) }} drawPart={({ part, acts }) => <PartOfPage part={part} page={place} links={page.links} acts={acts} />} />;
  }
  if (writes || (!value && !isNone)) return <Waiting why={undefined} />;
  return hasWords(parts) ? <Text parts={parts} links={page.links} values={page.values} opensAll drawPart={(part) => <PartOfPage part={part} page={place} links={page.links} />} /> : <p className="soft">It begins empty.</p>;
}

/** So long one waits until typed words have arrived. */
const ARRIVED = 5_000;
/** Sends what was typed, and says whether all of it is saved. */
function isStored(writing: Writing): Promise<boolean> {
  writing.now();
  return new Promise((resolve) => {
    let end = () => undefined as void;
    const done = (is: boolean) => {
      clearTimeout(timer);
      end();
      resolve(is);
    };
    const timer = setTimeout(() => done(writing.isSaved), ARRIVED);
    end = writing.watch(() => writing.isSaved && done(true));
    if (writing.isSaved) done(true);
  });
}

const textBox = () => document.querySelector<HTMLElement>("#doc [contenteditable=true]");
const toTitle = () => {
  const title = document.getElementById("title");
  if (!(title instanceof HTMLTextAreaElement)) return false;
  title.focus();
  title.select();
  return undefined;
};
const toComment = () => {
  const page = askable();
  page?.take("");
  return page !== undefined;
};
const toText = () => void textBox()?.dispatchEvent(new Event(BEGIN));

function WrittenTitle({ page, writing }: { page: string; writing: Writing }) {
  const title = useSyncExternalStore(
    useCallback((tell: () => void) => writing.watch(tell), [writing]),
    () => writing.told.title,
  );
  useEffect(() => {
    if (!wasBegun(page)) return;
    // The text is there a moment after the title, and until then what is typed is still kept.
    setTimeout(() => {
      const { words, isHere } = firstKeys.take();
      const title = document.getElementById("title");
      const at = document.activeElement;
      // Whoever made it a moment ago begins with its title, unless they went on to something else already.
      const isFree = isHere || !at || at === document.body || at.id === "scroll";
      if (isFree && title instanceof HTMLTextAreaElement) writeKept(words, title, () => (toText(), textBox()));
      else writing.entitle(words);
    });
  }, [page]);
  return <Title title={title} writes onTitle={(words) => writing.entitle(words)} onEnter={toText} />;
}

/** The place that a page lies in, as the way to it names that. */
const aboveOf = (way: Own["way"], key: string): { key: string; name: string } | undefined => {
  const [above, last] = [parents(key).at(-1), way.at(-1)];
  return above === undefined || !last ? undefined : { key: above, name: last.name };
};
