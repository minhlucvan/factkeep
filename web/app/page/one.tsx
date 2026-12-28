import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";

import type { Called, ChangedCollection, Column, Commit, Face, Held, Kind, Page as PageShown, PageAt, PageSteps, PlaceIn, Policy, Reviewed } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
import { Below, hasWords, isBare, LinkedContext, linkedIn, LivesIn, OUTSIDE, partsOf, Text, whereTo, type Rows } from "../folder/index.tsx";
import { addressOf, Adds, Page, PageMenu, type KindOfProperty, type PageLook, Star, Versions, Waiting, wayTo } from "../frame/index.tsx";
import { toPage } from "../heights.ts";
import { lookOf } from "../looks.ts";
import { usePlace } from "../place.ts";
import { belowOf, besidesOf, calledOf, folderAddress, pageOf, placesIn, reviewOf, rowsOf, stepsOf, TODAY, touchedBy, TRUST, versionsOf } from "../questions.ts";
import { goesToo } from "../trash/index.tsx";
import { copyName, forPrograms } from "../programs.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { hasNoSteps, useReading, Way } from "../work/index.tsx";
import { isMandate, nameOf, parents, placeName, whyOf } from "../words.ts";
import { useAim } from "./aim.ts";
import { isMoved } from "./asked.ts";
import { Above, Banner, Press } from "./above.tsx";
import { CoverPicture } from "../../design/covers.tsx";
import { Title } from "../../design/title.tsx";
import { coverOf } from "./cover.ts";
import { useCover } from "./cover-menu.tsx";
import { frameChange, lookIn } from "./frame.ts";
import { AllHere, InTheTrash, isPolicy, usePolicy, WasThen } from "./holding.tsx";
import { IconMenu } from "./icon-menu.tsx";
import { lookNow } from "./icon.ts";
import { coversOf, sourcesOf } from "./covers.ts";
import { coming } from "./coming.ts";
import { NoPage, ToWhatIsThere, useEmpty } from "./empty.tsx";
import type { Writing } from "./editor/index.tsx";
import { copyPage, makePage, wasBegun } from "./making.ts";
import { storedAddress, When } from "./parts.tsx";
import { MadeFor, useOfWork, type OfWork } from "./of-work.tsx";
import { olderIn, Properties, rowsIn, withNew } from "./properties.tsx";
import { hasSeen, isRead, mayApprove, passageOf, seenOf } from "./says.ts";
import { useStill } from "./still.ts";
import { Under } from "./under.tsx";
import { Yes, type Writes } from "./yes.tsx";
import "./page.css";

type Editor = typeof import("./editor/index.tsx");
/** The editor is as large as all else together, so it comes only for whoever may write. */
const useEditor = coming<Editor>(() => import("./editor/index.tsx"));

const versionAddress = (place: string, version: number): string => folderAddress(place, [["v", String(version)]]);
const seen = (query: URLSearchParams): number | undefined => {
  const version = Number(query.get("v"));
  return Number.isSafeInteger(version) && version > 0 ? version : undefined;
};

/** A page: its title, its properties, whether one can trust it, its text to write in, and what lies in it. Where nobody
 * has written yet, all of that is empty, and the first words make the page. */
