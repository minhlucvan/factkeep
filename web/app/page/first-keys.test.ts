import { expect, test } from "vitest";

import { FirstKeys } from "./first-keys.ts";

type Press = { key: string; metaKey?: boolean; ctrlKey?: boolean; altKey?: boolean; repeat?: boolean };
/** A window that says of each key whether it went on to where the keyboard was. */
function desk() {
  const heard = new Map<string, (event: Event) => void>();
  const where = { addEventListener: (name: string, does: (event: Event) => void) => void heard.set(name, does), removeEventListener: (name: string) => void heard.delete(name) };
  const keys = new FirstKeys(where as unknown as Window);
  const press = (one: Press | string) => {
    let goesOn = true;
    const event = { metaKey: false, ctrlKey: false, altKey: false, repeat: false, isComposing: false, preventDefault: () => (goesOn = false), stopImmediatePropagation: () => undefined, ...(typeof one === "string" ? { key: one } : one) };
    heard.get("keydown")?.(event as unknown as Event);
    return goesOn;
  };
  return { keys, press, write: (words: string) => [...words].map((one) => press(one === "\n" ? "Enter" : one)), touch: () => heard.get("pointerdown")?.({} as Event), heard };
}

/// Scenario: web-pages: Typing at once in a new page
test("what is typed while a page is made is kept for it, and presses no button", () => {
  const { keys, write, heard } = desk();
  expect(write("a")).toEqual([true]);
  keys.keep();
  expect(write("Open day")).toEqual(Array(8).fill(false));
  expect(keys.take()).toEqual({ words: "Open day", isHere: true });
  // From then on each key goes where the keyboard is.
  expect([write("x"), heard.size]).toEqual([[true], 0]);
  expect(keys.take()).toEqual({ words: "", isHere: false });
});

test("a key that takes something away does so, and a line goes on to the text", () => {
  const { keys, write, press } = desk();
  keys.keep();
  // The key that chose the kind may still be down.
  press({ key: "Enter", repeat: true });
  write("Teaa");
  press("Backspace");
  press("Shift");
  write("\nGreen");
  press({ key: "@", ctrlKey: true, altKey: true });
  expect(keys.take()).toEqual({ words: "Tea\nGreen@", isHere: true });
});

test("whoever goes on to something else keeps the keyboard there, and their words are kept too", () => {
  for (const leaves of [{ key: "k", metaKey: true }, { key: "Tab" }, { key: "Escape" }, undefined]) {
    const { keys, write, press, touch } = desk();
    keys.keep();
    write("Tea");
    if (leaves) expect(press(leaves)).toBe(true);
    else touch();
    expect(write("x")).toEqual([true]);
    expect(keys.take()).toEqual({ words: "Tea", isHere: false });
  }
});

test("if no page came, nothing is kept for another one", () => {
  const { keys, write } = desk();
  keys.keep();
  write("Tea");
  keys.drop();
  expect(write("x")).toEqual([true]);
  keys.keep();
  expect(keys.take().words).toBe("");
});
