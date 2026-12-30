import type { Agents, Offered, PluginList } from "../../client/shapes.ts";
import { nameFrom, nameOf } from "../words.ts";

/** Something that a person can add, and how it stands in this space. */
export type Ware = { id: string; kind: "agent" | "plugin"; name: string; about: string; stands: Stands; handbook?: string; writes?: boolean; files?: readonly string[] };
export type Stands = "new" | "waits" | "here";
/** What the button and the card say of it. */
export const SAYS: Record<Stands, string> = { new: "Add", waits: "Waits for a yes", here: "In this space" };

/** All that comes with the program. The agent with which each space begins comes first. */
export function waresOf({ offers, plugins }: Offered, agents: Agents["agents"], brought: PluginList["plugins"]): Ware[] {
  const ofAgent = (name: string): Stands => {
    const line = agents.find(({ agent }) => agent === `agents/${name}`);
    return !line ? "new" : line.approved === undefined ? "waits" : "here";
  };
  const ofPlugin = (key: string): Stands => {
    const line = brought.find((one) => one.key === key);
    return !line ? "new" : line.versions.some(({ state }) => state === "approved" || state === "let_on") ? "here" : "waits";
  };
  return [
    ...offers.map(({ name, about, handbook, writes }): Ware => ({ id: `agents/${name}`, kind: "agent", name: nameOf(`agents/${name}`), about, handbook, writes, stands: ofAgent(name) })),
    ...plugins.map(({ key, title, about, files }): Ware => ({ id: key, kind: "plugin", name: title, about, files, stands: ofPlugin(key) })),
  ];
}

export type Shelf = "all" | "agents" | "plugins";
/** What stands on one shelf and has these words. */
export function found(all: readonly Ware[], shelf: Shelf, words: string): Ware[] {
  const asked = words.trim().toLowerCase();
  return all.filter(({ kind, name, about }) => (shelf === "all" || shelf === `${kind}s`) && `${name} ${about}`.toLowerCase().includes(asked));
}

/** A folder of a person's computer has at most so many files. More is a whole project, chosen by mistake. */
export const MOST = 200;
export type Chosen = { key: string; files: { path: string; file: File }[]; left: number };

/** What a chosen folder brings, or why it brings nothing. The browser names each file with the folder in front. */
export function chosen(all: readonly File[]): Chosen | { why: string } {
  const [folder = ""] = (all[0]?.webkitRelativePath ?? "").split("/");
  if (!all.length || !folder) return { why: "There is no file in this folder." };
  const inside = all.map((file) => ({ path: file.webkitRelativePath.slice(folder.length + 1), file }));
  const isKept = ({ path }: { path: string }) => !path.split("/").some((part) => part.startsWith(".") || part.startsWith("node_") && part.endsWith("modules") && part.length === 12);
  const files = inside.filter(isKept);
  const has = (name: string) => files.some(({ path }) => path === name);
  const place = has("plugin.toml") ? "plugins" : has("AGENTS.md") ? "agents" : undefined;
  if (!place) return { why: `“${folder}” is no agent and no plugin. An agent has a file AGENTS.md at the top of its folder, and a plugin has plugin.toml.` };
  if (files.length > MOST) return { why: `“${folder}” has ${files.length} files, and at most ${MOST} come in. Choose the folder of the agent or the plugin alone.` };
  return { key: `${place}/${nameFrom(folder)}`, files, left: inside.length - files.length };
}
