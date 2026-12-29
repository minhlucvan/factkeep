import { expect, test } from "vitest";

import { kindOf, sizeOf } from "./made.tsx";

// Scenario: web-frame: A page or a file that is no text
test("a file says in words what it is, and how large", () => {
  expect(kindOf("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")).toBe("Excel");
  expect(kindOf("image/png")).toBe("a picture");
  expect(kindOf("application/octet-stream")).toBe("a file");
  expect([sizeOf(12), sizeOf(4300), sizeOf(25_400_000)]).toEqual(["12 bytes", "4.3 KB", "25 MB"]);
});
