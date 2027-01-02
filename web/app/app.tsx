import { useCallback, useEffect, useMemo, useReducer, useRef, useState, type MouseEvent, type ReactNode } from "react";
import { flushSync } from "react-dom";

import { hearCopies } from "../client/copied.ts";
import { thisTab } from "../client/news.ts";
import { Space } from "../client/space.ts";
import { Away, Refusal, Wire } from "../client/wire.ts";
import { Toast, type Said } from "../design/toast.tsx";
import { asksAhead } from "./ahead.ts";
import { Frame, TabsHolder, useOpenTabs } from "./frame/index.tsx";
import { capsOf } from "./key-names.ts";
import { keys, useCommands } from "./keys.ts";
import { Later, Part } from "./later.tsx";
import { makeNamed, NewPageButton, NewPageWindow } from "./new-page.tsx";
import { Openings } from "./opening.tsx";
import { begunIn, fetchPage, letterKey, OnePage } from "./page/index.tsx";
import { toPage, useHeights } from "./heights.ts";
import { changeHistory } from "./history.ts";
import { catchesFiles } from "./dropped.ts";
import { asksToLeave } from "./leaving.ts";
import { Nothing } from "./nothing.tsx";
import { newAddress, placeIn } from "./questions.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type How, type Place, type Telling } from "./using.tsx";
import { isView, ownName, whyOf } from "./words.ts";

const AGENTS = new Part(() => import("./agents/index.tsx"));
const REST = new Part(() => import("./rest/index.tsx"));
const SPACE = new Part(() => import("./space/index.tsx"));
const PEOPLE = new Part(() => import("./people/index.tsx"));
const THING = new Part(() => import("./thing/index.tsx"));
const TODAY = new Part(() => import("./today/index.tsx"));
const HOME = new Part(() => import("./welcome/index.tsx"));
const TOUR = new Part(() => import("./tour/index.tsx"));
const BRING_IN = new Part(() => import("./bring-in/index.tsx"));
/** These come only when somebody opens them. */
const LESSON = new Part(() => import("./lesson.tsx"));
const GRAPH = new Part(() => import("./graph/index.tsx"));
const MARKET = new Part(() => import("./market/index.tsx"));
const KINDS = new Part(() => import("./kinds/index.tsx"));
const VIEWS = new Part(() => import("./views/index.tsx"));
/** The part that an address needs. The app waits for it before it draws anything, so the way back finds its height. */
const partOf = ({ path, query }: Place) => (path.startsWith("/agents/") || path.startsWith("/plugins/") ? AGENTS : path === "/home" ? HOME : path === "/tour" ? TOUR : path === "/bring-in" ? BRING_IN : path === "/today" ? (query.has("learn") ? LESSON : TODAY) : path === "/start" ? SPACE : path.startsWith("/w/") ? THING : path === "/people" ? (query.has("new") ? AGENTS : PEOPLE) : path === "/pages" && !query.has("find") && !placeIn(path, query) ? SPACE : path === "/graph" ? GRAPH : path === "/kinds" ? KINDS : isView(placeIn(path, query) ?? "") ? VIEWS : path === "/marketplace" ? MARKET : (path === "/pages" && query.has("find")) || path.startsWith("/trust/") || path.startsWith("/t/") || ["/tasks", "/new", "/journal", "/tips", "/activity", "/agents", "/trust"].includes(path) ? REST : undefined);

