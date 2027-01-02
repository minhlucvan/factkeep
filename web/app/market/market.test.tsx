import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { Refusal } from "../../client/wire.ts";
import { GoingContext, SpaceContext, type Going } from "../using.tsx";
import { bring } from "../bring.ts";
import { One, Shelves } from "./index.tsx";
import { chosen, found, MOST, waresOf } from "./words.ts";

const offered = {
  offers: [
    { name: "admin", about: "Looks after the space", handbook: "# admin\n\n## Role\n\nI look.", writes: true },
    { name: "researcher", about: "Finds answers", handbook: "# researcher\n\n## Role\n\nI find.", writes: false },
    { name: "writer", about: "Writes pages", handbook: "# writer", writes: true },
  ],
  plugins: [{ key: "plugins/dsh", title: "DeepSeek Harness", about: "Runs agents", files: ["plugin.toml"] }, { key: "plugins/care", title: "Morning round", about: "Asks admin", files: ["plugin.toml", "round.md"] }],
};
const agents = [{ agent: "agents/admin", approved: 1 }, { agent: "agents/writer", waits: 1 }] as never;
const brought = [{ key: "plugins/dsh", versions: [{ version: 1, state: "approved" }] }, { key: "plugins/care", versions: [{ version: 1, state: "waiting" }] }] as never;
const all = waresOf(offered, agents, brought);

const words = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");
function drawn(what: React.ReactNode, role = "work"): string {
  const going = { place: { before: "", path: "/marketplace", query: new URLSearchParams() }, link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  const space = { me: { name: "people/ana", role }, saved: "all", watchSaved: () => () => undefined } as never;
  return renderToStaticMarkup(<SpaceContext value={space}><GoingContext value={going}>{what}</GoingContext></SpaceContext>);
}

/// Scenario: marketplace: A person looks for an agent
test("each one says whether this space has it", () => {
  expect(all.map(({ id, stands }) => [id, stands])).toEqual([["agents/admin", "here"], ["agents/researcher", "new"], ["agents/writer", "waits"], ["plugins/dsh", "here"], ["plugins/care", "waits"]]);
  expect(found(all, "plugins", "").map(({ name }) => name)).toEqual(["DeepSeek Harness", "Morning round"]);
  expect(found(all, "all", " ANSWERS ").map(({ name }) => name)).toEqual(["researcher"]);
  const html = words(drawn(<Shelves all={all} />));
  for (const noise of ["Nothing works", "Somebody gave you"]) expect(html).not.toContain(noise);
  for (const part of ["In this space", "Waits for a yes", "Morning round", "Choose a folder"]) expect(html).toContain(part);
});

const one = (id: string) => all.find((ware) => ware.id === id)!;
/// Scenario: marketplace: Before it is added
test("a person reads what an agent reads, writes and costs, and the button comes with it", () => {
  const html = words(drawn(<One ware={one("agents/researcher")} />));
  for (const part of ["All pages of this space.", "sent to DeepSeek", "Nothing. It answers", "Factkeep app on a Mac", "5 million tokens a day", "I find.", "Add researcher"]) expect(html).toContain(part);
  expect(drawn(<One ware={one("agents/writer")} />)).toContain('href="/agents/writer"');
  for (const id of ["plugins/dsh", "plugins/care"]) for (const part of ["sent to DeepSeek", "Reads", "Writes", "Works on"]) expect(words(drawn(<One ware={one(id)} />)), id).toContain(part);
  expect(words(drawn(<One ware={one("plugins/care")} />))).toContain("Read it and decide");
});

/// Scenario: marketplace: A person who only reads
test("who only reads is told who can add it", () => {
  const html = words(drawn(<One ware={one("agents/researcher")} />, "read"));
  expect(html).not.toContain("Add researcher");
  expect(html).toContain("Somebody who may write in this space can add it");
  expect(words(drawn(<Shelves all={all} />, "read"))).not.toContain("Choose a folder");
});

const file = (path: string, text = "x") => Object.defineProperty(new File([text], path.split("/").at(-1)!), "webkitRelativePath", { value: path });
/// Scenario: marketplace: A folder of one's own
test("a folder comes in under its name, without what is hidden", async () => {
  const folder = chosen([file("Stock Helper/AGENTS.md", "# hi"), file("Stock Helper/.env"), file("Stock Helper/skills/count/SKILL.md"), file("Stock Helper/node_modules/a/b.js")]);
  if ("why" in folder) throw new Error(folder.why);
  expect([folder.key, folder.files.map(({ path }) => path), folder.left]).toEqual(["agents/stock-helper", ["AGENTS.md", "skills/count/SKILL.md"], 2]);
  expect(chosen([file("sales/plugin.toml"), file("sales/AGENTS.md")])).toMatchObject({ key: "plugins/sales" });

  const kept: string[] = [];
  const sent: unknown[] = [];
  const space = { keepFile: async (sum: string) => void kept.push(sum), act: async (path: string, body: unknown) => void sent.push([path, body]) } as never;
  await bring(space, folder);
  expect(kept).toHaveLength(2);
  expect(sent).toEqual([["/v1/team/push", { artifacts: [{ key: "agents/stock-helper", artifact: { _artifact: { title: "stock-helper", body: { folder: { "AGENTS.md": { sha256: kept[0], size: 4 }, "skills/count/SKILL.md": { sha256: kept[1], size: 1 } } } } } }] }]]);

  const taken = { keepFile: async () => undefined, act: () => Promise.reject(new Refusal(409, { code: "conflict", message: "no" })) } as never;
  await expect(bring(taken, folder)).rejects.toThrow("There is an agent “stock-helper” here already");
});

/// Scenario: marketplace: A folder that is neither
test("another folder brings nothing, and says why", () => {
  expect(chosen([file("photos/a.png"), file("photos/in/AGENTS.md")])).toMatchObject({ why: expect.stringContaining("no agent and no plugin") });
  expect(chosen([file("big/AGENTS.md"), ...Array.from({ length: MOST }, (_, at) => file(`big/${at}.md`))])).toMatchObject({ why: expect.stringContaining("201 files") });
  expect(chosen([])).toMatchObject({ why: expect.any(String) });
});
