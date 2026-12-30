import { expect, test, vi } from "vitest";

import type { Space } from "../../client/space.ts";
import { Away, Refusal } from "../../client/wire.ts";
import { beginHere, begunAt } from "./begun.ts";
import { putAt, putFile, putsBelow, whyNotPut } from "./put-in.ts";

const NONE = new AbortController().signal;
const tea = (name = "May sales.xlsx") => new File(["tea"], name, { type: "application/x-tea" });

/** A server where these places are taken. */
function server(taken: readonly string[] = [], code = "conflict", me: object = {}) {
  const did: string[] = [];
  const keepFile = vi.fn(async (sha256: string) => void did.push(`bytes ${sha256.length}`));
  const act = vi.fn(async (_: string, { artifacts: [one] }: { artifacts: { key: string; artifact: object }[] }, __: readonly string[]) => {
    did.push(one!.key);
    if (taken.includes(one!.key)) throw new Refusal(409, { code, message: code });
  });
  return { did, act, keepFile, space: { act, keepFile, me, isThere: async () => true } as unknown as Space };
}

/// Scenario: agent-documents: Dropped on a page
test("a file stands below the page with its name, and its bytes came before it", async () => {
  const { did, act, space } = server();
  expect(await putFile(space, tea(), "reports/may", NONE)).toEqual({ key: "reports/may/may-sales-xlsx", title: "May sales.xlsx" });
  expect(did).toEqual(["bytes 64", "reports/may/may-sales-xlsx"]);
  const [path, body] = act.mock.lastCall!;
  expect(path).toBe("/v1/team/push");
  const bytes = { outside: { sha256: expect.stringMatching(/^[0-9a-f]{64}$/), size: 3 } };
  // Without a version that was seen, the server never writes over a page that is there.
  expect(body).toEqual({ artifacts: [{ key: "reports/may/may-sales-xlsx", artifact: { _artifact: { title: "May sales.xlsx", body: { file: { name: "May sales.xlsx", media: "application/x-tea", bytes } } } } }] });
});

test("the same name twice gives two files, and one can tell them apart", async () => {
  const all = ["a/may-sales-xlsx", "a/may-sales-xlsx-2"];
  expect(await putFile(server(all).space, tea(), "a", NONE)).toEqual({ key: "a/may-sales-xlsx-3", title: "May sales.xlsx (3)" });
  const file = server(all);
  await putFile(file.space, tea(), "a", NONE);
  expect(JSON.stringify(file.act.mock.lastCall![1])).toContain('"name":"May sales.xlsx"');
  expect(file.keepFile).toHaveBeenCalledTimes(1);
  // Screenshots all have one name, and people paste many.
  const many = server(["a/image-png", ...Array.from({ length: 60 }, (_, at) => `a/image-png-${at + 2}`)]);
  expect((await putFile(many.space, tea("image.png"), "a", NONE)).key).toMatch(/^a\/image-png-[a-z0-9]{6}$/);
});

test("another no is no taken name, and what was stopped is never written", async () => {
  const no = server(["a/may-sales-xlsx"], "invalid");
  await expect(putFile(no.space, tea(), "a", NONE)).rejects.toThrow("invalid");
  expect(no.act).toHaveBeenCalledTimes(1);
  const stop = new AbortController();
  const { act, keepFile, space } = server();
  keepFile.mockImplementation(async () => (stop.abort(), undefined));
  await expect(putFile(space, tea(), "a", stop.signal)).rejects.toThrow();
  expect(act).not.toHaveBeenCalled();
});

