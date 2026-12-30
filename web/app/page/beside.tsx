import { useLayoutEffect, useMemo, useRef, useState } from "react";

import type { Called, Page as PageShown, PageSteps } from "../../client/shapes.ts";
import { SignButton } from "../../design/button.tsx";
import { Sign } from "../../design/signs.tsx";
import { Below, hasWords, opener, OUTSIDE, queryIn, partsOf, Text, whereTo, withBeside } from "../folder/index.tsx";
import { addressOf, Waiting, wayTo, type KindOfProperty } from "../frame/index.tsx";
import { toPage } from "../heights.ts";
import { useNewPage } from "../new-page.tsx";
import { type By, isWriting, keys, useCommands } from "../keys.ts";
import { usePlace } from "../place.ts";
import { calledOf, pageOf, stepsOf } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { parents, placeName, whyOf } from "../words.ts";
import { Way } from "../work/index.tsx";
import { type Comments, CommentsHere, useComments } from "./comments.tsx";
import { Banner, Press } from "./above.tsx";
import { BEGIN } from "./aim.ts";
import { touchedIn, useDoes, useLooked } from "./doing.ts";
import type { TabsNow, Writing } from "./editor/index.tsx";
import { firstKeys, type Typed } from "./first-keys.ts";
import { usePolicy } from "./holding.tsx";
import { runIn, useJudged } from "./judged.tsx";
import { useOfWork } from "./of-work.tsx";
import { storedAddress } from "./parts.tsx";
import { ToWhatIsThere } from "./empty.tsx";
import { makePage, wasBegun } from "./making.ts";
import { putAt, putsBelow } from "./put-in.ts";
import { NewTitle } from "./new-title.tsx";
import { noPage, useEditor, useWriting, type Editor } from "./own-text.ts";
import { PartOfPage } from "./part.tsx";
import { TabsRow } from "./tabs.tsx";
import { useStill } from "./still.ts";
import { WithProperties } from "./with-properties.tsx";

/** A page beside the table that it is a row of: how it stands, its properties, and its text, to write in for whoever may.
 * One more press makes it large. */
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
  // A menu above it and a box to write in have an Escape of their own.
  const closes = (by: By) => {
    const on = document.activeElement;
    return part.current?.contains(on) && !isWriting(on) && (by === "click" || keys.target === on) ? close() : false;
  };
  useCommands({ back: closes });
  const space = useSpace();
  const writes = page !== undefined && page.writes && page.version === page.newest && !page.trashed && !page.frame.locked && page.doc !== undefined;
  // Whoever begins a page writes in it in a moment.
  const { part: editor, why: whyNoEditor } = useEditor(writes || begun !== undefined);
  const none = useMemo(() => noPage(place, ""), [place]);
  const { writing, left, why: whyNoText } = useWriting(space, page ?? none, writes, editor);
  const whyNot = whyNoEditor ?? whyNoText;
  const toText = () => {
    const text = part.current?.querySelector<HTMLElement>("#doc [contenteditable=true]") ?? null;
    text?.dispatchEvent(new Event(BEGIN));
    return text;
  };
  const large = link(addressOf(place, own?.page ?? null));
  const title = page?.title ?? own?.page?.title ?? placeName(place, own?.written);
  return (
    <aside id="beside" ref={part} tabIndex={-1} aria-label={title}>
      <div className="top">
        <a className="ib" href={large.href} aria-label="Open as a page" title="Open as a page" onClick={large.onOpen}>
          <Sign name="window" />
        </a>
        <SignButton sign="close" name="Close" onClick={close} />
      </div>
      {begun ? (
        <NewTitle place={place} typed={begun} writing={editor && writing} isStuck={whyNot !== undefined || (page !== undefined && !writes)} toText={toText} />
      ) : (
        <h2 className="name">
          <bdi>{title}</bdi>
        </h2>
      )}
      {page ? <Inside page={page} waits={waits} onShow={show} text={{ editor, writing, left, whyNot }} /> : own && !own.page ? <InFolder place={place} title={title} /> : why === undefined ? <Waiting why={why} /> : <p role="alert">{whyOf(why)}</p>}
    </aside>
  );
}

