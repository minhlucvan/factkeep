import { afterEach, expect, test, vi } from "vitest";

import { asksToLeave } from "./leaving.ts";

afterEach(() => vi.unstubAllGlobals());

test("the browser asks before the tab closes, as long as something is not saved", () => {
  const window = new EventTarget();
  vi.stubGlobal("addEventListener", window.addEventListener.bind(window));
  vi.stubGlobal("removeEventListener", window.removeEventListener.bind(window));
  const space = { saved: "all" as "all" | "on its way" | "not all" };
  const ends = asksToLeave(space);
  const isAsked = () => !window.dispatchEvent(new Event("beforeunload", { cancelable: true }));
  expect(isAsked()).toBe(false);
  for (const saved of ["not all", "on its way"] as const) {
    space.saved = saved;
    expect(isAsked(), saved).toBe(true);
  }
  ends();
  expect(isAsked()).toBe(false);
});
