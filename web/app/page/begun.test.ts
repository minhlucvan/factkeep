import { expect, test, vi } from "vitest";

import { actOn, beginHere, begunAt, begunIn, letterKey, makeWork, workNow } from "./begun.ts";

const act = (fails = "") =>
  vi.fn(async (path: string, body: { title?: string; for?: string }) => {
    if (path === fails) throw new Error("no");
    if (path === "/v1/do/job.begin") return { task: "sys/tasks/a/job", version: 1, page: { key: "untitled-7", version: 1 } };
    return { line: { key: "sys/tasks/a/job", version: 2, title: "Untitled", for: body.for } };
  });
const makes = (sends: ReturnType<typeof act>, at: string) => makeWork({ act: sends as never }, begunAt(at)!);

test("new work is only in the app until something is written, and is made once", async () => {
  const { key, address } = beginHere({ below: "fairs" });
  expect(begunIn(new URLSearchParams(address.split("?")[1]))).toBe(key);
  expect(address).toContain("&in=fairs");
  expect(begunAt(key)).toMatchObject({ below: "fairs", made: undefined });
  expect(workNow(begunAt(key)!, "people/ana")).toMatchObject({ writing: true, may_give: false, task: { page: "fairs", asked_by: "people/ana", writing: true } });
  const sends = act();
  const [one, two] = await Promise.all([makes(sends, key), makes(sends, key)]);
  expect(one).toBe(two);
  expect(sends.mock.calls.map(([path, body]) => [path, body])).toEqual([["/v1/do/job.begin", { title: "Untitled", writing: true, below: "fairs" }]]);
  // Both addresses are the same page, so what stands on the screen stays there.
  expect([letterKey("untitled-7"), letterKey(key), letterKey("fairs")]).toEqual([key, key, "fairs"]);
  expect(begunAt("untitled-7")).toBe(begunAt(key));
});

test("what does not work the first time is tried again", async () => {
  const { key } = beginHere({});
  await expect(makes(act("/v1/do/job.begin"), key)).rejects.toThrow("no");
  expect((await makes(act(), key)).page.key).toBe("untitled-7");
});

test("work for an agent is for that one from its first letter", async () => {
  const { key } = beginHere({ who: "agents/penna" });
  expect(workNow(begunAt(key)!, "people/ana").task.for).toBe("agents/penna");
  expect((await makes(act(), key)).task.version).toBe(2);
  // The page is there, whether this works or not.
  const { key: other } = beginHere({ who: "agents/penna" });
  expect((await makes(act("/v1/do/task.change"), other)).task.version).toBe(1);
});

test("an address that was loaded anew begins the same empty page", () => {
  expect(begunIn(new URLSearchParams("new=q1w2e3&in=fairs"))).toBe("fairs/untitled-q1w2e3");
  expect(begunAt("fairs/untitled-q1w2e3")).toMatchObject({ below: "fairs", made: undefined });
  expect(begunIn(new URLSearchParams("view=board"))).toBeUndefined();
});

test("the first property makes the work, and what comes next is about the newest", async () => {
  const { key } = beginHere({});
  const sends = act();
  const moved = vi.fn();
  begunAt(key)!.watchers.add(moved);
  await actOn({ act: sends as never }, key, "/v1/do/task.change", { task: "", saw: 0, until: "2027-01-04" }, []);
  await actOn({ act: sends as never }, key, "/v1/do/task.change", { task: "", saw: 0, for: "agents/penna" }, []);
  await actOn({ act: sends as never }, key, "/v1/do/page.set", { key, name: "place", was: null, now: "Larkmoor" }, []);
  expect(sends.mock.calls.map(([, body]) => body).slice(1)).toEqual([
    { task: "sys/tasks/a/job", saw: 1, until: "2027-01-04" },
    { task: "sys/tasks/a/job", saw: 2, for: "agents/penna" },
    { key: "untitled-7", name: "place", was: null, now: "Larkmoor" },
  ]);
  expect(moved).toHaveBeenCalled();
  // Any other page is sent as it is.
  await actOn({ act: sends as never }, "fairs", "/v1/do/page.set", { key: "fairs", saw: 0 }, []);
  expect(sends.mock.lastCall?.[1]).toEqual({ key: "fairs", saw: 0 });
});
