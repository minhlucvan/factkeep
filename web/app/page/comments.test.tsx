import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Agents, Thread } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { GoingContext, SpaceContext, TellingContext, type Going, type Telling } from "../using.tsx";
import { CommentsButton, CommentsHere, CommentsTab, OneThread, type Comments } from "./comments.tsx";

const NOW = new Date().toISOString();
const said = (key: string, by: string, text: string, more = {}) => ({ key, version: 1, by, at: NOW, text, ...more });
const one = (more: Partial<Thread> = {}): Thread => ({ thread: "sys/reviews/a/c1", about: 2, said: [said("sys/reviews/a/c1", "people/ana", "@stock how many grams?", { mentions: ["agents/stock"] })], may_resolve: true, ...more });
const agent = (name: string, more = {}) => ({ agent: name, approved: 1, seat: { place: "writes", window: true, tools: {} }, stands: "in", quiet: false, ...more });
const agents = { agents: [agent("agents/stock")] } as unknown as Agents;

const comments = (more: Partial<Comments> = {}): Comments =>
  ({ page: "a", version: 2, me: "people/tom", open: 1, resolved: 0, here: [one()], atWords: [], why: undefined, isThere: true, speaks: true, writes: true, frame: {}, who: ["people/ana", "agents/stock"], agents, answerers: agents.agents, names: {}, does: async () => true, show: () => undefined, onOpened: () => undefined, ...more }) as unknown as Comments;

const drawn = (it: React.ReactNode, answers: Record<string, unknown> = {}) => {
  const read = (question: string) => (question in answers ? { answer: { at: 1, value: answers[question] }, state: "fresh" } : {});
  const space = { me: { name: "people/tom", role: "work" }, answers: { read, watch: () => () => undefined }, words: { at: () => "", watch: () => () => undefined } } as unknown as Space;
  const going = { link: (to: string) => ({ href: to, onOpen: () => undefined }), go: () => undefined } as unknown as Going;
  const telling = { say: () => undefined, tell: () => undefined } as unknown as Telling;
  return renderToStaticMarkup(
    <SpaceContext value={space}>
      <GoingContext value={going}>
        <TellingContext value={telling}>{it}</TellingContext>
      </GoingContext>
    </SpaceContext>,
  );
};
const wordsOf = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ").trim();

// Scenario: web-pages: A thread on the page
test("a thread has who said what, the oldest first, and a place to reply", () => {
  const html = drawn(<CommentsHere comments={comments({ here: [one({ said: [...one().said, said("sys/tasks/1", "agents/stock", "310 grams.", { is_answer: true, rests_on: [{ key: "a/count", version: 3 }] })] })], names: { "a/count": "The count" } })} />);
  expect(wordsOf(html)).toMatch(/Ana .*how many grams\?.* stock .*310 grams\..*From The count/);
  expect(html).toContain('<b class="men">@stock</b>');
  expect(html).toContain('aria-label="Reply"');
  expect(html).toContain('placeholder="Add a comment. @ asks a person or an agent"');
  expect(html).toContain('id="sys/tasks/1"');
});

// Scenario: web-pages: Someone who only reads
test("who only reads gets the threads and nothing to press, and an empty page says nothing", () => {
  const html = drawn(<CommentsHere comments={comments({ speaks: false, here: [one({ may_resolve: false })] })} />);
  expect(html).toContain("how many grams?");
  expect(html).not.toMatch(/<input|<button/);
  expect(drawn(<CommentsHere comments={comments({ speaks: false, here: [], open: 0 })} />)).toBe("");
});

// Scenario: web-pages: To name somebody asks them
test("an agent that was asked stands in the thread until it answers", () => {
  const asked = (stage: string) => [{ agent: "agents/stock", question: "sys/tasks/1", stage, quiet: false }];
  expect(wordsOf(drawn(<CommentsHere comments={comments({ here: [one({ asked: asked("claimed") })] })} />))).toContain("stock reads the page…");
  expect(wordsOf(drawn(<CommentsHere comments={comments({ here: [one({ asked: asked("ready") })] })} />))).toContain("Nobody has answered yet. It stays here.");
});

