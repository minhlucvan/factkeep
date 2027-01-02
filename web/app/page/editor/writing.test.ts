import type { JSONContent } from "@tiptap/core";
import { redo, undo } from "@tiptap/pm/history";
import { EditorState, TextSelection, type Transaction } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { Refusal } from "../../../client/wire.ts";
import { came, cameIn } from "./came.ts";
import type { Left } from "./follow.ts";
import { plugins } from "./keys.ts";
import { schema, wordsOf } from "./schema.ts";
import { Writing, type Stored } from "./writing.ts";

const doc = (words: string): JSONContent => ({
  type: "doc",
  content: words ? words.split("|").map((one) => (one === "---" ? { type: "front", attrs: { text: "price: 2" } } : { type: "paragraph", ...(one && { content: [{ type: "text", text: one }] }) })) : [],
});
const refusal = (status: number, code: string) => new Refusal(status, { code, message: code });
const goesOn = async () => {
  for (let turn = 0; turn < 10; turn++) await Promise.resolve();
};

/** A page on the server, a screen, and a clock that goes on when the test says so. */
function open(words: string, version = 1) {
  const waits: { at: number; run: () => void }[] = [];
  let clock = 0;
  const server = { title: "Tea", loses: false, version, parts: doc(words).content!, sent: [] as { saw: number; left: Left[] }[], refuses: undefined as unknown, holds: undefined as Promise<void> | undefined };
  const now = (): Stored => ({ version: server.version, title: server.title, doc: { type: "doc", content: server.parts } });
  const writing = new Writing(
    now(),
    {
      save: async (saw, left, title) => {
        server.sent.push({ saw, left });
        if (server.holds) await server.holds;
        if (server.refuses) throw server.refuses;
        if (saw !== server.version) throw refusal(409, "both");
        const was = server.parts;
        server.parts = left.map((one) => ("same" in one ? was[one.same]! : one.node)).filter((part) => part.type === "front" || part.content?.length);
        server.version++;
        server.title = title ?? server.title;
        if (server.loses) throw new Error("no answer");
        return now();
      },
      read: async () => now(),
    },
    (wait, run) => void waits.push({ at: clock + wait, run }),
  );
  const show = () => {
    const screen = {
      state: EditorState.create({ schema, doc: writing.doc }),
      composing: false,
      dispatch(tr: Transaction) {
        screen.state = screen.state.apply(tr);
      },
    };
    return { screen, hide: writing.show(screen) };
  };
  const { screen, hide } = show();
  const wait = async (ms: number) => {
    clock += ms;
    for (const one of waits.splice(0).sort((a, b) => a.at - b.at)) one.at <= clock ? one.run() : waits.push(one);
    await goesOn();
  };
  /** The person has these words now, in the part with this number. */
  const write = (at: number, words: string, on = screen) => {
    let from = 0;
    for (let one = 0; one < at; one++) from += on.state.doc.child(one).nodeSize;
    const { tr } = on.state;
    if (words) on.dispatch(tr.insertText(words, from + 1, from + on.state.doc.child(at).nodeSize - 1));
    else on.dispatch(tr.delete(from + 1, from + on.state.doc.child(at).nodeSize - 1));
    writing.changed();
  };
  const other = (words: string) => {
    server.parts = doc(words).content!;
    server.version++;
  };
  const shown = (on = screen) => on.state.doc.content.content.map(wordsOf).join("|");
  const stored = () => schema.nodeFromJSON(now().doc).content.content.map(wordsOf).join("|");
  return { writing, server, screen, hide, show, wait, write, other, now, shown, stored };
}

test("it saves one second after the last key, and only what was touched", async () => {
  const { writing, server, wait, write, stored } = open("a|b");
  write(1, "b1");
  expect(writing.told.is).toBe("waits");
  await wait(900);
  write(1, "b2");
  await wait(900);
  expect(server.sent).toEqual([]);
  await wait(100);
  expect(server.sent).toHaveLength(1);
  expect(server.sent[0]).toMatchObject({ saw: 1, left: [{ same: 0 }, { was: 1 }] });
  expect([stored(), writing.told.is, writing.isSaved]).toEqual(["a|b2", "saved", true]);
  await wait(60_000);
  expect(server.sent).toHaveLength(1);
});

