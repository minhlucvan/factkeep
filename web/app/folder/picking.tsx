import { useContext, useEffect, useState } from "react";

import type { Agents, Column, Found, Held, KindList, Members, Places } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Choosing, type Choice } from "../../design/choosing.tsx";
import { LinkedContext } from "../linked.ts";
import { lookOf } from "../looks.ts";
import { AGENTS, foundBy, KINDS, MEMBERS, placesIn, rowsOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { isAgent, nameOf, whyOf } from "../words.ts";
import { calledIn, said, type Rows } from "./asked.ts";
import { butItself, kindFor, narrowed, partsOfHeld, toggled } from "./picks.ts";

/** Nobody waits for the answer to half a word. */
const PAUSE = 150;
/** So many stand in the list. Whoever looks for another one types. */
const MOST = 50;
const [SEVERAL, NONE] = ["#several", "#none"];

type Offers = { all: Choice[]; isAsking: boolean };

/** People first, then agents. */
function useWho(isWanted: boolean): Offers {
  const { value, why } = useAnswer<Members>(isWanted ? MEMBERS : null);
  // An agent can have a handbook and no login yet.
  const { value: seats } = useAnswer<Agents>(isWanted ? AGENTS : null);
  const here = (value?.members ?? []).filter(({ stands }) => stands !== "out").map(({ name }) => name);
  const prepared = (seats?.agents ?? []).filter(({ approved, stands }) => approved !== undefined && stands !== "out").map(({ agent }) => agent);
  const all = [...new Set([...here, ...prepared])].map((id): Choice => ({ id, name: nameOf(id), sign: isAgent(id) ? "agent" : "person" }));
  return { all: all.toSorted((one, other) => Number(isAgent(one.id)) - Number(isAgent(other.id)) || one.name.localeCompare(other.name, "en-GB")), isAsking: !value && why === undefined };
}

/** Pages of the kind that the property leads to. If it names none, all pages, and before a word is typed the first places. */
function usePages(column: Column, words: string, isWanted: boolean): Offers {
  const [asked, setAsked] = useState(words);
  useEffect(() => {
    const timer = setTimeout(() => setAsked(words), words ? PAUSE : 0);
    return () => clearTimeout(timer);
  }, [words]);
  const { value: kinds, why: whyNoKinds } = useAnswer<KindList>(isWanted ? KINDS : null);
  const isKnown = kinds !== undefined || whyNoKinds !== undefined;
  const kind = kindFor(kinds?.kinds ?? [], column);
  // A view that somebody saved could leave some of them out.
  const ofKind = (words: string) => rowsOf({ in: kind!, view: { id: "", name: "", layout: "table" }, limit: 100, ...(words && { words }) });
  const { value: first, why: whyNoFirst } = useAnswer<Rows>(isWanted && kind ? ofKind("") : null);
  const isAllHere = first !== undefined && first.groups.every(({ next }) => !next);
  const question = !isWanted || !isKnown ? null : kind ? (first && !isAllHere && asked ? ofKind(asked) : null) : asked ? foundBy(asked) : placesIn("");
  const { value: more, why } = useAnswer<Rows | Found | Places>(question);
  const found = question === null ? first : more;
  const pages = !found ? [] : "groups" in found ? found.groups.flatMap(({ rows }) => rows) : "found" in found ? found.found : found.places.flatMap(({ key, page }) => (page ? [{ key, ...page }] : []));
  const all = pages.map(({ key, title, ...page }): Choice => ({ id: `[[${key}]]`, name: title, look: lookOf(key, page) }));
  const isLate = !(kind && isAllHere) && words !== asked;
  return { all, isAsking: !isKnown || isLate || (!found && why === undefined && whyNoFirst === undefined) };
}

/** The value of a property that is a page or a person: one picks it by its name. A press takes that one in place of what is
 * there, and whoever wants several says so first. With `isOne` there are never several, and `itself` is no page to choose. */
export function Picking({ column, value, at, itself, isOne = false, onSave, onClose }: { itself?: string | undefined; isOne?: boolean; column: Column; value: Held; at: () => HTMLElement | null; onSave: (was: Held, now: Held) => Promise<void>; onClose: () => void }) {
  const called = useContext(LinkedContext);
  const [words, setWords] = useState("");
  const [now, setNow] = useState(value);
  const [isSeveral, setSeveral] = useState(Array.isArray(value));
  /** What this person took here, whose names the page around does not know yet. */
  const [names, setNames] = useState<readonly Choice[]>([]);
  const isWho = column.kind === "who";
  const people = useWho(isWho);
  const pages = usePages(column, words.trim(), !isWho);
  const { all: found, isAsking } = isWho ? people : pages;
  const all = butItself(found, itself);
  const mine = partsOfHeld(now);
  const lineOf = (id: string): Choice => [...all, ...names].find((one) => one.id === id) ?? { id, name: said(id, column.kind, called), sign: isWho ? (isAgent(id) ? "agent" : "person") : "doc" };
  // What is there stands first, so that Enter alone changes nothing.
  const lines = words.trim() ? narrowed(all, words) : [...mine.map(lineOf), ...all.filter(({ id }) => !mine.includes(id))];
  const shown = isAsking && words.trim() ? [] : lines.slice(0, MOST).map((one) => ({ ...one, isChosen: mine.includes(one.id) }));
  const acts: Choice[] = words.trim()
    ? []
    : [...(isSeveral || isOne ? [] : [{ id: SEVERAL, name: "Choose several", sign: "list" as const }]), ...(mine.length ? [{ id: NONE, name: "Empty", sign: "close" as const }] : [])];
  const save = async (next: Held) => {
    try {
      await onSave(now, next);
      setNow(next);
    } catch (error) {
      if (!(error instanceof Refusal) || error.code !== "both" || error.now === undefined) throw new Error(whyOf(error));
      setNow(error.now);
      throw new Error(`Someone else wrote “${said(error.now, column.kind, called) || "nothing"}” here. Choose again to put yours in its place.`);
    }
  };
  const choose = async (id: string) => {
    if (id === SEVERAL) return setSeveral(true);
    if (id === NONE) {
      await save(null);
      return onClose();
    }
    if (!isSeveral) {
      if (mine.length !== 1 || mine[0] !== id) await save(id);
      return onClose();
    }
    setNames([...names, lineOf(id)]);
    await save(toggled(now, id));
    setWords("");
  };
  const nothing = isWho ? "Nobody here has this name." : "No page here has this name.";
  return (
    <Choosing
      name={calledIn(column)}
      hint={isWho ? "Find a person or an agent" : "Find a page"}
      at={at}
      isOpen
      onClose={onClose}
      words={words}
      onWords={setWords}
      all={[...shown, ...acts]}
      isAsking={isAsking}
      isSeveral={isSeveral}
      foot={isAsking ? "One moment…" : words.trim() && !shown.length ? nothing : lines.length > MOST ? "Type to find more." : undefined}
      onChoose={choose}
    />
  );
}