/** What this app draws. The server has the same list. Any other address gets the page that says so. */
function drawn({ path, query }: Place): ReactNode {
  if (path === "/pages" && query.has("find")) return <Later part={REST}>{({ Found }) => <Found words={query.get("find") ?? ""} />}</Later>;
  // New work has an address of the tasks until the server knows it, and the same page goes on then.
  const folder = placeIn(path, query) ?? (path === "/tasks" ? begunIn(query) : undefined);
  if (folder && isView(folder)) return <Later part={VIEWS}>{({ OneView }) => <OneView key={folder} name={folder} query={query} />}</Later>;
  if (folder) return <OnePage key={letterKey(folder)} place={folder} query={query} />;
  if (path === "/pages") return <Later part={SPACE}>{({ SpacePage }) => <SpacePage />}</Later>;
  if (path === "/people" && query.has("new")) return <Later part={AGENTS}>{({ NewAgent }) => <NewAgent has={query.get("new") === "have"} />}</Later>;
  if (path === "/people") return <Later part={PEOPLE}>{({ People }) => <People isTable={query.get("view") === "table"} />}</Later>;
  if (path === "/home") return <Later part={HOME}>{({ Home }) => <Home />}</Later>;
  if (path === "/tour") return <Later part={TOUR}>{({ Tour }) => <Tour />}</Later>;
  if (path === "/bring-in") return <Later part={BRING_IN}>{({ BringIn }) => <BringIn />}</Later>;
  // It is no page of the space and sends nothing, so the server does not know it.
  if (path === "/today" && query.has("learn")) return <Later part={LESSON}>{({ Lesson }) => <Lesson />}</Later>;
  if (path === "/today") return <Later part={TODAY}>{({ Today }) => <Today query={query} />}</Later>;
  if (path === "/graph") return <Later part={GRAPH}>{({ GraphPage }) => <GraphPage query={query} />}</Later>;
  if (path === "/kinds") return <Later part={KINDS}>{({ KindsPage }) => <KindsPage />}</Later>;
  if (path === "/marketplace") return <Later part={MARKET}>{({ Market }) => <Market query={query} />}</Later>;
  if (path === "/journal") return <Later part={REST}>{({ Journal }) => <Journal by={query.get("by") || null} isByKind={query.get("view") === "kind"} />}</Later>;
  if (path === "/tips") return <Later part={REST}>{({ Tips }) => <Tips scope={query.get("scope") ?? ""} />}</Later>;
  if (path === "/trust") return <Later part={REST}>{({ Trust }) => <Trust query={query} />}</Later>;
  if (path.startsWith("/trust/")) return <Later part={REST}>{({ Mandate }) => <Mandate key={path} name={path.slice("/trust/".length)} />}</Later>;
  if (path === "/activity") return <Later part={REST}>{({ Activity }) => <Activity />}</Later>;
  if (path === "/agents") return <Later part={REST}>{({ Logins }) => <Logins />}</Later>;
  // A task has no page before it is made. An address of before still leads to where one makes it.
  if (path === "/tasks" || path === "/new") return <Later part={REST}>{({ Tasks }) => <Tasks query={path === "/new" ? new URLSearchParams() : query} />}</Later>;
  if (path.startsWith("/t/")) return <Later part={REST}>{({ OneTask }) => <OneTask key={path} name={`sys/tasks/${path.slice("/t/".length)}`} />}</Later>;
  if (path.startsWith("/agents/")) return <Later part={AGENTS}>{({ Agent }) => <Agent name={path.slice(1)} query={query} />}</Later>;
  if (path.startsWith("/plugins/")) return <Later part={AGENTS}>{({ Brought }) => <Brought key={path} address={path} />}</Later>;
  if (path === "/start") return <Later part={SPACE}>{({ Start }) => <Start />}</Later>;
  if (path.startsWith("/w/")) return <Later part={THING}>{({ Thing }) => <Thing key={path} name={path.slice("/w/".length)} query={query} />}</Later>;
  return <Nothing />;
}

/** The addresses that the server sends to this app. All others load anew. One that ends with a slash is all below it. */
const ANSWERS = document.querySelector<HTMLMetaElement>('meta[name="answers"]')?.content.split(" ") ?? [];
const isOurs = (path: string): boolean => ANSWERS.some((one) => (one.endsWith("/") ? path.startsWith(one) : path === one));

const PREFIX = /^\/s\/[^/]+/;
function here(): Place {
  const before = PREFIX.exec(location.pathname)?.[0] ?? "";
  const now = newAddress(location.pathname.slice(before.length), new URLSearchParams(location.search), location.hash);
  // Whoever has a link of before gets the same page, and the way back does not stop there.
  if (now && !changeHistory("replaceState", history.state, before + now)) location.replace(before + now);
  return { before, path: location.pathname.slice(before.length) || "/", query: new URLSearchParams(location.search) };
}

