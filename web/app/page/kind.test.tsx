import { renderToStaticMarkup } from "react-dom/server";
import { expect, test, vi } from "vitest";

import type { Column, KindProperty, KindList, KindShown, OneProperty, Page } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { GoingContext, type Going, TellingContext } from "../using.tsx";
import { whyOf } from "../words.ts";
import { itsKind, OfKind, PagesThatLead } from "./kind.tsx";
import { OfName } from "./of-name.tsx";
import { Properties, rowsIn } from "./properties.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const shown = (what: React.ReactNode) =>
  renderToStaticMarkup(
    <TellingContext value={{ say: () => {}, tell: () => {} }}>
      <GoingContext value={going}>{what}</GoingContext>
    </TellingContext>,
  );
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ").trim();

const STOCK: KindProperty = { id: "p-4", name: "Stock", field: "stock", type: "number" };
const FARM: KindProperty = { id: "p-5", name: "Supplier", field: "supplier", type: "page", to: "types/supplier" };
const variety: KindShown = { key: "types/variety", saw: 5, name: "Variety", icon: "leaf", color: "green", has: [STOCK, FARM], places: ["teas"], from: "factkeep", does: [], works: [], pages: 1, begins: "" };
const kinds: KindList = { kinds: [variety], sets: [], writes: true };
const page = (list: OneProperty[], more: object = {}) => ({ key: "teas/zhu", title: "Zhu", version: 3, newest: 3, trashed: false, writes: true, look: {}, links: {}, from_file: null, fields: [], properties: { list, beside: [] }, kind: { key: "types/variety", name: "Variety", icon: "leaf", own: false }, ...more }) as unknown as Page;

/// Scenario: web-pages: The line below the title names the kind
test("a page names its kind with its sign, and leads to it", () => {
  const html = shown(<OfKind kind={{ key: "types/variety", name: "Variety", icon: "leaf", own: false }} />);
  expect(plain(html)).toBe("Variety");
  expect(html).toContain('href="/pages/types/variety"');
  expect(html).toContain('title="What a variety has and does"');
  expect(html).toContain("<svg");
});

/// Scenario: web-pages: A page lacks something of its kind
test("what the kind has and the page lacks is an empty row that knows what it holds", () => {
  const list: OneProperty[] = [{ name: "stock", called: "Stock", held: "310", has: STOCK }, { name: "supplier", called: "Supplier", held: null, has: FARM, missing: true }];
  const { rows } = rowsIn(page(list), []);
  expect(rows.map(({ column, value }) => [column.id, column.called, column.kind, value])).toEqual([["p-4", "Stock", "number", "310"], ["p-5", "Supplier", "page", null]]);
  // The table around the page knows the same two, and they stand here once.
  const around: Column[] = [{ name: "stock", id: "p-4", called: "Stock", kind: "number" }, { name: "supplier", id: "p-5", called: "Supplier", kind: "page" }];
  expect(rowsIn(page(list), around).rows).toHaveLength(2);
});

/// Scenario: web-pages: A property for all pages of a kind
test("a property of a page with a kind is for all pages of the kind, if this person may change it", () => {
  expect(itsKind(page([]), kinds)).toMatchObject({ key: "types/variety", all: "varieties", saw: 5, writes: true });
  const adds = (writes: boolean) => shown(<Properties page={page([])} columns={[]} older={{}} me="people/ana" kind={itsKind(page([]), { ...kinds, writes })} adding="number" onAdding={() => {}} onAdd={async () => true} onTell={() => {}} onPut={async () => {}} onTake={async () => {}} onSeen={() => {}} />);
  expect(plain(adds(true))).toContain("For all varieties");
  expect(plain(adds(false)), "the kind is not theirs to change").not.toContain("For all varieties");
  expect(itsKind(page([]), undefined), "an older server").toBeUndefined();
  expect(itsKind(page([], { kind: undefined }), kinds)).toBeUndefined();
});

/// Scenario: web-pages: The name of a property of a kind
test("the window of a name says for whom a change holds, and leads to the kind", () => {
  const own = { name: "Stock", known: [], forPrograms: "stock", ways: [], place: "Teas", onFrom: undefined, onCopy: vi.fn(), onTell: vi.fn(), ofKind: { name: "Variety", all: "varieties", sign: "leaf" as const, href: "/w/types/variety", onOpen: vi.fn() } };
  const mine = shown(<OfName {...own} onRename={vi.fn()} onOff={vi.fn()} />);
  expect(plain(mine)).toMatch(/All about Variety Take off .*A change here holds for all varieties\.$/);
  expect(mine).toContain('aria-label="Name of the property"');
  const theirs = shown(<OfName {...own} onRename={undefined} onOff={undefined} />);
  expect(plain(theirs)).toContain("All about Variety");
  expect(theirs).not.toMatch(/Take off|Name of the property|holds for all/);
});

