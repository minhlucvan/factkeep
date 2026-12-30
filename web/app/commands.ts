import type { Role } from "../client/shapes.ts";
import type { SignName } from "../design/signs.tsx";
import all from "./commands.json";

/** Something that a person can do, and the keys for it. What it does is not here: the part of the app that is on the screen
 * says that it can do it, with `useCommands`. */
export type Command = {
  id: string;
  name: string;
  /** Other words that people look for. */
  also?: string;
  /** Such as `y`, `mod+k` or `g t`. `q *` is `q` and then any letter that no other command has there. `mod` is ⌘ on a Mac and Ctrl elsewhere. Without one it stands only where one looks for it. */
  keys?: readonly string[];
  /** `everywhere`, or places such as `list page`: a list that one goes along, an open page, something in Today that waits for
   * this person, the graph. */
  where: string;
  /** The least role, if not everyone may. */
  from?: Role;
  /** It gives a yes or a no, gives work, rights or a way in, or takes something back. No other command does it by itself. */
  careful?: boolean;
  /** The name of the address that does the same, as in the table of the server. */
  call?: string;
  /** How it is called after the first key of a chain, as in "Go to: Today". */
  short?: string;
  /** Goes on as long as the key is held. */
  held?: boolean;
  /** The box shows it only to who types a word for it. */
  asked?: boolean;
  /** With a sign it stands in the box to find. */
  sign?: SignName;
};

/** The one list. The server reads the same file. */
export const COMMANDS = all as readonly Command[];

/** What is wrong with the names and the keys of a list, in words. */
export function clashes(commands: readonly Command[]): string[] {
  const wrong: string[] = [];
  commands.forEach((one, at) => {
    for (const other of commands.slice(at + 1)) {
      if (one.id === other.id) wrong.push(`two are called \`${one.id}\``);
      const [mine, its] = [one, other].map(({ where }) => where.split(" ")) as [string[], string[]];
      if (![...mine, "everywhere"].some((place) => its.includes(place)) && !mine.includes("everywhere")) continue;
      for (const mine of one.keys ?? []) for (const its of other.keys ?? []) {
        if (mine === its) wrong.push(`\`${one.id}\` and \`${other.id}\` both have \`${mine}\``);
        else if (its.startsWith(`${mine} `)) wrong.push(`\`${mine}\` of \`${one.id}\` begins \`${its}\` of \`${other.id}\``);
        else if (mine.startsWith(`${its} `)) wrong.push(`\`${its}\` of \`${other.id}\` begins \`${mine}\` of \`${one.id}\``);
      }
    }
  });
  return wrong;
}
