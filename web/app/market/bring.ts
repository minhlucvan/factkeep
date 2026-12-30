import type { Space } from "../../client/space.ts";
import { Refusal } from "../../client/wire.ts";
import { AGENTS, PLUGINS, TODAY } from "../questions.ts";
import type { Chosen } from "./words.ts";

const sumOf = async (bytes: ArrayBuffer): Promise<string> => [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map((byte) => byte.toString(16).padStart(2, "0")).join("");

/** Hands in a folder as an agent or a plugin that nobody approved. Its files come first, and it stands there wholly or not
 * at all. Without a version, the server writes over nothing. */
export async function bring(space: Pick<Space, "act" | "keepFile">, { key, files }: Pick<Chosen, "key" | "files">, other = "Give your folder another name."): Promise<void> {
  // Only a page with a safe address may do this.
  if (!globalThis.crypto?.subtle) throw new Error("This browser takes files only at an address that begins with https. Open Factkeep there.");
  const stop = new AbortController().signal;
  const folder: Record<string, { sha256: string; size: number }> = {};
  for (const { path, file } of files) {
    const bytes = await file.arrayBuffer();
    const sha256 = await sumOf(bytes);
    await space.keepFile(sha256, new Blob([bytes]), stop);
    folder[path] = { sha256, size: bytes.byteLength };
  }
  const [place, name] = key.split("/") as [string, string];
  try {
    await space.act("/v1/team/push", { artifacts: [{ key, artifact: { _artifact: { title: name, body: { folder } } } }] }, [AGENTS, PLUGINS, TODAY]);
  } catch (why) {
    if (why instanceof Refusal && ["conflict", "exists", "place_taken"].includes(why.code)) throw new Error(`There is ${place === "agents" ? "an agent" : "a plugin"} “${name}” here already, and it stays as it is. ${other}`);
    throw why;
  }
}