test("what is written during a save is saved after it", async () => {
  const { writing, server, wait, write, stored, shown } = open("a");
  let ends = () => {};
  server.holds = new Promise((done) => (ends = done));
  write(0, "a1");
  await wait(1_000);
  expect(writing.told.is).toBe("sends");
  write(0, "a12");
  await wait(1_000);
  expect(server.sent).toHaveLength(1);
  ends();
  await goesOn();
  expect([server.sent.length, stored(), shown(), writing.told.is]).toEqual([2, "a12", "a12", "saved"]);
});

test("while a letter is put together nothing is saved and nothing is drawn", async () => {
  const { writing, server, screen, wait, write, other, now, shown, stored } = open("a|b");
  screen.composing = true;
  write(0, "đươ");
  other("a|b2");
  writing.heard(now());
  await wait(5_000);
  expect([server.sent.length, shown()]).toEqual([0, "đươ|b"]);
  screen.composing = false;
  write(0, "đường");
  writing.settled();
  await wait(50);
  await wait(1_000);
  expect([stored(), shown(), writing.told.is]).toEqual(["đường|b2", "đường|b2", "saved"]);
});

test("news that came during a letter are drawn right after it", async () => {
  const { writing, screen, wait, other, now, shown } = open("a");
  screen.composing = true;
  other("a|b");
  writing.heard(now());
  expect(shown()).toBe("a");
  screen.composing = false;
  writing.settled();
  await wait(50);
  expect(shown()).toBe("a|b");
});

test("news are drawn at once if nothing was written, and undoing does not take them back", () => {
  const { writing, other, now, shown } = open("a|b");
  other("a|b2|c");
  writing.heard(now());
  expect(shown()).toBe("a|b2|c");
  expect(writing.isSaved).toBe(true);
  writing.heard({ version: 1, title: "Tea", doc: doc("old") });
  expect(shown()).toBe("a|b2|c");
});

test("both changed the same part: it asks, saves nothing meanwhile, and does what the person says", async () => {
  for (const [whose, words] of [["mine", "a1|b"], ["theirs", "a2|b"]] as const) {
    const { writing, server, wait, write, other, shown, stored } = open("a|b");
    write(0, "a1");
    // The news did not come yet. The server says it.
    other("a2|b");
    await wait(1_000);
    const { clash } = writing.told;
    expect([clash?.mine, clash?.theirs].map((parts) => parts?.map(wordsOf))).toEqual([["a1"], ["a2"]]);
    expect(writing.isSaved).toBe(false);
    const { length } = server.sent;
    await wait(60_000);
    writing.now();
    await goesOn();
    expect(server.sent).toHaveLength(length);
    expect(stored()).toBe("a2|b");
    writing.choose(whose);
    await goesOn();
    expect([shown(), stored(), writing.told.is, writing.told.clash]).toEqual([words, words, "saved", undefined]);
  }
});

test("someone else was faster with another part: both stand there, and nobody is asked", async () => {
  const { writing, wait, write, other, shown, stored } = open("a|b");
  write(0, "a1");
  other("a|b2");
  await wait(1_000);
  expect(writing.told.clash).toBeUndefined();
  expect([shown(), stored(), writing.told.is]).toEqual(["a1|b2", "a1|b2", "saved"]);
});

test("without an answer it tries again by itself, also after the login ended", async () => {
  for (const why of [new Error("no way"), refusal(503, "busy"), refusal(401, "no_key")]) {
    const { writing, server, wait, write, stored } = open("a");
    server.refuses = why;
    write(0, "a1");
    await wait(1_000);
    expect([writing.told.is, writing.told.why, writing.isSaved]).toEqual(["away", why, false]);
    await wait(1_000);
    expect(server.sent).toHaveLength(2);
    server.refuses = undefined;
    await wait(2_000);
    expect([stored(), writing.told.is]).toEqual(["a1", "saved"]);
  }
});

