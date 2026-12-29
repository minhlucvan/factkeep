import { useEffect, useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";

import type { Called, Page as PageShown, PageSaved, PageSteps } from "../../client/shapes.ts";
import { SignButton } from "../../design/button.tsx";
import { Sign } from "../../design/signs.tsx";
import { UNTITLED } from "../../design/title.tsx";
import { Below, hasWords, opener, queryIn, partsOf, Text, withBeside } from "../folder/index.tsx";
import { addressOf, Waiting, wayTo, type KindOfProperty } from "../frame/index.tsx";
import { toPage } from "../heights.ts";
import { usePlace } from "../place.ts";
import { calledOf, pageOf, stepsOf, touchedBy } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { parents, placeName, whyOf } from "../words.ts";
import { Way } from "../work/index.tsx";
import { CommentsHere, useComments } from "./comments.tsx";
import { Banner, Press } from "./above.tsx";
import { calling } from "./calling.ts";
import { touchedIn, useDoes, useLooked } from "./doing.ts";
import { firstKeys, type Typed } from "./first-keys.ts";
import { usePolicy } from "./holding.tsx";
import { runIn, useJudged } from "./judged.tsx";
import { useOfWork } from "./of-work.tsx";
import { storedAddress } from "./parts.tsx";
import { ToWhatIsThere } from "./empty.tsx";
import { wasBegun } from "./making.ts";
import { useStill } from "./still.ts";
import { WithProperties } from "./with-properties.tsx";

/** A page beside the table that it is a row of: how it stands, its properties, and its text to read. One more press makes it
 * large, and there one writes in the text. */
export function PageBeside({ place }: { place: string }) {
  const { place: at, go, link } = useGoing();
  const { one: own, isKnown } = usePlace(place);
  const { value: came, why, isFresh, at: upto } = useAnswer<PageShown>(isKnown && own && !own.page ? null : pageOf(place));
  const { page, waits, show } = useStill(came, undefined);
  useLooked(place, page && !waits && !page.trashed ? page.version : undefined, isFresh ? upto : undefined);
  const part = useRef<HTMLElement>(null);
  /** Somebody made it a moment ago, and it has no title yet. */
  const [begun, setBegun] = useState<Typed>();
  // Whoever opened it goes on in it, and is back at the row after it. An address that opens it takes no keyboard.
  useLayoutEffect(() => {
    const [aside, back] = [part.current, opener.now];
    opener.now = undefined;
    if (wasBegun(place)) setBegun(firstKeys.take());
    else if (back) aside?.focus({ preventScroll: true });
    return () => {
      if (!aside?.contains(document.activeElement)) return;
      if (back?.isConnected) back.focus({ preventScroll: true });
      else toPage();
    };
  }, []);
  const close = () => go(withBeside(at, undefined) ?? wayTo(place), "instead");
  const onKeyDown = (event: KeyboardEvent) => {
    const on = event.target as HTMLElement;
    // A menu above it and a box to write in have an Escape of their own.
    if (event.key === "Escape" && event.currentTarget.contains(on) && !on.matches("input, textarea, [contenteditable=true]")) close();
  };
  const large = link(addressOf(place, own?.page ?? null));
  const title = page?.title ?? own?.page?.title ?? placeName(place, own?.written);
  return (
    <aside id="beside" ref={part} tabIndex={-1} aria-label={title} onKeyDown={onKeyDown}>
      <div className="top">
        <a className="ib" href={large.href} aria-label="Open as a page" title="Open as a page" onClick={large.onOpen}>
          <Sign name="window" />
        </a>
        <SignButton sign="close" name="Close" onClick={close} />
      </div>
      {begun ? (
        <FirstTitle place={place} typed={begun} version={page?.version} onDone={() => part.current?.querySelector<HTMLElement>(`[aria-label="Properties"] button`)?.focus()} />
      ) : (
        <h2 className="name">
          <bdi>{title}</bdi>
        </h2>
      )}
      {page ? <Inside page={page} waits={waits} onShow={show} /> : own && !own.page ? <InFolder place={place} title={title} /> : why === undefined ? <Waiting why={why} /> : <p role="alert">{whyOf(why)}</p>}
    </aside>
  );
}

/** So long nobody typed a letter, before the title is saved. */
const PAUSE = 600;

/** The title of a page that was made a moment ago. It is there before the page has come, and `typed` is what
 * was written before that, so that no letter is lost. */
function FirstTitle({ place, typed, version, onDone }: { place: string; typed: Typed; version: number | undefined; onDone: () => void }) {
  const space = useSpace();
  const { tell } = useTelling();
  const [words, setWords] = useState(() => typed.words.split("\n")[0] ?? "");
  const box = useRef<HTMLTextAreaElement>(null);
  const [title] = useState(() =>
    calling(
      async (title, saw) => {
        const { doc } = await space.asStored(place, saw);
        // Nothing but its title changes: each part of the text stays the same.
        const left = (doc?.content ?? []).map((_, same) => ({ same }));
        return (await space.act<PageSaved>("/api/page/save", { key: place, saw, title, left }, touchedBy(place))).version;
      },
      (why) => tell(whyOf(why)),
    ),
  );
  const start = useRef(words);
  useLayoutEffect(() => {
    title.type(start.current);
    // Whoever went on to something else meanwhile keeps the keyboard there.
    if (!typed.isHere) return;
    box.current?.focus({ preventScroll: true });
    box.current?.setSelectionRange(start.current.length, start.current.length);
  }, [title, typed]);
  useEffect(() => {
    if (version !== undefined) title.stands(version);
    const timer = setTimeout(title.now, PAUSE);
    return () => clearTimeout(timer);
  }, [title, version, words]);
  // Whoever closes the page does not leave words behind that wait for their turn.
  useEffect(() => () => title.now(), [title]);
  return (
    <>
      <h2 className="unseen">{words || UNTITLED}</h2>
      <textarea
        ref={box}
        className="name"
        rows={1}
        placeholder={UNTITLED}
        aria-label="Title"
        value={words}
        onChange={(event) => {
          const now = event.target.value.replace(/\n/g, " ");
          setWords(now);
          title.type(now);
        }}
        onBlur={title.now}
        onKeyDown={(event) => {
          if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
          event.preventDefault();
          title.now();
          onDone();
        }}
      />
    </>
  );
}

/** What a folder without words of its own holds. It has its view for itself, and the address is that of the page beside it. */
function InFolder({ place, title }: { place: string; title: string }) {
  const [query, setQuery] = useState(() => new URLSearchParams());
  return <Below place={place} title={title} query={query} inText={{ turn: (address) => setQuery(queryIn(address)) }} />;
}

function Inside({ page, waits, onShow }: { page: PageShown; waits: string | undefined; onShow: () => void }) {
  const { key, version } = page;
  const policy = usePolicy(key);
  const ofWork = useOfWork(key);
  const touched = touchedIn(key);
  const does = useDoes(touched);
  const { value: steps, why: whyNoSteps } = useAnswer<PageSteps>(page.trashed ? null : stepsOf(key));
  const run = page.trashed ? undefined : runIn({ value: steps, why: whyNoSteps });
  const judged = useJudged({ page, policy, isBehind: waits !== undefined, writing: undefined, isPlain: false, run, of: ofWork, touched, does });
  const [adding, setAdding] = useState<KindOfProperty>();
  const above = parents(key);
  const { value: called } = useAnswer<Called>(calledOf(above));
  const way = above.map((one) => ({ name: called?.names[one] ?? placeName(one) }));
  const parts = useMemo(() => (page.doc ? partsOf(page.doc, page.title) : []), [page.doc, page.title]);
  const comments = useComments({ page, parts, blocks: undefined, isMarked: false });
  return (
    <>
      {judged.state}
      {run && <Way page={key} title={page.title} said={steps} onRead={() => undefined} />}
      {waits && (
        <Banner>
          <p>{waits}</p>
          <Press onClick={onShow}>Show it</Press>
        </Banner>
      )}
      {judged.above}
      <WithProperties way={way} page={page.frame.locked ? { ...page, writes: false } : page} adding={adding} onAdding={setAdding} touched={touched} does={does} />
      <CommentsHere comments={comments} />
      {hasWords(parts) && <Text parts={parts} links={page.links} values={page.values} opensAll={page.waits === true} />}
      {!page.doc && <ToWhatIsThere address={storedAddress(key, version)} />}
    </>
  );
}
