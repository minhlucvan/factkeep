import { expect, test } from "vitest";

import { hearCopies, isOurCopy, wasCopied } from "./copied.ts";

test("a tab knows what it copied, and what another tab did, letter by letter", () => {
  const sent: unknown[] = [];
  const channel = { onmessage: null as BroadcastChannel["onmessage"], postMessage: (data: unknown) => void sent.push(data), close: () => {} };
  expect(isOurCopy("")).toBe(false);
  const ends = hearCopies(() => channel);
  wasCopied("a");
  expect([sent, isOurCopy("a"), isOurCopy("a ")]).toEqual([["a"], true, false]);
  channel.onmessage!.call(channel as unknown as BroadcastChannel, { data: "b" } as MessageEvent);
  expect([isOurCopy("a"), isOurCopy("b")]).toEqual([false, true]);
  ends();
  wasCopied("c");
  expect(sent).toEqual(["a"]);
  // Some browsers refuse such a channel.
  hearCopies(() => { throw new Error("no"); })();
  expect(isOurCopy("c")).toBe(true);
});
