import { expect, test, vi } from "vitest";

import { Refusal } from "../../client/wire.ts";
import { leaving, toldBy } from "./saving.ts";

const LINE = "Germination goes from 0 to 100. Change it, or press Escape.";
const unfit = () => new Refusal(400, { code: "does_not_fit", message: "Germination goes from 0 to 100 (`varieties/black-krim`). Nothing was written: change this, and try again", values: [{ fits: "Germination goes from 0 to 100" }] });
/** The yellow line of the app, and a box in which somebody writes. `takes` is what the server takes. */
function box(takes: (words: string) => boolean) {
  const line = { now: "" };
  const send = vi.fn((words: string) => (takes(words) ? Promise.resolve() : Promise.reject(unfit())));
  const told = toldBy({ say: () => undefined, tell: (words) => (line.now = words), untell: (words) => (line.now === words ? (line.now = "") : undefined) });
  const one = leaving(told);
  return { line, send, save: (words: string, how: "asked" | "left") => one.save(words, how, () => send(words)), leaves: one.leaves };
}

/// Scenario: web-pages: A value does not fit
test("a refusal says what fits and what to do, without an address of the page", async () => {
  const { line, save } = box(() => false);
  expect(await save("960", "asked")).toBe("refused");
  expect(line.now).toBe(LINE);
});

/// Scenario: web-pages: The right value comes after a wrong one
test("the refusal goes with the right value, and with Escape", async () => {
  const right = box((words) => words === "96");
  await right.save("960", "asked");
  expect(await right.save("96", "asked")).toBe("saved");
  expect(right.line.now).toBe("");
  const left = box(() => false);
  await left.save("960", "asked");
  expect(left.leaves()).toBe(true);
  // The keyboard leaves the box once more while it goes away.
  expect(left.leaves()).toBe(false);
  expect(await left.save("961", "left")).toBe("nothing");
  expect(left.line.now).toBe("");
  // What something else said meanwhile stays.
  const { line, save, leaves } = box(() => false);
  await save("960", "asked");
  line.now = "The server does not answer.";
  leaves();
  expect(line.now).toBe("The server does not answer.");
});

/// Scenario: web-pages: A refusal is closed
test("a press elsewhere does not send the same refused value again", async () => {
  const { line, send, save } = box((words) => words === "96");
  await save("960", "asked");
  line.now = "";
  expect(await save("960", "left")).toBe("nothing");
  expect(send).toHaveBeenCalledTimes(1);
  expect(line.now).toBe("");
  // Whoever asks for it once more, or wrote something else, is heard.
  await save("960", "asked");
  expect(send).toHaveBeenCalledTimes(2);
  expect(await save("96", "left")).toBe("saved");
});

test("two at once are one", async () => {
  const { send, save } = box(() => true);
  await Promise.all([save("96", "asked"), save("96", "left")]);
  expect(send).toHaveBeenCalledTimes(1);
});
