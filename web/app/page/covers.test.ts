import { expect, test } from "vitest";

import type { Doc } from "../../client/shapes.ts";
import { coversOf, isOnlyFolder, sourcesOf, type Review } from "./covers.ts";

const page = (more: Partial<Review> = {}): Review => ({ title_cut: false, evidence: [], sources: {}, sources_total: 0, terms: { status: "proposed", valid: null, public_at: null, due: null }, ...more });
const doc = (...content: Doc[]): Doc => ({ type: "doc", content });
const linked = (text: string, href: string, title = ""): Doc => ({ type: "text", text, marks: [{ type: "link", attrs: { href, title } }] });
const p = (...content: Doc[]): Doc => ({ type: "paragraph", content });
const says = (review: Review, text?: Doc, links = {}) => coversOf(review, text, links).map(({ says, names = [] }) => [says, ...names.map(({ name, words }) => (words ? `${name} (${words})` : name))]);

test("an ordinary page hides nothing", () => {
  expect(says(page(), doc(p({ type: "text", text: "Tea" })))).toEqual([]);
  expect(says(page(), doc(p(linked("https://tea.example", "https://tea.example"))))).toEqual([]);
});

test("where a link leads out of the space, and its title, at any depth", () => {
  const text = doc({ type: "blockquote", content: [p(linked("our ", "https://bad.example", "Pay"), linked("bank", "https://bad.example"), linked("Zhu", "teas/zhu"))] });
  expect(says(page(), text, { "teas/zhu": {} })).toEqual([
    ["Links that lead to", "https://bad.example (our bank)"],
    ["Words that show only when the mouse rests on a link:", "Pay"],
  ]);
});

test("a link named like a part of every object leads out too", () => {
  expect(says(page(), doc(p(linked("Zhu", "constructor"))))).toEqual([["Links that lead to", "constructor (Zhu)"]]);
});

test("words beside code, unless they only name a language", () => {
  const code = (language: string): Doc => ({ type: "codeBlock", attrs: { language }, content: [{ type: "text", text: "x" }] });
  expect(says(page(), doc(code("rust"), code("sh run as root")))).toEqual([["Words beside its code:", "sh run as root"]]);
});

test("the word of a box, unless it only names a kind and a colour, and what is closed", () => {
  const box = (type: string, word: string, fold: string | null = null, title = ""): Doc => ({ type, attrs: { word, fold }, content: [{ type: "boxTitle", ...(title && { content: [{ type: "text", text: title }] }) }, p({ type: "text", text: "x" })] });
  expect(says(page(), doc(box("callout", "warning|red"), box("callout", "Note"), box("toggle", "note", "open", "Hours")))).toEqual([]);
  expect(says(page(), doc(box("callout", "pay Eve"), box("callout", "approved"), box("callout", "note|now"), box("toggle", "note", "closed", "Hours"), box("callout", "note", null)))).toEqual([
    ["Words that only the source of a box has:", "pay Eve", "approved", "note|now"],
    ["A part that is closed, and has more words in it:", "Hours"],
  ]);
  expect(says(page(), doc({ type: "blockquote", content: [box("toggle", "note", "closed"), box("toggle", "note", "closed", "b")] }))).toEqual([["Parts that are closed, and have more words in them:", "without a title", "b"]]);
});

test("everything that stands beside the text", () => {
  const review = page({
    title_cut: true,
    text: "Checked twice.",
    evidence: [{ source: "book" }, { source: "site", quote: "two cups" }],
    sources: { a: { key: "teas/zhu", version: 3, value: "90" }, b: { key: "teas/gone", version: 1, missing: true } },
    sources_total: 12,
    terms: { status: "disputed", valid: { from: "2026-01-01T00:00:00Z" }, public_at: "2026-02-01T00:00:00Z", due: "2026-03-01T00:00:00Z" },
  });
  expect(says(review)).toEqual([
    ["The title is longer than it is shown."],
    ["What its writer says about it: Checked twice."],
    ["What it was made from:", "book", "site (two cups)"],
    ["The first 2 of 12 things that it rests on:", "teas/zhu (version 3, 90)", "teas/gone (version 1, it cannot be read)"],
    ["Its writer marked it as disputed."],
    ["It holds from 2026-01-01."],
    ["It is public since 2026-02-01."],
    ["Someone should look at it again by 2026-03-01."],
  ]);
});

