import { expect, test } from "vitest";

import type { Spaces } from "../../client/shapes.ts";
import { accountGroups } from "./account.tsx";

const spaces: Spaces["spaces"] = [{ address: "acme", name: "My space", you: "Ana", role: "manage" }];
const names = (groups: ReturnType<typeof accountGroups>) => groups.flatMap((group) => group.items.map((item) => item.name));
const items = (groups: ReturnType<typeof accountGroups>) => groups.flatMap((group) => group.items);

/// Scenario: team-app: The space menu has no key for a person
test("the space menu offers a manager Invite a person and New space, and no key", () => {
  const groups = accountGroups({ role: "manage", workspace: "acme" }, spaces);
  expect(names(groups)).toEqual(["My space", "Settings of this space", "Invite a person", "New space"]);
  const all = items(groups);
  expect(all.some((item) => /key/i.test(item.name) || item.href === "/sign-in")).toBe(false);
  expect(all[0]).toMatchObject({ href: "/s/acme/today", isChosen: true, says: "looks after it" });
});

test("someone who may only read gets Settings and no Invite a person, New space or key", () => {
  const groups = accountGroups({ role: "read", workspace: "acme" }, []);
  expect(names(groups)).toEqual(["Settings of this space"]);
  expect(items(groups).some((item) => /key/i.test(item.name) || item.href === "/sign-in")).toBe(false);
});
