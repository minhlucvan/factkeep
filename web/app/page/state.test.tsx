import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Page } from "../../client/shapes.ts";
import { GoingContext, type Going } from "../using.tsx";
import { State } from "./state.tsx";

const going = { link: (to: string) => ({ href: to, onOpen: () => {} }) } as unknown as Going;
const AT = "2026-12-01T10:00:00Z";
const page = (more: object = {}) => ({ key: "teas/zhu", version: 3, newest: 3, trashed: false, title: "Zhu", by: { person: "people/ben" }, at: AT, history: [{ version: 3, by: { person: "people/ben" } }], from_file: null, ...more }) as unknown as Page;
const yes = (more: object = {}) => ({ version: 3, by: "people/ana", at: AT, words: false, fields: [], look: false, own: false, agents_get: 3, ...more });
type Own = Parameters<typeof State>[0];
const drawn = (more: Partial<Own> = {}) =>
  renderToStaticMarkup(
    <GoingContext value={going}>
      <State page={page()} stands="nothing" me="people/ana" decides={false} onApprove={undefined} {...more} />
    </GoingContext>,
  );
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ").replaceAll(" ,", ",").trim();

/// Scenario: web-pages: One line says how a page stands
test("one line below the title says how the page stands", () => {
  expect(plain(drawn({ stands: "approved", page: page({ approved: yes() }) }))).toMatch(/^Approved by Ana, /);
  expect(plain(drawn({ stands: "approved", page: page({ approved: yes({ by: null }) }) }))).toMatch(/^Approved by a person, /);
  expect(plain(drawn())).toBe("Nobody has approved it yet");
  expect(plain(drawn({ me: "people/ben" }))).toBe("Draft, only you wrote here");
  expect(plain(drawn({ page: page({ version: 0, newest: 0, at: "", history: [] }) }))).toBe("Nobody has written here yet");
  expect(plain(drawn({ page: page({ version: 0, newest: 0, at: "", history: [], work: {} as never }) })), "new work says how far it is in its rows").toBe("");
  expect(plain(drawn({ page: page({ trashed: true }) }))).toBe("In the trash");
  // The box below it says which version that is.
  expect(plain(drawn({ page: page({ newest: 4 }) }))).toBe("");
});

test("something new waits for whoever decides, and for the yes of a person for all others", () => {
  for (const stands of ["look again", "waits"] as const) {
    const own = { stands, page: page({ ...(stands === "look again" && { approved: yes({ version: 2, look: true }) }) }) };
    expect(plain(drawn({ ...own, decides: true }))).toBe("Something new waits for you");
    expect(plain(drawn(own))).toBe("Waits for the yes of a person");
  }
  // Nothing on the page changed. Only what it rests on did, and a line of its own says that. The dot is not green then.
  expect(drawn({ stands: "look again", decides: true, page: page({ approved: yes({ look: true }) }) })).toContain('class="dot waits"');
  expect(drawn({ stands: "approved", page: page({ approved: yes() }) })).toContain('class="dot"');
  expect(plain(drawn({ stands: "look again", decides: true, page: page({ approved: yes({ look: true }) }) }))).toMatch(/^Approved by Ana, /);
  expect(plain(drawn({ stands: "own", page: page({ approved: yes({ version: 2, own: true }) }) }))).toBe("Changed after your yes");
  expect(plain(drawn({ stands: "refused" }))).toBe("A person said no to it");
});

test("nothing is said twice where the line that asks stands below", () => {
  const own = { stands: "waits" as const, decides: true, isSaid: true };
  expect(drawn(own)).toBe("");
  expect(plain(drawn({ ...own, page: page({ by: { agent: "agents/writer" } }) }))).toBe("Written by writer");
  expect(plain(drawn({ ...own, page: page({ trashed: true }) }))).toBe("In the trash");
});

test("whoever decides can approve in the line, and only where nobody has said anything yet", () => {
  const may = { decides: true, onApprove: () => undefined };
  expect(drawn(may)).toContain(">Approve</button>");
  expect(drawn({ ...may, me: "people/ben" }), "also a draft of one's own").toContain(">Approve</button>");
  expect(drawn({ ...may, stands: "approved", page: page({ approved: yes() }) })).not.toContain("Approve<");
  expect(drawn()).not.toContain("Approve<");
});

