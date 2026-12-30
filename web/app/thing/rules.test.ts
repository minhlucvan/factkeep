import { expect, test } from "vitest";

import type { Block, Mark, Reviewed } from "../../client/shapes.ts";
import { placeName } from "../words.ts";
import { askedOf, besideFile, changesOf, fileNamed, filesOf, mayDecide, meansOf, nameOfThing, officeSays, ownLine, strangeIn, tipsBeside, withoutTitle, type FolderRule } from "./rules.ts";

const review = (own: Partial<Reviewed>) => ({ key: "prices/milk", kind: "fact", version: 2, latest: 2, title: null, standing: "waiting", moved: [], gone: false, unchecked: false, ...own }) as Reviewed;

/** Scenario: web-frame: A stored value is called by its words */
test("a value without a title is called by its own words, and by its address only without any", () => {
  expect(nameOfThing(review({ text: "Germination of Black Krim, in percent\n\nMeasured twice." }))).toBe("Germination of Black Krim, in percent");
  expect(nameOfThing(review({ text: " " }))).toBe("Milk");
  expect(nameOfThing(review({ key: "agents/reporter", kind: "folder", title: "reporter" }))).toBe("The handbook of reporter");
  expect(nameOfThing(review({ key: "sys/folders/larkmoor" }))).toBe("The folder larkmoor");
  // An address that the program made for itself is no name.
  expect(nameOfThing(review({ key: "sys/runs/8f3a" }))).toBe("A work");
});

/** Scenario: web-frame: An older version is only read */
test("a tip has a way back to its neighbours, and is not called by its brackets", () => {
  expect(tipsBeside("prices/tips/ask")).toBe("/tips?scope=prices");
  expect(tipsBeside("tips/ask")).toBe("/tips");
  for (const other of ["prices/tips", "prices/tips/ask/more", "prices/ask"]) expect(tipsBeside(other)).toBeUndefined();
  expect(nameOfThing({ key: "prices/tips/ask-first", title: null, text: '{"_tip":{"title":"Ask"}}', blocks: [] })).toBe(placeName("ask-first"));
});

test("only the newest version can be decided on, by whoever may, and only if all below it can be read", () => {
  expect(mayDecide(review({}), "approve")).toBe(true);
  expect(mayDecide(review({}), "work")).toBe(false);
  expect(mayDecide(review({ version: 1 }), "manage")).toBe(false);
  expect(mayDecide(review({ gone: true }), "manage")).toBe(false);
  expect(mayDecide(review({ unreadable: "it is damaged" }), "manage")).toBe(false);
  // Two things have a yes of their own: a draft in Today, and a mandate on its page.
  expect(mayDecide(review({ key: "sys/drafts/t1/1" }), "manage")).toBe(false);
  expect(mayDecide(review({ key: "mandates/tea-prices" }), "manage")).toBe(false);
});

/** Scenario: web-frame: All files of a handbook */
test("the handbook comes first, then its rights, and each file says whether it changed", () => {
  const table = { shape: "table", text: "", marks: [], heading: null, columns: ["File", "Bytes"], rows: [["a.md", "1"], ["agent.toml", "2"], ["AGENTS.md", "3"], ["new.md", "4"]], cells: [[2, 1, "9"]], new_rows: [3], gone_rows: [["old.md", "5"]] } as unknown as Block;
  expect(filesOf(review({ kind: "folder", blocks: [table] }))).toEqual({
    all: [{ path: "AGENTS.md", change: "changed" }, { path: "agent.toml" }, { path: "a.md" }, { path: "new.md", change: "new" }],
    gone: ["old.md"],
  });
  expect(filesOf(review({ kind: "folder" }))).toEqual({ all: [], gone: [] });
});

test("nobody hears that a change cannot be marked while its mark stands there", () => {
  const cannot = "the two versions differ in a way that this page cannot mark";
  const file = (only_bytes?: boolean) => review({ not_compared: cannot, file: { name: "may.xlsx", media: "", size: 1, ...(only_bytes && { only_bytes }) } });
  expect(besideFile(file(true), true).not_compared).toBeNull();
  expect(besideFile(file(true), false).not_compared).toBe(cannot);
  // Its name changed too, and no mark in the file says that.
  expect(besideFile(file(), true).not_compared).toBe(cannot);
});

test("an address says which version, since which one, and how", () => {
  const asked = (words: string) => askedOf(new URLSearchParams(words));
  expect(asked("v=3&since=1&side=1")).toEqual({ version: 3, since: 1, isBeside: true, isStored: false });
  expect(asked("v=x&since=-2")).toEqual({ isBeside: false, isStored: false });
  expect(asked("v=3&stored=1")).toEqual({ version: 3, isBeside: false, isStored: true });
});

/** Scenario: web-frame: A stored value is called by its words */
test("a value has its words for a name, wherever the server puts them", () => {
  const blocks = [{ shape: "paragraph", n: 0, text: "Germination of Black Krim, in percent" }] as unknown as Reviewed["blocks"];
  expect(nameOfThing({ key: "germination/black-krim", title: null, blocks } as unknown as Reviewed)).toBe("Germination of Black Krim, in percent");
  expect(meansOf({ key: "germination/black-krim", standing: "accepted" } as Reviewed)).toContain("accepted it already");
});

