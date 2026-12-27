import { expect, test, vi } from "vitest";

import { Refusal } from "../../client/wire.ts";
import { makePolicy } from "./making.ts";

const space = (taken: readonly string[], code = "exists") => {
  const act = vi.fn(async (_: string, body: { key: string }) => {
    if (taken.includes(body.key)) throw new Refusal(409, { code, message: code });
    return { key: body.key, version: 1 };
  });
  return { act, space: { act } as never };
};

test("a policy that is there is never replaced", async () => {
  const { act, space: one } = space(["policies/travel", "policies/travel-2"]);
  expect(await makePolicy(one, "Travel", ["/v1/trust"])).toBe("policies/travel-3");
  expect(act.mock.lastCall).toEqual(["/v1/do/page.save", { key: "policies/travel-3", title: "Travel", text: "" }, ["/v1/trust"]]);
});

test("its address is one that the server takes, and another no is said", async () => {
  expect(await makePolicy(space([]).space, "Đường / Zoë: 50%", [])).toBe("policies/duong-zoe-50");
  expect(await makePolicy(space([]).space, "茶", [])).toBe("policies/page");
  await expect(makePolicy(space(["policies/travel"], "invalid").space, "Travel", [])).rejects.toThrow("invalid");
});
