import { expect, test } from "vitest";

import { MAPS } from "./maps.ts";
import { whereIs } from "./parts.ts";
import { lacks, told, whyNot } from "./told.ts";

/// Scenario: file-views: PDF
test("of what the closed frame says, only what we know counts", () => {
  expect(told({ is: "open", pages: 3 })).toEqual({ is: "open", pages: 3 });
  expect(told({ is: "drawn" })).toEqual({ is: "drawn" });
  expect(told({ is: "high", by: 1200.4 })).toEqual({ is: "high", by: 1201 });
  for (const wrong of [null, "open", {}, { is: "open", pages: "3" }, { is: "open", pages: 0 }, { is: "high", by: Number.NaN }, { is: "high", by: -4 }, { is: "high", by: 1e12 }, { is: "lacks", what: "<b>" }, { is: "not", why: "Call this number" }]) {
    expect(told(wrong)).toBeUndefined();
  }
});

test("the closed frame gets only the few files that a PDF can need, each by its name", () => {
  expect(told({ is: "wants", what: "jbig2.wasm" })).toEqual({ is: "wants", what: "jbig2.wasm" });
  expect(told({ is: "wants", what: 4 })).toBeUndefined();
  for (const name of ["jbig2.wasm", "openjpeg.wasm", "FoxitSymbol.pfb", "FoxitDingbats.pfb", "UniGB-UCS2-H.bcmap", "V.bcmap"]) expect(whereIs(name), name).toBeTruthy();
  for (const other of ["", "/v1/me", "../v1/me", "pdf.sandbox.min.mjs", "openjpeg_nowasm_fallback.js", "constructor", "__proto__", "./V.bcmap"]) expect(whereIs(other), other).toBeUndefined();
  // Two maps under each other's names would show wrong letters, and nobody would hear of it.
  for (const [name, address] of Object.entries(MAPS)) expect(address).toMatch(new RegExp(`/${name}$`));
  expect(Object.keys(MAPS)).toHaveLength(168);
});

/// Scenario: file-views: Too large, locked or damaged
test("a file with a password and a damaged one are told apart, and only the first is called locked", () => {
  expect(told({ is: "not", why: "locked" })).toEqual({ is: "not", why: "locked" });
  expect(whyNot("locked")).toBe("This PDF has a password, so it cannot be shown here.");
  expect(whyNot("damaged")).toBe("This PDF is damaged, so it cannot be shown here.");
  expect(whyNot("not come")).toBe("What shows a PDF did not come. Load the page again.");
});

/// Scenario: file-views: A chart and a comment
test("what is missing in the drawing is named once, whatever is missing", () => {
  expect(lacks(new Set())).toBeUndefined();
  expect(lacks(new Set(["pictures"]))).toBe("Some pictures of this PDF are not shown here.");
  expect(lacks(new Set(["pictures", "letters"]))).toBe("Some letters and pictures of this PDF are not shown here.");
});
