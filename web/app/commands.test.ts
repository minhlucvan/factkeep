import { expect, test } from "vitest";

import { clashes, COMMANDS, type Command } from "./commands.ts";
import { Holding } from "./holding.ts";
import { Keys } from "./keys.ts";

const one = (id: string, keys: string[], where: Command["where"] = "everywhere"): Command => ({ id, name: id, keys, where });

/// Scenario: keyboard: Two commands want one key
test("two commands that hold at one place have no key in common, and none begins with the key of another", () => {
  expect(clashes(COMMANDS)).toEqual([]);
  expect(clashes([one("a", ["x"]), one("b", ["x"], "today")])).toEqual(["`a` and `b` both have `x`"]);
  expect(clashes([one("a", ["x"], "graph"), one("b", ["x"], "today")])).toEqual([]);
  expect(clashes([one("a", ["g"], "today"), one("b", ["g t"])])).toEqual(["`g` of `a` begins `g t` of `b`"]);
  expect(clashes([one("a", ["g p"]), one("b", ["g t"])])).toEqual([]);
  expect(clashes([one("a", ["x"]), one("a", ["y"])])).toEqual(["two are called `a`"]);
});

type Press = Partial<Pick<KeyboardEvent, "code" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey" | "repeat" | "isComposing" | "defaultPrevented" | "keyCode">> & { on?: string; altGraph?: boolean };

/** Presses a key, as on something that lies in `on`. Gives what ran, and whether the browser still has the key. */
function pressed(key: string, { on, altGraph = false, ...more }: Press = {}, { isMac = true, hasLetters = true, taken = COMMANDS } = {}) {
  const ran: string[] = [];
  const keys = new Keys(taken, { isMac, hasLetters: () => hasLetters, holding: new Holding(), tell: () => undefined });
  for (const { id } of taken) keys.can(id, () => void ran.push(id));
  let isLeft = true;
  const target = { closest: (asked: string) => (on !== undefined && asked.split(", ").includes(on) ? {} : null) };
  keys.hear({ key, code: "", timeStamp: 0, metaKey: false, ctrlKey: false, altKey: false, shiftKey: false, repeat: false, isComposing: false, defaultPrevented: false, keyCode: 0, ...more, target, getModifierState: (name: string) => name === "AltGraph" && altGraph, preventDefault: () => (isLeft = false) } as unknown as KeyboardEvent);
  return [ran.join(), isLeft];
}
const NOTHING = ["", true];

test("a key does what the list says, and any other one is left to the browser", () => {
  expect(pressed("k", { metaKey: true })).toEqual(["find", false]);
  expect(pressed("\\", { metaKey: true, altKey: true, shiftKey: true }), "as on a German keyboard").toEqual(["side", false]);
  expect(pressed("?", { shiftKey: true })).toEqual(["keys", false]);
  expect(pressed("y")).toEqual(["yes", false]);
  expect(pressed("Y", { shiftKey: true })).toEqual(["yes", false]);
  expect(pressed("b")).toEqual(["different", false]);
  // Whoever writes a page of work hands it over without the mouse.
  expect(pressed("Enter", { metaKey: true, on: "[contenteditable]" })).toEqual(["give", false]);
  expect(pressed("Escape")).toEqual(["graph-back", false]);
  for (const key of ["q", "Tab", " ", "Enter"]) expect(pressed(key), key).toEqual(NOTHING);
  for (const key of ["t", "w", "n", "l", "r", "1", "y", "z"]) expect(pressed(key, { metaKey: true }), key).toEqual(NOTHING);
  for (const more of [{ shiftKey: true }, { altKey: true }]) expect(pressed("k", { metaKey: true, ...more })).toEqual(NOTHING);
  expect(pressed("y", { altKey: true })).toEqual(NOTHING);
});

test("a letter with Control is the system's on a Mac, and ours elsewhere", () => {
  expect(pressed("k", { ctrlKey: true })).toEqual(NOTHING);
  expect(pressed("k", { ctrlKey: true }, { isMac: false })).toEqual(["find", false]);
  expect(pressed("k", { metaKey: true }, { isMac: false })).toEqual(NOTHING);
  // AltGr writes a sign there, and says that Control is down.
  expect(pressed("\\", { ctrlKey: true, altKey: true, altGraph: true }, { isMac: false })).toEqual(NOTHING);
});

/// Scenario: keyboard: A word in Vietnamese
test("whoever writes, puts a letter together, or has something open only does that", () => {
  for (const on of ["input", "textarea", "select", "[contenteditable]", "[role=dialog]", "[role=menu]"]) for (const key of ["y", "?", "/"]) expect(pressed(key, { on }), `${key} on ${on}`).toEqual(NOTHING);
  for (const more of [{ isComposing: true }, { keyCode: 229 }]) for (const key of ["y", "Escape"]) expect(pressed(key, more)).toEqual(NOTHING);
  expect(pressed("Process", { code: "KeyY" })).toEqual(NOTHING);
  expect(pressed("đ", { code: "KeyD" })).toEqual(NOTHING);
  expect(pressed("y", { defaultPrevented: true })).toEqual(NOTHING);
  // These write nothing, and close what they opened.
  for (const on of ["[contenteditable]", "[role=dialog]"]) expect(pressed("k", { metaKey: true, on })).toEqual(["find", false]);
  expect(pressed("Escape", { on: "[role=dialog]" })).toEqual(NOTHING);
  expect(pressed("Escape", { on: "input" })).toEqual(["graph-back", false]);
});

test("without Latin letters on the keyboard, the place of the key counts", () => {
  expect(pressed("υ", { code: "KeyY" })).toEqual(["yes", false]);
  expect(pressed("л", { code: "KeyK", metaKey: true })).toEqual(["find", false]);
  // Here Z and Y stand at other places, and the letter is what one reads on it.
  expect(pressed("y", { code: "KeyZ" })).toEqual(["yes", false]);
});

/// Scenario: keyboard: Letters are off
test("whoever turned single letters off has all other keys", () => {
  for (const key of ["y", "?", "/"]) expect(pressed(key, {}, { hasLetters: false }), key).toEqual(NOTHING);
  expect(pressed("k", { metaKey: true }, { hasLetters: false })).toEqual(["find", false]);
  expect(pressed("Escape", {}, { hasLetters: false })).toEqual(["graph-back", false]);
});

/// Scenario: keyboard: The key for the yes is held down
test("a held key counts once, and the browser does not get the rest of it", () => {
  expect(pressed("y", { repeat: true })).toEqual(["", false]);
  expect(pressed("k", { metaKey: true, repeat: true })).toEqual(["", false]);
});

test("a command is there as long as what is on the screen can do it", () => {
  const ran: string[] = [];
  const keys = new Keys(COMMANDS, { isMac: true, hasLetters: () => true, holding: new Holding(), tell: () => undefined });
  let time = 0;
  const press = () => keys.hear({ key: "y", timeStamp: (time += 1_000), target: null, getModifierState: () => false, preventDefault: () => undefined } as unknown as KeyboardEvent);
  press();
  const first = keys.can("yes", () => void ran.push("first"));
  const second = keys.can("yes", () => void ran.push("second"));
  press();
  second();
  press();
  first();
  press();
  expect(ran).toEqual(["second", "first"]);
  expect(() => keys.can("fly", () => undefined)).toThrow("`fly` is not in web/app/commands.json");
});
