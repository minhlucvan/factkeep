import { expect, test } from "vitest";

import { settingsShowOf } from "./settings-show.ts";

test("an address opens the part of Settings that it names, and other shows stay as they are", () => {
  expect(settingsShowOf("plugins", null)).toEqual({ part: "plugins" });
  expect(settingsShowOf("vault", null)).toEqual({ part: "vault" });
  expect(settingsShowOf("models", null)).toEqual({ part: "models" });
  expect(settingsShowOf("profiles", null)).toEqual({ part: "profiles" });
  expect(settingsShowOf("profile", "coder")).toEqual({ part: "profiles", profile: "coder" });
  expect(settingsShowOf("profile", null)).toEqual({ part: "profiles" });
  expect(settingsShowOf("trash", null)).toBeUndefined();
  expect(settingsShowOf(null, "coder")).toBeUndefined();
  expect(settingsShowOf("access", null)).toBeUndefined();
});
