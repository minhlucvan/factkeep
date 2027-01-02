import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { MadeKeyShown } from "./index.tsx";
import { madeKeyWords } from "./logins.ts";

const plain = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");
const ORIGIN = "http://127.0.0.1:4197";
const SECRET = "fk_test_secret";

/// Scenario: team-app: A person's key from Logins and keys is a sign-in link
test("a person's key from Logins and keys is a sign-in link, not the raw key", () => {
  const words = madeKeyWords("people/ana", ORIGIN);
  expect(words.title).toBe("The sign-in link for Ana");
  for (const part of ["Send it to Ana in private", "Opening it signs them in at http://127.0.0.1:4197", "Nobody can see it again"]) expect(words.says).toContain(part);
  const html = renderToStaticMarkup(<MadeKeyShown name="people/ana" secret={SECRET} from={ORIGIN} onDone={() => undefined} />);
  expect(html).toContain('value="http://127.0.0.1:4197/sign-in#fk_test_secret"');
  expect(plain(html)).toContain("Copy link");
  expect(plain(html)).not.toContain(SECRET);
  expect(plain(html)).not.toContain("Copy the key");
});

/// Scenario: team-app: A key for an agent stays a key
test("an agent's key from Logins and keys is still shown once as a key", () => {
  const words = madeKeyWords("agents/writer", ORIGIN);
  expect(words.title).toBe("The key of writer");
  expect(words.says).toBe("Copy it now. Nobody can see it again, also not here.");
  const html = renderToStaticMarkup(<MadeKeyShown name="agents/writer" secret={SECRET} from={ORIGIN} onDone={() => undefined} />);
  expect(html).toContain('value="fk_test_secret"');
  expect(plain(html)).toContain("Copy the key");
  expect(plain(html)).not.toContain("Copy link");
  expect(html).not.toContain("/sign-in#");
});
