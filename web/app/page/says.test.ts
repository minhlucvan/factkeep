import { expect, test } from "vitest";

import type { Page, Reviewed } from "../../client/shapes.ts";
import { hasSeen, isRead, mayApprove, passageOf, seenOf, sinceYes, standsNow, wordsOf, menuOfYes } from "./says.ts";

const by = (person: string) => ({ person });
const page = (more: Partial<Page> = {}): Page => ({
  key: "teas/zhu", version: 3, newest: 3, title: "Zhu", by: by("people/ana"), at: "2026-12-01T10:00:00Z", trashed: false, writes: true, look: {}, frame: {},
  properties: { list: [], beside: [] }, links: {}, from_file: null, history: [], only_words_of_folder: false,
  standing: "waiting", waits: true, may_approve: true, fields: [], values: [], moved: [], rests_on: [], upto: 9, ...more,
});
const review = (more: Partial<Reviewed> = {}): Reviewed => ({
  key: "teas/zhu", kind: "document", version: 3, latest: 3, title: "Zhu", title_cut: false, shown: "s", standing: "waiting", before: null, decision: null, unchecked: false,
  gone: false, ignored: 0, moved: [], weak: [], cannot_read: [], cannot_read_total: 0, comments: [], comments_hidden: 0,
  by: "people/ana", mark: "m", recorded_at: "", due: null, utc_offset: 0, versions: [], terms: { kind: "asserted", status: "proposed", valid: null, public_at: null, due: null }, evidence: [], sources: {}, sources_total: 0, ...more,
});
const ruling = (more = {}) => ({ mandate: { key: "sys/mandates/new-pages", version: 1 }, given_by: "people/ana", accepted: true, ...more });
const yes = (more = {}) => ({ version: 2, by: "people/ana", at: "2026-12-01T10:00:00Z", words: true, fields: [], look: false, own: false, agents_get: 2, ...more });

test("how a page stands is one thing at a time", () => {
  expect(standsNow(page(), review())).toBe("waits");
  expect(standsNow(page({ approved: yes({ look: true }) }), undefined)).toBe("look again");
  expect(standsNow(page({ approved: yes({ version: 3 }), waits: false }), review({ standing: "approved" }))).toBe("approved");
  expect(standsNow(page({ approved: yes({ own: true }), waits: false }), review())).toBe("own");
  expect(standsNow(page({ standing: "refused", waits: false }), review({ standing: "refused" }))).toBe("refused");
  expect(standsNow(page({ waits: false }), review())).toBe("nothing");
  // An older version and one in the trash say nothing of a yes.
  expect(standsNow(page({ version: 2 }), review())).toBe("nothing");
  // Nobody is told that it waits before it is known what for.
  expect(standsNow(page(), undefined)).toBe("nothing");
});

test("what is not as it was approved stands there once each", () => {
  const value = { cite: 0, key: "teas/hill", title: "Hill", name: "price", was: "2", now: "3", by: null, at: null };
  const all = sinceYes(page({
    approved: yes({ look: true, fields: [{ name: "kind", was: "green", now: null }] }),
    values: [value, { ...value, cite: 1 }, { ...value, cite: 2, key: "teas/lost", title: null, name: null, now: null }],
    moved: [{ key: "teas/hill", version: 4 }, { key: "teas/other", version: 1 }],
  }));
  expect(all).toEqual([
    { of: "Hill", name: "price", was: "2", now: "3", key: "teas/hill" },
    { of: null, key: "teas/lost" },
    { of: null, key: "teas/other", rests: true },
    { name: "kind", was: "green", now: null },
    { text: true },
  ]);
  // The version is another one, and nothing of that shows. It must not look as if nothing changed.
  expect(sinceYes(page({ approved: yes({ look: true, words: false }) }))).toEqual([{ text: false }]);
});

test("nobody says yes to what they did not read, or to what cannot be checked", () => {
  expect(mayApprove(page(), review(), 3, true)).toBe(true);
  expect(mayApprove(page(), review(), 3, false)).toBe(false);
  expect(mayApprove(page({ may_approve: false }), review(), 3, true)).toBe(false);
  for (const wrong of [{ unchecked: true }, { moved: ["teas/hill"] }, { version: 2 }, { gone: true }, { unreadable: "no" }]) expect(mayApprove(page(), review(wrong), 3, true), JSON.stringify(wrong)).toBe(false);
  // What moved directly below it can be shown beside the text, and then the yes covers it.
  const moved = { moved: [{ key: "teas/hill", version: 2 }], below: [{ key: "teas/hill", used: 1, version: 2, was: 1, now: 2, by: by("people/ben"), at: null }] };
  expect(mayApprove(page(moved), review({ moved: ["teas/hill"] }), 3, true)).toBe(true);
  expect(mayApprove(page({ ...moved, key: "sys/drafts/may/1" }), review({ moved: ["teas/hill"] }), 3, true)).toBe(false);
  // The words on the screen are still those of the version before.
  expect(mayApprove(page(), review(), 2, true)).toBe(false);
});