export function OnePage({ place, query }: { place: string; query: URLSearchParams }) {
  const { me } = useSpace();
  const version = seen(query);
  const { one: own, isKnown, why: whyNoPlace, isFresh: isBesideFresh, at: besideAt } = usePlace(place);
  // A page in the trash is in no list, but its address still leads to it.
  const isAsked = isKnown && (own ? own.page?.opens === true : true);
  const { value: came, why, isFresh, at } = useAnswer<PageShown>(isAsked ? pageOf(place, version) : null);
  const { page, waits, show } = useStill(came, version);
  // Whoever opens the newest version has seen it. So has whoever opens what the app cannot draw, and is led to it.
  const isLeading = own?.page?.opens === false;
  useLooked(place, isLeading ? own?.page?.version : page && !waits && !page.trashed && page.version === page.newest ? page.version : undefined, isLeading ? (isBesideFresh ? besideAt : undefined) : isFresh ? at : undefined);
  const ofWork = useOfWork(place);
  // A result stands with its work, as long as it has no place of its own.
  const above = ofWork ? [...parents(ofWork.work.key), ofWork.work.key] : parents(place);
  const { value: called } = useAnswer<Called>(calledOf(above));
  const title = page?.title ?? own?.page?.title ?? placeName(place, own?.written);
  // The page knows best how it looks, also one of before or in the trash.
  const look = lookOf(place, page ? { ...(own?.page?.table && { table: true }), ...page.look } : (own?.page ?? null));
  const way = above.map((key) => ({ name: called?.names[key] ?? placeName(key), to: wayTo(key) }));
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
  if (page) return <Written page={page} title={title} look={look} way={way} query={query} {...(ofWork && { ofWork })} {...(waits && { waits, onShow: show })} />;
  if (isNew) return <Written page={noPage(place, title)} title={title} look={look} way={way} query={query} isNew />;
  return (
    <Page look={look} title={title} way={way} isWide tools={<Star key={place} place={place} />}>
      <Leaving onLeave={(isHere) => (wasHere.current = isHere)} />
      {own?.page && !own.page.opens && <ToWhatIsThere address={addressOf(place, own.page)} isAtOnce={isMandate(place) && version === undefined} />}
      {why !== undefined && !isNone && <p role="alert">{whyOf(why)}</p>}
      {isNone && !isAsking && <NoPage place={place} empty={isOurs(place) ? "taken" : empty} why={whyNotKnown} />}
      {isThere && !isAsking ? <Below place={place} title={title} query={query} /> : <Waiting why={whyNoPlace} />}
    </Page>
  );
}

/** Says whether the page has the keyboard in the moment in which its frame goes. */
function Leaving({ onLeave }: { onLeave: (isHere: boolean) => void }) {
  useLayoutEffect(() => () => onLeave(document.activeElement?.id === "scroll"), []);
  return null;
}

/** Where Factkeep keeps what is no page, such as a mandate or the rule of a folder. Nobody can write a page there. */
const isOurs = (place: string): boolean => place === "sys" || place.startsWith("sys/");

/** Tells the server once for each version that this person has it before them. */
function useLooked(place: string, version: number | undefined, at: Commit | undefined): void {
  const space = useSpace();
  const told = useRef("");
  useEffect(() => {
    const which = `${version} ${place}`;
    if (version === undefined || at === undefined || told.current === which) return;
    told.current = which;
    void space.looked(place, at, [TODAY]);
  }, [space, place, version, at]);
}

const isMissing = (why: unknown): boolean => why instanceof Refusal && why.status === 404;

/** A place where no page is yet, as if it were an empty one. */
const noPage = (key: string, title: string): PageShown => ({
  key,
  version: 0,
  newest: 0,
  title,
  by: {},
  at: "",
  trashed: false,
  writes: true,
  look: {},
  frame: {},
  properties: { list: [], beside: [] },
  doc: { type: "doc", content: [] },
  links: {},
  from_file: null,
  history: [],
  only_words_of_folder: false,
});

type Own = { page: PageShown; title: string; look: ReturnType<typeof lookOf>; way: { name: string; to: string }[]; query: URLSearchParams; isNew?: boolean; ofWork?: OfWork; waits?: string; onShow?: () => void };

