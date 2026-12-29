/** What gives a page its title while somebody still types it. `stands` says at which version the page is, and before the
 * first one nothing is sent. `now` saves what is new, one title after the other. */
export type Calling = { type: (words: string) => void; stands: (version: number) => void; now: () => void };

export function calling(save: (title: string, saw: number) => Promise<number>, tell: (why: unknown) => void): Calling {
  let typed = "";
  let saved = "";
  let version: number | undefined;
  let isBusy = false;
  const send = async () => {
    if (isBusy || version === undefined || !typed || typed === saved) return;
    isBusy = true;
    const title = typed;
    try {
      const made = await save(title, version);
      version = Math.max(version, made);
      saved = title;
    } catch (why) {
      isBusy = false;
      tell(why);
      return;
    }
    isBusy = false;
    if (typed !== title) await send();
  };
  return {
    type: (words) => void (typed = words.replace(/\s+/g, " ").trim()),
    stands: (at) => void (version = Math.max(version ?? 0, at)),
    now: () => void send(),
  };
}
