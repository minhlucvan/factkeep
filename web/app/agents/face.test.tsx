import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { Tile } from "../../design/tile.tsx";
import { lookOfAgent } from "../looks.ts";
import { sent } from "./face.tsx";

const agent = "agents/keeper";
const dsh = { runs: "plugins/dsh" };

// Scenario: agents-as-pages: An agent with an icon of its own
test("the program is the icon, and goes into the corner of one that somebody chose", () => {
  expect(lookOfAgent({ agent, seat: dsh })).toEqual({ sign: "waves", tone: "blue" });
  const own = lookOfAgent({ agent, seat: dsh, look: { icon: "book", color: "yellow" } });
  expect(own).toEqual({ sign: "book", tone: "yellow", mark: "waves" });
  expect(renderToStaticMarkup(<Tile look={own} />)).toContain('class="mark"');
  expect(lookOfAgent({ agent, seat: { runs: "plugins/other" } }).sign).toBe("plug");
});

// Scenario: agents-as-pages: Nobody said the program
test("without a program it has the sign of an agent, and nobody guesses", () => {
  const plain = lookOfAgent({ agent, seat: {} });
  expect(plain).toEqual({ sign: "agent", tone: "teal" });
  expect(renderToStaticMarkup(<Tile look={plain} />)).not.toContain("mark");
});

test("a colour alone keeps the program in sight, and no page gets the mark of one", () => {
  expect(sent({ icon: "waves", color: "pink" })).toEqual({ icon: "agent", color: "pink" });
  expect(sent({ icon: "cup" })).toEqual({ icon: "cup" });
});
