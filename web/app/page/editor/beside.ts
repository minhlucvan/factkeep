import type { Node as Part } from "@tiptap/pm/model";

import { plain } from "../../../client/plain.ts";
import { calledBox } from "../../words.ts";
import { wordsOf } from "./schema.ts";

/** What a person reads of these parts. */
export const readsAs = (parts: readonly Part[]): string => parts.map(wordsOf).join("\n");

const LOOKS: Record<string, string> = { bold: "Bold", italic: "Italic", strike: "Struck out", code: "Code" };
const KINDS: Record<string, string> = { blockquote: "A quotation", codeBlock: "Code", paragraph: "Text" };

/** Everything about these parts that their words alone do not say, each in one line, in the order of the text. */
function aboutAll(parts: readonly Part[]): string[] {
  const all: string[] = [];
  const see = (node: Part, isTop: boolean) => {
    const { type, attrs } = node;
    const said = `“${plain(node.text ?? wordsOf(node)).replace(/\s+/g, " ").trim()}”`;
    if (type.name === "heading") all.push(`${said} is a heading of level ${attrs["level"]}`);
    else if (type.name === "listItem") all.push(attrs["done"] === null ? `${said} is a line of a list` : `${said} is ${attrs["done"] ? "ticked" : "not ticked"}`);
    else if (type.name === "tableRow") all.push(`A row: ${node.children.map((cell) => plain(wordsOf(cell)) || "empty").join(" | ")}`);
    else if (type.name === "callout" || type.name === "toggle") all.push(`${said} is in a box: ${attrs["word"] ? plain(String(attrs["word"])) : calledBox("note")}${attrs["fold"] ? `, ${attrs["fold"]}` : ""}`);
    else if (type.name === "orderedList") all.push(`A list with numbers, from ${attrs["start"]}`);
    else if (KINDS[type.name] && (isTop || type.name !== "paragraph")) all.push(`${KINDS[type.name]}${attrs["language"] ? ` in ${plain(String(attrs["language"]))}` : ""}: ${said}`);
    for (const { type, attrs } of node.marks) {
      if (type.name === "link") all.push(`${said} leads to ${plain(String(attrs["href"]))}${attrs["title"] ? `, with the words ${plain(String(attrs["title"]))}` : ""}`);
      else if (LOOKS[type.name]) all.push(`${LOOKS[type.name]}: ${said}`);
    }
    node.forEach((one) => see(one, false));
  };
  for (const part of parts) see(part, true);
  return all;
}

/** Whoever chooses between two forms of the same words has to see what differs: what only these parts have, beside those. */
export function beside(these: readonly Part[], those: readonly Part[]): string[] {
  const other = new Set(aboutAll(those));
  const only = [...new Set(aboutAll(these))].filter((one) => !other.has(one));
  if (only.length) return only;
  // Nobody gets two that look alike without a word about it.
  return other.size > new Set(aboutAll(these)).size ? ["Without what the other one has"] : ["The same, but written in another way"];
}