const isForTab = (event: MouseEvent): boolean => (event.metaKey || event.ctrlKey) && !event.shiftKey && !event.altKey && !event.button;
/** The words of a link, until its page says what it is called. */
const nameIn = (it: EventTarget): string => (it instanceof Element && (it.querySelector("bdi, [title]") ?? it).textContent?.trim()) || "The page";

/** Whoever wants another tab or another window gets it from the browser. */
const isForUs = (event: MouseEvent): boolean => !(event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button);

export function App() {
  const [space, setSpace] = useState<Space>();
  const [why, setWhy] = useState<string>();
  useEffect(() => {
    let isOver = false;
    const begin = async () => {
      const wire = new Wire(here().before);
      // The frame does not wait for the part of a page, but it is on its way.
      if (placeIn(here().path, here().query)) fetchPage();
      try {
        // A part that does not come says so itself, on its own page.
        const part = partOf(here())?.get().catch(() => undefined);
        const [me, at] = await Promise.all([wire.me(), wire.head(), part]);
        if (isOver) return;
        setSpace(new Space(me, at, wire, thisTab()));
        // The others come now, while nobody waits for them.
        fetchPage();
        for (const one of [TODAY, SPACE, PEOPLE, AGENTS, REST, THING]) one.get().catch(() => undefined);
      } catch (error) {
        if (isOver) return;
        // The server knows which page a person sees who is not signed in.
        if (error instanceof Refusal && error.status === 401) return location.reload();
        if (error instanceof Away || (error instanceof Refusal && error.isPassing)) {
          setWhy("The server does not answer. This page tries again by itself.");
          setTimeout(() => void begin(), 2_000);
        } else {
          setWhy(whyOf(error));
        }
      }
    };
    void begin();
    return () => {
      isOver = true;
    };
  }, []);
  if (space) return <Inside space={space} />;
  return (
    <main id="main" className="alone">
      {why === undefined ? <p className="soft opening">Opening…</p> : <p role="alert">{why}</p>}
    </main>
  );
}

function Inside({ space }: { space: Space }) {
  const [, draw] = useReducer((turn: number) => turn + 1, 0);
  useEffect(() => space.watch(draw), [space]);
  const [said, setSaid] = useState<Said>();
  /** What `Z` takes back. It stays after the words about it are gone, until something newer can be taken back. */
  const [before, setBefore] = useState<() => void>();
  const say = useCallback((said: Said) => {
    const pressed = said.keys ? "" : keys.pressed;
    const now: Said = pressed ? { ...said, keys: capsOf(pressed) } : said;
    const { undo } = now;
    if (!undo || now.isOwnUndo) return setSaid(now);
    const once = () => {
      setBefore(undefined);
      setSaid(undefined);
      undo();
    };
    setBefore(() => once);
    setSaid({ ...now, undo: once });
  }, []);
  useCommands(before ? { undo: before } : {});
  const [news, setNews] = useState("");
  const telling = useMemo<Telling>(() => ({ say, tell: setNews, untell: (words) => setNews((now) => (now === words ? "" : now)) }), [say]);
  const inTab = useRef<(to: string, name: string) => void>(() => undefined);
  const onTab = useCallback((to: string, name: string) => inTab.current(to, name), []);
  const going = useWays(() => setNews(""), onTab);
  const tabs = useOpenTabs(going);
  useEffect(() => {
    inTab.current = (to, name) => {
      tabs.add(to, name);
      setSaid({ says: `${name} is open in a tab.` });
    };
  }, [tabs]);

  useEffect(() => asksToLeave(space), [space]);
  useEffect(() => asksAhead(space, going.place.before), [space, going.place.before]);
  useEffect(() => hearCopies(), []);
  useEffect(() => catchesFiles((says) => setSaid({ says })), []);

  const { state } = space.access;
  if (state.is === "covered") {
    return (
      <Alone title="You are signed out">
        <p>What you typed is still in this tab. Sign in again as {ownName(space.me.name)}, and this page goes on.</p>
        <p>
          <a href="/sign-in" target="_blank" rel="noopener">
            Sign in, in a new tab
          </a>
        </p>
      </Alone>
    );
  }
  if (state.is === "left") {
    const title = { "signed out": "You are signed out", "no longer in": "You are no longer in this space", "someone else": "Someone else signed in" }[state.why];
    return (
      <Alone title={title}>
        <p>This tab knows nothing of the space any more.{state.lost > 0 && " Something that you typed was not saved, and it is lost."}</p>
        <p>
          <a href="/">Open Factkeep again</a>
        </p>
      </Alone>
    );
  }
  const { place } = going;
  const at = `${place.path}?${place.query}`;
  return (
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>
          <NewPageWindow><TabsHolder value={tabs}><Openings onTab={onTab}>
          <Frame at={at} adds={<NewPageButton />} makes={makeNamed} news={space.isAway ? "The server does not answer. This page tries again by itself." : news} onNews={space.isAway ? undefined : () => setNews("")}>
            {drawn(place)}
          </Frame>
          </Openings></TabsHolder></NewPageWindow>
          <Toast said={said} onEnd={() => setSaid(undefined)} />
        </TellingContext>
      </GoingContext>
    </SpaceContext>
  );
}

