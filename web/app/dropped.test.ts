import { expect, test, vi } from "vitest";

import { catchesFiles } from "./dropped.ts";

test("a file that is dropped beside a page never takes the place of the app", () => {
  vi.stubGlobal("window", new EventTarget());
  const said: string[] = [];
  const end = catchesFiles((words) => said.push(words), window);
  const drop = (types: string[]) => {
    const event = Object.assign(new Event("drop", { cancelable: true }), { dataTransfer: { types } });
    return !window.dispatchEvent(event);
  };
  expect([drop(["Files"]), drop(["text/plain"])]).toEqual([true, false]);
  expect(said).toEqual(["Nothing was put in. Drop a file on the text of a page that you can write in."]);
  end();
  expect(drop(["Files"])).toBe(false);
  vi.unstubAllGlobals();
});