/** Scenario: web-frame: What a folder brings in */
test("a newer rule of a folder says in words what is other, and never that nothing is", () => {
  const was: FolderRule = { parts: [{ path: "notes", to: "notes", files: 14 }, { path: "old", to: "old", files: 2 }], kept_by: "agents/admin", held: [{ why: "key", count: 1 }] };
  const now: FolderRule = { parts: [{ path: "notes", to: "team/notes", files: 15 }, { path: "trials", to: "trials", files: 48 }], out: [{ path: "private", why: "It holds names" }], kept_by: "agents/keeper", held: [{ why: "key", count: 2 }] };
  expect(changesOf(was, now)).toEqual([
    "“notes” goes to team/notes, and not to notes any more",
    "“notes” has 15 files, and had 14",
    "“trials” comes in too, to trials: 48 files",
    "“old” does not come in any more",
    "“private” stays out: It holds names",
    "Keeper keeps it in step, and not Admin any more",
    "The program counted again what it holds back",
  ]);
  expect(changesOf(was, was)).toEqual([]);
  expect(changesOf(was, { ...was, more: 1 } as FolderRule)).toEqual(["Something changed that this page has no words for. Read how it is stored"]);
});

/** Scenario: agent-documents: A person reads what the yes lets in */
test("a rule that lets Office files in says so in plain words, before the yes and as a change", () => {
  const was: FolderRule = { parts: [{ path: "notes", to: "notes", files: 14 }], kept_by: "agents/admin", held: [] };
  const now: FolderRule = { ...was, office: true };
  const yes = (rule: FolderRule) => meansOf({ key: "sys/folders/larkmoor", standing: "waiting" } as Reviewed, rule);
  expect(officeSays(now)).toContain("Excel, Word and PowerPoint files come in too");
  // The page above says the rest. Here it takes back "in both directions" for these files, and says nothing twice.
  expect(yes(now)).toContain("in both directions. Office files go one way. Before your yes");
  expect(yes(now)).not.toContain("come in too");
  expect(officeSays(was)).toBeUndefined();
  expect(yes(was)).not.toContain("Office");
  expect(changesOf(was, now)).toEqual(["Excel, Word and PowerPoint files come in too"]);
  expect(changesOf(now, was)).toEqual(["Excel, Word and PowerPoint files do not come in any more"]);
  // The page knows the word, so it does not warn of it.
  expect(strangeIn(now)).toEqual([]);
});

/// Scenario: web-frame: All that a yes covers stands before it
test("a heading that only says the title again is left out", () => {
  const heading = (marks: Mark[]) => ({ shape: "heading", level: 1, text: "Bean", marks }) as const;
  const told = (marks: Mark[]) => ({ title: "Bean", blocks: [heading(marks), { shape: "paragraph", text: "Sow it.", marks: [] }] }) as unknown as Reviewed;
  expect(withoutTitle(told([])).blocks).toHaveLength(1);
  expect(withoutTitle(told([[0, 4, "link", "https://bean.example/"]])).blocks).toHaveLength(2);
});

test("a file that only this person put in waits for nobody, and its line says so as on a page", () => {
  const wrote = (...who: [string, string][][]) => who.map((wrote, at) => ({ version: who.length - at, wrote }));
  const [ana, ben, penna] = [[["session", "default"], ["person", "people/ana"]], [["person", "people/ben"]], [["person", "people/ana"], ["agent", "agents/penna"]]] as [string, string][][];
  const said = (more: object) => ownLine({ standing: "waiting", before: null, decision: null, ...more } as unknown as Parameters<typeof ownLine>[0], "people/ana");
  expect(said({ versions: wrote(ana!) })).toBe("Draft, only you wrote here");
  expect(said({ versions: wrote(ana!, ana!) })).toBe("Draft, only you wrote here");
  expect(said({ versions: wrote(ana!, ben!) }), "somebody else wrote before").toBe("Nobody has approved it yet");
  expect(said({ versions: wrote(ana!), before: 1, decision: { act: "approve", by: "people/ana", version: 1 } })).toBe("Changed after your yes");
  // What somebody else or an agent made asks for a yes.
  expect([said({ versions: wrote(ben!) }), said({ versions: wrote(penna!) }), said({ versions: wrote(ana!, ana!), before: 1, decision: { act: "approve", by: "people/ben", version: 1 } }), said({ versions: undefined })]).toEqual([undefined, undefined, undefined, undefined]);
});

test("a file keeps what it is when it gets another name", () => {
  expect(fileNamed("Prices spring.pdf", "Prices.pdf")).toBe("Prices spring.pdf");
  expect(fileNamed(" Prices spring ", "Prices.pdf")).toBe("Prices spring.pdf");
  expect(fileNamed("Prices v1.2", "Prices.pdf")).toBe("Prices v1.2.pdf");
  expect(fileNamed("Prices.PDF", "Prices.pdf")).toBe("Prices.PDF");
  expect(fileNamed("Notes", "README")).toBe("Notes");
  expect(fileNamed("  ", "Prices.pdf")).toBeUndefined();
  expect(fileNamed("Prices", "Prices.pdf")).toBeUndefined();
});
