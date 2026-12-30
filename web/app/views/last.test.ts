import { expect, test } from "vitest";

import type { ShownView } from "../../client/views.ts";
import { Refusal } from "../../client/wire.ts";
import { lastOf } from "./last.ts";

const shown: ShownView = { title: "What to order", at: "2026-12-30T09:00:00Z", show: [{ look: "text", text: "Inside" }] };
const refused = (status: number) => new Refusal(status, { code: "x", message: "x" });
const asking = { value: undefined, why: undefined };

test("while the next answer is on its way the last one stays", () => {
  expect(lastOf(lastOf(undefined, { value: shown, why: undefined }), asking)).toBe(shown);
  // Nobody took it away: the server is only away or busy.
  for (const why of [new TypeError("no answer"), refused(503)]) expect(lastOf(shown, { value: undefined, why })).toBe(shown);
});

test("what somebody may no longer see is forgotten at once, and does not come back at the next turn", () => {
  for (const status of [401, 403, 404]) {
    // The answers keep what they had beside the reason.
    for (const value of [undefined, shown]) {
      const after = lastOf(shown, { value, why: refused(status) });
      expect(after, String(status)).toBeUndefined();
      expect(lastOf(after, asking), "another setting asks anew").toBeUndefined();
    }
  }
});
