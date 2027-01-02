import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Doc, LeadsTo } from "../../client/shapes.ts";
import { Drawn, hasWords, notesIn, partsOf } from "./text.tsx";

const link = (to: string) => ({ href: to, onOpen: () => undefined });
const words = (text: string, ...marks: NonNullable<Doc["marks"]>): Doc => ({ type: "text", text, marks });
const line = (...content: Doc[]): Doc => ({ type: "paragraph", content });
const drawn = (content: Doc[], links: Record<string, LeadsTo> = {}) => renderToStaticMarkup(<Drawn parts={content} links={links} link={link} />).replace(/^<div class="page-text" data-text="">|<\/div>$/g, "");
const to = (href: string) => ({ type: "link", attrs: { href, title: "" } });
const HILL: LeadsTo = { to: "suppliers/hill", title: "Hill Farm", opens: true, heading: null };

/// Scenario: views: Two pages, two limits
test("where two versions stand beside each other, a view says what each of them sets", () => {
  const part = { type: "part", attrs: { show: "view", to: "/views/low", title: "What is low", kind: null, view: null, whole: false, set: { below: "600" } } };
  const shown = renderToStaticMarkup(<Drawn parts={[part]} links={{}} link={() => ({ href: "", onOpen: () => undefined })} />);
  expect(shown.replaceAll(/<[^>]+>/g, "")).toBe("What is low below: 600");
});

test("the properties and a heading with the title are not said again, and all else is", () => {
  const front: Doc = { type: "front", attrs: { text: "kind: green" } };
  const heading = (...content: Doc[]): Doc => ({ type: "heading", attrs: { level: 1 }, content });
  const doc = (...content: Doc[]): Doc => ({ type: "doc", content });
  expect(partsOf(doc(front, heading(words(" Our  teas ")), line(words("a"))), "Our teas")).toEqual([line(words("a"))]);
  expect(partsOf(doc(heading(words("Other"))), "Our teas")).toHaveLength(1);
  // A link says more than its words.
  expect(partsOf(doc(heading(words("Our teas", to("https://shop.example/")))), "Our teas")).toHaveLength(1);
  expect(hasWords(partsOf(doc(front, heading(words("Our teas"))), "Our teas"))).toBe(false);
  expect(hasWords([line()])).toBe(false);
  expect(hasWords([line(words("a"))])).toBe(true);
});

test("parts and looks", () => {
  expect(drawn([line(words("a", { type: "bold" }, { type: "code" }), { type: "wrap" }, words("b"), { type: "hardBreak" })])).toBe("<p><code><strong>a</strong></code> b<br/></p>");
  expect(drawn([{ type: "orderedList", attrs: { start: 3 }, content: [{ type: "listItem", attrs: { done: null }, content: [line(words("a"))] }] }])).toBe('<ol start="3"><li><p>a</p></li></ol>');
  expect(drawn([{ type: "bulletList", content: [{ type: "listItem", attrs: { done: true }, content: [line(words("a"))] }] }])).toContain('aria-label="Done"');
  expect(drawn([{ type: "asIs", attrs: { text: "<b onclick=x>" } }])).toBe('<pre class="as-is">&lt;b onclick=x&gt;</pre>');
  // What this version of the app does not know is still said.
  expect(drawn([{ type: "later", content: [line(words("a"))] }])).toBe("<div><p>a</p></div>");
});

test("a box, and a part that opens", () => {
  const title: Doc = { type: "boxTitle", content: [words("Hours")] };
  const box = (type: string, attrs: object, ...content: Doc[]): Doc => ({ type, attrs: { word: "note", tone: null, fold: null, ...attrs }, content });
  expect(drawn([box("callout", { word: "warning", tone: "orange" }, title, line(words("a")))])).toBe('<div class="callout tone-orange" role="note" aria-label="Warning"><p><b>Hours</b></p><p>a</p></div>');
  const closed = box("toggle", { fold: "closed" }, title, line(words("a")));
  expect(drawn([closed])).toBe("<details><summary>Hours</summary><p>a</p></details>");
  expect(drawn([box("toggle", { fold: "open" }, title)])).toContain("<details open");
  // Nobody is asked about words that they do not see.
  expect(renderToStaticMarkup(<Drawn parts={[closed]} links={{}} link={link} opensAll />)).toContain("<details open");
  expect(drawn([box("callout", { tone: "x onclick=y" }, line(words("a")))])).toContain('class="callout"');
});

