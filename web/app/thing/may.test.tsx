import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { SeatWords } from "./may.tsx";

/// Scenario: web-frame: What an agent may do is read in words
test("what an agent may do stands in words, and its tools are no lock", () => {
  const shown = renderToStaticMarkup(<SeatWords seat={{ place: "sees", tools: { mail: "asks", shell: "no" } }} />).replace(/<[^>]+>/g, "");
  expect(shown).toContain("It writes nothing. The server holds it to this.");
  expect(shown).toContain("mail: asks a person first");
  expect(shown).toContain("shell: no");
  expect(shown).toContain("an instruction and no lock");
  expect(renderToStaticMarkup(<SeatWords seat={{ place: "writes", tools: {} }} />)).toContain("says nothing about tools");
});
