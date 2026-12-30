import type { AgentAsks, Few, HandInShown, Look as Known, MandateChange, MandateDay, NeedsYes, NewsLine, Sampled, TaskLine, ViewInNeed, WaitsForMe } from "../../client/shapes.ts";
import type { Look } from "../../design/tile.tsx";
import { broughtBy, changedInLines, folderName, isFolder, pageAddress, taskAddress, whatMoved, whoDid } from "../journal/index.tsx";
import { LOOKS, lookOf } from "../looks.ts";
import { dayWords, isMandate, large, lastPart, mandateAddress, mandateName, many, missesIn, nameOf, pageRead, parents, placeName, sentence } from "../words.ts";

/** One line of Today: what it is about, what happened, and who did it when. */
export type DayRow = {
  id: string;
  look: Look;
  name: string;
  /** Nothing as long as it is not known. */
  to: string | undefined;
  says: string[];
  /** What the row is about, for a screen reader and under the pointer. The design does not write it. */
  about?: string;
  /** Who did it, if the words do not say it. */
  by: string | null;
  at: string;
  /** The time stands only under the pointer. */
  isTimeless?: true;
};

const FOLDER: Look = { sign: "folder", tone: "grey" };
const WORK: Look = { sign: "list", tone: "blue" };
const QUESTION: Look = { sign: "pen", tone: "yellow" };
/** How much of a question stands there. All of it stands with its task. */
const LONGEST = 400;

const isHandbook = (key: string) => /^agents\/[^/]+$/.test(key);
const looks = (key: string, known?: Record<string, Known>): Look => (isFolder(key) ? FOLDER : isMandate(key) ? LOOKS.mandate : lookOf(key, known?.[key] ?? {}));
/** What has no title of its own gets the end of its address for one, so it is written as the side writes it. */
const called = (key: string, title: string) => (isHandbook(key) ? nameOf(key) : isFolder(key) ? large(folderName(key)) : title !== lastPart(key) ? title : isMandate(key) ? mandateName(key) : placeName(key));
/** A handbook gets its yes where its tools and its rights stand too, and a mandate where all that it says stands. */
const addressOf = (key: string) => (isMandate(key) ? mandateAddress(key) : key.startsWith("agents/") ? `/w/${key}` : pageAddress(key));

/** A step of work that waits for this person. */
export function mineRow({ run, page, title, doing, why: reason, at }: WaitsForMe): DayRow {
  return { id: run, look: WORK, name: title, to: pageAddress(page.key), says: [doing ? `Waits for you: ${doing}` : "Waits for you"], ...(reason && { about: reason }), by: null, at, isTimeless: true };
}

/** Files of a space that somebody handed in. Whoever may not read a part of them hears no title of it. */
export function handedRow({ key, title, by, at, closed }: HandInShown, me: string): DayRow {
  const who = whoDid(by, me);
  return { id: key, look: lookOf("types", null), name: `${who} ${who === "You" ? "want" : "wants"} to change how the space is built`, to: undefined, says: title ? [title] : closed ? [sentence(closed)] : [], by: null, at };
}

/** The steps that were read from a page are kept below its id, and a person reads them on the page itself. */
export const pageOfSteps = ({ kind, key }: NeedsYes): string | undefined => (kind === "steps" ? pageRead(key) : undefined);

/** What needs a yes, where the text of a page waits beside its steps. */
export type Both = NeedsYes & { text?: NeedsYes };
/** The same with each page once: its steps and its text are two lines of one row, which stands where the first of them was.
 * `pageOf` says where the page with this id stands, if that is known. */
export function oncePerPage(few: Few<NeedsYes | WaitsForMe>, pageOf: (id: string) => string | undefined): Few<Both | WaitsForMe> {
  const isYes = (one: NeedsYes | WaitsForMe): one is NeedsYes => !("run" in one);
  const all = few.list.filter(isYes);
  const textOf = (one: NeedsYes) => {
    const id = pageOfSteps(one);
    const page = id === undefined ? undefined : pageOf(id);
    return page === undefined ? undefined : all.find(({ kind, key }) => (kind === "page" || kind === "rule") && key === page);
  };
  const stepsOf = new Map(
    all.flatMap((one) => {
      const text = textOf(one);
      return text ? [[text, { ...one, text }] as const] : [];
    }),
  );
  const done = new Set<string>();
  const list = few.list.flatMap((one): (Both | WaitsForMe)[] => {
    if (!isYes(one)) return [one];
    const both = stepsOf.get(one) ?? [...stepsOf.values()].find(({ key }) => key === one.key);
    if (!both) return [one];
    if (done.has(both.key)) return [];
    done.add(both.key);
    return [both];
  });
  return { ...few, list, total: few.total - (few.list.length - list.length) };
}

