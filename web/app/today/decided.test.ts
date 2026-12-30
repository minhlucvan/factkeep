import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { Holding } from "../holding.ts";
import { Decided, type Done } from "./decided.ts";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

function person() {
  const said: string[] = [];
  const asked: string[] = [];
  const holding = new Holding();
  const decided = new Decided(holding, {
    changed: () => undefined,
    left: (id) => void said.push(`left ${id}`),
    done: (id, { choice }) => void said.push(`done ${id} ${choice}`),
    back: (id) => void said.push(`back ${id}`),
    refused: (id, _, why) => void said.push(`refused ${id}: ${String(why)}`),
    takeBack: async (id, undo) => void asked.push(`${id} ${JSON.stringify(undo)}`),
  });
  const yes = (id: string, answer: () => Promise<Done["undo"]> = async () => [{ key: id, decision: 2 }]) =>
    decided.decide(id, id, {
      choice: "yes",
      send: () => {
        asked.push(`send ${id}`);
        return answer();
      },
    });
  return { said, asked, holding, decided, yes, wait: () => vi.advanceTimersByTimeAsync(1_000) };
}

/// Scenario: keyboard: The server refuses
test("nothing is called decided before the server took it, and what it refused is back with the reason", async () => {
  const { said, decided, yes, wait } = person();
  yes("a", () => Promise.reject(new Error("a newer one came")));
  expect(decided.all.get("a")).toEqual({ choice: "yes", isOnItsWay: true });
  await wait();
  expect(said).toEqual(["left a", "refused a: Error: a newer one came"]);
  expect(decided.all.size).toBe(0);
  yes("a");
  await wait();
  expect(said.slice(2)).toEqual(["left a", "done a yes"]);
  expect(decided.all.get("a")).toEqual({ choice: "yes", undo: [{ key: "a", decision: 2 }] });
});

test("what was taken back in time never reaches the server", async () => {
  const { said, asked, decided, yes, wait } = person();
  yes("a");
  await decided.takeBackLast();
  await wait();
  expect([said, asked, decided.all.size]).toEqual([["left a", "back a"], [], 0]);
});

test("the way back is for the last one, also while the server still has it", async () => {
  const { asked, decided, yes, wait } = person();
  yes("a");
  await wait();
  let answer: (undo: Done["undo"]) => void = () => undefined;
  yes("b", () => new Promise((go) => (answer = go)));
  await wait();
  const isBack = decided.takeBackLast();
  await wait();
  expect(asked, "neither the one before it nor nothing").toEqual(["send a", "send b"]);
  answer([{ key: "b", decision: 7 }]);
  await isBack;
  expect(asked.at(-1)).toBe('b [{"key":"b","decision":7}]');
  expect([...decided.all.keys()]).toEqual(["a"]);
});

test("what nobody can take back does not lead to the one before it", async () => {
  const { asked, decided, yes, wait } = person();
  yes("a");
  await wait();
  decided.settled("b", "b", { choice: "said", words: "On Friday" });
  expect(decided.canTakeBack).toBe(false);
  await decided.takeBackLast();
  expect(asked).toEqual(["send a"]);
});
