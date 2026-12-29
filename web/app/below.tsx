import type { Below as One, Page, Reviewed } from "../client/shapes.ts";
import { changesOf, Compared, Gone, isToldByProperties, New, type Change } from "./comparing/index.tsx";
import { addressOf } from "./frame/index.tsx";
import { reviewOf } from "./questions.ts";
import { useGoing, useSpace, useWatching } from "./using.tsx";
import { nameInWords, placeName } from "./words.ts";

/** The answers so far, each by its question. */
export type Told = Readonly<Record<string, Reviewed | undefined>>;

const questionOf = ({ key, version, used }: One): string => reviewOf(key, version ?? undefined, used);
const isPage = ({ title }: One): boolean => title !== undefined;

/** What has to be asked, so that both versions of each page stand here. */
export const comparisonsOf = (all: readonly One[]): string[] => all.filter((one) => isPage(one) && one.version !== null).map(questionOf);

/** What moved below a page and does not stand in its line yet. Of another page only one value stands there, and more of it
 * can have changed. */
export const toRead = ({ below = [], values = [] }: Page): One[] => below.filter((one) => isPage(one) || !values.some(({ key }) => key === one.key));

/** Whether old and new of each stand here. A comparison with another version is none. */
export const isAllThere = (all: readonly One[], told: Told): boolean =>
  all.every((one) => {
    if (one.version === null) return false;
    if (!isPage(one)) return one.was !== undefined && one.now !== undefined;
    const answer = told[questionOf(one)];
    return answer !== undefined && answer.version === one.version && answer.since === one.used && !answer.unreadable;
  });

/** Whether a yes can say that this page is still right with what moved below it. A draft goes back to its task, and nobody
 * can tell what a word says now whose value is gone. */
export const staysAsItIs = ({ key, version, newest, trashed, below = [], values = [], closed = 0 }: Page): boolean =>
  below.length > 0 && !closed && version === newest && !trashed && !key.startsWith("sys/drafts/") && below.every((one) => one.version !== null) && values.every(({ now }) => now !== null);

/** Whether all that moved below this page stands here, so that a yes can cover it. */
export const showsAll = (page: Page, told: Told): boolean => !page.closed && (page.below?.length ?? 0) === (page.moved?.length ?? 0) && isAllThere(toRead(page), told);

/** So many values stand in one line. */
export const FEW = 3;
/** One page or value that moved, as a line tells it. `hasMore`: the line does not say all of it. */
export type Moved = { key: string; title: string; changes: Change[]; hasMore: boolean; isGone: boolean };

/** What moved below a page, short enough for one line. With `isAll` nothing more is to be read. */
export function whatMoved(page: Page, told: Told, called: Readonly<Record<string, string>> = {}): { pages: Moved[]; isAll: boolean } {
  const { below = [], values = [], moved = [] } = page;
  let left = FEW;
  const pages = [...new Set([...moved, ...values].map(({ key }) => key))].map((key): Moved => {
    const one = below.find((one) => one.key === key);
    const its = values.filter((value) => value.key === key && value.now !== null);
    const answer = one && isPage(one) ? told[questionOf(one)] : undefined;
    const isRead = answer !== undefined && one !== undefined && isAllThere([one], told);
    const fromText = its.map(({ name, was, now }): Change => ({ ...(name !== null && { name: nameInWords(name) }), was, now: now! }));
    const isPlain = one !== undefined && !isPage(one) && one.was !== undefined && one.now !== undefined;
    const all = isRead && answer.properties?.length ? changesOf(answer) : fromText.length ? fromText : isPlain ? [{ was: words(one.was), now: words(one.now) }] : [];
    // The same value can stand in the text several times.
    const changes = all.filter((one, at) => all.findIndex((other) => JSON.stringify(other) === JSON.stringify(one)) === at);
    const few = changes.slice(0, left);
    left -= few.length;
    const isTold = isRead ? isToldByProperties(answer) : (one === undefined || !isPage(one)) && changes.length > 0;
    const title = one?.title ?? its.find(({ title }) => title)?.title ?? called[key] ?? placeName(key);
    return { key, title, changes: few, hasMore: !isTold || few.length < changes.length, isGone: moved.some((one) => one.key === key && one.version === null) };
  });
  return { pages, isAll: pages.length > 0 && pages.every(({ hasMore, isGone }) => !hasMore || isGone) };
}

/** Nobody says yes to what they may not read. The server tells only that there is something. */
export const Closed = ({ page }: { page: Page }) => (page.closed ? <p>Something below this page that you may not read changed, so your yes cannot cover it. Ask someone who may read it.</p> : null);

/** Asks for all comparisons. */
export function useBelow(all: readonly One[]): Told {
  const { answers } = useSpace();
  const questions = comparisonsOf(all);
  useWatching(questions);
  return Object.fromEntries(questions.map((question) => [question, answers.read(question).answer?.value as Reviewed | undefined]));
}

const words = (value: unknown): string => (typeof value === "string" ? value : JSON.stringify(value));

/** What changed below a page since it was written, old and new, for whoever says that the page is still right. */
export function Below({ all, told, called = {} }: { all: readonly One[]; told: Told; called?: Readonly<Record<string, string>> | undefined }) {
  const { link } = useGoing();
  if (!all.length) return null;
  return (
    <section className="below" aria-label="What changed below it">
      {all.map((one) => {
        const { key, title, was, now, version } = one;
        const { href, onOpen } = link(addressOf(key, { opens: true }));
        const answer = told[questionOf(one)];
        return (
          <div key={key}>
            <p>
              <a href={href} onClick={onOpen}>
                <bdi>{title ?? called[key] ?? placeName(key)}</bdi>
              </a>
              {version === null
                ? " is not there any more."
                : !isPage(one) && (
                    <>
                      {" "}
                      {was === undefined ? "had a value that you cannot read" : <Gone says="was"><bdi>{words(was)}</bdi></Gone>} {now === undefined ? "is a page now" : <New says="now"><bdi>{words(now)}</bdi></New>}
                    </>
                  )}
            </p>
            {isPage(one) && version !== null && (answer ? <Compared told={answer} /> : <p>The comparison is not here yet.</p>)}
          </div>
        );
      })}
    </section>
  );
}
