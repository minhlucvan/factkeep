import type { Journal, JournalEntry, PageAt } from "../../client/shapes.ts";
import { changedInWords } from "./changed.ts";
import { folderName, isFolder } from "./folders.ts";
import { ownThing } from "./things.ts";
import { large, lastPart, many, nameOf, namesIn, parents, placeName, plainTitle, sentence as whole } from "../words.ts";

const [DRAFTS, TASKS] = ["sys/drafts/", "sys/tasks/"];

/** Words of ours, and those that someone else wrote. */
export type Words = (string | { own: string })[];

export type JournalRow = {
  id: string;
  sentence: Words;
  kind: "Did" | "Learned" | "Not sure";
  /** Whose face stands there. Nobody's, if a folder outside brought it. */
  who: string | null;
  place: string;
  at: string;
  to: string;
  /** More about it, in the words of who did it. */
  says: string[];
  /** The first pages that it is about, and how many come after them. */
  others: { key: string; name: string; to: string }[];
  more: number;
};

const KINDS = { did: "Did", learned: "Learned", not_sure: "Not sure" } as const satisfies Record<JournalEntry["act"], JournalRow["kind"]>;
/** So many pages of one act have their names there. */
const NAMED = 3;

/** Who did it, as one says it to `me`. */
export const whoDid = (by: string | null | undefined, me: string): string => (by === me ? "You" : by ? nameOf(by) : "Someone");
export const taskAddress = (key: string): string => `/t/${key.startsWith(TASKS) ? key.slice(TASKS.length) : key}`;
/** What the program keeps for itself has no address among the pages. */
export const pageAddress = (key: string, version?: number): string => `${key.startsWith("sys/") ? "/w/" : "/pages/"}${key}${version ? `?v=${version}` : ""}`;

/** What one folder did with its pages. `pages` counts all of them, also those that changed or went. */
export function broughtBy({ pages, changed = 0, trashed = 0 }: { pages: number; changed?: number; trashed?: number }, from = "", isAll = true): string {
  const fresh = pages - changed - trashed;
  const count = (number: number) => (isAll ? "" : "at least ") + many(number, "page");
  const said = [fresh > 0 && `Brought in ${count(fresh)}${from && ` from ${from}`}`, changed > 0 && `${count(changed)}${fresh > 0 || !from ? "" : ` from ${from}`} changed`, trashed > 0 && `${count(trashed)}${fresh + changed > 0 || !from ? "" : ` from ${from}`} went to the trash`];
  return whole(said.filter(Boolean).join(", and ")).slice(0, -1);
}

type Joined = JournalEntry & { came: Map<string, PageAt>; isWhole: boolean };

/** A folder brings its pages in parts. What follows on another by the same one and on the same day is one act for a person.
 * A page that came in and then changed on that day came in. */
function joined(entries: readonly JournalEntry[], isAll: boolean): Joined[] {
  const all: Joined[] = [];
  for (const one of entries) {
    const last = all.at(-1);
    const goesOn = one.folder && last?.folder === one.folder && Boolean(last.trashed) === Boolean(one.trashed) && new Date(last.at).toDateString() === new Date(one.at).toDateString();
    if (goesOn) {
      for (const page of one.pages ?? []) last.came.set(page.key, page);
      // What changed is said of one act, and this row has two.
      delete last.changed;
    }
    else all.push({ ...one, came: new Map(one.pages?.map((page) => [page.key, page])), isWhole: true });
  }
  const last = all.at(-1);
  if (last?.folder && !isAll) last.isWhole = false;
  return all;
}

/** Whether the last act goes on in the next part, so that its number is not whole yet. */
export const goesOn = (parts: readonly Journal[]): boolean => Boolean(parts.at(-1)?.next && parts.at(-1)?.entries.at(-1)?.folder);

/** The journal as rows. `isAll` says whether nothing comes after these entries. */
export function rowsOf(entries: readonly JournalEntry[], me: string, isAll: boolean): JournalRow[] {
  const seen = new Map<string, number>();
  return joined(entries, isAll).map((one) => {
    const pages = [...one.came.values()];
    const [first] = pages;
    const name = `${one.at} ${one.by} ${one.act} ${one.task ?? first?.key ?? ""}`;
    const before = seen.get(name) ?? 0;
    seen.set(name, before + 1);
    const isNamed = !one.folder && (pages.length > 1 || (one.task && !one.under));
    const about = one.under ?? first?.key;
    return {
      id: `${name} ${before}`,
      sentence: sentenceOf(one, pages, me),
      kind: KINDS[one.act],
      who: one.folder ? null : (one.by ?? null),
      place: about && !about.startsWith("sys/") ? placeOf(about) : "",
      at: one.at,
      to: addressOf(one, first),
      says: saysOf(one, pages),
      others: isNamed ? othersOf(one, pages) : [],
      more: isNamed ? Math.max(0, pages.length - NAMED) : 0,
    };
  });
}

function placeOf(key: string): string {
  const [first] = parents(key);
  // Agents are no pages for a person, and stand under this name at the side.
  if (first === "agents") return "Members";
  return first ? placeName(first) : "";
}

