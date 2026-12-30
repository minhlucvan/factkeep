import type { Space } from "../../client/space.ts";
import { Away, Refusal } from "../../client/wire.ts";
import { belowOf, placesIn } from "../questions.ts";
import { letters, nameFrom, whyOf } from "../words.ts";
import { begunAt, makeWork, tellMade } from "./begun.ts";

/** So many files of one name get a number. Screenshots all have the same one, and later ones get letters. */
const NUMBERED = 9;
/** As the server counts it. */
const MB = 1024 * 1024;
/** What the server answers if a page is there already, or was there. */
const TAKEN = ["conflict", "exists", "place_taken"];

/** A draft and what the server keeps for itself have no pages below them. */
const mayHoldFiles = (key: string): boolean => !key.startsWith("sys/");

/** The files that were put in here. The server says a moment later where the links of the page lead. */
const made = new Set<string>();
/** Where a link leads that this tab just made for a file. */
export function putAt(link: string): string | undefined {
  const key = /^\[\[([^[\]|]+)/.exec(link)?.[1];
  return key !== undefined && made.has(key) ? key : undefined;
}

/** What a person can do something about, in our words. */
class NotPut extends Error {}

/** Keeps a file of this computer as a page below another one. It stands there wholly or not at all: its bytes come first,
 * and no page has a word of it before. The server looks into it for keys, as for every document. */
export async function putFile(space: Pick<Space, "act" | "keepFile" | "isThere" | "me">, file: File, under: string, stop: AbortSignal): Promise<{ key: string; title: string }> {
  // Only a page with a safe address may do this.
  if (!globalThis.crypto?.subtle) throw new NotPut("This browser takes files only at an address that begins with https. Open Factkeep there.");
  const most = space.me.largest_file;
  // The size of one that is a little too large is not rounded down to what is allowed.
  if (most !== undefined && file.size > most) throw new NotPut(`It is too large: ${Math.ceil((file.size / MB) * 10) / 10} MB, at most ${Math.floor((most / MB) * 10) / 10} MB. Make it smaller, or split it.`);
  const bytes = await file.arrayBuffer().catch(() => {
    throw new NotPut("It could not be read from your computer. See whether it is still there.");
  });
  const sha256 = [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map((byte) => byte.toString(16).padStart(2, "0")).join("");
  try {
    await space.keepFile(sha256, new Blob([bytes]), stop);
  } catch (why) {
    // The server says no to a large file while it still comes, and a browser does not always hear that.
    if (why instanceof Away && !stop.aborted && (await space.isThere())) throw new NotPut("The server broke off while it came, so it may be too large. Make it smaller, or try once more.");
    throw why;
  }
  const body = { file: { name: file.name, media: file.type || "application/octet-stream", bytes: { outside: { sha256, size: bytes.byteLength } } } };
  // New work that nobody wrote in yet has no page on the server. Its first file makes it, and only one that came.
  stop.throwIfAborted();
  const begun = begunAt(under);
  const below = begun ? (await makeWork(space, begun)).page.key : under;
  if (begun) tellMade(begun);
  const first = `${below}/${nameFrom(file.name)}`;
  for (let turn = 1; ; turn++) {
    stop.throwIfAborted();
    const [key, title] = turn === 1 ? [first, file.name] : turn <= NUMBERED ? [`${first}-${turn}`, `${file.name} (${turn})`] : [`${first}-${letters(6)}`, file.name];
    try {
      // Without `saw` the server writes over nothing.
      await space.act("/v1/team/push", { artifacts: [{ key, artifact: { _artifact: { title, body } } }] }, [placesIn(below), belowOf(below)]);
      made.add(key);
      return { key, title };
    } catch (why) {
      if (why instanceof Away) throw new NotPut("The server did not answer at the end, so it may be there. Look at the pages in here before you put it in again.");
      if (!(why instanceof Refusal) || !TAKEN.includes(why.code) || turn > NUMBERED) throw why;
    }
  }
}

type Put = (file: File, stop: AbortSignal) => Promise<{ key: string; title: string }>;
/** The same, and what goes wrong says why in words for the person. The editor is loaded alone and does not know our errors. */
export const saysWhy =
  (put: Put): Put =>
  (file, stop) =>
    put(file, stop).catch((why: unknown) => {
      const { says, isForAll } = whyNotPut(why);
      throw Object.assign(new Error(says), { isForAll });
    });

/** Puts files below this page, if it can hold any. */
export const putsBelow = (space: Pick<Space, "act" | "keepFile" | "isThere" | "me">, key: string): Put | undefined => (mayHoldFiles(key) ? saysWhy((file, stop) => putFile(space, file, key, stop)) : undefined);

/** Why a file did not come, and what to do. `isForAll` says that the next one would not come either. */
export function whyNotPut(why: unknown): { says: string; isForAll: boolean } {
  if (why instanceof Away) return { says: "The server did not answer. Put it in again when it is back.", isForAll: true };
  if (!(why instanceof Refusal)) return { says: whyOf(why), isForAll: false };
  if (why.status === 401 || why.status === 403) return { says: "You have no right to write here. Ask somebody who looks after this space.", isForAll: true };
  const most = /more than (\d+ [KM]B)/.exec(why.message)?.[1];
  if (why.code === "too_large" && most) return { says: `It is larger than ${most}, the most that this server takes. Make it smaller, or split it.`, isForAll: false };
  // The server names the address of the page first, for programs.
  const says = why.message.replace(/^`[^`]*`: /, "");
  return { says: whyOf(new Refusal(why.status, { code: why.code, message: says })), isForAll: false };
}