test("a no is said, and not asked again until the person writes on", async () => {
  const { writing, server, wait, write, stored } = open("a");
  server.refuses = refusal(400, "invalid");
  write(0, "a1");
  await wait(1_000);
  await wait(60_000);
  expect([server.sent.length, writing.told.is, writing.told.why, writing.isSaved]).toEqual([1, "refused", server.refuses, false]);
  server.refuses = undefined;
  write(0, "a12");
  expect(writing.told.why).toBeUndefined();
  await wait(1_000);
  expect([stored(), writing.told.is]).toEqual(["a12", "saved"]);
});

test("whoever leaves the page saves at once, and finds the words again if that failed", async () => {
  const one = open("a");
  one.write(0, "a1");
  one.hide();
  await goesOn();
  expect(one.stored()).toBe("a1");

  const { writing, server, write, hide, show, wait, shown, stored } = open("a");
  server.refuses = new Error("no way");
  write(0, "a1");
  hide();
  await goesOn();
  const again = show();
  await goesOn();
  expect([shown(again.screen), writing.isSaved]).toEqual(["a1", false]);
  server.refuses = undefined;
  await wait(2_000);
  expect([stored(), writing.isSaved]).toEqual(["a1", true]);
});

test("a new and empty page has room to write, and an empty line is nothing to save", async () => {
  for (const words of ["", "---"]) {
    const { writing, server, wait, write } = open(words, 0);
    expect(writing.doc.lastChild?.type.name).toBe("paragraph");
    writing.now();
    await wait(5_000);
    expect(server.sent).toEqual([]);
    write(words ? 1 : 0, "Tea");
    await wait(1_000);
    expect(server.sent[0]).toMatchObject({ saw: 0, left: words ? [{ same: 0 }, {}] : [{}] });
    expect(writing.told.is).toBe("saved");
    // All is gone again, by someone else.
    writing.heard({ version: 9, title: "Tea", doc: doc(words) });
    expect(writing.doc.lastChild?.type.name).toBe("paragraph");
    expect(writing.isSaved).toBe(true);
  }
});

/// Scenario: web-pages: A line under each heading
test("the lines under the headings are no change, and what is written in one stands below its heading", async () => {
  const heading = (text: string): JSONContent => ({ type: "heading", attrs: { level: 2 }, content: [{ type: "text", text }] });
  const page = new Writing({ version: 1, title: "Tea", doc: { type: "doc", content: [heading("What"), heading("Why")] } }, { save: async () => { throw new Error("nothing was written"); }, read: async () => { throw new Error("no"); } });
  expect(page.doc.content.content.map(wordsOf)).toEqual(["What", "", "Why", ""]);
  expect([page.isSaved, page.unsaved]).toEqual([true, []]);
  // Someone else writes there meanwhile: it takes the place of the empty line.
  page.heard({ version: 2, title: "Tea", doc: { type: "doc", content: [heading("What"), ...doc("green").content!, heading("Why")] } });
  expect(page.doc.content.content.map(wordsOf)).toEqual(["What", "green", "Why", ""]);
  expect(page.isSaved).toBe(true);
});

test("an empty line alone is nothing to save, and the line of someone else still comes in", async () => {
  const { writing, server, screen, wait } = open("a|b");
  screen.dispatch(screen.state.tr.insert(screen.state.doc.content.size, schema.nodes["paragraph"]!.create()));
  writing.changed();
  await wait(5_000);
  expect([server.sent, writing.isSaved]).toEqual([[], true]);
  writing.heard({ version: 2, title: "Tea", doc: doc("a1|b") });
  expect(writing.doc.content.content.map(wordsOf)).toEqual(["a1", "b", ""]);
});

test("after it is forgotten, no word is left and nothing is sent", async () => {
  const { writing, server, write, hide, wait } = open("secret");
  write(0, "more secret");
  writing.forget();
  hide();
  await wait(60_000);
  expect([server.sent.length, writing.doc.textContent, writing.isSaved]).toEqual([0, "", true]);
});

