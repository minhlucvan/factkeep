import { expect, test, vi } from "vitest";

import { Part } from "./later.tsx";

test("a part of the app is asked for once, and is there from then on", async () => {
  const load = vi.fn(async () => ({ name: "rest" }));
  const part = new Part(load);
  expect(part.here).toBeUndefined();
  const [one, two] = await Promise.all([part.get(), part.get()]);
  expect(one).toBe(two);
  expect(part.here).toEqual({ name: "rest" });
  expect(load).toHaveBeenCalledTimes(1);
});

test("a part that did not come is asked for again", async () => {
  const load = vi.fn<() => Promise<string>>().mockRejectedValueOnce(new Error("away")).mockResolvedValueOnce("here");
  const part = new Part(load);
  await expect(part.get()).rejects.toThrow("away");
  expect(part.here).toBeUndefined();
  await expect(part.get()).resolves.toBe("here");
});
