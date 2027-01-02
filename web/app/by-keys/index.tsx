import { useEffect, useMemo, useRef, useState } from "react";

import { isTold, setTold } from "../../client/kept.ts";
import type { Today } from "../../client/shapes.ts";
import { COMMANDS, type Command } from "../commands.ts";
import { capsOf } from "../key-names.ts";
import { hears, isWriting, keys, useCommands, useIsWriting } from "../keys.ts";
import { useNewWork } from "../new-work.ts";
import { isKey, placeIn, TODAY } from "../questions.ts";
import { NEW_AGENT } from "../words.ts";
import { taskAddress } from "../journal/index.tsx";
import { useAnswer, useGoing, useOpening, useSpace, useTelling } from "../using.tsx";
import { across, areaNow, entries, step, toArea, toEntry } from "./areas.ts";
import { Hand, useTakingBack, type Handed } from "./hand.tsx";
import { newlyDone } from "./handed-over.ts";
import { Look } from "./look.tsx";
import { MoveTo } from "./move-to.tsx";
import { useAgain } from "./use-macros.tsx";
import { ChainHint, isPlain, KeysPanel } from "./panel.tsx";
import { afterGone, Trail } from "./step.ts";
import "./by-keys.css";

/** Whoever knows the second key is not shown it. */
const HINT_AFTER = 300;
const LIT = 450;
/** Whoever holds a key so long lets go of it to end something. */
const HELD = 260;
/** So long a page may take to come back before nobody waits for its entry any more. */
const LONGEST = 5_000;
/** After so many clicks somebody is told once that there is a key. */
const CLICKS = 3;

/** An entry of a list that has the keyboard, or had it last. */
export type Entry = { element: HTMLElement; at: number; address: string; name: string; key: string | undefined };

/** The page that an address leads to. Today names what waits by its page. */
function keyIn(address: string, before: string): string | undefined {
  if (!address) return undefined;
  const { pathname, searchParams } = new URL(address, location.origin);
  const path = pathname.slice(before.length);
  const key = path === "/today" ? searchParams.get("go") : placeIn(path, searchParams);
  return key && isKey(key) ? key : undefined;
}

