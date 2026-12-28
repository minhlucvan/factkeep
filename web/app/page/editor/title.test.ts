import type { JSONContent } from "@tiptap/core";
import { EditorState, TextSelection, type Transaction } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { guard, KEYS } from "./keys.ts";
import { schema, wordsOf } from "./schema.ts";
import { asLine, withTitle } from "./title.ts";
import { Writing, type Stored } from "./writing.ts";

const t = (text: string, ...marks: string[]): JSONContent => ({ type: "text", text, ...(marks.length && { marks: marks.map((type) => ({ type })) }) });
const h = (level: number, ...content: JSONContent[]): JSONContent => ({ type: "heading", attrs: { level }, content });
const p = (words: string): JSONContent => ({ type: "paragraph", content: [t(words)] });
const front: JSONContent = { type: "front", attrs: { text: "price: 2" } };
const doc = (...content: JSONContent[]): JSONContent => ({ type: "doc", content });
const shape = (one: JSONContent) => one.content?.map(({ type }) => type);

test("a heading that only says the title again stands there unseen, and goes back as it was", () => {
  for (const [first, title] of [[h(1, t("Green tea")), "Green tea"], [h(3, t("Green ", "bold"), t(" tea")), " Green tea "]] as const) {
    const one = withTitle(doc(front, first, p("Mild")), title);
    expect(shape(one)).toEqual(["front", "titleLine", "paragraph"]);
    expect(wordsOf(schema.nodeFromJSON(one).child(1))).toBe("");
    expect(asLine(one.content![1]!)).toEqual(first);
  }
});

test("what says more than the title is shown", () => {
  const linked: JSONContent = { ...t("Tea"), marks: [{ type: "link", attrs: { href: "https://bad.example" } }] };
  for (const [one, title] of [
    [doc(h(1, t("Tea and more"))), "Tea"],
    [doc(h(1, linked)), "Tea"],
    [doc(h(1, { ...t("Tea"), marks: [{ type: "value", attrs: { cite: 0 } }] })), "Tea"],
    [doc(p("Tea")), "Tea"],
    [doc(p("x"), h(1, t("Tea"))), "Tea"],
    [doc(h(1)), ""],
    [doc(), "Tea"],
  ] as const) {
    expect(withTitle(one, title)).toEqual(one);
  }
});

const goesOn = async () => {
  for (let turn = 0; turn < 10; turn++) await Promise.resolve();
};
function open(...content: JSONContent[]) {
  const server = { version: 1, title: "Tea", content, sent: [] as unknown[], titled: (title: string) => title };
  const now = (): Stored => ({ version: server.version, title: server.title, doc: doc(...server.content) });
  const waits: (() => void)[] = [];
  const writing = new Writing(
    now(),
    {
      save: async (saw, left, title) => {
        server.sent.push({ saw, left, title });
        const was = server.content;
        server.content = left.map((one) => ("same" in one ? was[one.same]! : one.node));
        server.title = server.titled(title ?? server.title);
        server.version++;
        return now();
      },
      read: async () => now(),
    },
    (_, run) => void waits.push(run),
  );
  const screen = {
    state: EditorState.create({ schema, doc: writing.doc, plugins: [guard] }),
    composing: false,
    dispatch(tr: Transaction) {
      screen.state = screen.state.apply(tr);
    },
  };
  writing.show(screen);
  const wait = async () => {
    for (const run of waits.splice(0)) run();
    await goesOn();
  };
  return { writing, server, screen, now, wait };
}

test("a new title is saved together with the heading that says it", async () => {
  const { writing, server, screen, wait } = open(h(1, t("Tea")), p("Mild"));
  writing.entitle("Green tea");
  expect([writing.told.title, writing.told.is, writing.isSaved]).toEqual(["Green tea", "waits", false]);
  await wait();
  expect(server.sent).toEqual([{ saw: 1, left: [{ was: 0, node: h(1, t("Green tea")) }, { same: 1 }], title: "Green tea" }]);
  expect([writing.told.title, writing.isSaved, wordsOf(screen.state.doc)]).toEqual(["Green tea", true, "Mild"]);
  await wait();
  expect(server.sent).toHaveLength(1);
});

