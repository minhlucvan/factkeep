import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { Heights } from "./heights.ts";

/** A window with one page in it. `grows` is what the browser says when something comes into the page. */
function stage() {
  const box = Object.assign(new EventTarget(), { scrollTop: 0, firstElementChild: {}, scrollTo: () => void (box.scrollTop = 0) });
  let grown: (() => void) | undefined;
  const here = new EventTarget();
  vi.stubGlobal("document", { getElementById: () => box });
  vi.stubGlobal("history", { state: { id: "one", top: 900 } });
  vi.stubGlobal("addEventListener", here.addEventListener.bind(here));
  vi.stubGlobal("removeEventListener", here.removeEventListener.bind(here));
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(tell: () => void) {
        grown = tell;
      }
      observe() {}
      disconnect() {
        grown = undefined;
      }
    },
  );
  /** Something comes in above, and the browser moves the page so that the same rows stay in sight. */
  const grows = () => {
    box.scrollTop += 700;
    grown?.();
  };
  return { box, grows, here };
}

beforeEach(() => void vi.useFakeTimers());
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

test("the way back holds the place while the rest of the page comes, for five seconds", () => {
  const { box, grows } = stage();
  new Heights().back();
  expect(box.scrollTop).toBe(900);
  grows();
  vi.advanceTimersByTime(4_900);
  grows();
  expect(box.scrollTop).toBe(900);
  vi.advanceTimersByTime(200);
  grows();
  expect(box.scrollTop, "nobody waits any more").toBe(1600);
});

// The bar at the side and a link in the page are pressed, and the cursor can come into the text without a key.
test.each(["wheel", "touchmove", "keydown", "pointerdown", "focusin"])("it lets go at once on %s", (name) => {
  const { box, grows, here } = stage();
  new Heights().back();
  here.dispatchEvent(new Event(name));
  box.scrollTop = 100;
  grows();
  expect(box.scrollTop).toBe(800);
});

test("it lets go when a part of the app moves the page", () => {
  const { box, grows } = stage();
  const heights = new Heights();
  heights.back();
  heights.letGo();
  box.scrollTop = 100;
  grows();
  expect(box.scrollTop).toBe(800);
});

test("it lets go when someone opens another page", () => {
  const { box, grows } = stage();
  const heights = new Heights();
  heights.back();
  heights.begin();
  grows();
  expect(box.scrollTop).toBe(700);
});