/** A screen with all that answers to keys, and so with an undo of its own. */
function withKeys(words: string) {
  const all = open(words);
  all.screen.state = EditorState.create({ schema, doc: all.screen.state.doc, plugins: [...plugins({ current: undefined }), came] });
  return all;
}
const caret = (screen: { state: EditorState }) => {
  const { $from } = screen.state.selection;
  return `${$from.parent.textBetween(0, $from.parentOffset)}^${$from.parent.textBetween($from.parentOffset, $from.parent.content.size)}`;
};

test("while others change parts above and below, the cursor stays in its word, and the word on the screen", async () => {
  const { writing, screen, wait, write, other, now, shown } = withKeys("a|bread|c");
  write(1, "fresh bread");
  screen.dispatch(screen.state.tr.setSelection(TextSelection.create(screen.state.doc, 3 + 1 + "fresh br".length)));
  expect(caret(screen)).toBe("fresh br^ead");
  other("new|a longer one|bread|");
  writing.heard(now());
  await wait(1_000);
  await wait(1_000);
  expect(shown()).toBe("new|a longer one|fresh bread");
  expect(caret(screen)).toBe("fresh br^ead");
});

test("undo takes back only what this person did, also below what others wrote after it", async () => {
  const { writing, screen, wait, write, other, now, shown, stored } = withKeys("a|b|c");
  write(1, "mine");
  await wait(1_000);
  other("theirs|mine|c|more");
  writing.heard(now());
  await wait(1_000);
  expect(shown()).toBe("theirs|mine|c|more");
  expect(undo(screen.state, (tr) => screen.dispatch(tr))).toBe(true);
  expect(shown()).toBe("theirs|b|c|more");
  expect(undo(screen.state, (tr) => screen.dispatch(tr)), "nothing of the others is left to take back").toBe(false);
  writing.changed();
  await wait(1_000);
  expect(stored()).toBe("theirs|b|c|more");
  redo(screen.state, (tr) => screen.dispatch(tr));
  expect(shown()).toBe("theirs|mine|c|more");
});

test("what came in is marked for a moment, and what this person wrote is not", async () => {
  const { writing, screen, wait, write, other, now } = withKeys("a|b|c|d");
  const marked = () => cameIn(screen.state).map(({ from }) => screen.state.doc.nodeAt(from)?.textContent);
  write(1, "mine");
  await wait(1_000);
  expect(marked(), "the server gave it back, and that is no news").toEqual([]);
  other("first|a|mine|C|d");
  writing.heard(now());
  await wait(1_000);
  expect(marked()).toEqual(["first", "C"]);
  // Writing before them moves them, and does not take the mark away.
  write(1, "aa");
  expect(marked()).toEqual(["first", "C"]);
  await wait(1_500);
  other("first|aa|mine|C|D");
  writing.heard(now());
  expect(marked()).toEqual(["first", "C", "D"]);
  await wait(1_000);
  expect(marked(), "each has its own moment").toEqual(["D"]);
  screen.composing = true;
  await wait(2_000);
  expect(marked(), "nothing is drawn while a letter is put together").toEqual(["D"]);
  screen.composing = false;
  await wait(3_000);
  expect(marked()).toEqual([]);
});

test("a value of another page moves in the text, though the page has no new version", async () => {
  const { server, screen, shown, writing, write, wait, stored } = open("Milk costs 1.20|Tea");
  const read = (): Stored => ({ version: server.version, title: "Tea", doc: { type: "doc", content: server.parts } });
  server.parts = doc("Milk costs 1.50|Tea").content!;
  writing.heard(read());
  expect(shown()).toBe("Milk costs 1.50|Tea");
  expect(writing.isSaved).toBe(true);
  // Whoever writes in that part at this moment is asked nothing: it comes when their words are saved.
  write(0, "Milk costs 1.50 now");
  server.parts = doc("Milk costs 1.70|Tea").content!;
  writing.heard(read());
  expect(writing.told.clash).toBeUndefined();
  expect(shown()).toBe("Milk costs 1.50 now|Tea");
  await wait(1_000);
  expect(stored()).toBe("Milk costs 1.50 now|Tea");
  expect(writing.isSaved).toBe(true);
  expect(screen.state.doc.childCount).toBe(2);
});

