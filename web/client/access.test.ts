import { afterEach, expect, test } from "vitest";

import { Access, type State } from "./access.ts";
import { Words } from "./words.ts";

const open: BroadcastChannel[] = [];
afterEach(() => {
  for (const one of open.splice(0)) one.close();
});

/** A tab with words that a person typed. The channel between the tabs is a real one. */
function tab(space: string, who: string, typed = "") {
  const words = new Words();
  words.type("teas/zhu", "question", typed);
  const states: State[] = [];
  const known = { unsaved: () => (words.isEmpty ? 0 : 1), forget: () => words.forget() };
  const access = new Access(space, who, known, (state) => void states.push(state), (name) => {
    const channel = new BroadcastChannel(name);
    open.push(channel);
    return channel;
  });
  return { access, states, typed: () => words.at("teas/zhu", "question") };
}

const arrived = () => new Promise((done) => setTimeout(done, 50));

/// Scenario: web-client: Someone is taken out of a space
test("all tabs of a space forget it, and those of another one stay", async () => {
  const [front, back] = [tab("tea", "ana"), tab("tea", "ana", "Half a question")];
  const other = tab("spice", "ana", "Stays");
  front.access.leave("no longer in");
  await arrived();
  expect(front.states).toEqual([{ is: "left", lost: 0, why: "no longer in" }]);
  expect(back.states).toEqual([{ is: "left", lost: 1, why: "no longer in" }]);
  expect([back.typed(), other.typed(), other.states]).toEqual(["", "Stays", []]);
  // Nothing brings it back.
  front.access.isBack("ana");
  await arrived();
  expect(back.access.state.is).toBe("left");
});

/// Scenario: web-client: The login ends while a person types
test("the same person finds their words again, and another one finds nothing", async () => {
  const [one, two] = [tab("tea", "ana", "Mine"), tab("tea", "ana", "Mine too")];
  one.access.loginEnded();
  await arrived();
  expect([one.access.state.is, two.access.state.is]).toEqual(["covered", "covered"]);
  two.access.isBack("ana");
  await arrived();
  expect([one.access.state.is, one.typed(), two.typed()]).toEqual(["here", "Mine", "Mine too"]);

  one.access.loginEnded();
  await arrived();
  two.access.isBack("ben");
  await arrived();
  expect(one.states.at(-1)).toEqual({ is: "left", lost: 1, why: "someone else" });
  expect([one.typed(), two.typed()]).toEqual(["", ""]);
});

test("before signing out, a person learns what all tabs did not save", async () => {
  const [one] = [tab("tea", "ana", "Mine"), tab("tea", "ana", "Mine too"), tab("tea", "ana"), tab("spice", "ana", "x")];
  expect(await one?.access.unsaved()).toBe(2);
});
