import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { Refusal } from "../../client/wire.ts";
import { Waiting } from "./waiting.tsx";

/// Scenario: web-frame: The server does not know a part yet
test("a part that the server does not know says nothing", () => {
  expect(renderToStaticMarkup(<Waiting why={new Refusal(404, { code: "not_found", message: "there is no such route: see docs/server.md" })} />)).toBe("");
  expect(renderToStaticMarkup(<Waiting why={new Refusal(404, { code: "not_found", message: "there is no page" })} />)).toContain("There is no page");
});