/// Scenario: first-day: A page in a personal space carries no draft or approval line
test("a page in a personal space carries no draft or approval line", () => {
  const may = { decides: true, onApprove: () => undefined, personal: true };
  expect(plain(drawn({ ...may, me: "people/ben" }))).toBe("");
  expect(drawn({ ...may, me: "people/ben" })).not.toContain("Approve");
  // A page that came from a folder still says where it is kept, and nothing of a draft.
  const kept = drawn({ ...may, me: "people/ben", page: page({ from_file: { folder: "fernhill", path: "notes.md" } }) });
  expect(kept).not.toContain("Draft");
  expect(kept).not.toContain("Approve");
  // A team space and an assistant's page keep the line and the button.
  expect(plain(drawn({ ...may, personal: false, me: "people/ben" }))).toContain("Draft, only you wrote here");
  expect(drawn({ ...may, personal: false, me: "people/ben" })).toContain(">Approve</button>");
});

test("the line says which agent wrote it and from which work it came", () => {
  const html = drawn({ page: page({ by: { agent: "agents/writer" } }), work: { key: "website/14", title: "Release 14" } });
  expect(plain(html)).toBe("Nobody has approved it yet Written by writer From Release 14");
  expect(html).toContain('href="/agents/writer"');
  expect(html).toContain('href="/pages/website/14"');
});

/// Scenario: web-pages: One line says where a page is saved
/// Scenario: web-pages: A folder that nobody looked at for some hours
test("a page from a folder says only its folder, and more where something is wrong", () => {
  const file = { folder: "sys/folders/larkmoor", path: "teas/Zhu.md" };
  const now = new Date().toISOString();
  const of = (round: object | undefined) => drawn({ page: page({ from_file: file, ...(round && { round }) }) });
  expect(plain(of({ at: now, is: "same" }))).toContain("Saved in the folder larkmoor");
  expect(of({ at: now, is: "same" }), "the way of the file is behind the press").not.toContain("Zhu.md");
  expect(plain(of(undefined))).toContain("Saved in the folder larkmoor");
  expect(plain(of({ at: now, is: "apart" }))).toContain("Not the same as its file");
  // The folder does not have the text of this page, and nobody has to repair anything.
  for (const [is, says] of [["kept_back", "The folder larkmoor keeps the approved text"], ["not_approved", "The folder larkmoor has a text that nobody approved"]]) {
    expect(plain(of({ at: now, is }))).toContain(says);
    expect(plain(of({ at: now, is }))).not.toContain("Saved in");
    expect(of({ at: now, is })).not.toContain("dot waits");
    expect(plain(of({ at: new Date(Date.now() - 25 * 3_600_000).toISOString(), is, silent: true }))).toContain("was last looked at");
  }
  // A few hours say nothing, and a mark on every page says nothing either.
  const hours = (many: number) => new Date(Date.now() - many * 3_600_000).toISOString();
  expect(plain(of({ at: hours(3), is: "same", silent: true }))).toContain("Saved in the folder larkmoor");
  expect(of({ at: hours(3), is: "same", silent: true })).not.toContain("dot waits");
  expect(plain(of({ at: hours(25), is: "same", silent: true }))).toContain("The folder larkmoor was last looked at");
});

test("a list without words of its own does not say that nobody wrote", () => {
  expect(drawn({ page: page({ version: 0, newest: 0, at: "", history: [] }), isList: true })).toBe("");
});

/// Scenario: work-pages: An agent throws the page away
test("who asks for the trash did not write the words, and whoever did is named", () => {
  const line = (version: number, by: object, more: object = {}) => ({ version, from: version, by, at: AT, ...more });
  const asked = (history: object[], more: object = {}) => plain(drawn({ isSaid: true, stands: "waits", page: page({ version: history.length, newest: history.length, asks: "trash", by: { agent: "agents/keeper" }, approved: yes({ version: 1 }), history, ...more }) }));
  const [keeper, writer, ana] = [{ agent: "agents/keeper" }, { agent: "agents/writer" }, { person: "people/ana" }];
  expect(asked([line(2, keeper), line(1, writer)])).toBe("Written by writer");
  expect(asked([line(2, keeper), line(1, ana)])).toBe("Written by Ana");
  // An older question that got a no is no writing either.
  expect(asked([line(3, keeper), line(2, { agent: "agents/helper" }), line(1, writer)])).toBe("Written by writer");
  expect(asked([line(3, keeper), line(2, writer), line(1, ana)], { approved: yes({ version: 1, words: true }) })).toBe("Written by writer");
  expect(asked([line(2, keeper, { from: 1 })])).toBe("Written by keeper");
  // Nobody knows who changed a file on a computer.
  expect(asked([line(2, keeper), line(1, { agent: "agents/admin" }, { folder: "sys/folders/shop" })])).toBe("");
});