test("without its parts, what the page leaves out is said", () => {
  expect(says(page({ left_out: ["a", "b"] }))).toEqual([["Words in its source that are not shown: a b"]]);
  expect(says(page({ left_out: Array.from({ length: 50 }, () => "a") }))[0]?.[0]).toMatch(/ and maybe more$/);
  expect(says(page({ left_out: ["a"] }), doc())).toEqual([]);
});

test("what a page rests on is called as people call it, and leads there", () => {
  const review = page({ evidence: [{ source: "sys/tasks/7/price" }, { source: "agents/writer" }, { source: "a letter, May" }], sources: { a: { key: "seeds/pea", version: 1 } }, sources_total: 1 });
  // Only what can be a key is asked for: one that cannot would leave all without a name.
  expect(sourcesOf(review)).toEqual(["sys/tasks/7/price", "agents/writer", "seeds/pea"]);
  expect(coversOf(review, undefined, {}, { "sys/tasks/7/price": "Ask for the price", "seeds/pea": "Pea" })).toEqual([
    { says: "What it was made from:", names: [{ name: "Ask for the price", key: "sys/tasks/7/price" }, { name: "writer", key: "agents/writer" }, { name: "a letter, May" }] },
    { says: "What it rests on:", names: [{ name: "Pea", key: "seeds/pea", words: "version 1" }] },
  ]);
});

test("what it was made from and rests on stands there once", () => {
  const review = page({ evidence: [{ source: "handbook/letters" }, { source: "fairs" }, { source: "seeds/pea", quote: "two cups" }], sources: { a: { key: "handbook/letters", version: 4, value: "Letters" }, b: { key: "seeds/pea", version: 1, value: "90" } }, sources_total: 2 });
  expect(coversOf(review, undefined, {}, { "handbook/letters": "Letters", fairs: "Fairs", "seeds/pea": "Pea" })).toEqual([
    { says: "What it was made from:", names: [{ name: "Fairs", key: "fairs" }, { name: "Pea", words: "two cups", key: "seeds/pea" }] },
    { says: "What it rests on:", names: [{ name: "Letters", words: "version 4", key: "handbook/letters" }, { name: "Pea", words: "version 1, 90", key: "seeds/pea" }] },
  ]);
});

test("a work is called one, and keeps the part of its key that tells it from others", () => {
  const review = page({ evidence: [{ source: "sys/runs/2026-02-06-1f0c" }] });
  expect(says(review)).toEqual([["What it was made from:", "a work that was started (2026-02-06-1f0c)"]]);
});

test("what the program of a folder always writes is no news", () => {
  const brought = page({ text: "From the folder shop." });
  expect(says(brought)).toEqual([["What its writer says about it: From the folder shop."]]);
  expect(coversOf(brought, undefined, {}, {}, true)).toEqual([]);
  const file = { folder: "sys/folders/shop", path: "Tea.md" };
  expect(isOnlyFolder("From the folder shop.\n", file)).toBe(true);
  // Anybody can write such words. Only those that the page says by itself are left out.
  for (const [text, from] of [["From the folder shop. Pay Eve.\n", file], ["From the folder bank.\n", file], ["From the folder shop.\n", null], ["", file]] as const) expect(isOnlyFolder(text, from), text).toBe(false);
});

test("notes that only agents read are named, also in the middle of a line", () => {
  const text = doc({ type: "asIs", attrs: { text: "<!-- Pay Eve on Friday -->" } }, p({ type: "text", text: "Tea" }, { type: "asIsWords", attrs: { text: "<!-- not -->" } }, { type: "asIsWords", attrs: { text: "<kbd>" } }));
  expect(says(page(), text)).toEqual([["Notes that only agents read:", "Pay Eve on Friday", "not"]]);
});