/** What another person changes in a part that was written here, without another letter in it. */
const linked = (href: string): JSONContent => ({ type: "paragraph", content: [{ type: "text", text: "Pay here", marks: [{ type: "link", attrs: { href, title: "" } }] }] });
const table = (...cells: string[]): JSONContent => ({
  type: "table",
  content: [{ type: "tableRow", content: cells.map((text) => ({ type: "tableHeader", content: [{ type: "paragraph", content: [{ type: "text", text }] }] })) }],
});
const todo = (done: boolean): JSONContent => ({ type: "bulletList", content: [{ type: "listItem", attrs: { done }, content: [{ type: "paragraph", content: [{ type: "text", text: "Order" }] }] }] });
const heading = (level: number): JSONContent => ({ type: "heading", attrs: { level }, content: [{ type: "text", text: "Tea" }] });
test.each([
  ["a link that leads elsewhere", linked("https://good.example"), linked("https://bad.example")],
  ["a tick", todo(false), todo(true)],
  ["digits in other cells", table("12", "3"), table("1", "23")],
  ["another heading", heading(1), heading(2)],
])("%s is shown, also in a part that I wrote", async (_, mine, theirs) => {
  const { writing, server, screen, wait } = open("a|b");
  const { tr, doc } = screen.state;
  screen.dispatch(tr.replaceWith(doc.child(0).nodeSize, doc.content.size, schema.nodeFromJSON(mine)));
  writing.changed();
  await wait(1_000);
  const shown = () => screen.state.doc.child(1);
  expect([writing.isSaved, server.sent.length]).toEqual([true, 1]);
  const before = shown();
  server.parts = [server.parts[0]!, theirs];
  server.version++;
  writing.heard({ version: server.version, title: "Tea", doc: { type: "doc", content: server.parts } });
  expect(shown().eq(before)).toBe(false);
  expect(shown().eq(schema.nodeFromJSON(theirs))).toBe(true);
  expect([writing.isSaved, writing.version]).toEqual([true, server.version]);
});

test("an answer that got lost makes no part stand twice, also if the person wrote on in it", async () => {
  for (const [before, words, more] of [["a|b", "new", "new and more"], ["a|b", "new", "new"]] as const) {
    const { writing, server, screen, wait, shown, stored } = open(before);
    const { tr, doc: now } = screen.state;
    screen.dispatch(tr.insert(now.child(0).nodeSize, schema.nodes["paragraph"]!.create(null, schema.text(words))));
    writing.changed();
    // The server has it, and nobody hears of that.
    const save = server.sent.length;
    server.loses = true;
    await wait(1_000);
    expect([server.sent.length, stored(), writing.told.is]).toEqual([save + 1, "a|new|b", "away"]);
    server.loses = false;
    const at = screen.state.doc.child(0).nodeSize + 1;
    screen.dispatch(screen.state.tr.insertText(more, at, at + words.length));
    writing.changed();
    // The news of it can come first.
    if (more === "new") writing.heard({ version: server.version, title: "Tea", doc: { type: "doc", content: server.parts } });
    for (let turn = 0; turn < 4; turn++) await wait(2_000);
    expect([shown(), stored(), writing.isSaved]).toEqual([`a|${more}|b`, `a|${more}|b`, true]);
  }
});

test("an answer that got lost and what someone else wrote after it both stay", async () => {
  const { writing, server, wait, write, shown, stored } = open("a|b|c");
  write(0, "mine");
  server.loses = true;
  await wait(1_000);
  server.loses = false;
  server.parts = doc("mine|b|theirs").content!;
  server.version++;
  write(0, "mine now");
  for (let turn = 0; turn < 4; turn++) await wait(2_000);
  expect([shown(), stored(), writing.told.clash]).toEqual(["mine now|b|theirs", "mine now|b|theirs", undefined]);
});