/** What a folder without words of its own holds. It has its view for itself, and the address is that of the page beside it. */
function InFolder({ place, title }: { place: string; title: string }) {
  const [query, setQuery] = useState(() => new URLSearchParams());
  return <Below place={place} title={title} query={query} inText={{ turn: (address) => setQuery(queryIn(address)) }} />;
}

/** What one writes with, as soon as it is there. */
type OwnText = { editor: Editor | undefined; writing: Writing | undefined; left: Writing | undefined; whyNot: unknown };

function Inside({ page, waits, onShow, text: { editor, writing, left, whyNot } }: { page: PageShown; waits: string | undefined; onShow: () => void; text: OwnText }) {
  const { key, version } = page;
  const policy = usePolicy(key);
  const ofWork = useOfWork(key);
  const touched = touchedIn(key);
  const does = useDoes(touched);
  const { value: steps, why: whyNoSteps } = useAnswer<PageSteps>(page.trashed ? null : stepsOf(key));
  const run = page.trashed ? undefined : runIn({ value: steps, why: whyNoSteps });
  const judged = useJudged({ page, policy, isBehind: waits !== undefined, writing, isPlain: false, run, of: ofWork, touched, does });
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
      {left && editor && <editor.Left writing={left} />}
      {writing && editor ? (
        <TextToWrite editor={editor} writing={writing} page={page} suggesting={comments.suggesting} onProperty={() => setAdding("text")} />
      ) : (
        <>
          {whyNot !== undefined && <p role="alert">This page can only be read now. {whyOf(whyNot)}</p>}
          {hasWords(parts) && <Text parts={parts} links={page.links} values={page.values} opensAll={page.waits === true} />}
        </>
      )}
      {!page.doc && <ToWhatIsThere address={storedAddress(key, version)} />}
    </>
  );
}

/** The same text as on the page itself, with its tabs. */
function TextToWrite({ editor: { PageText }, writing, page, suggesting, onProperty }: { editor: Editor; writing: Writing; page: PageShown; suggesting: Comments["suggesting"]; onProperty: () => void }) {
  const space = useSpace();
  const { go } = useGoing();
  const { say, tell } = useTelling();
  const newPage = useNewPage();
  const { key, links, values } = page;
  const [tab, setTab] = useState(0);
  const [tabs, setTabs] = useState<TabsNow>();
  const [isNaming, setNaming] = useState(false);
  const known = useMemo(() => ({ links, values: values ?? [] }), [links, values]);
  const open = (link: string) => {
    const to = Object.hasOwn(links, link) ? links[link] : undefined;
    const put = to ? undefined : putAt(link);
    const way = put === undefined ? to && whereTo(to) : addressOf(put, { opens: false });
    if (way) go(way);
    else if (OUTSIDE.test(link)) window.open(link, "_blank", "noopener,noreferrer");
    else tell("There is no page with this name yet.");
  };
  return (
    <>
      <TabsRow names={tabs?.names ?? []} now={tab} acts={tabs} isNaming={isNaming} onNaming={setNaming} onGo={setTab} />
      <PageText
        writing={writing}
        writes
        opensAll={page.waits === true || page.approved?.own === true}
        known={known}
        onGo={(one) => go(addressOf(one.key, one))}
        say={(says) => say({ says })}
        onOpen={open}
        onMake={(title) => makePage(space, title, key)}
        onFile={putsBelow(space, key)}
        tab={tab}
        onTabs={(now) => {
          setTabs(now);
          setTab(now.now);
        }}
        onParts={() => undefined}
        suggesting={suggesting}
        beyond={{ onPage: newPage ? () => newPage(key) : undefined, onProperty, onTab: () => setNaming(true), onAdded: (undo) => say({ says: "Added to the page.", undo }) }}
        drawPart={({ part, acts }) => <PartOfPage part={part} page={key} links={links} acts={acts} />}
      />
    </>
  );
}
