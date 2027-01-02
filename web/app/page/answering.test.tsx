import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { SpaceContext, type Telling, TellingContext } from "../using.tsx";
import { Answering, sortedOut } from "./answering.tsx";

const all = [{ text: "Who reads it?", choices: ["Customers", "Shops"] }, { text: "What is a good one?" }];
const drawn = (role: string, typed: Record<string, string> = {}, isWork = true) => {
  const space = { me: { name: "people/ana", role }, answers: { read: () => ({}), watch: () => () => undefined }, words: { at: (_: string, box: string) => typed[box] ?? "", watch: () => () => undefined } } as unknown as Space;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <TellingContext value={{} as Telling}>
        <Answering page={{ key: "letter", version: 3 }} all={all} touched={[]} onAnswer={() => []} {...(isWork && { without: { path: "", body: {} } })} />
      </TellingContext>
    </SpaceContext>,
  );
};
const plain = (html: string) => html.replaceAll(/<[^>]+>/g, "|").replaceAll(/\|+/g, "|");

/// Scenario: work-pages: Four questions
test("the questions stand together, each with its answers and a line for another one, and one press sends them", () => {
  const html = drawn("approve");
  expect(plain(html)).toBe("|2 questions for you|Who reads it?|Customers|Shops|What is a good one?|Send answers|Begin without answers|");
  expect(html.match(/type="radio"/g)).toHaveLength(2);
  expect(html.match(/role="combobox"/g)).toHaveLength(2);
});

/// Scenario: work-pages: Ana answers
test("what was chosen and what was typed stay until they are sent", () => {
  const html = drawn("approve", { "answer to Who reads it?": "Shops", "answer to What is a good one?": "Like the one of May" });
  expect(html).toMatch(/<input[^>]*type="radio"[^>]*checked=""[^>]*value="Shops"|<input[^>]*value="Shops"[^>]*checked=""/);
  expect(html).toContain(">Like the one of May</textarea>");
  expect(html.match(/value="Shops"/g), "a chosen answer is not typed as well").toHaveLength(1);
});

/// Scenario: work-pages: Ana answers
test("one left open is no answer, and words that name a person are a comment for that one", () => {
  const typed = new Map([["Who reads it?", "Shops"], ["What is a good one?", "  "], ["Until when?", "@Tom do you know?"]]);
  const { answers, talk } = sortedOut([...all, { text: "Until when?" }], (text) => typed.get(text) ?? "", ["people/tom"]);
  expect(answers).toEqual([{ question: "Who reads it?", answer: "Shops" }]);
  expect(talk).toEqual([{ question: "Until when?", words: "@Tom do you know?", mentions: ["people/tom"] }]);
});

/// Scenario: work-pages: An agent answers
test("who may not approve can ask somebody, and has no answers to press", () => {
  const html = drawn("work");
  expect(html).not.toContain('type="radio"');
  expect(plain(html)).not.toContain("Begin without answers");
  expect(drawn("read")).not.toContain("<input");
});

/// Scenario: task-plans: A question is still open
test("a plan has the same part, and there nobody has to begin without", () => {
  expect(plain(drawn("approve", {}, false))).toContain("|Send answers|");
  expect(plain(drawn("approve", {}, false))).not.toContain("Begin without");
});
