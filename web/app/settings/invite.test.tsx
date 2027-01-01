import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import { signInLinkOf, signInLinkTitle, signInLinkWords } from "../../design/sign-in-link.ts";
import { SignInLink } from "../../design/sign-in-link.tsx";
import { inviteWords } from "./invite.tsx";

const plain = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ");
const ORIGIN = "http://127.0.0.1:4197";
const SECRET = "fk_test_secret";

/// Scenario: team-app: Inviting a person shows a sign-in link
test("an invited person gets a sign-in link with Copy link, and never the key", () => {
  const made = inviteWords.made("Ana", ORIGIN);
  expect(inviteWords.button).toBe("Make a sign-in link");
  expect(made.title).toBe(signInLinkTitle("Ana"));
  expect(made.title).toBe("The sign-in link for Ana");
  expect(made.says).toBe(signInLinkWords("Ana", ORIGIN));
  for (const part of ["Send it to Ana in private", "Opening it signs them in at http://127.0.0.1:4197", "Nobody can see it again"]) expect(made.says).toContain(part);
  expect(signInLinkOf(ORIGIN, SECRET)).toBe("http://127.0.0.1:4197/sign-in#fk_test_secret");

  const html = renderToStaticMarkup(<SignInLink name={made.title} from={ORIGIN} words={SECRET} onDone={() => undefined} />);
  expect(html).toContain('value="http://127.0.0.1:4197/sign-in#fk_test_secret"');
  expect(html.toLowerCase()).toContain("readonly");
  for (const part of ["Copy link", "Done"]) expect(plain(html)).toContain(part);
  // The secret stands only in the link, never as text a person copies as a key.
  expect(plain(html)).not.toContain(SECRET);
  expect(plain(html)).not.toContain("Copy the key");
});