test("only what the server knows and safe addresses are links", () => {
  for (const bad of ["javascript:alert(1)", " javascript:alert(1)", "//evil.example", "constructor", "other.md"]) {
    expect(drawn([line(words("press", to(bad)))]), bad).not.toContain("<a");
  }
  expect(drawn([line(words("press", to("https://shop.example/")))])).toContain('rel="noopener noreferrer"');
  expect(drawn([line(words("press", to("hill.md")))], { "hill.md": HILL })).toContain('<a href="/pages/suppliers/hill" title="Hill Farm">press</a>');
  expect(drawn([line(words("See [[Hill Farm]] and [[None]]"))], { "[[Hill Farm]]": HILL, "[[None]]": { to: null, many: 0 } })).toBe(
    '<p>See <a class="men" href="/pages/suppliers/hill" title="Hill Farm">Hill Farm</a> and <span class="soft">None (no page yet)</span></p>',
  );
});

test("notes that only agents read are counted, and shown as words to whoever wants them", () => {
  const note = (type: string, text: string): Doc => ({ type, attrs: { text } });
  const parts = [note("asIs", "<!-- pay <b>Eve</b> -->"), line(words("a "), note("asIsWords", "<!-- two -->")), note("asIs", "<div><!-- seen --></div>"), { type: "toggle", attrs: { fold: "closed" }, content: [{ type: "boxTitle" }, note("asIs", "<!-- in -->")] }];
  expect(notesIn(parts)).toBe(3);
  const hidden = drawn(parts);
  expect(hidden).not.toMatch(/Eve|two|in --/);
  expect(hidden).toContain("seen");
  const shown = renderToStaticMarkup(<Drawn parts={parts} links={{}} link={link} showsNotes />);
  expect(shown).toContain("&lt;!-- pay &lt;b&gt;Eve");
  expect(shown).toContain('<span class="as-is">&lt;!-- two --&gt;</span>');
  expect(shown, "nobody has to look for it in there").toContain("<details open");
});

test("a value that moved can be pressed by whoever reads, also in a link", () => {
  const value = { cite: 1, key: "products/milk", title: "Milk", name: "Price", was: "3.20", now: "3.40", by: { person: "people/ben" }, at: "2026-03-05T10:00:00Z" };
  const fact = (cite: number) => ({ type: "value", attrs: { cite, shown: "3.40", stored: "3.20" } });
  const shown = (...content: Doc[]) => renderToStaticMarkup(<Drawn parts={[line(...content)]} links={{ "[[Hill]]": HILL }} link={link} values={[value]} />);
  expect(shown(words("3.40", fact(1)))).toMatch(/<button[^>]*class="fact new"[^>]*>3.40<\/button>/);
  // A link cannot hold a button.
  expect(shown(words("3.40", { type: "link", attrs: { href: "https://a.example" } }, fact(1)))).toMatch(/3.40<\/a> <button[^>]*>changed<\/button>/);
  expect(shown(words("3.40", fact(0)))).toContain('<span class="fact"');
});

test("a link that several pages could mean lets a person choose", () => {
  const some: LeadsTo = { to: null, many: 3, name: "Readme" };
  expect(drawn([line(words("[[Readme]]"))], { "[[Readme]]": some })).toContain('<a class="men" href="/pages?find=Readme"');
  const two: LeadsTo = { ...some, many: 2, one_of: [{ key: "teas/a", title: "First", opens: true }, { key: "teas/b", title: "Second", opens: true }] };
  expect(drawn([line(words("[[Readme]]"))], { "[[Readme]]": two })).toMatch(/<button[^>]*aria-haspopup="menu"[^>]*>Readme/);
});

test("the name of a page has the looks that names have in the design, and other links have theirs", () => {
  expect(drawn([line(words("[[Hill]]"))], { "[[Hill]]": HILL })).toContain('<a class="men" href="/pages/suppliers/hill"');
  expect(drawn([line(words("the farm", to("hill.md")))], { "hill.md": HILL })).toContain('<a href="/pages/suppliers/hill"');
});