function Written({ page, title, look: lookOfPage, way, query, isNew = false, ofWork, waits, onShow }: Own) {
  const space = useSpace();
  const { go } = useGoing();
  const telling = useTelling();
  const { say, tell } = telling;
  const { key, version, newest, trashed } = page;
  const isOld = version !== newest;
  const policy = usePolicy(key);
  // A text is a column that is easy to read, and a table needs the room.
  const { value: below } = useAnswer<Rows>(belowOf(key));
  const { value: steps } = useAnswer<PageSteps>(isNew || trashed || isOld ? null : stepsOf(key));
  const readSteps = useReading(key);
  const { frame } = page;
  const isWide = frame.wide || (!trashed && !isOld && below !== undefined && !isBare(below));
  const mayWrite = page.writes && !isOld && !trashed && page.doc !== undefined;
  const writes = mayWrite && !frame.locked;
  const { part: editor, why: whyNoEditor } = useEditor(writes);
  const { writing, left, why: whyNoText } = useWriting(space, page, writes, editor);
  const touched = [...(isPolicy(key) ? [TRUST, TODAY] : []), pageOf(key), versionsOf(key), besidesOf(key), belowOf(key), placesIn(way.length ? (parents(key).at(-1) ?? "") : "")];

  /** Does one thing, once, and says if it did not work. */
  const isBusy = useRef(false);
  const does = async <Value,>(path: string, body: unknown, also: readonly string[] = []): Promise<Value | undefined> => {
    if (isBusy.current) return undefined;
    isBusy.current = true;
    try {
      return await space.act<Value>(path, body, [...touched, ...also]);
    } catch (error) {
      tell(whyOf(error));
      return undefined;
    } finally {
      isBusy.current = false;
    }
  };

  const open = (link: string) => {
    const to = Object.hasOwn(page.links, link) ? page.links[link] : undefined;
    const way = to && whereTo(to);
    if (way) return go(way);
    if (OUTSIDE.test(link)) return void window.open(link, "_blank", "noopener,noreferrer");
    tell(page.links_unknown || !to ? "Nobody can say yet where this leads. Try it again in a moment." : "There is no page with this name yet.");
  };
  const trash = async () => {
    const done = await does<PageShown>("/api/page/trash", { key, saw: newest }, touchedBy(key));
    if (!done) return;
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
      if (doc && (await does("/api/page/save", { key, saw: newest, title, left: (doc.content ?? []).map((node) => ({ node })) }))) go(folderAddress(key));
    } catch (error) {
      tell(whyOf(error));
    }
  };
  const makeSteps = async () => {
    if (writing && !(await isStored(writing))) return tell("Your last words are not saved yet. Try it again in a moment.");
    await readSteps();
  };
  const more = [
    ...(mayWrite && hasNoSteps(steps) ? [{ id: "steps", name: "Make steps out of it", says: "So that work can follow this page", sign: "list" as const }] : []),
    ...(mayWrite && !isNew ? [{ id: "copy", name: "Duplicate", sign: "doc" as const }] : []),
    { id: "stored", name: "How it is stored", sign: "clock" as const },
    forPrograms(key),
    ...(mayWrite && !isNew ? [{ id: "trash", name: "Move to the trash", sign: "trash" as const, ...goesToo(page) }] : []),
  ];
  const tools = isNew ? undefined : (
    <>
      <Star key={key} place={key} />
      <Versions key={`of ${key}`} place={key} addressOf={(one) => (one === newest ? folderAddress(key) : versionAddress(key, one))} now={version} />
      <PageMenu look={lookIn(frame)} {...(mayWrite && { onLook: (now: PageLook) => void setFrame(now) })} more={more} onMore={(id) => (id === "trash" ? void trash() : id === "copy" ? void copy() : id === "steps" ? void makeSteps() : id === "programs" ? void copyName(key, telling) : go(storedAddress(key, version)))} />
    </>
  );
  const heading = writing ? <WrittenTitle page={key} writing={writing} /> : <Title title={title} writes={false} onTitle={() => undefined} onEnter={() => undefined} />;
  const [adding, setAdding] = useState<KindOfProperty>();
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
  const face = writes && !isNew ? { look: ownLook, onLook } : undefined;
  const { cover: change, add: addCover } = useCover(face);
  const look = ownLook === page.look ? lookOfPage : lookOf(key, ownLook);
  const shown = coverOf(ownLook);
  const cover = shown && (
    <>
      <CoverPicture name={shown} />
      {change}
    </>
  );
  // With a row below the title there is a place for more of them.
  const adds = writes && !isNew && (
    <>
      {addCover}
      {!adding && !rowsIn(page, []).rows.length && <Adds onProperty={setAdding} />}
    </>
  );
  // Nobody is asked for a yes about words that they do not see.
  const isAsked = page.waits === true || page.approved?.own === true;
  const known = useMemo(() => ({ links: page.links, values: page.values ?? [] }), [page.links, page.values]);
  useAim(!writes || (writing !== undefined && editor !== undefined) || whyNot !== undefined);
  const parts = page.doc ? partsOf(page.doc, page.title) : [];
  return (
    <Page look={look} title={title} way={way} tools={tools} heading={heading} tile={face && <IconMenu {...face} shown={look} />} cover={cover} adds={adds || undefined} isWide={isWide} font={frame.font} isSmall={frame.small}>
      <LivesIn page={page} />
      {ofWork && <MadeFor result={ofWork} />}
      <Way key={`way of ${key}`} page={key} title={title} said={steps} onRead={() => void makeSteps()} />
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
          {page.writes && (
            <Press kind="solid" onClick={() => void does("/api/page/back", { key, saw: newest }, touchedBy(key))}>
              Bring it back
            </Press>
          )}
        </Banner>
      )}
      {isOld && (
        <Banner>
          <p>
            <b>{nameOf(page.by.agent ?? page.by.person ?? "someone")}</b> {version === 1 ? "made" : "changed"} the page, <When at={page.at} />. <WasThen policy={policy} version={version} />
          </p>
          {page.writes && !trashed && (
            <Press kind="solid" onClick={() => void bringBack()}>
              Bring it back
            </Press>
          )}
          <Press onClick={() => go(folderAddress(key))}>Back to now</Press>
        </Banner>
      )}
      <Judged page={page} policy={policy} isBehind={waits !== undefined} writing={writing} isPlain={isOld || isNew} touched={touched} does={does}>
        <WithProperties page={frame.locked ? { ...page, writes: false } : page} adding={adding} onAdding={setAdding} touched={touched} does={does} />
        {left && editor && !isOld && <editor.Left writing={left} />}
        {writing && editor ? (
          <editor.PageText writing={writing} writes opensAll={isAsked} known={known} onGo={(one) => go(addressOf(one.key, one))} say={(says) => say({ says })} onOpen={open} onMake={(title) => makePage(space, title, key)} />
        ) : (
          <>
            {whyNot !== undefined && <p role="alert">This page can only be read now. {whyNoEditor === undefined ? whyOf(whyNoText) : "What one writes with did not come. Load the page again to write."}</p>}
            {hasWords(parts) && (
              <div id="doc">
                <Text parts={parts} links={page.links} values={page.values} opensAll={isAsked || isOld} />
              </div>
            )}
          </>
        )}
        {!page.doc && <ToWhatIsThere address={storedAddress(key, version)} />}
      </Judged>
      {!trashed && !isOld && <Below place={key} title={title} query={query} />}
      {!trashed && !isOld && !isNew && <Under key={key} page={page} />}
    </Page>
  );
}

