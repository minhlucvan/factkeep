/** What was copied last from a page of ours, letter by letter. Any other site can put the same kind of data on the
 * clipboard, so only what is known here counts as ours. It stays in the memory of the tabs that are open now. */
let last: string | undefined;

const NAME = "factkeep-copied";
let others: Pick<BroadcastChannel, "postMessage"> | undefined;

/** From now on this tab hears what the others copy. Without such a channel each tab knows only its own. */
export function hearCopies(channel: (name: string) => Pick<BroadcastChannel, "postMessage" | "onmessage" | "close"> = (name) => new BroadcastChannel(name)): () => void {
  let one: ReturnType<typeof channel>;
  try {
    one = channel(NAME);
  } catch {
    return () => undefined;
  }
  one.onmessage = ({ data }: MessageEvent) => {
    if (typeof data === "string") last = data;
  };
  others = one;
  return () => {
    if (others === one) others = undefined;
    one.close();
  };
}

export function wasCopied(what: string): void {
  last = what;
  others?.postMessage(what);
}

export const isOurCopy = (what: string): boolean => what !== "" && what === last;