function Alone({ title, children }: { title: string; children: ReactNode }) {
  useEffect(() => {
    document.title = `${title} · Factkeep`;
  }, [title]);
  return (
    <main id="main" className="alone">
      <h1>{title}</h1>
      {children}
    </main>
  );
}

/** A browser that can take a picture of the page that was there and of the one that came, and fade the one into the
 * other. A page without it changes as it did. */
type WithTransitions = Document & { startViewTransition?: (change: () => void) => unknown };
const isCalm = (): boolean => typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;
/** Changes the page now, with a soft change from the one before where the browser can make one. */
function softly(change: () => void): void {
  const starts = (document as WithTransitions).startViewTransition;
  if (isCalm() || typeof starts !== "function") return change();
  try {
    starts.call(document, change);
  } catch {
    change();
  }
}

/** Where one is, and the ways from there. */
function useWays(onGo: () => void, onTab: (to: string, name: string) => void): Going {
  const [place, setPlace] = useState(here);
  const heights = useHeights();
  useEffect(() => {
    const back = () => {
      if (!isOurs(here().path)) return location.reload();
      softly(() => {
        flushSync(() => setPlace(here()));
        heights.back();
      });
    };
    addEventListener("popstate", back);
    return () => removeEventListener("popstate", back);
  }, [heights]);
  return useMemo(() => {
    const go = (to: string, how: How = "anew") => {
      const address = place.before + to;
      const next = new URL(to, location.origin);
      if (!isOurs(next.pathname)) return location.assign(address);
      if (address !== location.pathname + location.search) {
        heights.keep();
        const isThere = how === "instead" ? changeHistory("replaceState", history.state, address) : changeHistory("pushState", heights.fresh(), address);
        // The browser takes no more addresses for some seconds. A link that loads the page anew always works.
        if (!isThere) return how === "instead" ? location.replace(address) : location.assign(address);
      }
      onGo();
      const before = document.activeElement;
      const show = () => {
        // The page has to be there before the keyboard can go to it.
        flushSync(() => setPlace(here()));
        if (how !== "anew") return;
        heights.begin();
        // A page that is there to be written in takes the keyboard itself.
        const now = document.activeElement;
        if (now === before || !now?.matches("#scroll :is(input, textarea)")) toPage();
      };
      // Another page fades over the one that was there. The same page with other words changes as it did.
      if (how === "anew" && next.pathname !== place.path) softly(show);
      else show();
    };
    const link = (to: string, how?: How) => ({
      href: place.before + to,
      onOpen: (event: MouseEvent) => {
        // As in a browser, but the tab is one of the app. The middle button still asks the browser for one of its own.
        if (isForTab(event) && isOurs(new URL(to, location.origin).pathname)) {
          event.preventDefault();
          return onTab(to, nameIn(event.currentTarget));
        }
        if (!isForUs(event)) return;
        event.preventDefault();
        go(to, how);
      },
    });
    const settle = (space: string) => {
      if (place.before) return;
      const address = `/s/${space}${location.pathname}${location.search}${location.hash}`;
      if (!changeHistory("replaceState", history.state, address)) return location.replace(address);
      setPlace(here());
    };
    return { place, go, link, settle };
    // `onGo` only clears what stands above the page.
  }, [place]);
}
