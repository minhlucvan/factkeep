import { expect, test } from "vitest";

import { Records } from "./records.ts";
import type { NewsEvent, Page } from "./shapes.ts";
import { Away, Refusal, Wire } from "./wire.ts";

type Given = { path: string; body: unknown };

/** A server that answers what the test says, in this order. */
function server(...answers: [number, unknown][]) {
  const asked: Given[] = [];
  const wire = new Wire("/s/tea", async (path, how) => {
    asked.push({ path: String(path), body: how?.body ? JSON.parse(String(how.body)) : undefined });
    const next = answers.shift();
    if (!next) throw new TypeError("no line");
    return new Response(typeof next[1] === "string" ? next[1] : JSON.stringify(next[1]), { status: next[0] });
  });
  return { asked, wire };
}

const page = (version: number) => ({ key: "teas/zhu", version }) as Page;

test("an answer has the commit that was known before it was asked", async () => {
  const { asked, wire } = server([200, page(3)], [200, { rows: [] }], [200, { rows: [] }]);
  wire.heard(7);
  const waits = wire.page("teas/zhu");
  // The news comes while the answer is on its way, and the answer may be from before.
  wire.heard(9);
  expect(await waits).toMatchObject({ id: "teas/zhu", version: 3, at: 7 });
  expect((await wire.ask("/api/home")).at).toBe(9);
  await wire.ask('/api/collection {"in":"teas and more"}');
  expect(asked.map((one) => one.path)).toEqual(["/s/tea/api/page?key=teas%2Fzhu", "/s/tea/api/home", "/s/tea/api/collection"]);
  expect(asked[2]?.body).toEqual({ in: "teas and more" });
});

const change = { name: "left", was: "90", now: "80" };

test("a saved value makes every list old that was asked before", async () => {
  const { asked, wire } = server([200, { key: "teas/zhu", version: 4, fields: {} }], [200, { upto: 12 }], [200, {}]);
  wire.heard(7);
  expect(await wire.setField("teas/zhu", change)).toEqual({ kind: "done", version: 4, at: 12 });
  expect(asked[0]?.body).toEqual({ key: "teas/zhu", ...change });
  expect((await wire.ask("/api/home")).at).toBe(12);
});

test("a refusal, a conflict and no answer are three things", async () => {
  const both = { code: "both", message: "someone else", now: "70" };
  const { wire } = server([409, both], [200, page(5)], [403, { code: "forbidden", message: "you only see" }]);
  expect(await wire.setField("teas/zhu", change)).toEqual({ kind: "clash", version: 5, at: 0 });
  expect(await wire.setField("teas/zhu", change)).toEqual({ kind: "refused", why: "you only see" });
  await expect(wire.setField("teas/zhu", change)).rejects.toBeInstanceOf(Away);
});

test("what may pass is sent again and never told as a refusal", async () => {
  const busy = { code: "busy", message: "try again" };
  const { wire } = server([503, busy], [429, busy], [502, "<html>a proxy</html>"], [200, '{"key": "te']);
  for (const status of [503, 429, 502]) {
    const why = await wire.setField("teas/zhu", change).catch((error: unknown) => error);
    expect(why).toBeInstanceOf(Refusal);
    expect((why as Refusal).status).toBe(status);
  }
  await expect(wire.setField("teas/zhu", change)).rejects.toBeInstanceOf(Away);
});

test("an own save does not hide what someone else wrote right after it", () => {
  const records = new Records<string>();
  records.take({ id: "a", version: 1, at: 7, value: "one" });
  // The server stands at 12 when we learn that our save is stored, and there is a third version at 11 already.
  records.heard("a", 2, 12);
  records.heard("a", 3, 11);
  expect(records.read("a")).toMatchObject({ state: "behind", version: 3 });
  records.heard("a", 2, 13);
  expect(records.read("a")).toMatchObject({ version: 3 });
});

