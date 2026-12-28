import { DOMSerializer } from "@tiptap/pm/model";
import { expect, test } from "vitest";

import { schema } from "./schema.ts";

/** What stands on the screen for one part, as ProseMirror is told. */
const drawn = (node: object) => {
  const one = schema.nodeFromJSON(node);
  return JSON.stringify(DOMSerializer.nodesFromSchema(schema)[one.type.name]!(one));
};

test("signs that nobody sees have a mark in a link by name and in a tag of others, and the page keeps them", () => {
  for (const node of [
    { type: "mention", attrs: { text: "[[Pay\u202Etxt.exe]]" } },
    { type: "asIsWords", attrs: { text: "<kbd>\u200Bx</kbd>" } },
    { type: "asIs", attrs: { text: "<div>\u202Ex</div>" } },
  ]) {
    expect(drawn(node), node.type).toContain("\uFFFD");
    expect(drawn(node), node.type).not.toMatch(/[\u202E\u200B]/);
    expect(schema.nodeFromJSON(node).toJSON()).toMatchObject(node);
  }
});