/** What goes with keys alone: moving through lists and areas, looking, going to a place, and what tells about it. */
export default function ByKeys({ isShown, onShow }: { isShown: boolean; onShow: (isShown: boolean) => void }) {
  const { me } = useSpace();
  const { place, go } = useGoing();
  const { say } = useTelling();
  const opening = useOpening();
  const newWork = useNewWork();
  const works = me.role !== "read";

  const [now, setNow] = useState<readonly Command[]>(() => keys.now());
  const [chain, setChain] = useState("");
  const [isHinted, setHinted] = useState(false);
  const [wrong, setWrong] = useState(0);
  const [lit, setLit] = useState("");
  const [used, setUsed] = useState<ReadonlySet<string>>(new Set());
  const writes = useIsWriting();
  const [entry, setEntry] = useState<Entry>();
  const [look, setLook] = useState<{ since: number }>();
  const [picked, setPicked] = useState<ReadonlyMap<string, string>>(new Map());
  const [moving, setMoving] = useState<ReadonlyMap<string, string>>();
  const [giving, setGiving] = useState<ReadonlyMap<string, string>>();
  const [handed, setHanded] = useState<Handed>();
  useTakingBack(handed);
  const last = useRef<Entry>(undefined);
  const trail = useMemo(() => new Trail(), []);

  // What the keys came to.
  const heard = useRef({ look, say });
  useEffect(() => void (heard.current = { look, say }));
  useEffect(() => {
    let isAsked = false;
    let ends: ReturnType<typeof setTimeout> | undefined;
    let hint: ReturnType<typeof setTimeout> | undefined;
    const off = hears((what) => {
      const { look, say } = heard.current;
      if (what.is === "can") {
        if (isAsked) return;
        isAsked = true;
        // A page that goes and one that comes both tell of each command.
        queueMicrotask(() => {
          isAsked = false;
          setNow(keys.now());
        });
      } else if (what.is === "chain") {
        clearTimeout(hint);
        setChain(keys.chain);
        setHinted(false);
        if (keys.chain) hint = setTimeout(() => setHinted(true), HINT_AFTER);
      } else if (what.is === "wrong") {
        setHinted(true);
        setWrong((count) => count + 1);
      } else if (what.is === "up") {
        if (what.key === " " && look && performance.now() - look.since > HELD) setLook(undefined);
      } else if (what.is === "nothing") {
        say({ says: "does nothing here", keys: capsOf(what.key), more: { name: "Show the keys", does: () => onShow(true) }, stays: 2_600 });
      } else if (what.is === "not yet") {
        say({ says: "is not ready. Press it again in a moment", keys: capsOf(what.key), stays: 2_600 });
      } else if (what.is === "done") {
        clearTimeout(ends);
        setLit(what.id);
        ends = setTimeout(() => setLit(""), LIT);
        if (what.by !== "key") return;
        setUsed((all) => (all.has(what.id) ? all : new Set([...all, what.id])));
        const one = COMMANDS.find(({ id }) => id === what.id);
        if (one && what.key && !isPlain(what.id)) say({ says: one.short ?? one.name, keys: capsOf(what.key), stays: 1_300 });
      }
    });
    return () => {
      off();
      clearTimeout(ends);
      clearTimeout(hint);
    };
  }, [onShow]);

  // What came out of work that was handed over here is told once, and never to somebody who is writing.
  const [waits, setWaits] = useState<ReadonlySet<string>>(new Set());
  const { value: today } = useAnswer<Today>(waits.size ? TODAY : null);
  useEffect(() => {
    const [first, ...more] = writes || giving ? [] : newlyDone(today, waits);
    if (!first) return;
    const done = [first, ...more];
    setWaits((all) => new Set([...all].filter((task) => !done.some((one) => one.task === task))));
    const to = me.role === "approve" || me.role === "manage" ? `/today${more.length ? "" : `?${new URLSearchParams({ go: first.key })}`}` : more.length ? "/tasks" : taskAddress(first.task!);
    say({ says: more.length ? `${done.length} results are ready` : `“${first.title}” is ready`, more: { name: more.length ? "Show them" : "Show it", does: () => go(to) }, stays: 9_000 });
  }, [today, waits, writes, giving, me.role, say, go]);

  // Where the keyboard is.
  useEffect(() => {
    const look = () => {
      const one = document.activeElement;
      if (!(one instanceof HTMLElement) || !one.closest("#scroll [data-list]")) return;
      const all = entries();
      const at = all.findIndex((it) => it === one || it.closest("li, tr")?.contains(one));
      const element = all[at];
      if (!element) return;
      const address = element.getAttribute("href") ?? "";
      last.current = { element, at, address, name: element.innerText.split("\n")[0]!.trim(), key: keyIn(address, place.before) };
      setEntry(last.current);
    };
    look();
    document.addEventListener("focusin", look);
    return () => document.removeEventListener("focusin", look);
  }, [place]);

  // An entry that goes takes the keyboard with it, so the next one gets it.
  useEffect(() => {
    if (!entry) return;
    const box = document.getElementById("scroll");
    const sees = new MutationObserver(() => {
      if (entry.element.isConnected || document.activeElement !== document.body) return;
      const all = entries();
      const to = afterGone(all.length, entry.at);
      if (to !== undefined) toEntry(all[to]!);
    });
    if (box) sees.observe(box, { childList: true, subtree: true });
    return () => sees.disconnect();
  }, [entry]);

  // The way back.
  const here = place.before + place.path + (place.query.size ? `?${place.query}` : "");
  const was = useRef({ here, length: history.length, state: history.state?.id as unknown });
  useEffect(() => {
    const before = was.current;
    const state = history.state?.id as unknown;
    was.current = { here, length: history.length, state };
    if (before.here === here) return;
    setLook(undefined);
    setEntry(undefined);
    setPicked(new Map());
    const from = last.current;
    last.current = undefined;
    const to = trail.cameTo(here);
    if (to === undefined) {
      // An address that took the place of another one is no step, and its entry in the history is the same.
      if (state !== before.state) trail.went(before.here, from?.address ?? "");
      return;
    }
    const until = performance.now() + LONGEST;
    let next = 0;
    const wait = () => {
      const all = entries();
      const one = all.find((it) => it.getAttribute("href") === to);
      const at = document.activeElement;
      // Whoever went on meanwhile has the last word.
      if (at !== document.body && at?.id !== "scroll") return;
      if (one) toEntry(one);
      else if (performance.now() < until) next = requestAnimationFrame(wait);
    };
    next = requestAnimationFrame(wait);
    return () => cancelAnimationFrame(next);
  }, [here, trail]);

  // Somebody who clicks often learns once that there is a key.
  useEffect(() => {
    const clicks = new Map<string, number>();
    const count = ({ detail, target }: MouseEvent) => {
      const id = detail > 0 && target instanceof Element ? target.closest<HTMLElement>("[data-command]")?.dataset["command"] : undefined;
      const one = id && COMMANDS.find((one) => one.id === id);
      if (!one || !one.keys?.length) return;
      clicks.set(one.id, (clicks.get(one.id) ?? 0) + 1);
      if (clicks.get(one.id) !== CLICKS || isTold(one.id)) return;
      setTold(one.id);
      // What the click did is said first.
      setTimeout(() => heard.current.say({ says: `does this too: ${one.short ?? one.name}`, keys: capsOf(one.keys!.find((key) => key.includes(" ") && key !== " ") ?? one.keys![0]!), stays: 3_000 }), 600);
    };
    document.addEventListener("click", count);
    return () => document.removeEventListener("click", count);
  }, []);

  /** Stops writing, and leaves all words where they are. `Tab` goes on from there. */
  const stop = (from: HTMLElement) => {
    from.blur();
    const isUnsent = from instanceof HTMLTextAreaElement || from instanceof HTMLInputElement ? from.dataset["unsent"] !== undefined && from.value.trim() !== "" : false;
    if (isUnsent) say({ says: "Not sent yet. Your words stay here", keys: ["Esc"], stays: 2_600 });
  };
  const back = (by: "key" | "click") => {
    if (by === "key" && again.stops()) return undefined;
    const on = document.activeElement;
    // What closed by this press already moved the keyboard.
    if (by === "key" && keys.target !== on && keys.target !== document.body) return undefined;
    if (look) return setLook(undefined);
    if (on instanceof HTMLElement && isWriting(on)) return stop(on);
    if (picked.size) return setPicked(new Map());
    if (areaNow() === "side") return toArea(entries().length ? "list" : "page", last.current?.element);
    if (!trail.isEmpty) return history.back();
    if (place.path === "/today" && place.query.size) return go("/today", "instead");
    return false;
  };
  const moves = (by: 1 | -1) => (how: "key" | "click", key?: string) => step(by, how === "key" ? key : "j", last.current?.element);
  const isAtEntry = entry !== undefined;
  const pageHere = placeIn(place.path, place.query);
  const chosen = (): ReadonlyMap<string, string> => {
    if (picked.size) return picked;
    if (entry?.key) return new Map([[entry.key, entry.name]]);
    return new Map(pageHere ? [[pageHere, document.title.replace(/ · Factkeep$/, "")]] : []);
  };
  const again = useAgain({ chosen, entry: () => (entry?.element.isConnected ? entry.element : undefined), here: pageHere ?? undefined });
  const { beside } = opening;
  const canPick = entry?.key !== undefined && place.path !== "/today";
  useCommands({
    keys: () => onShow(!isShown),
    down: moves(1),
    up: moves(-1),
    right: () => across(1, last.current?.element),
    left: () => across(-1, last.current?.element),
    back,
    ...again.commands,
    learn: () => go("/today?learn=keys"),
    today: () => go("/today"),
    home: () => go("/home"),
    pages: () => go("/pages"),
    tasks: () => go("/tasks"),
    agents: () => go("/agents"),
    graph: () => go("/graph"),
    members: () => go("/people"),
    journal: () => go("/journal"),
    ...(works && { hand: () => setGiving(chosen()), page: () => opening.newPage(), task: () => newWork(), invite: opening.invite, agent: () => go(NEW_AGENT), plugins: () => opening.settings("plugins") }),
    ...(isAtEntry && { look: () => setLook((now) => (now ? undefined : { since: performance.now() })) }),
    ...(isAtEntry && entry.key && beside && { beside: () => beside(entry.key!) }),
    ...(works && canPick && { pick: () => setPicked((all) => (all.has(entry.key!) ? new Map([...all].filter(([key]) => key !== entry.key)) : new Map([...all, [entry.key!, entry.name]]))) }),
    ...(works && (picked.size > 0 || canPick || (pageHere && !place.query.has("new"))) && { move: () => setMoving(chosen()) }),
  }, true);

  // The rows belong to other parts, which draw them anew when they like.
  useEffect(() => {
    const mark = () => {
      for (const one of entries()) {
        const key = keyIn(one.getAttribute("href") ?? "", place.before);
        one.closest("li, tr")?.toggleAttribute("data-picked", key !== undefined && picked.has(key));
      }
    };
    mark();
    const box = document.getElementById("scroll");
    if (!picked.size || !box) return;
    const sees = new MutationObserver(mark);
    sees.observe(box, { childList: true, subtree: true });
    return () => sees.disconnect();
  }, [picked, place.before]);

  return (
    <>
      <div id="chain" role="status" key={wrong} data-wrong={wrong ? "" : undefined} hidden={!chain}>
        {chain && isHinted && <ChainHint chain={chain} now={now} letters={again.letters} />}
      </div>
      <div className="unseen" role="status">
        {picked.size > 0 && `${picked.size} selected`}
      </div>
      {look && entry && <Look entry={entry} onClose={() => setLook(undefined)} />}
      {moving && <MoveTo all={moving} onClose={() => setMoving(undefined)} onMove={(to) => void again.change(to, moving, () => setPicked(new Map()))} />}
      {again.parts}
      {giving && (
        <Hand
          all={giving}
          version={!picked.size && !entry && place.query.has("v") ? Number(place.query.get("v")) : undefined}
          onClose={() => setGiving(undefined)}
          onMade={(made) => {
            setHanded(made);
            setPicked(new Map());
            setWaits((all) => new Set([...all, made.task]));
          }}
        />
      )}
      {isShown && <KeysPanel now={now} lit={lit} used={used} isWriting={writes || giving !== undefined} onClose={() => onShow(false)} />}
    </>
  );
}
