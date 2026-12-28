import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { beside } from "./beside.ts";
import { Both, BothTitles, Trouble } from "./both.tsx";
import { schema } from "./schema.ts";

const text = (words: string, ...marks: object[]) => ({ type: "text", text: words, ...(marks.length && { marks }) });
const node = (json: object) => schema.nodeFromJSON(json);
const p = (...content: object[]) => ({ type: "paragraph", content });
const link = (href: string) => node(p(text("Pay "), text("here", { type: "link", attrs: { href, title: "" } })));
const todo = (done: boolean) => node({ type: "bulletList", content: [{ type: "listItem", attrs: { done }, content: [p(text("Order"))] }] });
const row = (...cells: string[]) => node({ type: "table", content: [{ type: "tableRow", content: cells.map((words) => ({ type: "tableCell", content: [p(text(words))] })) }] });

test.each([
  [link("https://good.example"), link("https://bad.example"), "“here” leads to https://good.example", "“here” leads to https://bad.example"],
  [todo(true), todo(false), "“Order” is ticked", "“Order” is not ticked"],
  [node(p(text("Tea", { type: "bold" }))), node(p(text("Tea"))), "Bold: “Tea”", "Without what the other one has"],
  [node({ type: "heading", attrs: { level: 1 }, content: [text("Tea")] }), node({ type: "heading", attrs: { level: 2 }, content: [text("Tea")] }), "“Tea” is a heading of level 1", "“Tea” is a heading of level 2"],
  [row("12", "3"), row("1", "23"), "A row: 12 | 3", "A row: 1 | 23"],
])("two forms of the same words say what differs", (mine, theirs, ours, others) => {
  expect([beside([mine], [theirs]), beside([theirs], [mine])]).toEqual([[ours], [others]]);
});

test("the choice shows it, and signs that nobody sees have a mark there", () => {
  const drawn = (one: object, two: object) => renderToStaticMarkup(<Both clash={{ mine: [node(one)], theirs: [node(two)] } as unknown as Parameters<typeof Both>[0]["clash"]} onChoose={() => {}} />);
  const a = drawn(link("https://good.example").toJSON(), link("https://bad.example").toJSON());
  expect(a).toContain("https://good.example");
  expect(a).toContain("https://bad.example");
  expect(drawn(p(text("one")), p(text("two")))).not.toContain("The words are the same");
  expect(drawn(p(text("one\u202Eexe")), p(text("two")))).toContain("one\uFFFDexe");
  expect(renderToStaticMarkup(<BothTitles titles={{ mine: "Mint", theirs: "Assam<b>" }} onChoose={() => {}} />)).toContain("Assam&lt;b&gt;");
});

test("after a refused save, the page says when it tries again: with the next words, or once the person has chosen", () => {
  const drawn = (hasToChoose: boolean) => renderToStaticMarkup(<Trouble trouble={{ is: "refused", why: new Error("no") }} hasToChoose={hasToChoose} />);
  expect(drawn(false)).toContain("tries again when you write on");
  expect(drawn(true)).not.toContain("when you write on");
  expect(drawn(true)).toContain("tries again when you have chosen below");
});
