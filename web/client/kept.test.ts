import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { areStepsHidden, choose, chosen, hideSteps, secret } from "./kept.ts";

const kept = new Map<string, string>();
beforeEach(() => {
  kept.clear();
  vi.stubGlobal("localStorage", {
    getItem: (name: string) => kept.get(name) ?? null,
    setItem: (name: string, value: string) => void kept.set(name, value),
    removeItem: (name: string) => void kept.delete(name),
  });
});
afterEach(() => vi.unstubAllGlobals());

test("a choice stays, and what is no choice counts as none", () => {
  expect(chosen("look")).toBeUndefined();
  choose("look", "dark");
  expect(chosen("look")).toBe("dark");
  expect([...kept.keys()]).toEqual(["factkeep-look"]);
  kept.set("factkeep-look", "purple");
  expect(chosen("look")).toBeUndefined();
  choose("look", undefined);
  expect(kept.size).toBe(0);
});

test("the sign-in of the pages of today is found", () => {
  expect(secret()).toBeUndefined();
  kept.set("factkeep-secret", "abc");
  expect(secret()).toBe("abc");
});

test("a browser that keeps nothing breaks nothing", () => {
  vi.stubGlobal("localStorage", undefined);
  choose("look", "dark");
  expect([chosen("look"), secret()]).toEqual([undefined, undefined]);
});

test("the first steps of a space stay hidden, also for the pages of today", () => {
  expect(areStepsHidden("/s/tea")).toBe(false);
  hideSteps("/s/tea");
  expect([areStepsHidden("/s/tea"), areStepsHidden("")]).toEqual([true, false]);
  expect([...kept.keys()]).toEqual(["steps hidden /s/tea"]);
});
