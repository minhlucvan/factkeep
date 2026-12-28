import type { Followable, Followed, RunLine } from "../client/shapes.ts";
import type { Space } from "../client/space.ts";
import { OneLine } from "../design/one-line.tsx";
import { AT_WORK, FOLLOWABLE, folderAddress, GOING_ON, runsOf, stepsOf, TODAY } from "./questions.ts";
import { useGoing, useSpace } from "./using.tsx";
import { pageRead, whyOf } from "./words.ts";

/** So long the line may be that says what the work is about. */
const MOST = 200;
/** Shorter words stand in every title, such as "how" or "we". */
const SHORTEST = 4;

/** The id of the page that this work follows, if it follows one. */
export const followed = ({ playbook: { key } }: Pick<RunLine, "playbook">): string | undefined => pageRead(key);

/** Those that a person can mean who types this. */
export function startsFor(all: readonly Followable[], words: string): Followable[] {
  const asked = words.toLowerCase().split(/\s+/).filter((word) => word.length >= SHORTEST);
  return all.filter(({ title }) => asked.some((word) => title.toLowerCase().includes(word)));
}

/** Starts work that follows this page, and gives the address of the new work. `list` is the page that lists it. */
export async function start(space: Pick<Space, "act">, page: string, line: string, list?: string): Promise<string> {
  const made = await space.act<Followed>("/v1/do/run.follow", { key: page, line, ...(list && { list }) }, [TODAY, AT_WORK, FOLLOWABLE, GOING_ON, stepsOf(page), runsOf(page), ...(list ? [runsOf(list)] : [])]);
  return folderAddress(made.page.key);
}

/** The one line that starts work: what it is about. What was typed stays after a refusal, which stands below it. */
export function StartWork({ page, title, list, ...own }: { page: string; title: string; list?: string; at: () => HTMLElement | null; isOpen: boolean; onClose: () => void }) {
  const space = useSpace();
  const { go } = useGoing();
  const send = async (line: string) => {
    try {
      const to = await start(space, page, line, list);
      go(to);
      // It can stand at the side, which stays. The keyboard is on the new page before it closes.
      own.onClose();
    } catch (error) {
      throw new Error(whyOf(error));
    }
  };
  return <OneLine {...own} name={`It follows ${title}`} hint="What is it? For example: Release 14" most={MOST} onSend={send} />;
}
