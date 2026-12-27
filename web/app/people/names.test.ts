import { expect, test } from "vitest";

import { keyOfPerson } from "./names.ts";

test("a name that people write becomes one for programs", () => {
  expect(keyOfPerson(" Zoë  Long ")).toBe("people/zoe-long");
  expect(keyOfPerson("O'Neil/2")).toBe("people/o-neil-2");
  expect(keyOfPerson("李")).toBeUndefined();
});
