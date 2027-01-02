import { expect, test } from "vitest";

import { settingsShowOf } from "./settings-show.ts";

test("an address opens the part of Settings that it names, and other shows stay as they are", () => {
  expect(settingsShowOf("plugins")).toEqual({ part: "plugins" });
  expect(settingsShowOf("vault")).toEqual({ part: "vault" });
  expect(settingsShowOf("models")).toEqual({ part: "models" });
  expect(settingsShowOf("trash")).toBeUndefined();
  expect(settingsShowOf(null)).toBeUndefined();
  expect(settingsShowOf("access")).toBeUndefined();
  // A profile address of 0.5 opens nothing now: there are no profiles.
  expect(settingsShowOf("profiles")).toBeUndefined();
  expect(settingsShowOf("profile")).toBeUndefined();
});