test("a no says why and what to do", async () => {
  const no = (status: number, code: string, message: string) => whyNotPut(new Refusal(status, { code, message }));
  expect(no(413, "too_large", "this is more than 100 MB: send less").says).toBe("It is larger than 100 MB, the most that this server takes. Make it smaller, or split it.");
  expect(no(403, "forbidden", "x")).toEqual({ says: "You have no right to write here. Ask somebody who looks after this space.", isForAll: true });
  expect(no(400, "invalid", "`a/env`: `.env` has the name of a file for keys or logins. Nothing was written: leave that file out").says).toBe("`.env` has the name of a file for keys or logins. Nothing was written: leave that file out.");
  expect(whyNotPut(new Away("x"))).toEqual({ says: "The server did not answer. Put it in again when it is back.", isForAll: true });
  // The server says no to a large file while it still comes, and a browser does not always hear that.
  const broke = server();
  broke.keepFile.mockRejectedValue(new Away("x"));
  const isThere = vi.fn(async () => true);
  const cut: unknown = await putFile({ ...broke.space, isThere } as unknown as Space, tea(), "a", NONE).catch((why: unknown) => why);
  expect(whyNotPut(cut)).toEqual({ says: "The server broke off while it came, so it may be too large. Make it smaller, or try once more.", isForAll: false });
  isThere.mockResolvedValue(false);
  expect(whyNotPut(await putFile({ ...broke.space, isThere } as unknown as Space, tea(), "a", NONE).catch((why: unknown) => why)).isForAll).toBe(true);
  // The answer to the last step is lost, so it may stand there.
  const { act, space } = server();
  act.mockRejectedValue(new Away("x"));
  const why: unknown = await putFile(space, tea(), "a", NONE).catch((why: unknown) => why);
  expect(whyNotPut(why).says).toBe("The server did not answer at the end, so it may be there. Look at the pages in here before you put it in again.");
  // Taken away from the computer meanwhile, or no file at all.
  const gone = { name: "x.pdf", type: "", size: 3, arrayBuffer: () => Promise.reject(new DOMException("x", "NotReadableError")) } as unknown as File;
  expect(whyNotPut(await putFile(space, gone, "a", NONE).catch((why: unknown) => why)).says).toBe("It could not be read from your computer. See whether it is still there.");
});

test("a draft holds no files, because no page can stand below it", () => {
  const { space } = server();
  expect(putsBelow(space, "sys/drafts/1/report")).toBeUndefined();
  expect(putsBelow(space, "reports/may")).toBeDefined();
});

test("a file opens from the moment it stands there, before the server says where links lead", async () => {
  const link = "[[b/may-sales-xlsx|May sales.xlsx]]";
  expect(putAt(link)).toBeUndefined();
  await putsBelow(server().space, "b")!(tea(), NONE);
  expect(putAt(link)).toBe("b/may-sales-xlsx");
  expect(["[[b/other|May sales.xlsx]]", "https://x.test/b/may-sales-xlsx", "[[constructor]]"].map(putAt)).toEqual([undefined, undefined, undefined]);
});

test("a file that is too large is told before it is sent, with the numbers of the server", async () => {
  const MB = 1024 * 1024;
  const sized = (size: number) => Object.defineProperty(tea("film.mov"), "size", { value: size });
  const says = async (size: number, me: object) => {
    const { did, space } = server([], "conflict", me);
    const why = await putFile(space, sized(size), "a", NONE).then(() => undefined, whyNotPut);
    return [why, did.length] as const;
  };
  const most = { largest_file: 64 * MB };
  expect(await says(110 * MB, most)).toEqual([{ says: "It is too large: 110 MB, at most 64 MB. Make it smaller, or split it.", isForAll: false }, 0]);
  // One byte too many never reads as "64 MB, at most 64 MB".
  expect((await says(64 * MB + 1, most))[0]?.says).toContain("64.1 MB, at most 64 MB");
  expect(await says(64 * MB, most)).toEqual([undefined, 2]);
  // An older server does not name it.
  expect(await says(110 * MB, {})).toEqual([undefined, 2]);
});

/// Scenario: work-pages: Left without a word
test("a file is the first thing in new work: that makes the work, and the file lies below its real page", async () => {
  const { key } = beginHere({ below: "fairs" });
  const did: string[] = [];
  const act = vi.fn(async (path: string, body: { artifacts?: { key: string }[] }) => {
    did.push(body.artifacts ? body.artifacts[0]!.key : path);
    return body.artifacts ? {} : { task: "tasks/7", version: 1, page: { key: "fairs/untitled-7", version: 1 } };
  });
  const moved = vi.fn();
  begunAt(key)!.watchers.add(moved);
  const space = { act, keepFile: async () => void did.push("bytes"), me: { largest_file: 5 }, isThere: async () => true } as unknown as Space;

  await expect(putsBelow(space, key)!(new File(["much too large"], "film.mov"), NONE)).rejects.toThrow("too large");
  expect(did, "a file that does not come makes no work").toEqual([]);

  expect(await putsBelow(space, key)!(tea(), NONE)).toEqual({ key: "fairs/untitled-7/may-sales-xlsx", title: "May sales.xlsx" });
  expect(did.at(0)).toBe("bytes");
  expect(did.at(-1)).toBe("fairs/untitled-7/may-sales-xlsx");
  expect(did).toHaveLength(3);
  expect(moved).toHaveBeenCalled();
});
