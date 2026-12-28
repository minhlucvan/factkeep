import { expect, test } from "vitest";

import { cellsOf } from "./page-cells.ts";

const TAB = "\t";

test("tabs and lines are cells, as a spreadsheet copies them", () => {
  expect(cellsOf(`Tea${TAB}Price\nMint${TAB}2\n`)).toEqual([["Tea", "Price"], ["Mint", "2"]]);
  expect(cellsOf(`Tea${TAB}Price`)).toEqual([["Tea", "Price"]]);
  expect(cellsOf(`Tea${TAB}\n${TAB}2\n`)).toEqual([["Tea", ""], ["", "2"]]);
});

test("a cell with lines, tabs or marks of its own stays one cell", () => {
  expect(cellsOf(`"Mint\nfresh"${TAB}2\n"a${TAB}b"${TAB}"say ""hi"""`)).toEqual([["Mint fresh", "2"], ["a b", 'say "hi"']]);
  // These marks belong to the words.
  expect(cellsOf(`"Mint"${TAB}5"\n"open${TAB}2`)).toEqual([['"Mint"', '5"'], ['"open', "2"]]);
});

test("words that only have tabs in them are no cells", () => {
  for (const words of ["Tea", "Tea\nMint", `Tea${TAB}2\nMint`, `${TAB}if (tea)\n${TAB}pour()`, "", "\n", TAB]) expect(cellsOf(words), JSON.stringify(words)).toBeUndefined();
});