/// Scenario: web-pages: A value does not fit
test("a value that does not fit says what fits, on the page and when it is refused", () => {
  const list: OneProperty[] = [{ name: "germination", called: "Germination", held: "140", has: { ...STOCK, id: "p-2", name: "Germination", field: "germination" }, fits: "Germination goes from 0 to 100" }];
  const html = shown(<Properties page={page(list)} columns={[]} older={{}} me="people/ana" adding={undefined} onAdding={() => {}} onAdd={async () => true} onTell={() => {}} onPut={async () => {}} onTake={async () => {}} onSeen={() => {}} />);
  expect(plain(html)).toContain("140 Germination goes from 0 to 100");
  const values = [{ key: "teas/zhu", name: "germination", fits: "Germination goes from 0 to 100" }];
  expect(whyOf(new Refusal(422, { code: "does_not_fit", message: "Germination goes from 0 to 100 (`teas/zhu`). Nothing was written: change this, and try again", values }))).toBe("Germination goes from 0 to 100.");
});

/// Scenario: web-pages: Pages that lead to this one by their kind
test("the pages that lead here stand below what people call them, and it says if there are more", () => {
  const html = shown(<PagesThatLead all={[{ kind: "types/variety", name: "Varieties", property: "Supplier", pages: [{ key: "teas/zhu", title: "Zhu", icon: "leaf" }], total: 3 }]} />);
  expect(plain(html)).toBe("Varieties Zhu And 2 more pages.");
  expect(html).toContain('href="/pages/teas/zhu"');
  expect(shown(<PagesThatLead all={[]} />)).toBe("");
});

/// Scenario: web-pages: A property leads to several pages
test("each of several links stands in one piece, with the comma behind it", () => {
  const words = ["[[a]]", "[[b]]"];
  const links = { "[[a]]": { to: "suppliers/ardent", title: "Ardent Cells" }, "[[b]]": { to: "suppliers/lowfield", title: "Lowfield Sensors" } };
  const list = [{ name: "rests_on", called: "Rests on", held: words }] as unknown as OneProperty[];
  for (const writes of [true, false]) {
    const html = shown(<Properties page={{ ...page(list), links, writes } as never} columns={[]} older={{}} me="people/ana" adding={undefined} onAdding={() => {}} onAdd={async () => true} onTell={() => {}} onPut={async () => {}} onTake={async () => {}} onSeen={() => {}} />);
    // The row lays out what stands right in it side by side, so all of them are one thing there.
    expect(html).toMatch(/<span class="value"><span class="leads"><span><a [^>]*><bdi>Ardent Cells<\/bdi><\/a>,<\/span> <span><a [^>]*><bdi>Lowfield Sensors<\/bdi><\/a><\/span><\/span>/);
  }
});

/// Scenario: computed-values: Shown where it stands
test("a worked-out value stands there with where it comes from, and nobody can type it", () => {
  const says = "the sum of Weight of each Batch that leads here in Variety";
  const has: KindProperty = { id: "p-9", name: "Kept", field: "kept", type: "number", unit: "g", says };
  const row = (worked: OneProperty["worked"]) => shown(<Properties page={page([{ name: "kept", called: "Kept", held: "5000", has, ...(worked && { worked }) }])} columns={[]} older={{}} me="people/ana" adding={undefined} onAdding={() => {}} onAdd={async () => true} onTell={() => {}} onPut={async () => {}} onTake={async () => {}} onSeen={() => {}} />);
  const html = row({ value: "450", unit: "g", left_out: [{ name: "Weight", empty: 2, unread: 1 }] });
  expect(plain(html)).toContain(`Kept 450 g Worked out: ${says}. Without 2 pages that have no Weight, and 1 page where it cannot be read.`);
  expect(html).toContain("450\u00a0g");
  expect(html.split('class="value worked"')[1], "there is nothing to press").not.toMatch(/^[^]*?<(button|input)[^]*?<\/span><\/div>/);
  expect(plain(html), "what the page itself says does not count").not.toContain("5000");
  expect(plain(row({ why: "Weight is missing" }))).toContain(`Kept Weight is missing Worked out: ${says}.`);
  expect(plain(row({ value: "33.3", unit: "g", rounded: true }))).toContain("33.3 g Worked out: " + says + ". It is rounded.");
  expect(plain(row(undefined)), "an older version of the page").toContain(`Kept Worked out: ${says}.`);
});

test("a number that somebody typed has its unit too", () => {
  const has: KindProperty = { id: "s", name: "Stock", field: "stock", type: "number", unit: "g" };
  const html = (held: string | null) => shown(<Properties page={page([{ name: "stock", called: "Stock", held, has }])} columns={[]} older={{}} me="people/ana" adding={undefined} onAdding={() => {}} onAdd={async () => true} onTell={() => {}} onPut={async () => {}} onTake={async () => {}} onSeen={() => {}} />);
  expect(html("200"), "the end of a line never parts them").toContain("200\u00a0g");
  expect(html("200")).toContain(": 200 g\"");
  expect(plain(html(null))).not.toContain("g ");
});
