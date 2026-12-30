import { afterEach, expect, test, vi } from "vitest";

import type { FrameOnAnswer, FrameReadAnswer } from "./shapes.ts";
import { factkeepOf, ticketIn, type Bridge } from "./frame.ts";
import { Refusal } from "./wire.ts";

const read = (token: string, name: string, first: string): FrameReadAnswer => ({
  view: "views/seed-map",
  version: 1,
  name,
  fields: [{ name: "Bed", type: "words" }],
  rows: [{ page: "beds/north", cells: [{ words: [first] }] }],
  token,
});

afterEach(() => vi.useRealTimers());

test("the ticket comes from the address of the frame, also behind a space", () => {
  expect(ticketIn("/frame/abc123")).toBe("abc123");
  expect(ticketIn("/s/acme/frame/abc123")).toBe("abc123");
  expect(ticketIn("/s/acme/frame/")).toBeUndefined();
  expect(ticketIn("/pages/some-page")).toBeUndefined();
});

test("a frame defines read and on, and no do", async () => {
  const bridge: Bridge = { frameRead: vi.fn(async (_ticket, name) => read("k1", name, "north")), frameOn: vi.fn(async () => ({ name: "beds", token: "k1", changed: false })) };
  const factkeep = factkeepOf("abc", bridge);
  expect(Object.keys(factkeep)).toEqual(["read", "on"]);
  expect("do" in factkeep).toBe(false);
  const answer = await factkeep.read("beds");
  expect(answer).toMatchObject({ name: "beds", token: "k1", version: 1 });
  expect(bridge.frameRead).toHaveBeenCalledWith("abc", "beds");
  // The token of a read is the first one that a watch asks after.
  const seen: string[] = [];
  const end = factkeep.on("beds", (one) => seen.push(one.token));
  await Promise.resolve();
  await Promise.resolve();
  expect(bridge.frameOn).toHaveBeenCalledWith("abc", "beds", "k1");
  end();
});

test("on calls back with the rows when they changed", async () => {
  vi.useFakeTimers();
  const reads: FrameReadAnswer[] = [read("k1", "beds", "north"), read("k2", "beds", "south")];
  const on: FrameOnAnswer[] = [
    { name: "beds", token: "k1", changed: false },
    { name: "beds", token: "k2", changed: true },
    { name: "beds", token: "k2", changed: false },
  ];
  const bridge: Bridge = {
    frameRead: vi.fn(async () => reads.shift() ?? read("k2", "beds", "south")),
    frameOn: vi.fn(async () => on.shift() ?? { name: "beds", token: "k2", changed: false }),
  };
  const factkeep = factkeepOf("abc", bridge, undefined, 10);
  await factkeep.read("beds");
  const seen: string[] = [];
  const end = factkeep.on("beds", (one) => seen.push(one.rows[0]?.cells[0]?.words?.[0] ?? ""));
  await vi.advanceTimersByTimeAsync(0);
  expect(seen).toEqual([]);
  await vi.advanceTimersByTimeAsync(10);
  expect(seen).toEqual(["south"]);
  expect(bridge.frameRead).toHaveBeenCalledTimes(2);
  end();
  vi.clearAllTimers();
});

test("a watch without a read before it gives the rows at once", async () => {
  vi.useFakeTimers();
  const bridge: Bridge = {
    frameRead: vi.fn(async () => read("k1", "beds", "north")),
    frameOn: vi.fn(async () => ({ name: "beds", token: "k1", changed: true })),
  };
  const factkeep = factkeepOf("abc", bridge, undefined, 10);
  const seen: string[] = [];
  const end = factkeep.on("beds", (one) => seen.push(one.token));
  await vi.advanceTimersByTimeAsync(0);
  expect(bridge.frameOn).toHaveBeenCalledWith("abc", "beds", undefined);
  expect(seen).toEqual(["k1"]);
  end();
  vi.clearAllTimers();
});

test("a stopped frame ends its reads and watches", async () => {
  const stopped = new Refusal(403, { code: "stopped", message: "these scripts are not trusted for this version now" });
  const bridge: Bridge = {
    frameRead: vi.fn(async () => { throw stopped; }),
    frameOn: vi.fn(async () => ({ name: "beds", token: "k1", changed: false })),
  };
  const ended = vi.fn();
  const factkeep = factkeepOf("abc", bridge, ended);
  await expect(factkeep.read("beds")).rejects.toThrow(/stopped/);
  expect(ended).toHaveBeenCalledTimes(1);
  await expect(factkeep.read("beds")).rejects.toThrow(/stopped/);
  const end = factkeep.on("beds", () => undefined);
  end();
  expect(bridge.frameRead).toHaveBeenCalledTimes(1);
  expect(bridge.frameOn).not.toHaveBeenCalled();
});

test("a watch ends when its poll is refused as stopped", async () => {
  vi.useFakeTimers();
  const stopped = new Refusal(403, { code: "stopped", message: "these scripts are not trusted for this version now" });
  const bridge: Bridge = {
    frameRead: vi.fn(async () => read("k1", "beds", "north")),
    frameOn: vi.fn(async () => { throw stopped; }),
  };
  const ended = vi.fn();
  const factkeep = factkeepOf("abc", bridge, ended, 10);
  factkeep.on("beds", () => undefined);
  await vi.advanceTimersByTimeAsync(0);
  expect(ended).toHaveBeenCalledTimes(1);
  await vi.advanceTimersByTimeAsync(100);
  expect(bridge.frameOn).toHaveBeenCalledTimes(1);
  vi.clearAllTimers();
});

test("outside a frame nothing is asked, and an error that is not stopped stays an error", async () => {
  const bridge: Bridge = { frameRead: vi.fn(async () => read("k1", "beds", "north")), frameOn: vi.fn(async () => ({ name: "beds", token: "k1", changed: false })) };
  const outside = factkeepOf(undefined, bridge);
  await expect(outside.read("beds")).rejects.toThrow(/not in a frame/);
  outside.on("beds", () => undefined)();
  expect(bridge.frameRead).not.toHaveBeenCalled();
  const bridgeBusy: Bridge = { frameRead: vi.fn(async () => { throw new Refusal(503, { code: "busy", message: "try again" }); }), frameOn: vi.fn(async () => ({ name: "beds", token: "k1", changed: false })) };
  const ended = vi.fn();
  const factkeep = factkeepOf("abc", bridgeBusy, ended);
  await expect(factkeep.read("beds")).rejects.toMatchObject({ status: 503 });
  expect(ended).not.toHaveBeenCalled();
});