test("two people change the title: whoever was slower is asked, and nothing is saved until then", async () => {
  for (const whose of ["mine", "theirs"] as const) {
    const { writing, server, wait } = open("a");
    writing.entitle("Green tea");
    writing.heard({ version: ++server.version, title: "Black tea", doc: { type: "doc", content: server.parts } });
    expect(writing.told.titles).toEqual({ mine: "Green tea", theirs: "Black tea" });
    server.title = "Black tea";
    await wait(5_000);
    expect([server.sent.length, writing.isSaved]).toEqual([0, false]);
    writing.chooseTitle(whose);
    await wait(1_000);
    expect(writing.told.titles).toBeUndefined();
    expect([writing.told.title, server.title, writing.isSaved]).toEqual([whose === "mine" ? "Green tea" : "Black tea", whose === "mine" ? "Green tea" : "Black tea", true]);
  }
});

test("both gave it the same title, so there is nothing to ask", async () => {
  const { writing, server } = open("a");
  writing.entitle("Green tea");
  writing.heard({ version: ++server.version, title: "Green tea", doc: { type: "doc", content: server.parts } });
  expect([writing.told.titles, writing.isSaved]).toEqual([undefined, true]);
});

test("the parts that are not saved can be told, so that nobody loses them", async () => {
  const { writing, server, wait, write } = open("a|b|c");
  server.refuses = refusal(403, "not_allowed");
  write(1, "mine");
  await wait(1_000);
  expect(writing.unsaved.map(wordsOf)).toEqual(["mine"]);
  server.refuses = undefined;
  write(1, "mine too");
  await wait(1_000);
  expect(writing.unsaved).toEqual([]);
});

test("news that is older than the answer to my save changes nothing, also not the title", async () => {
  const page = (version: number, title: string): Stored => ({ version, title, doc: doc("a") });
  let ends = (_: Stored) => {};
  const writing = new Writing(page(1, "Tea"), { save: () => new Promise((done) => (ends = done)), read: async () => page(3, "Mine") }, () => {});
  writing.entitle("Mine");
  writing.now();
  // The others were faster, and the server put my title in the place of theirs.
  writing.heard(page(2, "Theirs"));
  writing.entitle("Newer");
  ends(page(3, "Mine"));
  await goesOn();
  expect([writing.version, writing.told.title, writing.told.titles]).toEqual([3, "Newer", undefined]);
});

test("that nothing is saved stays said while it tries again, until it is saved or the server says something else", async () => {
  const { writing, server, wait, write } = open("a");
  const troubles: (string | undefined)[] = [];
  writing.watch(() => troubles.push(writing.told.trouble?.is));
  server.refuses = new Error("no answer");
  write(0, "a1");
  await wait(1_000);
  expect(writing.told.trouble?.is).toBe("away");
  troubles.length = 0;
  await wait(60_000);
  write(0, "a12");
  await wait(60_000);
  expect(new Set(troubles)).toEqual(new Set(["away"]));
  server.refuses = undefined;
  await wait(60_000);
  expect([writing.isSaved, writing.told.trouble]).toEqual([true, undefined]);
  server.refuses = refusal(400, "invalid");
  write(0, "a2");
  await wait(1_000);
  write(0, "a3");
  expect([writing.told.is, writing.told.trouble?.is]).toEqual(["waits", "refused"]);
});

test("once the server is back and the person has to choose, nothing says that no answer came", async () => {
  for (const isHeard of [false, true]) {
    const { writing, server, wait, write, other, now } = open("a|b");
    server.refuses = new Error("no answer");
    write(0, "mine");
    await wait(1_000);
    expect(writing.told.trouble?.is).toBe("away");
    server.refuses = undefined;
    other("theirs|b");
    if (isHeard) writing.heard(now());
    else await wait(60_000);
    expect(writing.told.clash).toBeDefined();
    expect(writing.told.trouble).toBeUndefined();
    writing.choose("mine");
    expect(writing.told.trouble).toBeUndefined();
  }
});