/** The text that this person writes in. It gets what others write, and comes from the server letter by letter. */
function useWriting(space: Space, page: PageShown, writes: boolean, editor: Editor | undefined): { writing: Writing | undefined; left: Writing | undefined; why: unknown } {
  const { key, version } = page;
  const [now, setNow] = useState<{ writing?: Writing; why?: unknown }>({});
  const { writing } = now;
  /** The values of other pages in the text, as it was last asked for. */
  const says = JSON.stringify(page.values ?? []);
  const asked = useRef<string>(undefined);
  useEffect(() => {
    if (!writes || !editor || (writing && (writing.version > version || (writing.version === version && asked.current === says)))) return;
    let isOver = false;
    const stored = version === 0 ? Promise.resolve(page) : space.asStored(key);
    stored.then(
      (page) => {
        if (isOver || !page.doc) return;
        asked.current = says;
        if (writing) writing.heard(editor.storedAs(page));
        else setNow({ writing: editor.writingOf(space, { key }, page) });
      },
      (why: unknown) => {
        // A text that is on the screen stays, and the next change asks again.
        if (!isOver && !writing) setNow({ why });
      },
    );
    return () => {
      isOver = true;
    };
    // Only another version, or a value that moved, is a reason to ask.
  }, [space, key, version, says, writes, writing, editor]);
  // Whoever leaves the page does not leave words behind that wait for their turn.
  useEffect(() => () => writing?.now(), [writing]);
  return { writing: writes ? writing : undefined, left: writes ? undefined : writing, why: now.why };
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

/** Whether the text on the screen is this version, and nothing in it waits. It can catch up long after the page came. */
const useIsSaved = (writing: Writing | undefined, version: number): boolean =>
  useSyncExternalStore(
    useCallback((tell: () => void) => writing?.watch(tell) ?? (() => undefined), [writing]),
    () => !writing || (writing.isSaved && writing.version === version),
  );

function WrittenTitle({ page, writing }: { page: string; writing: Writing }) {
  const title = useSyncExternalStore(
    useCallback((tell: () => void) => writing.watch(tell), [writing]),
    () => writing.told.title,
  );
  useEffect(() => {
    // Whoever made it a moment ago begins with its title, unless they went on to something else already.
    const at = document.activeElement;
    if (wasBegun(page) && (!at || at === document.body || at.id === "scroll")) document.getElementById("title")?.focus({ preventScroll: true });
  }, [page]);
  const toText = () => document.querySelector<HTMLElement>("#doc [contenteditable=true]")?.focus();
  return <Title title={title} writes onTitle={(words) => writing.entitle(words)} onEnter={toText} />;
}

type Does = <Value>(path: string, body: unknown, also?: readonly string[]) => Promise<Value | undefined>;

/** The properties, with what the folder around the page says of them. */
function WithProperties({ page, adding, onAdding, touched, does }: { page: PageShown; adding: KindOfProperty | undefined; onAdding: (kind: KindOfProperty | undefined) => void; touched: readonly string[]; does: Does }) {
  const space = useSpace();
  const { key } = page;
  const place = parents(key).at(-1);
  const { value: around } = useAnswer<Rows>(place ? rowsOf({ in: place, limit: 1 }) : null);
  /** Those that this person made here. The folder knows one as soon as a page has a value for it. */
  const [made, setMade] = useState<readonly Column[]>([]);
  const columns = useMemo(() => withNew(around?.columns ?? [], made), [around, made]);
  const linked = linkedIn({ groups: [{ rows: [{ fields: Object.fromEntries(page.properties.list.map(({ name, held }) => [name, held])) }] }], columns } as unknown as Rows);
  const { value: called } = useAnswer<Called>(calledOf(linked));
  const { tell } = useTelling();
  const put = async (column: Column, was: Held, now: Held) => {
    await space.act<PageAt>("/v1/do/page.set", { key, ...(place && { in: place }), name: column.name, was, now }, touched);
    if (!place || !around || !made.includes(column)) return;
    // The server describes no property that no page has, so its kind comes behind its first value. The value stands,
    // also if this does not work.
    const what = { type: { property: `field:${column.name}`, type: column.kind } };
    try {
      await space.act<ChangedCollection>("/v1/do/collection.change", { in: place, ...(around.saw !== null && { saw: around.saw }), what }, [rowsOf({ in: place, limit: 1 }), belowOf(place)]);
    } catch (error) {
      tell(whyOf(error));
    }
  };
  /** It is on this page until it has a value, and then the folder has it. */
  const add = (name: string, kind: Kind) => setMade([...made, { name, id: name, called: name, kind }]);
  return (
    <LinkedContext value={called?.names ?? {}}>
      <Properties page={page} columns={columns} older={olderIn(around?.collection.properties as { id: string; was?: string[] }[] | undefined)} adding={adding} onAdding={onAdding} onAdd={add} onTell={tell} onPut={put} onSeen={() => void does("/api/page/seen", { key, upto: page.upto })} />
    </LinkedContext>
  );
}

/** The mandates that said something about this version. */
const mandatesOf = ({ accepted }: PageShown, review: Reviewed | undefined): string[] => [...new Set([accepted?.mandate, review?.ruling?.mandate, ...(review?.ruling?.also ?? []).map(({ mandate }) => mandate)].flatMap((one) => one?.key ?? []))];

type About = { key: string; version: number; shown: string } | undefined;
type JudgedOwn = { page: PageShown; policy: Policy | undefined; isBehind: boolean; writing: Writing | undefined; isPlain: boolean; touched: readonly string[]; does: Does; children: React.ReactNode };

/** What stands above and below the text for whoever has to know whether it is right. */
function Judged({ page, policy, isBehind, writing, isPlain, touched, does, children }: JudgedOwn) {
  const space = useSpace();
  const { tell, say } = useTelling();
  const { key, version, approved } = page;
  const me = space.me.name;
  const decides = page.may_approve === true || (page.trashed && (space.me.role === "approve" || space.me.role === "manage"));
  // What was approved is compared with what stands there now, and nothing else counts as that comparison.
  const since = approved && approved.version < version ? approved.version : undefined;
  const question = isPlain ? null : reviewOf(key, version, since);
  const { value: found, why } = useAnswer<Reviewed>(question);
  // An answer about another version says nothing of this one.
  const review = !isPlain && found?.version === version ? found : undefined;
  /** What this person had in front of them when they read the page. */
  const [seen, setSeen] = useState(() => seenOf(page));
  const { version: read } = seen;
  const hasRead = isRead(page, read, me);
  const onSeen = () => setSeen(seenOf(page));
  const { value: news } = useAnswer<Reviewed>(!hasRead && !isPlain ? reviewOf(key, version, read) : null);
  const [writes, setWrites] = useState<Writes>();
  /** A no or a comment is about the version that stood there when the person began with it. */
  const aim = useRef<About>(undefined);
  const part = useRef<HTMLElement>(null);
  const chosen = useChosen();
  const { value: called } = useAnswer<Called>(calledOf([...(review ? sourcesOf(review) : []), ...mandatesOf(page, review)]));
  const covers = review ? coversOf(review, page.doc, page.links, called?.names, page.only_words_of_folder) : [];
  const isAsked = page.waits === true || approved?.own === true;
  const isSaved = useIsSaved(writing, version);
  const go = () => {
    part.current?.scrollIntoView({ block: "center" });
    part.current?.focus({ preventScroll: true });
  };
  const again = [...touched, ...(question ? [question] : [])];
  const act = async (path: string, body: unknown, says: string, onMoved?: () => void): Promise<boolean> => {
    try {
      const done = await space.act<{ problem?: string } | null>(path, body, again);
      // It counts all the same, so nobody sends it again.
      if (done?.problem) tell(done.problem);
      else say({ says });
      return true;
    } catch (error) {
      tell(whyOf(error));
      if (isMoved(error)) onMoved?.();
      return false;
    }
  };
  const about = review && { key, version: review.version, shown: review.shown };
  const begin = (writes: Writes) => {
    setWrites(writes);
    aim.current = writes && about;
  };
  const send = async (path: string, more: object, says: string): Promise<boolean> => {
    const to = aim.current ?? about;
    if (!to) return false;
    // The server said that something came meanwhile. Whoever sends it again after that means what stands there now.
    return act(path, { ...to, ...more }, says, () => (aim.current = undefined));
  };
  return (
    <>
      {/* The text stays at its place in here, whatever comes and goes beside it. Else the cursor would be lost. */}
      <Above page={page} review={review} me={me} policy={policy} called={called?.names} covers={covers} isCurrent={!isBehind && isSaved} isSeen={hasSeen(page, seen, me)} onSeen={onSeen} onGo={go} onStill={() => void does("/api/page/still", { key, saw: version, moved: page.moved })} onRefuse={() => { begin({ what: "no" }); go(); }} />
      {children}
      {!isPlain && <Yes
        pageKey={key}
        called={called?.names}
        me={me}
        review={review}
        why={why}
        decides={decides}
        isAsked={isAsked}
        isAbove={approved?.look === true}
        isReady={!isBehind && !!review && isSaved && mayApprove({ ...page, may_approve: decides }, review, writing?.version ?? version, hasRead)}
        news={hasRead ? undefined : news?.version === version && news.since === read ? news : "comes"}
        onRead={onSeen}
        covers={covers}
        writes={writes}
        onWrites={begin}
        chosen={() => {
          const words = chosen();
          return words && { quote: words.quote, at: passageOf(review?.blocks ?? [], words.quote, words.before) };
        }}
        onDecide={(what, words) => send("/api/decide", { act: what, words }, what === "approve" ? "You said yes." : "You said no.")}
        onComment={(at: PlaceIn | undefined, words) => send("/api/comment", { at: at ?? null, words }, "Your comment is saved.")}
        onSettle={(comment) => act("/api/settle", { key: comment }, "The comment is settled.")}
        isTrashed={page.trashed}
        part={part}
      />}
    </>
  );
}

/** So much of what stands before the chosen words tells them apart from equal ones. */
const BEFORE = 20;
/** The words that were chosen last in the text. A press on a button takes the choice away, so it is remembered. */
function useChosen(): () => { quote: string; before: string } | undefined {
  const last = useRef<{ quote: string; before: string }>(undefined);
  useEffect(() => {
    const look = () => {
      const selection = getSelection();
      const text = document.getElementById("doc");
      if (!selection?.rangeCount || !text?.contains(selection.anchorNode)) return;
      if (selection.isCollapsed) return void (last.current = undefined);
      const range = selection.getRangeAt(0);
      const start = range.startContainer.parentElement?.closest("p, h1, h2, h3, h4, h5, h6, li, td, th, pre");
      // A comment is about words of one part.
      if (!start?.contains(range.endContainer)) return void (last.current = undefined);
      const lead = range.cloneRange();
      lead.selectNodeContents(start);
      lead.setEnd(range.startContainer, range.startOffset);
      const quote = range.toString().trim();
      last.current = quote ? { quote, before: lead.toString().slice(-BEFORE) } : undefined;
    };
    document.addEventListener("selectionchange", look);
    return () => document.removeEventListener("selectionchange", look);
  }, []);
  return useCallback(() => last.current, []);
}
