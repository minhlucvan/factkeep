import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { changeHistory, KeptState } from "./history.ts";

/** A browser that refuses the 101st change within 10 seconds, as Safari does. */
function stage() {
  const times: number[] = [];
  const history = {
    state: { id: "one" } as Record<string, unknown> | null,
    replaceState: vi.fn((state: Record<string, unknown> | null) => {
      if (times.filter((time) => time > Date.now() - 10_000).length >= 100) throw new DOMException("more than 100 times per 10 seconds", "SecurityError");
      times.push(Date.now());
      history.state = state;
    }),
    pushState: vi.fn(),
  };
  vi.stubGlobal("history", history);
  return history;
}

beforeEach(() => void vi.useFakeTimers());
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test("a change that the browser refuses breaks nothing, and says so", () => {
  stage();
  for (let turn = 0; turn < 100; turn++) expect(changeHistory("replaceState", {})).toBe(true);
  expect(changeHistory("replaceState", {})).toBe(false);
});

test("any other fault is still heard", () => {
  stage().replaceState.mockImplementation(() => {
    throw new DOMException("a function in the state", "DataCloneError");
  });
  expect(() => changeHistory("replaceState", {})).toThrow("a function");
});

test("many changes of what is kept are written once, beside what stands there", () => {
  const history = stage();
  const kept = new KeptState();
  for (const tabs of [1, 2, 3]) kept.put({ tabs });
  expect(history.replaceState).not.toHaveBeenCalled();
  vi.advanceTimersByTime(300);
  expect(history.replaceState).toHaveBeenCalledTimes(1);
  expect(history.state).toEqual({ id: "one", tabs: 3 });
});

test("what is kept is written at once when the page is left", () => {
  const history = stage();
  const kept = new KeptState();
  kept.put({ tabs: 1 });
  kept.write();
  expect(history.state).toEqual({ id: "one", tabs: 1 });
  vi.advanceTimersByTime(5_000);
  expect(history.replaceState).toHaveBeenCalledTimes(1);
});

test("what was refused is written later", () => {
  const history = stage();
  for (let turn = 0; turn < 100; turn++) changeHistory("replaceState", history.state);
  const kept = new KeptState();
  kept.put({ tabs: 1 });
  vi.advanceTimersByTime(5_000);
  expect(history.state).toEqual({ id: "one" });
  vi.advanceTimersByTime(7_000);
  expect(history.state).toEqual({ id: "one", tabs: 1 });
});