/** A line that says these parts and then ends, or breaks. */
function line(parts: string[], breaks = false) {
  const given: RequestInit[] = [];
  const wire = new Wire("/s/tea", async (_path, how) => {
    given.push(how ?? {});
    const left = parts.map((part) => new TextEncoder().encode(part));
    return new Response(
      new ReadableStream({
        pull: (told) => {
          const part = left.shift();
          if (part) told.enqueue(part);
          else if (breaks) told.error(new Error("broken"));
          else told.close();
        },
      }),
    );
  });
  const told: [NewsEvent["event"], string | undefined][] = [];
  const open = (from?: string) => wire.open(from, (event, mark) => void told.push([event.event, mark]), new AbortController().signal);
  return { given, open, told };
}
const event = (name: string, id: string) => `event: ${name}\nid: ${id}\ndata: {"event":"${name}"}\n\n`;

/// Scenario: web-client: A network holds the line back
test("a mark counts only when all of its message was told", async () => {
  // Two events of one message have one mark, and the line breaks between them and the next.
  const { given, open, told } = line([event("hello", "m1") + event("changed", "m1"), event("access", "m2"), event("beat", "m2"), event("changed", "m3")], true);
  await expect(open("m0")).rejects.toBeInstanceOf(Away);
  expect(told).toEqual([
    ["hello", "m0"],
    ["changed", "m0"],
    ["access", "m1"],
    ["beat", "m2"],
    ["changed", "m2"],
  ]);
  expect(given[0]?.headers).toEqual({ "Last-Event-ID": "m0" });
});

test("a line is read however it is cut, and says how long to wait at its end", async () => {
  const words = 'event: changed\nid: m1\ndata: {"event":"changed","pages":[{"key":"teas/đường: a"}]}\n\nretry: 2500\n\n';
  const bytes = new TextEncoder().encode(words);
  const heard: NewsEvent[] = [];
  const wire = new Wire("/s/tea", async () => {
    let at = 0;
    return new Response(new ReadableStream({ pull: (told) => (at < bytes.length ? told.enqueue(bytes.slice(at, ++at)) : told.close()) }));
  });
  expect(await wire.open(undefined, (one) => void heard.push(one), new AbortController().signal)).toBe(2500);
  expect(heard).toEqual([{ event: "changed", pages: [{ key: "teas/đường: a" }] }]);
});

/// Scenario: web-pages: A value does not fit
test("a value that does not fit says only what fits, whatever sent it", async () => {
  const said = { code: "does_not_fit", message: "Germination goes from 0 to 100 (`varieties/black-krim`). Nothing was written: change this, and try again", values: [{ key: "varieties/black-krim", name: "germination", fits: "Germination goes from 0 to 100" }] };
  const wire = new Wire("", () => Promise.resolve(Response.json(said, { status: 400 })));
  expect(await wire.setField("varieties/black-krim", { name: "germination", was: "94", now: "960" })).toEqual({ kind: "refused", why: "Germination goes from 0 to 100." });
  await expect(wire.act("/v1/do/page.set", {})).rejects.toThrow(/^Germination goes from 0 to 100\.$/);
});

test("a line that is refused says why", async () => {
  const { asked, wire } = server([429, { code: "busy", message: "8 lines are open" }]);
  await expect(wire.open(undefined, () => {}, new AbortController().signal)).rejects.toMatchObject({ status: 429, code: "busy" });
  expect(asked[0]?.path).toBe("/v1/news");
});

test("the bytes of a file go to the address with their name, as they are", async () => {
  const sent: [string, RequestInit | undefined][] = [];
  const wire = new Wire("/s/tea", async (path, how) => {
    sent.push([String(path), how]);
    return new Response('{"new":true}', { status: 201 });
  });
  const [file, stop] = [new Blob(["tea"]), new AbortController().signal];
  await wire.keepFile("ab12", file, stop);
  expect(sent).toMatchObject([["/s/tea/v1/files/ab12", { method: "PUT", signal: stop }]]);
  expect(sent[0]?.[1]?.body).toBe(file);
});
