import { beginWork, type WorkPage } from "../../client/handed.ts";
import type { JobShown } from "../../client/jobs.ts";
import type { ChangedTask, PageAt, TaskLine } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { UNTITLED } from "../../design/title.tsx";
import { AT_WORK, belowOf, placesIn, TODAY } from "../questions.ts";

/** What the server made of new work. */
export type Made = { task: PageAt; page: PageAt };
/** New work whose page is open and that nobody wrote a letter of yet, so the server knows nothing of it. */
export type Begun = {
  /** The key by which the app knows its page until the server gives it one. */
  key: string;
  below: string;
  who: string | undefined;
  /** Says what did not work although the page is there. */
  tell: (why: unknown) => void;
  making: Promise<Made> | undefined;
  made: Made | undefined;
  /** Its page came from the server once. From then on only that counts. */
  isThere: boolean;
  watchers: Set<() => void>;
};

const all = new Map<string, Begun>();

/** Opens a page for new work and gives its address. Whoever goes away again without a word made nothing. */
export function beginHere({ below = "", who, tell = () => undefined }: { below?: string; who?: string | undefined; tell?: (why: unknown) => void }): { key: string; address: string } {
  const id = Array.from(crypto.getRandomValues(new Uint8Array(6)), (byte) => (byte % 36).toString(36)).join("");
  const begun = begin(id, below);
  Object.assign(begun, { who, tell });
  return { key: begun.key, address: `/tasks?${new URLSearchParams({ new: id, ...(below && { in: below }) })}` };
}

function begin(id: string, below: string): Begun {
  const key = `${below && `${below}/`}untitled-${id}`;
  const begun: Begun = all.get(key) ?? { key, below, who: undefined, tell: () => undefined, making: undefined, made: undefined, isThere: false, watchers: new Set() };
  all.set(key, begun);
  return begun;
}

/** The key of the new work that an address of the tasks opens. One that was loaded anew begins it again. */
export function begunIn(query: URLSearchParams): string | undefined {
  const id = query.get("new");
  return id ? begin(id, query.get("in") ?? "").key : undefined;
}

/** New work by its key, the one in the app or that of the server. */
export const begunAt = (key: string): Begun | undefined => all.get(key) ?? [...all.values()].find(({ made }) => made?.page.key === key);
/** One key for both, so that the page stays on the screen while its address changes. */
export const letterKey = (key: string): string => begunAt(key)?.key ?? key;

/** Makes it on the server: its task and its page, once. Nobody hears of it before it is handed over. */
export function makeWork(space: Pick<Space, "act">, begun: Begun): Promise<Made> {
  begun.making ??= make(space, begun).catch((why: unknown) => {
    begun.making = undefined;
    throw why;
  });
  return begun.making;
}

async function make(space: Pick<Space, "act">, begun: Begun): Promise<Made> {
  const { below, who } = begun;
  const touched = [AT_WORK, TODAY, placesIn(below), ...(below ? [belowOf(below)] : [])];
  const { path, body } = beginWork(UNTITLED, below);
  const { task, version, page } = await space.act<JobShown>(path, body, touched);
  if (!page) throw new Error("the server made this work without a page: open it under Tasks");
  const made: Made = { task: { key: task, version }, page: { key: page.key, version: page.version } };
  if (who) {
    // The page is there, whether this works or not.
    await space.act<ChangedTask>("/v1/do/task.change", { task, saw: version, for: who }, touched).then(({ line }) => (made.task = { key: line.key, version: line.version }), begun.tell);
  }
  begun.made = made;
  return made;
}

type Names = { key?: unknown; task?: unknown; saw?: unknown };
/** Does something with this page. The first time, that makes the work, and then it is about what the server made. */
export async function actOn<Value>(space: Pick<Space, "act">, key: string, path: string, body: unknown, touches: readonly string[]): Promise<Value> {
  const begun = begunAt(key);
  if (!begun) return space.act<Value>(path, body, touches);
  const { task, page } = await makeWork(space, begun);
  const asks = body as Names;
  const at = asks.task === "" || asks.task === task.key ? task : page;
  const meant = { ...asks, ...(at === task && { task: task.key }), ...(asks.key === begun.key && { key: page.key }), ...(asks.saw === 0 && { saw: at.version }) };
  try {
    const said = await space.act<Value & Partial<PageAt> & { line?: PageAt }>(path, meant, touches);
    // What comes next is about the newest.
    if (said.line?.key === task.key) task.version = said.line.version;
    if (said.key === page.key && said.version !== undefined) page.version = said.version;
    return said;
  } finally {
    tellMade(begun);
  }
}

/** Says that its page can go to the address that it has now. */
export const tellMade = (begun: Begun): void => begun.watchers.forEach((tell) => tell());

/** What its page shows as long as the server knows nothing of it. */
export function workNow({ key, below, who }: Begun, me: string): WorkPage {
  const task: TaskLine = { key: "", version: 0, title: UNTITLED, state: "open", is: "to_do", writing: true, asked_by: me, own_page: key, changed_at: "", ...(below && { page: below }), ...(who && { for: who }) };
  return { task, is: "to_do", writing: true, may_give: false, boxes_to_add: 0 };
}