test("a page that someone else changed meanwhile has to be read again, and one's own words not", () => {
  const history = (...all: [version: number, by: object][]) => page({ history: all.map(([version, by]) => ({ version, from: version, by, at: "" })) });
  expect(isRead(history([3, by("people/ana")], [2, by("people/ben")]), 2, "people/ana")).toBe(true);
  expect(isRead(history([3, by("people/ben")], [2, by("people/ana")]), 2, "people/ana")).toBe(false);
  // An agent that writes for a person is not that person.
  expect(isRead(history([3, { person: "people/ana", agent: "agents/writer" }]), 2, "people/ana")).toBe(false);
  expect(isRead(history([3, by("people/ben")]), 3, "people/ana")).toBe(true);
});

test("a comment names its words with a little around them, and never half a sign", () => {
  const blocks = [{ text: "Tea is mild." }, { text: "Tea is strong, and tea is cheap." }, { text: "gone", change: "gone" }];
  expect(passageOf(blocks, "Tea is", "")).toBeUndefined();
  expect(passageOf(blocks, "strong", "Tea is ")).toEqual({ passage: { quote: "strong", before: "Tea is ", after: ", and tea is cheap." } });
  // The same words stand three times, and what stands before them says which are meant.
  expect(passageOf(blocks, "is", "and tea ")).toEqual({ passage: { quote: "is", before: "Tea is strong, and tea ", after: " cheap." } });
  expect(passageOf(blocks, "gone", "")).toBeUndefined();
  expect(passageOf(blocks, "", "")).toBeUndefined();
  const long = `${"a".repeat(8)}\u{1F375}${"b".repeat(31)}x${"c".repeat(31)}\u{1F375}`;
  const { passage } = passageOf([{ text: long }], "x", "") as { passage: { before: string; after: string } };
  expect(() => encodeURIComponent(passage.before) + encodeURIComponent(passage.after)).not.toThrow();
});

test("a person reads the reasons of a no, and no inner address", () => {
  const said = (act: "approve" | "refuse", words: string) => wordsOf({ act, words, version: 1, by: "people/ana", recorded_at: "" });
  const forAgents = "Refused. The open comments below `sys/reviews/teas/zhu` say what is wrong.";
  expect([said("refuse", forAgents), said("refuse", "It is mild."), said("approve", ""), said("refuse", `${forAgents} And more.`)]).toEqual([undefined, "It is mild.", undefined, `${forAgents} And more.`]);
});

test("what a mandate accepted is apart from what a person approved", () => {
  const accepted = page({ standing: "accepted", accepted: ruling(), waits: false });
  expect(standsNow(accepted, undefined)).toBe("accepted");
  // An older yes says nothing of this version, and a page that a person has to look at says so first.
  expect(standsNow({ ...accepted, approved: yes() }, review())).toBe("accepted");
  expect(standsNow({ ...accepted, approved: yes({ look: true }) }, review())).toBe("look again");
  expect(standsNow({ ...accepted, version: 2 }, review())).toBe("nothing");
});

test("nobody says that a page is still right for what came while they looked at it", () => {
  const one = (version: number, person = "people/ben") => ({ version, from: version, by: by(person), at: "2026-12-01T10:00:00Z" });
  const milk = (version: number) => [{ key: "prices/milk", version }];
  const now = page({ moved: milk(2), history: [one(3)] });
  expect(hasSeen(now, seenOf(now), "people/ana")).toBe(true);
  expect(hasSeen(page({ moved: milk(3), history: [one(3)] }), seenOf(now), "people/ana")).toBe(false);
  expect(hasSeen(page({ version: 4, moved: milk(2), history: [one(4), one(3)] }), seenOf(now), "people/ana")).toBe(false);
  expect(hasSeen(page({ version: 4, moved: milk(2), history: [one(4, "people/ana"), one(3)] }), seenOf(now), "people/ana")).toBe(true);
});

/// Scenario: page-editing: Nothing waits
test("a yes that nobody asks for is one press away, and so is taking one back", () => {
  const page = (more: object) => ({ key: "teas/zhu", version: 2, newest: 2, trashed: false, history: [], ...more }) as unknown as Page;
  const review = { version: 2 } as Reviewed;
  const names = (one: Page, decides = true, me = "people/ana") => menuOfYes(one, review, decides, me).map(({ name }) => name);
  const yes = { version: 2, by: "people/ana" };
  expect(names(page({}))).toEqual(["Say yes to this page"]);
  expect(names(page({ standing: "refused" }))).toEqual(["Say yes to this page"]);
  expect(names(page({ approved: yes }))).toEqual(["Take back my yes"]);
  expect(names(page({ approved: yes }), true, "people/ben")).toEqual(["Take back the yes"]);
  expect(names(page({ waits: true })), "the yellow line has it").toEqual([]);
  expect(names(page({}), false)).toEqual([]);
  expect(menuOfYes(page({}), undefined, true, "people/ana"), "nobody knows yet how it stands").toEqual([]);
  const says = (key: string) => menuOfYes(page({ key, approved: yes }), review, true, "people/ana")[0]?.says;
  expect(says("policies/travel")).toBe("Agents stop working by it");
  expect(says("teas/zhu"), "agents read this page with a yes or without").not.toContain("Agents");
});
