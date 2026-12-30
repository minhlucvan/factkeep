import { EditorState, TextSelection } from "@tiptap/pm/state";
import { expect, test } from "vitest";

import { Away, Refusal } from "../../../client/wire.ts";
import { isFileLine } from "../../file-line.ts";
import { guard } from "./keys.ts";
import { saysWhy } from "../put-in.ts";
import { filesIn } from "./pasting.ts";
import { putting, Puts, whereIs, type PutFile } from "./putting.ts";
import { found } from "./slash.ts";
import { offersFor } from "./offers.ts";
import { schema, wordsOf } from "./schema.ts";

type Json = { type: string; attrs?: Record<string, unknown>; content?: Json[]; text?: string };
const p = (words = ""): Json => ({ type: "paragraph", ...(words && { content: [{ type: "text", text: words }] }) });
const file = (name: string) => new File(["x"], name);
const folder = (name: string) => ({ files: [file(name)], folders: [name] });

/** A page that someone writes in, without a browser. */
function page(put: PutFile, ...content: Json[]) {
  let state = EditorState.create({ doc: schema.nodeFromJSON({ type: "doc", content }), plugins: [guard, putting] });
  state = state.apply(state.tr.setSelection(TextSelection.atEnd(state.doc)));
  const lines: { words: readonly string[]; isOver: boolean; close: () => void }[] = [];
  const said: string[] = [];
  const view = {
    get state() {
      return state;
    },
    dispatch: (tr: EditorState["tr"]) => {
      state = state.apply(tr);
      state.doc.check();
    },
  };
  const line = (close: () => void) => {
    const mine = { words: [] as readonly string[], isOver: false, close };
    lines.push(mine);
    return { dom: {} as HTMLElement, say: (words: readonly string[], isOver: boolean) => void Object.assign(mine, { words, isOver }) };
  };
  const puts = new Puts(view, saysWhy(put), line, (words) => said.push(words));
  return { puts, view, lines, said, shape: () => state.doc.content.content.map(wordsOf), json: () => state.doc.toJSON() as { content: Json[] } };
}
const there: PutFile = async ({ name }) => ({ key: `a/${name.replace(".", "-")}`, title: name });

/// Scenario: agent-documents: Dropped on a page
test("the page links to a file only when it is there, and on a line of its own", async () => {
  let arrive = () => undefined as void;
  const { puts, view, lines, shape, json } = page(({ name }) => new Promise((done) => (arrive = () => done({ key: "a/may-pdf", title: name }))), p("Tea"), p("Milk"));
  const waits = puts.take({ files: [file("may.pdf")], folders: [] }, 2);
  expect([shape(), lines[0]?.words, whereIs(view.state).length]).toEqual([["Tea", "Milk"], ["Putting in may.pdf…"], 1]);
  // They write on above it meanwhile.
  view.dispatch(view.state.tr.insertText("Green ", 1));
  arrive();
  await waits;
  expect(shape()).toEqual(["Green Tea", "may.pdf", "Milk"]);
  expect(json().content[1]).toEqual({ type: "paragraph", content: [{ type: "mention", attrs: { text: "[[a/may-pdf|may.pdf]]" } }] });
  expect(whereIs(view.state)).toEqual([]);
});

test("several stand there in their order, and an empty line stays below to write in", async () => {
  const { puts, shape, lines } = page(there, p("Tea"), p());
  await puts.take({ files: ["a.pdf", "b.docx", "c.png"].map(file), folders: [] });
  expect(shape()).toEqual(["Tea", "a.pdf", "b.docx", "c.png", ""]);
  expect(lines[0]?.words).toEqual(["Putting in 3 of 3: c.png…"]);
});

test("what does not come says why until someone closes it, and the others come", async () => {
  const { puts, view, lines, shape } = page(async (one, stop) => (one.name === "b.mov" ? Promise.reject(new Refusal(413, { code: "too_large", message: "this is more than 100 MB: send less" })) : there(one, stop)), p("Tea"));
  await puts.take({ files: ["a.pdf", "b.mov", "c.png"].map(file), folders: ["Plans"] });
  expect(shape()).toEqual(["Tea", "a.pdf", "c.png"]);
  expect(lines[0]).toMatchObject({ isOver: true, words: ["Plans is a folder, and a page takes only files. Open it and drop the files in it.", "b.mov is not here. It is larger than 100 MB, the most that this server takes. Make it smaller, or split it."] });
  expect(whereIs(view.state)).toHaveLength(1);
  lines[0]!.close();
  expect(whereIs(view.state)).toEqual([]);
});

