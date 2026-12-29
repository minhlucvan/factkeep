import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Page } from "../../client/shapes.ts";
import { GoingContext, type Going, TellingContext } from "../using.tsx";
import { newName, OfName } from "./of-name.tsx";
import { Properties } from "./properties.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const AT = "2026-02-03T09:00:00Z";
const links = { "[[Hill]]": { to: "suppliers/hill", title: "Hill Farm", opens: true, heading: null } };
const page = (list: object[], more: object = {}) => ({ key: "teas/zhu", title: "Zhu", version: 3, newest: 3, trashed: false, writes: true, may_approve: true, look: {}, links, from_file: null, fields: [], properties: { list, beside: [] }, ...more }) as unknown as Page;
const drawn = (shown: Page) =>
  renderToStaticMarkup(
    <TellingContext value={{ say: () => {}, tell: () => {} }}>
      <GoingContext value={going}>
        <Properties page={shown} columns={[]} older={{}} me="people/ana" adding={undefined} onAdding={() => {}} onAdd={async () => true} onTell={() => {}} onPut={async () => {}} onTake={async () => {}} onSeen={() => {}} />
      </GoingContext>
    </TellingContext>,
  );
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ").replaceAll(" ,", ",").trim();

// Scenario: web-pages: Each value says who wrote it
test("who wrote a value stands at the end of its line, and a press there opens its window", () => {
  const html = drawn(page([{ name: "stock", held: "310", by: { agent: "agents/stock" }, at: AT }]));
  expect(plain(html)).toMatch(/^Stock 310 stock, /);
  expect(html).toContain('aria-label="Where Stock comes');
  expect(drawn(page([{ name: "stock", held: "310" }])), "the server does not say it").not.toContain("Where Stock comes");
});

test("what others changed still says what it was, until this person saw it", () => {
  const fields = [{ name: "stock", was: "340", now: "310", by: { person: "people/ben" }, at: AT }];
  const html = plain(drawn(page([{ name: "stock", held: "310", by: { person: "people/ben" }, at: AT }], { fields, upto: 7 })));
  expect(html).toMatch(/Stock 310 was 340, changed .* by Ben/);
  expect(html).toContain("Seen");
});

// Scenario: web-pages: A value that is a page leads there
test("a value that is a page is a link, also for who may change it, and a pen beside it changes it", () => {
  const list = [{ name: "farm", held: "[[Hill]]" }];
  const html = drawn(page(list));
  expect(html).toContain('href="/pages/suppliers/hill"');
  expect(html).toContain("Change Farm");
  expect(drawn(page(list, { writes: false }))).not.toContain("Change Farm");
  expect(drawn(page([{ name: "farm", held: ["[[Hill]]", "Elsewhere"] }])), "a list of both is changed as before").not.toContain("Change Farm");
});

type OwnName = Parameters<typeof OfName>[0];
const named = (more: Partial<OwnName> = {}) =>
  renderToStaticMarkup(
    <OfName name="Stock" known={[]} forPrograms="stock" ways={undefined} place="Varieties" onRename={() => {}} onFrom={() => {}} onOff={() => {}} onCopy={() => {}} onTell={() => {}} {...more} />,
  );

// Scenario: web-pages: The name of a property has what one can do with it
test("the name of a property opens its new name, where it comes from, and the way to take it off", () => {
  const html = named();
  expect(html).toContain('aria-label="Name of the property"');
  expect(html).toContain('value="Stock"');
  expect(plain(html)).toBe("Where it comes from Take off Name for programs stock A new name holds for all pages in Varieties.");
  // Whoever only reads sees what there is to know, and nothing to change.
  expect(plain(named({ onRename: undefined, onOff: undefined }))).toBe("Where it comes from Name for programs stock");
  expect(plain(named({ onFrom: undefined, onRename: undefined, onOff: undefined }))).toBe("Name for programs stock");
});

test("a new name is sent once, and not if it is taken or as before", () => {
  const known = [{ name: "left", id: "p-1", called: "Left", kind: "number" as const }];
  expect(newName("Stock", " Grams ", known)).toEqual({ name: "Grams" });
  for (const same of ["Stock", " Stock ", ""]) expect(newName("Stock", same, known)).toEqual({});
  expect(newName("Stock", "left", known).why).toContain("This name is taken.");
});
