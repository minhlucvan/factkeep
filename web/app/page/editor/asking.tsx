import type { Editor } from "@tiptap/core";
import { useEffect, useId, useState } from "react";

import type { Found, KindList, Places } from "../../../client/shapes.ts";
import type { ViewList } from "../../../client/views.ts";
import { lookOf } from "../../looks.ts";
import { foundBy, KINDS, placesIn, VIEWS } from "../../questions.ts";
import { useAnswer } from "../../using.tsx";
import { putLink } from "./acts.ts";
import type { First } from "./keys.ts";
import { linkTo } from "./links.ts";
import { placeOfSlash } from "./looks.ts";
import { goal, Offers, optionId, type Line } from "./menu.tsx";
import { add, listsOf, offersFor, viewsOf, type Beyond } from "./offers.ts";
import { found, slash, type Asked } from "./slash.ts";

/** Makes a page with this title below the one that is written. */
export type Make = (title: string) => Promise<{ key: string; title: string }>;
type Offer = Exclude<Line, "between"> & { act: () => void };

/** So many pages are offered. */
const MOST = 6;
/** Nobody waits for the answer to half a word. */
const PAUSE = 150;

/** The pages that an `@` or two brackets may mean, and whether the answer is still on its way. */
function usePages(words: string | undefined): { pages: { key: string; title: string; icon?: string }[]; isAsking: boolean } {
  const [asked, setAsked] = useState(words);
  useEffect(() => {
    const timer = setTimeout(() => setAsked(words), words && asked !== undefined ? PAUSE : 0);
    return () => clearTimeout(timer);
  }, [words]);
  const { value, why } = useAnswer<Found | Places>(asked === undefined ? null : asked ? foundBy(asked) : placesIn(""));
  const all = !value ? [] : "found" in value ? value.found : value.places.flatMap(({ key, page }) => (page ? [{ key, ...page }] : []));
  // An answer to other words is none.
  const isAsking = words !== undefined && (words !== asked || (!value && why === undefined));
  return { pages: isAsking ? [] : all.slice(0, MOST), isAsking };
}

/** What stands behind a `/` or an `@`, as a list to choose from while one goes on writing. */
export function Asking({ editor, first, beyond, onMake, say }: { editor: Editor; first: First; beyond: Beyond; onMake: Make; say: (words: string) => void }) {
  const id = useId();
  const [at, setAt] = useState(0);
  /** Where a person said with Escape that a sign is only a sign. */
  const [closed, setClosed] = useState<number>();
  /** Where a person asked for a list or a view and not yet said which. */
  const [step, setStep] = useState<{ of: string; at: number }>();
  const now = editor.isEditable && editor.isFocused ? slash(editor.state) : undefined;
  const asked = now?.from === closed ? undefined : now;
  const { pages, isAsking } = usePages(asked && asked.sign !== "/" ? asked.query.trim() : undefined);
  const of = asked?.sign === "/" && step?.at === asked.from ? step.of : undefined;
  const { value: kinds } = useAnswer<KindList>(of === "list" ? KINDS : null);
  const { value: all } = useAnswer<ViewList>(asked?.sign === "/" ? VIEWS : null);
  const views = viewsOf(all?.views);
  const lines = !asked ? [] : asked.sign === "/" ? blocks(asked) : isAsking ? [] : offers(asked);
  const chosen = lines[Math.min(at, lines.length - 1)];
  useEffect(() => setAt(0), [asked?.query, asked?.sign, of]);
  useEffect(() => {
    if (now) return;
    setClosed(undefined);
    setStep(undefined);
  }, [!now]);

  function blocks(asked: Asked): Offer[] {
    if (of) return (of === "list" ? listsOf(kinds?.kinds) : views).map((one) => ({ ...one, act: () => add(editor, one, asked, beyond) }));
    return found(asked.query, offersFor(beyond, views.length > 0)).map((one) => ({ ...one, act: () => (one.id === "list" || one.id === "view" ? setStep({ of: one.id, at: asked.from }) : add(editor, one, asked, beyond)) }));
  }
  function offers(asked: Asked): Offer[] {
    const put = (key: string, title: string) => putLink(linkTo(key, title), asked)(editor.state, editor.view.dispatch);
    const all: Offer[] = pages.map(({ key, title, ...page }) => ({ id: `page ${key}`, name: title, look: lookOf(key, page), act: () => put(key, title) }));
    const called = asked.query.trim();
    if (!called) return all;
    const make = async () => {
      try {
        const { key, title } = await onMake(called);
        if (editor.isDestroyed) return;
        // The person may have written on meanwhile. Then the words stay as they are.
        if (put(key, title)) say("");
        else say(`The page “${title}” is made.`);
      } catch (why) {
        say(why instanceof Error ? why.message : "the page was not made");
      }
    };
    return [...all, { id: "new", name: `New page “${called}”`, sign: "plus", act: () => void make() }];
  }
  const choose = (line: string) => {
    const one = lines.find(({ id }) => id === line);
    one?.act();
    // A window or a line for a name has the keyboard then.
    if (!["page", "property", "tab"].includes(line)) editor.view.focus();
  };
  useEffect(() => {
    const text = editor.view.dom;
    if (!asked || (!chosen && !isAsking)) return;
    if (chosen) {
      text.setAttribute("aria-controls", "sug");
      text.setAttribute("aria-activedescendant", optionId(id, chosen.id));
    }
    first.current = (event) => {
      const next = chosen && ["ArrowDown", "ArrowUp"].includes(event.key) ? goal(event.key, lines.indexOf(chosen), lines.length) : undefined;
      if (next !== undefined) setAt(next);
      // While the answer is on its way, nobody knows what this key would take.
      else if (event.key === "Enter" || event.key === "Tab") chosen && choose(chosen.id);
      else if (event.key === "Escape") setClosed(asked.from);
      else return false;
      return true;
    };
    return () => {
      first.current = undefined;
      text.removeAttribute("aria-activedescendant");
      text.removeAttribute("aria-controls");
    };
  });
  const what = asked?.sign === "/" ? "block" : "line";
  return (
    <>
      <p className="unseen" role="status">
        {chosen ? `${lines.length === 1 ? `1 ${what}` : `${lines.length} ${what}s`}. Arrow keys choose, and Enter takes one.` : ""}
      </p>
      {chosen && asked && <Offers id={id} name={asked.sign !== "/" ? "Pages" : of === "list" ? "A list of" : of ? "Views" : "Add here"} lines={lines} at={lines.indexOf(chosen)} spot={placeOfSlash(editor.view, asked.from)} onChoose={choose} />}
    </>
  );
}