/** What an agent made in its work, and no page yet. */
export const isDraft = (key: string): boolean => key.startsWith("sys/drafts/");

/** One after the other. Some of them end with a mark of their own. */
export const inSentences = (says: readonly string[]): string => says.map((one, at) => (at === says.length - 1 || /[.?!…]$/.test(one) ? one : `${one}.`)).join(" ");

/** Where a draft goes. Its own name stands there as its title writes it, such as "Gull Point". */
const placeOf = (place: string, title?: string | null): string[] => {
  const last = placeName(place);
  return [...parents(place).map((key) => placeName(key)), title && title.toLowerCase() === last.toLowerCase() ? title : last];
};

/** What waits for the yes of this person, and why. `page` is the one that the steps are from. */
export function yesRow(one: Both, me: string, page?: string): DayRow {
  // The checks of a kind are kept beside its page.
  const key = one.kind === "check" ? parents(one.key).at(-1)! : one.key;
  return {
    id: one.key,
    look: looks(one.place ?? page ?? key, one.looks),
    name: called(key, one.title),
    // Where steps are kept is no page to read.
    to: pageOfSteps(one) === undefined ? addressOf(key) : page && pageAddress(page),
    says: [why(one, whoDid(one.by, me)), one.place ? `It goes to ${placeOf(one.place, one.title).join(" / ")}` : "", one.text ? why(one.text, whoDid(one.text.by, me)) : ""].filter(Boolean),
    by: null,
    at: one.at,
    isTimeless: true,
  };
}

/** What a mandate did, in words. */
export function mandateSays({ accepted, waits, paused, until, without_giver }: MandateDay): string[] {
  return [
    `${many(accepted, "change")} done without asking you`,
    waits ? `${many(waits, "change")} ${waits === 1 ? "waits" : "wait"} for you` : "",
    without_giver ?? "",
    paused ? `It is paused: ${paused.why}` : "",
    until ? `until ${dayWords(until)}` : "",
  ].filter(Boolean);
}

/** A view that does not work any more, and what it needs. It is so until somebody changes it, so it has no time. */
export const viewRow = ({ view, title, why }: ViewInNeed): DayRow => ({ id: view, look: LOOKS.view, name: title, to: addressOf(view), says: [why], by: null, at: "", isTimeless: true });

/** One of the accepted changes to look at afterwards. */
export function sampleRow({ key, version, title, at, mandate, under }: Sampled): DayRow {
  return { id: `${key}@${version}`, look: lookOf(key, {}), name: called(key, title), to: `${addressOf(key)}`, says: [`Accepted under ${mandateName(mandate, under)}`], by: null, at };
}

/** One that a mandate accepted, below the name of that mandate: what is different in it. */
export function acceptedRow({ key, version, title, at, looks: known, ...what }: MandateChange): DayRow {
  return { id: `${key}@${version}`, look: looks(key, known), name: called(key, title), to: addressOf(key), says: whatMoved(what), by: null, at };
}

/** How much is in a plan, as far as the server counts it. */
const inPlan = ({ steps, questions: asks }: NeedsYes): string => {
  const parts = [steps ? many(steps, "step") : "", asks ? (asks === 1 ? "one question" : many(asks, "question")) : ""].filter(Boolean);
  return parts.length ? `, ${parts.join(" and ")}` : "";
};

function why(one: NeedsYes, who: string): string {
  const { kind, key, version, folder, trashed, asks, why: reason, by, checks = [] } = one;
  if (kind === "check") {
    const all = checks.map((words) => `“${words}”`).join(", ");
    const [one, many] = by ? [`${who} wrote a check`, `${who} wrote ${checks.length} checks`] : ["A check waits", `${checks.length} checks wait`];
    return `${checks.length === 1 ? one : many}: ${all}`;
  }
  if (kind === "stopped") return `${who} changed it, and it waits: ${reason ?? "a mandate left it to you"}`;
  if (asks) return `${who} ${who === "You" ? "want" : "wants"} ${asks === "trash" ? "to put it in the trash" : "to bring it back from the trash"}`;
  if (trashed) return folder ? `It went to the trash, as in ${folderName(folder)}` : `${who} moved it to the trash`;
  const isNew = version === 1;
  switch (kind) {
    case "result":
      return isDraft(key) ? `${who} finished it` : isNew ? `${who} finished it, a new page` : `${who} finished it, and changed the page`;
    case "agent":
      return isNew ? `${who} prepared this agent. Is its handbook right?` : `${who} changed its handbook. Is it still right?`;
    case "folder":
      return isNew ? `${who} suggested what comes in` : `${who} changed what comes in`;
    case "playbook":
      return isNew ? `${who} wrote this playbook` : `${who} changed this playbook`;
    case "rule":
      return isNew ? `${who} wrote this for all agents. Is it right?` : `${who} changed this for all agents. Is it right?`;
    case "plan":
      return `${who} ${isNew ? "wrote" : "changed"} it${inPlan(one)}`;
    case "steps":
      return "New steps were read from the text. Are they right?";
    case "mandate":
      return isNew ? `${who} asks to do something without asking you` : `${who} changed what happens without asking you`;
    case "page":
      return folder ? `It changed in ${folderName(folder)}, after a yes` : `${who} changed it after a yes`;
  }
}

