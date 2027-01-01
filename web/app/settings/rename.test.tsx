import { renderToStaticMarkup } from "react-dom/server";
import { expect, test } from "vitest";

import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
import { AGENTS, AT_WORK, LOGINS, MEMBERS, SPACES } from "../questions.ts";
import { SpaceContext } from "../using.tsx";
import { ownName } from "../words.ts";
import { NameEditor, NameSetting, saveName } from "./rename.tsx";

const plain = (html: string) => html.replaceAll(/<[^>]+>/g, " ").replaceAll(/\s+/g, " ").trim();
const TOUCHES = [SPACES, MEMBERS, AGENTS, AT_WORK, LOGINS].join(" ");

/** A space that only writes down what it is asked to send. */
function aSpace() {
  const calls: string[] = [];
  const space = {
    act: async (path: string, body: unknown, touches: readonly string[]) => {
      calls.push(`act ${path} ${JSON.stringify(body)} ${touches.join(" ")}`);
      return {};
    },
    refreshMe: async () => {
      calls.push("refresh");
    },
  };
  return { calls, space: space as unknown as Space };
}

/// Scenario: team-app: The space is renamed in Settings
test("the name of the space has an Edit control that sends the new name and asks again for what shows it", async () => {
  const { calls, space } = aSpace();
  await saveName(space, "space", "  Larkmoor Seeds  ");
  expect(calls).toEqual([`act /v1/do/space.rename {"name":"Larkmoor Seeds"} ${TOUCHES}`, "refresh"]);
  const shown = renderToStaticMarkup(
    <SpaceContext value={space}><NameSetting kind="space" label="Name" says="At the head of the side list" value="My space" /></SpaceContext>,
  );
  expect(plain(shown)).toBe("Name At the head of the side list My space Edit");
  expect(shown).toContain("<button type=\"button\" class=\"button line\">Edit</button>");
});

/// Scenario: team-app: A person changes their own name in Settings
test("the name of the person has the same Edit control, and it sends their own name", async () => {
  const { calls, space } = aSpace();
  await saveName(space, "you", "Mai Tran");
  expect(calls).toEqual([`act /v1/do/person.rename {"name":"Mai Tran"} ${TOUCHES}`, "refresh"]);
  const shown = renderToStaticMarkup(
    <SpaceContext value={space}><NameSetting kind="you" label="Name" says="How others see you" value="You" /></SpaceContext>,
  );
  expect(plain(shown)).toBe("Name How others see you You Edit");
  // The first person stands as You, and not by the name of their key.
  expect(ownName("people/you")).toBe("You");
  expect(ownName("people/mai-tran")).toBe("Mai Tran");
});

/// Scenario: team-app: A name that is refused says why
test("a name that is refused stays in the field with the refusal beside it, and nothing is asked again", async () => {
  const fields = {
    label: "Name",
    typed: "李小龍",
    why: "Write your name with letters from a to z, at most 60, such as Ana Lee.",
    isSaving: false,
    onChange: () => undefined,
    onSave: () => undefined,
    onCancel: () => undefined,
  };
  const shown = renderToStaticMarkup(<NameEditor {...fields} />);
  expect(plain(shown)).toContain("Save Cancel");
  expect(shown).toContain("value=\"李小龍\"");
  expect(shown).toContain('role="alert"');
  expect(plain(shown)).toContain("Write your name with letters from a to z, at most 60, such as Ana Lee.");
  // A refusal from the server is passed on, and nothing is asked again.
  const refused = {
    act: async () => {
      throw new Refusal(409, { code: "taken", message: "`people/ben` is already the name of somebody else here: choose another name" });
    },
    refreshMe: async () => {
      throw new Error("nobody asks again after a refusal");
    },
  } as unknown as Space;
  await expect(saveName(refused, "you", "Ben")).rejects.toThrow("already the name of somebody else");
});
