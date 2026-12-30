import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { COMMANDS } from "./commands.ts";
import { Holding } from "./holding.ts";
import { Keys, type Heard } from "./keys.ts";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

/** A person at Today with some things that wait. Each yes takes the next one. */
function today(waits = 3) {
  const [sent, back, heard]: [string[], string[], Heard["is"][]] = [[], [], []];
  const holding = new Holding();
  const keys = new Keys(COMMANDS, { isMac: true, hasLetters: () => true, holding, tell: ({ is }) => void (is === "can" || is === "done" || heard.push(is)) });
  let next = 0;
  let isWriting = false;
  keys.can("yes", () => {
    const id = `${++next}`;
    if (next > waits) return;
    holding.hold({ send: (isLeaving) => void sent.push(isLeaving ? `${id} leaving` : id), back: () => void back.push(id) });
  });
  keys.can("different", () => void (isWriting = true));
  const press = (key: string, more: Partial<KeyboardEvent> = {}) =>
    keys.hear({ key, code: "", timeStamp: performance.now(), target: { closest: (asked: string) => (isWriting && asked.includes("textarea") ? {} : null) }, getModifierState: () => false, preventDefault: () => undefined, ...more } as unknown as KeyboardEvent);
  const type = (words: string, pause = 100) => {
    for (const letter of words) {
      press(letter);
      vi.advanceTimersByTime(pause);
    }
  };
  return { sent, back, heard, holding, keys, press, type, isWriting: () => isWriting, wait: (time = 1_000) => vi.advanceTimersByTime(time) };
}

/// Scenario: keyboard: A word at the wrong place
test("a word that is typed where no text is decides nothing", () => {
  for (const word of ["why", "yes", "maybe", "every", "why yet"]) {
    const { sent, back, heard, type, wait } = today();
    type(word);
    wait();
    expect(sent, word).toEqual([]);
    // What went from the screen at once is back.
    expect(back, word).toEqual(word === "yes" ? ["1"] : []);
    expect(heard[0], word).toBe(word === "yes" ? "typing" : "nothing");
  }
});

/// Scenario: keyboard: Several in a row
test("a yes that was meant is sent: after a moment, with the next key, or when the page closes", () => {
  const { sent, press, holding, wait } = today();
  press("y");
  expect(sent, "not yet").toEqual([]);
  press("y");
  expect(sent).toEqual(["1"]);
  wait();
  expect(sent).toEqual(["1", "2"]);
  press("y");
  holding.settle(true);
  wait();
  expect(sent).toEqual(["1", "2", "3 leaving"]);
});

test("after a pause a letter is a key again", () => {
  const { sent, press, wait } = today();
  press("w");
  press("y");
  wait(599);
  press("y");
  wait(601);
  press("y");
  wait();
  expect(sent).toEqual(["1"]);
});

/// Scenario: keyboard: A click beside the button, and then words
test("letters after a click that hit nothing are typing, and one alone is still a key", () => {
  const typed = today();
  typed.keys.missed();
  typed.type("no new price yet");
  typed.wait();
  expect([typed.sent, typed.isWriting(), typed.heard[0]]).toEqual([[], false, "typing"]);

  const meant = today();
  meant.keys.missed();
  meant.press("y");
  meant.wait(2_000);
  expect(meant.sent).toEqual(["1"]);

  const hit = today();
  hit.keys.missed();
  hit.keys.hit();
  hit.press("n");
  expect(hit.isWriting()).toBe(true);
});

test("a key whose command only has to wait for its page is no typing", () => {
  const { sent, back, heard, keys, press, wait } = today();
  press("y");
  const end = keys.can("later", undefined);
  press("l");
  expect([sent, back, heard]).toEqual([["1"], [], ["not yet"]]);
  end();
  wait();
  press("l");
  expect(heard).toEqual(["not yet", "nothing"]);
});

/// Scenario: keyboard: A double click on Yes
test("the second half of a double click decides nothing, and a click for the next one does", () => {
  const holding = new Holding();
  const click = (after: number, detail: number) => holding.isTooSoon({ detail, timeStamp: performance.now() + after });
  expect(click(0, 2), "before anything was decided").toBe(false);
  holding.hold({ send: () => undefined, back: () => undefined });
  expect([click(0, 1), click(150, 2), click(399, 1), click(600, 2)]).toEqual([true, true, true, true]);
  expect([click(400, 1), click(2_000, 2)]).toEqual([false, false]);
  // A press of a key on the button is meant for what stands there.
  expect(click(100, 0)).toBe(false);
});
