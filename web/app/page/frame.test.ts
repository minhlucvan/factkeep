import { expect, test } from "vitest";

import { frameChange, lookIn } from "./frame.ts";

test("only the one thing that was pressed is sent", () => {
  const was = { font: "serif", wide: true } as const;
  const look = lookIn(was);
  expect(frameChange(was, { ...look, font: "mono" })).toEqual({ font: "mono" });
  expect(frameChange(was, { ...look, font: undefined })).toEqual({ font: null });
  expect(frameChange(was, { ...look, isWide: false })).toEqual({ wide: false });
  expect(frameChange(was, { ...look, isSmall: true })).toEqual({ small: true });
  expect(frameChange(was, { ...look, isLocked: true })).toEqual({ locked: true });
  expect(frameChange({ locked: true }, { ...lookIn({ locked: true }), isLocked: false })).toEqual({ locked: false });
});

test("the choice of now changes nothing", () => {
  for (const was of [{}, { font: "mono", small: true, locked: true }] as const) expect(frameChange(was, lookIn(was))).toBeUndefined();
});