test("after a lost connection nobody tries the rest", async () => {
  const tried: string[] = [];
  const { puts, lines, shape } = page(async ({ name }) => (tried.push(name), Promise.reject(new Away("x"))), p("Tea"));
  await puts.take({ files: ["a.pdf", "b.pdf", "c.pdf"].map(file), folders: [] });
  expect([tried, shape()]).toEqual([["a.pdf"], ["Tea"]]);
  expect(lines[0]?.words).toEqual(["a.pdf and 2 more are not here. The server did not answer. Put it in again when it is back."]);
});

test("whoever leaves the page stops it, and is told", async () => {
  const { puts, said, shape } = page((_, stop) => new Promise((_done, no) => stop.addEventListener("abort", () => no(new Error("x")))), p("Tea"));
  const waits = puts.take({ files: ["a.pdf", "b.pdf"].map(file), folders: [] });
  puts.end();
  await waits;
  expect([shape(), said]).toEqual([["Tea"], ["a.pdf and 1 more were not put in, because you left the page first."]]);
  // The last step cannot be stopped.
  let arrive = () => undefined as void;
  const late = page(({ name }) => new Promise((done) => (arrive = () => done({ key: "a/a-pdf", title: name }))), p("Tea"));
  const still = late.puts.take({ files: [file("a.pdf")], folders: [] });
  late.puts.end();
  arrive();
  await still;
  expect([late.shape(), late.said]).toEqual([["Tea"], ["a.pdf lies below the page. You left before the page could link to it."]]);
});

test("it stands below a list or a table, and never above the title", async () => {
  const list: Json = { type: "bulletList", content: [{ type: "listItem", attrs: { done: null }, content: [p("Mint")] }] };
  const { puts, shape } = page(there, list, p("Milk"));
  await puts.take({ files: [file("a.pdf")], folders: [] }, 4);
  expect(shape()).toEqual(["Mint", "a.pdf", "Milk"]);
  const front: Json = { type: "front", attrs: { text: "price: 2" } };
  const top = page(there, front, p("Tea"));
  await top.puts.take({ files: [file("a.pdf")], folders: [] }, 0);
  expect(top.json().content.map(({ type }) => type)).toEqual(["front", "paragraph", "paragraph"]);
  // Whoever deletes all of the text around it still gets the file.
  let arrive = () => undefined as void;
  const gone = page(({ name }) => new Promise((done) => (arrive = () => done({ key: "a", title: name }))), p("Tea"), p("Milk"));
  const waits = gone.puts.take({ files: [file("a.pdf")], folders: [] }, 2);
  gone.view.dispatch(gone.view.state.tr.delete(1, gone.view.state.doc.content.size - 1));
  arrive();
  await waits;
  expect(gone.shape().filter(Boolean)).toEqual(["a.pdf"]);
});

test("words win where a program puts a picture of them beside", () => {
  const given = (all: Record<string, string>, files: File[], isFolder = false) => ({
    types: [...Object.keys(all), ...(files.length ? ["Files"] : [])],
    getData: (type: string) => all[type] ?? "",
    files: files as unknown as FileList,
    items: files.map((one) => ({ kind: "file", getAsFile: () => one, webkitGetAsEntry: () => ({ isDirectory: isFolder }) })) as unknown as DataTransferItemList,
  });
  const one = file("a.png");
  expect(filesIn(given({ "text/plain": "1\t2", "text/html": "<table>" }, [one]))).toBeUndefined();
  // The computer gives the name of a file as words.
  expect(filesIn(given({ "text/plain": "a.png" }, [one]))).toEqual({ files: [one], folders: [] });
  expect(filesIn(given({ "text/html": "<img>" }, [one]))).toEqual({ files: [one], folders: [] });
  expect(filesIn(given({}, [file("Plans")], true))).toEqual({ files: [], folders: folder("Plans").folders });
  expect(filesIn(given({ "text/plain": "Tea" }, []))).toBeUndefined();
});

test("the menu offers a file only where one can stand", () => {
  expect(found("file", offersFor({ onFile: () => undefined }))[0]).toMatchObject({ id: "file", name: "File" });
  expect(found("file", offersFor({})).map(({ id }) => id)).not.toContain("file");
});

test("a link to a file that stands alone looks like a file", () => {
  const line = (text: string): Json => ({ type: "paragraph", content: [{ type: "text", text }] });
  expect(["[[a/may-xlsx|May.xlsx]]", "[[a/x|Plan.PDF (2)]]"].map((one) => isFileLine(line(one)))).toEqual([true, true]);
  expect(isFileLine({ type: "paragraph", content: [{ type: "mention", attrs: { text: "[[a/x|x.docx]]" } }] })).toBe(true);
  for (const one of ["[[a/may|May]]", "See [[a/x|x.pdf]]", "x.pdf", "[[a/x|Version 1.2]]"]) expect(isFileLine(line(one)), one).toBe(false);
});
