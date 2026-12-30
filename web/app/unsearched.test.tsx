import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Reviewed, Role } from "../client/shapes.ts";
import type { Space } from "../client/space.ts";
import { reviewOf } from "./questions.ts";
import { BeforeYes } from "./thing/index.tsx";
import { Unsearched, UnsearchedIn } from "./unsearched.tsx";
import { SpaceContext } from "./using.tsx";

const plain = (html: string) => html.replaceAll(/<[^>]+>/g, "");
const words = (...files: string[]) => plain(renderToStaticMarkup(<Unsearched files={files} />));
const review = (more: Partial<Reviewed> = {}) => ({ key: "offers/may", version: 2, latest: 2, standing: "waiting", gone: false, unseen: ["quote.pdf"], ...more }) as unknown as Reviewed;
const LINE = "Factkeep could not search all of quote.pdf for passwords. Open it before you say yes.";

/** Scenario: agent-documents: A person decides about a file that nobody can look into */
test("the line names what nobody could search", () => {
  expect(words()).toBe("");
  expect(words("quote.pdf")).toBe(LINE);
  expect(words("")).toBe("Factkeep could not search all of this file for passwords. Open it before you say yes.");
  expect(words("a.pdf", "b.xlsm")).toBe("Factkeep could not search all of a.pdf and b.xlsm for passwords. Open them before you say yes.");
  expect(words("a.pdf", "b.xlsm", "c.pdf")).toContain("all of a.pdf, b.xlsm and c.pdf for");
  expect(words("a.pdf", "b.xlsm", "c.pdf", "d.pdf")).toContain("all of a.pdf, b.xlsm and 2 more files for");
});

/// Scenario: file-views: Nothing to show
test("what nobody can see here is named beside the yes", () => {
  const said = (hidden: string[], files: string[] = []) => plain(renderToStaticMarkup(<Unsearched files={files} hidden={hidden} />));
  expect(said([""])).toBe("This file cannot be shown here. Open it before you say yes.");
  expect(said([""], [""])).toBe("This file cannot be shown here. Factkeep could not search all of this file for passwords. Open it before you say yes.");
  expect(said(["a.zip"])).toBe("a.zip cannot be shown here. Open it before you say yes.");
  expect(said(["a.zip", "b.bin"], ["a.zip"])).toBe("a.zip and b.bin cannot be shown here. Factkeep could not search all of a.zip for passwords. Open them before you say yes.");
});

test("it stands right above what the yes means, and plain", () => {
  const html = renderToStaticMarkup(<BeforeYes review={review()} rule={undefined} role="approve" />);
  expect(plain(html)).toBe(`${LINE}People and agents can rely on it after your yes.`);
  expect(html).not.toContain("class=");
});

test("it is there only while a yes is open for this version and this person may give it", () => {
  const drawn = (more: Partial<Reviewed>, role: Role = "approve") => plain(renderToStaticMarkup(<BeforeYes review={review(more)} rule={undefined} role={role} />));
  expect(drawn({ standing: "accepted" })).toContain(LINE);
  expect(drawn({ standing: "approved" })).toBe("");
  expect(drawn({ latest: 3 })).toBe("");
  expect(drawn({}, "work")).toBe("");
});

test("it stands in Today too, where one says yes without opening the page", () => {
  const drawn = (trashed: boolean, unseen: string[]) => {
    const read = (question: string) => (question === reviewOf("offers/may", 2, 1) ? { answer: { at: 1, value: review({ unseen }) }, state: "fresh" } : {});
    const space = { answers: { read, watch: () => () => undefined } } as unknown as Space;
    return renderToStaticMarkup(
      <SpaceContext value={space}>
        <UnsearchedIn one={{ key: "offers/may", version: 2, before: 1, trashed }} />
      </SpaceContext>,
    );
  };
  // As small and quiet as the sentence below it.
  expect(drawn(false, ["quote.pdf"])).toContain('<p class="soft small">');
  expect(plain(drawn(false, ["quote.pdf"]))).toBe(LINE);
  expect(drawn(false, [])).toBe("");
  expect(drawn(true, ["quote.pdf"])).toBe("");
});