/** Why it stands among what waits. What nobody took is no question, and there is nothing to answer. */
export function saysOfAsk({ for: whose, held_by: last, nobody_took: isLeft, asks = 0, ...line }: AgentAsks): string {
  const misses = missesIn(line as Pick<TaskLine, "state" | "thrown_away">);
  if (misses !== undefined) return misses.split(":")[0]!;
  const agent = isLeft ? whose : (last ?? whose);
  if (isLeft) return agent ? `${nameOf(agent)} has not taken it for an hour` : "Nobody took it for an hour. It can still be taken";
  return `${agent ? nameOf(agent) : "An agent"} asks you ${asks > 1 ? many(asks, "question") : "something"}`;
}

/** What an agent asks, in its own words. */
export function askRow({ key, title, state, changed_at, for: agent }: AgentAsks, me: string): DayRow {
  const asks = typeof state === "object" && "waiting" in state ? state.waiting : "";
  const letters = [...asks];
  return {
    id: key,
    look: QUESTION,
    name: letters.length > LONGEST ? `${letters.slice(0, LONGEST).join("")}…` : asks || title,
    to: taskAddress(key),
    says: [],
    ...(asks && { about: `About ${title}` }),
    by: agent ? whoDid(agent, me) : "An agent",
    at: changed_at,
  };
}

/** What others did since this person looked. */
export function newsRow(one: NewsLine, me: string): DayRow {
  if (one.kind === "folder") {
    return { id: one.folder, look: FOLDER, name: large(folderName(one.folder)), to: pageAddress(one.folder), says: [broughtBy(one)], by: null, at: one.at };
  }
  const { key, version } = one.page;
  const who = whoDid(one.by, me);
  if (one.kind === "work") {
    return { id: one.run, look: one.looks?.[key] ? looks(key, one.looks) : WORK, name: one.title, to: pageAddress(key), says: [happenedIn(one)], by: who, at: one.at };
  }
  const own = { look: looks(key, one.looks), by: who, at: one.at };
  if (one.kind === "answer") {
    return { ...own, id: one.question, name: called(key, one.called?.[key] ?? placeName(key)), to: `${addressOf(key)}#${one.question}`, says: ["Answered your question"] };
  }
  const row = { ...own, id: key, name: called(key, one.title), to: addressOf(key) };
  const changed = one.changed && !one.trashed ? changedInLines(one.changed) : [];
  // A handbook and a rule have a name for people, so what changed in them stands below that.
  if (changed.length && !isHandbook(key) && !isFolder(key)) return { ...row, says: changed };
  return { ...row, says: [large(change(key, version === 1, one.trashed === true)), ...changed] };
}

/** What someone did in a work, as its own page says it too. */
function happenedIn({ what, step, to, why: words, doing }: NewsLine & { kind: "work" }): string {
  const place = (name: string | undefined) => `step ${name?.replace("step-", "") ?? ""}`;
  const said = (did: string, more: string | undefined) => (more ? `${did}: ${more}` : did);
  switch (what) {
    case "started":
      return "Started it";
    case "taken":
      return said(`Began ${place(step)}`, doing);
    case "done":
      return said(`Finished ${place(step)}`, doing);
    case "signed":
      return "Signed it";
    case "given":
      return said(`Gave ${place(step)} to ${nameOf(to ?? "")}`, doing);
    case "sent_back":
      return said(`Sent it back to ${place(to)}`, words);
    case "refused":
      return said(`Said no to ${place(step)}`, words);
    case "skipped":
      return said(`Left out ${place(step)}`, words);
    case "stopped":
      return said("Stopped it", words);
  }
}

function change(key: string, isNew: boolean, isTrashed: boolean): string {
  if (isTrashed) return "moved it to the trash";
  if (isHandbook(key)) return isNew ? "wrote its handbook" : "changed its handbook";
  if (isFolder(key)) return isNew ? "suggested what comes in" : "changed what comes in";
  return isNew ? "made the page" : "changed the page";
}