test("a page without that heading only gets the title, and an empty title is none", async () => {
  const { writing, server, now, wait } = open(p("Mild"));
  writing.entitle("  ");
  await wait();
  expect(server.sent).toEqual([]);
  writing.entitle("Mint");
  writing.entitle("Tea");
  await wait();
  expect(server.sent, "back at what it was").toEqual([]);
  writing.entitle("Assam");
  Object.assign(server, { version: 2, title: "Assam" });
  writing.heard(now());
  await wait();
  expect(server.sent, "someone else gave it the same one").toEqual([]);
  expect(writing.isSaved).toBe(true);
  writing.entitle("Mint");
  await wait();
  expect(server.sent).toEqual([{ saw: 2, left: [{ same: 0 }], title: "Mint" }]);
});

test("a title that the server writes in another way is sent once", async () => {
  const { writing, server, wait } = open(p("Mild"));
  server.titled = (title) => title.toLowerCase();
  writing.entitle("Mint");
  await wait();
  await wait();
  expect([server.sent.length, writing.told.title, writing.isSaved]).toEqual([1, "mint", true]);
});

// Until 28 December the title of this person won without a word. That loses the other one, so whoever was slower is asked.
test("someone else's title comes in, and this person is asked if they write one too", async () => {
  const { writing, server, now, wait } = open(h(1, t("Tea")), p("Mild"));
  Object.assign(server, { version: 2, title: "Assam", content: [h(1, t("Assam")), p("Mild")] });
  writing.heard(now());
  expect(writing.told.title).toBe("Assam");
  writing.entitle("Mint");
  Object.assign(server, { version: 3, title: "Zhu" });
  writing.heard(now());
  expect([writing.told.title, writing.told.titles]).toEqual(["Mint", { mine: "Mint", theirs: "Zhu" }]);
  await wait();
  expect(server.title).toBe("Zhu");
  writing.chooseTitle("mine");
  await wait();
  expect(server.title).toBe("Mint");
});

test("two give the page a title at once: they are asked about the title, and not about a heading that they do not see", async () => {
  const { writing, server, now, wait } = open(h(1, t("Tea")), p("Mild"));
  writing.entitle("Mint");
  Object.assign(server, { version: 2, title: "Assam", content: [h(1, t("Assam")), p("Strong")] });
  writing.heard(now());
  expect([writing.told.clash, writing.told.titles]).toEqual([undefined, { mine: "Mint", theirs: "Assam" }]);
  writing.chooseTitle("mine");
  await wait();
  expect([server.title, server.content]).toEqual(["Mint", [h(1, t("Mint")), p("Strong")]]);
  expect(writing.isSaved).toBe(true);
});

test("a person cannot take away what they do not see, and nothing goes above it", () => {
  const { screen } = open(front, h(1, t("Tea")), p("Mild"), p("Strong"));
  expect(screen.state.doc.childCount).toBe(4);
  let all = screen.state;
  KEYS["Mod-a"]!(all, (tr) => (all = all.apply(tr)));
  expect(shape(all.applyTransaction(all.tr.deleteSelection()).state.doc.toJSON())).toEqual(["front", "titleLine", "paragraph"]);
  const at = screen.state.doc.child(0).nodeSize + screen.state.doc.child(1).nodeSize;
  const start = screen.state.apply(screen.state.tr.setSelection(TextSelection.create(screen.state.doc, at + 1)));
  let now = start;
  KEYS["Backspace"]!(start, (tr) => (now = now.apply(tr)));
  KEYS["Alt-Shift-ArrowUp"]!(start, (tr) => (now = now.apply(tr)));
  expect(shape(now.doc.toJSON())).toEqual(["front", "titleLine", "paragraph", "paragraph"]);
});