// Scenario: web-pages: An answer goes on
test("only an answer has a menu, and only for who may write", () => {
  const answered = [one({ said: [said("sys/tasks/1", "agents/stock", "310", { is_answer: true })] })];
  expect(drawn(<CommentsHere comments={comments({ here: answered })} />)).toContain('aria-label="What to do with this answer"');
  expect(drawn(<CommentsHere comments={comments()} />)).not.toContain("What to do with this answer");
  expect(drawn(<CommentsHere comments={comments({ here: answered, speaks: false })} />)).not.toContain("What to do with this answer");
});

// Scenario: web-pages: The panel lists the threads
test("the panel has all open threads, says the words they are about, and folds what is resolved", () => {
  const at = { passage: { quote: "Splits after heavy rain" } };
  const html = drawn(<CommentsTab comments={comments({ atWords: [one({ thread: "w", at })], resolved: 2 })} />);
  expect(html).toMatch(/<button[^>]*class="qt"[^>]*>.*Splits after heavy rain/);
  expect(wordsOf(html)).toContain("2 resolved");
  expect(html).not.toContain(' id="sys/reviews');
  expect(wordsOf(drawn(<CommentsTab comments={comments({ here: [], open: 0 })} />))).toBe("No open comments.");
});

test("words that are gone from the text are still said", () => {
  expect(wordsOf(drawn(<CommentsHere comments={comments({ here: [one({ at: { passage: { quote: "42 shops" } } })] })} />))).toContain("42 shops (no longer in the text)");
});

// Scenario: web-pages: A thread is resolved
test("a resolved thread can be opened again and takes no reply before that", () => {
  const resolved = one({ resolved: { by: "people/ana", at: NOW } });
  const html = drawn(<CommentsTab comments={comments({ here: [], open: 0, resolved: 1 })} />, { "/v1/page/threads?page=a&resolved=true": { threads: [resolved], open: 0, resolved: 1, newest: 2 } });
  expect(wordsOf(html)).toContain("Open again");
  expect(html).not.toContain('aria-label="Reply"');
});

test("the button in the bar counts the open ones", () => {
  const button = (open: number) => drawn(<CommentsButton open={open} isOn={false} onPress={() => undefined} />);
  expect(button(2)).toContain('aria-label="Comments, 2 open"');
  expect(button(2)).toContain("<i>2</i>");
  expect(button(0)).not.toContain("<i>");
});

// Scenario: page-questions: The page moved on
test("a question says that the page changed since, and a comment between people does not", () => {
  const answered = one({ about: 1, said: [...one().said, said("sys/tasks/1", "agents/stock", "310", { is_answer: true })] });
  expect(wordsOf(drawn(<CommentsHere comments={comments({ here: [answered] })} />)).match(/an older version/g)).toHaveLength(1);
  expect(wordsOf(drawn(<CommentsHere comments={comments({ here: [{ ...answered, about: 2 }] })} />))).not.toContain("older version");
  expect(wordsOf(drawn(<CommentsHere comments={comments({ here: [one({ about: 1 })] })} />))).not.toContain("older version");
});

/// Scenario: web-frame: All that is counted is gone through
test("a thread that stands alone names its words, and says that they are gone only if they are", () => {
  const at = { passage: { quote: "32 pages" } };
  const it = one({ at });
  const alone = (more: Partial<Comments>) => wordsOf(drawn(<OneThread one={it} comments={comments(more)} where="alone" />));
  expect(alone({ here: [], atWords: [it] })).toMatch(/^32 pages (?!\(no longer)/);
  expect(alone({ here: [it], atWords: [] })).toContain("32 pages (no longer in the text)");
  // The words are on the page, so nothing here leads to them.
  expect(drawn(<OneThread one={it} comments={comments({ here: [], atWords: [it] })} where="alone" />)).not.toContain('class="qt" type="button"');
});