function addressOf(one: Joined, first?: PageAt): string {
  if (one.folder && one.came.size !== 1) return pageAddress(one.folder);
  if (one.under) return pageAddress(one.under);
  if (one.task) return taskAddress(one.task);
  return first ? pageAddress(first.key, first.version) : "/journal";
}

function saysOf(one: JournalEntry, pages: readonly PageAt[]): string[] {
  const words = [one.words ?? "", one.changed ? large(changedInWords(one.changed)) : ""].filter(Boolean);
  if (one.act === "not_sure") return one.words ? [`About ${plainTitle(one.title)}`] : [];
  if (one.under) return [one.title, ...words];
  // How a collection is shown is no page, and then these words are the sentence.
  return one.task || pages.length ? words : [];
}

/** What a person calls the page that this is about. `isNew` is for what stands there for the first time. */
function thing({ key }: PageAt, title: string, isNew = false): Words {
  if (/^agents\/[^/]+$/.test(key)) return [isNew ? "a handbook for " : "the handbook of ", { own: nameOf(key) }];
  if (isFolder(key)) return [`what comes in from ${folderName(key)}`];
  if (/(^|\/)playbooks\//.test(key)) return ["the playbook ", { own: title }];
  const own = title === key || title === lastPart(key) ? ownThing(key) : undefined;
  return own ? [own] : [{ own: title }];
}

/** Who did what. If a folder outside brought it, nobody is named: its program only carried it. */
function sentenceOf(one: Joined, pages: readonly PageAt[], me: string): Words {
  if (one.folder) return broughtSentence(one, one.folder, pages);
  const [first] = pages;
  const [who, own] = [whoDid(one.by, me), { own: plainTitle(one.title) }];
  if (one.act === "not_sure") return [`${who} ${who === "You" ? "are" : "is"} not sure: `, { own: one.words || one.title }];
  if (one.act === "learned") return [`${who} learned: `, own];
  if (one.under) return [`${who} answered a question under `, { own: one.called?.[one.under] ?? placeName(one.under) }];
  if (one.task) return [`${who} finished `, own];
  if (!first) return [`${who} `, { own: one.words || one.title }];
  if (one.judged === "let_on") return [`${who} let the work go on with `, ...thing(first, one.title), ", which is not signed yet"];
  if (one.judged && one.trashed) return [`${who} said yes to the trash for `, ...thing(first, one.title)];
  if (one.judged) return [`${who} ${one.judged === "refused" ? "refused" : "approved"} `, ...thing(first, one.title)];
  if (one.asks) {
    const what: Words = pages.length > 1 ? [many(pages.length, "page")] : thing(first, one.title);
    return [`${who} asked to ${one.asks === "trash" ? "put" : "bring"} `, ...what, one.asks === "trash" ? " into the trash" : " back from the trash"];
  }
  if (one.words) return [`${who} said about `, ...thing(first, one.title)];
  if (pages.length > 1) return [`${who} ${one.trashed ? `moved ${many(pages.length, "page")} to the trash` : `wrote ${many(pages.length, "page")}`}`];
  if (one.trashed) return [`${who} moved `, ...thing(first, one.title), " to the trash"];
  const isNew = first.version === 1;
  return [`${who} ${isNew ? (isFolder(first.key) ? "suggested" : "wrote") : "changed"} `, ...thing(first, one.title, isNew)];
}

function broughtSentence(one: Joined, folder: string, pages: readonly PageAt[]): Words {
  const from = folderName(folder);
  const [first] = pages;
  // The title is that of the first page only.
  if (first && pages.length === 1 && one.isWhole) {
    if (one.trashed) return [{ own: one.title }, ` went to the trash, as in ${from}`];
    return first.version > 1 ? [{ own: one.title }, ` changed in ${from}`] : ["Brought in ", { own: one.title }, ` from ${from}`];
  }
  const count = one.trashed ? { trashed: pages.length } : { changed: pages.filter(({ version }) => version > 1).length };
  return [broughtBy({ pages: pages.length, ...count }, from, one.isWhole)];
}

function othersOf(one: JournalEntry, pages: readonly PageAt[]): JournalRow["others"] {
  const listed = pages.map(({ key }) => ({ key, page: one.called?.[key] === undefined ? null : { title: one.called[key] }, written: null }));
  const name = namesIn(listed);
  return pages.slice(0, NAMED).map(({ key, version }) => ({ key, name: key.startsWith(DRAFTS) ? "a draft" : name(key), to: pageAddress(key, version) }));
}

const [dayOf, yearOf] = [new Intl.DateTimeFormat("en-GB", { weekday: "long", day: "numeric", month: "long" }), new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "long", year: "numeric" })];
/** The rows of each day, in the order in which they stand. */
export function byDay(rows: readonly JournalRow[], now: Date): { name: string; rows: JournalRow[] }[] {
  const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1).toDateString();
  const days: { name: string; rows: JournalRow[] }[] = [];
  for (const row of rows) {
    const at = new Date(row.at);
    const id = at.toDateString();
    const name = id === now.toDateString() ? "Today" : id === yesterday ? "Yesterday" : at.getFullYear() === now.getFullYear() ? dayOf.format(at).replace(",", "") : yearOf.format(at);
    const last = days.at(-1);
    if (last?.name === name) last.rows.push(row);
    else days.push({ name, rows: [row] });
  }
  return days;
}
