import { expect, test } from "vitest";

import type { Reviewed, TipLine } from "../../client/shapes.ts";
import { skillsIn } from "../harness/index.ts";
import { knowledgeOf, tipFrom } from "./folder.ts";

const folder = (...paths: string[]) => ({ kind: "folder", blocks: [{ shape: "table", text: "", marks: [], heading: null, columns: ["File", "Size"], rows: paths.map((path) => [path, "1 KB"]) }] }) as unknown as Reviewed;
const tip = (key: string, by: string, reach: TipLine["reach"] = "shadow") => ({ key, by, reach }) as TipLine;

/// Scenario: bundle-pages: What lies in the folder
test("a skill is a folder with its own text, wherever the folder of the agent keeps it", () => {
  expect(skillsIn(folder("AGENTS.md", "agent.toml", "skills/compare-numbers/SKILL.md", "skills/compare-numbers/more.md", "skills/low_stock/SKILL.md"))).toEqual([
    { path: "skills/compare-numbers/SKILL.md", id: "compare-numbers", name: "Compare numbers" },
    { path: "skills/low_stock/SKILL.md", id: "low_stock", name: "Low stock" },
  ]);
  expect(skillsIn(folder(".agents/skills/a/SKILL.md")).map(({ id }) => id)).toEqual(["a"]);
  // The runner takes only the first of the two places, and so does this list.
  expect(skillsIn(folder(".agents/skills/a/SKILL.md", "skills/b/SKILL.md")).map(({ id }) => id)).toEqual(["b"]);
  expect(skillsIn(undefined)).toEqual([]);
});

test("its knowledge is what it wrote and what lies in its folder, and nothing of another agent", () => {
  const all = [tip("agents/stock/tips/a", "people/ana"), tip("shop/tips/b", "agents/stock"), tip("agents/stocks/tips/c", "people/ana"), tip("shop/tips/d", "agents/other"), tip("shop/tips/e", "agents/stock", "retired")];
  expect(knowledgeOf(all, "agents/stock").map(({ key }) => key)).toEqual(["agents/stock/tips/a", "shop/tips/b"]);
});

/// Scenario: bundle-pages: Knowledge from a person
test("a person writes plain words, and the first line is the title", () => {
  const { key, tip } = tipFrom("agents/stock", "Stock is in grams.\nAsk how large the bag is, and count in grams.", "people/ana");
  expect(key).toMatch(/^agents\/stock\/tips\/stock-is-in-grams-[a-z0-9]{4}$/);
  expect(tip).toEqual({ title: "Stock is in grams.", do: "Ask how large the bag is, and count in grams.", when: "With every task", why: "Ana wrote it for this agent", ends_if: "A person takes it back" });
  expect(tipFrom("agents/stock", "  Only grams  ", "people/ana").tip.do).toBe("Only grams");
});
