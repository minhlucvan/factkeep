import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Reviewed } from "../../client/shapes.ts";
import { Marked } from "./warnings.tsx";

const drawn = (status: string) => renderToStaticMarkup(<Marked review={{ terms: { status } } as unknown as Reviewed} />).replaceAll(/<[^>]+>/g, "");

/// Scenario: web-pages: The writer of a page marked it as wrong
test("the top of a page says that its writer marked it as wrong, superseded or disputed", () => {
  expect(drawn("wrong")).toBe("Its writer marked this as wrong. Do not rely on it.");
  expect(drawn("superseded")).toBe("Its writer marked this as superseded. Something newer took its place.");
  expect(drawn("disputed")).toBe("Its writer marked this as disputed. Not everyone agrees with it.");
  for (const plain of ["proposed", "supported"]) expect(drawn(plain), plain).toBe("");
});
