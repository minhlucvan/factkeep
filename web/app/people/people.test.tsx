import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { type Going, GoingContext } from "../using.tsx";
import type { One } from "./everyone.ts";
import { Standing } from "./people.tsx";

test("an agent is here only while something was heard of it, and else one reads when that was", () => {
  const stands = (seconds: number, more: object = {}) => {
    const heard_at = new Date(Date.now() - seconds * 1000).toISOString();
    const one = { name: "agents/writer", line: { agent: "agents/writer", approved: 1, seat: { place: "writes", window: true, tools: {} }, stands: "team", quiet: false, heard_at, ...more } } as One;
    return renderToStaticMarkup(<GoingContext value={{} as Going}><Standing one={one} hasAdmin /></GoingContext>).replace(/<[^>]*>/g, "");
  };
  expect(stands(10)).toBe("Here, nothing to do");
  // It asks at least every 100 seconds, and the server writes that down once a minute.
  expect(stands(160)).toBe("Here, nothing to do");
  expect(stands(12 * 60 + 5)).toBe("Last here 12 min ago");
  expect(stands(30 * 3600, { quiet: true })).toMatch(/^Away since /);
});
