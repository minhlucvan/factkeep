/** What Create a space does to the server: keeps the files, starts the assistant's task, and asks again. */
import type { Assigned, NewTask, SpaceMade } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Wire } from "../../client/wire.ts";
import { SPACES, tasksOf } from "../questions.ts";
import { letters } from "../words.ts";
import {
  briefKey,
  briefText,
  planKey,
  revisionTaskOf,
  sha256Of,
  sourcesKey,
  taskOf,
  type BuildFile,
  type BuildMeta,
} from "./space.ts";

export type SpaceTalk = Pick<Space, "act" | "keepFile">;
export type PickedBuild = { path: string; file: File };

/** A read of one page through `/v1/page`, whose text is the Markdown that was saved. */
export type PageRead = { version: number; newest?: number; text?: { markdown?: string | null } | null; page?: { key?: string; title?: string } };
export const pageReadOf = (key: string): string => `/v1/page?${new URLSearchParams({ key })}`;
export const markdownOf = (read: PageRead | undefined): string | undefined => read?.text?.markdown ?? undefined;

/** The newest tasks of the space, enough to find the tasks of one build by their scope. */
export const BUILD_TASKS = tasksOf({});

export const makeSpace = (space: Pick<Space, "act">, name: string): Promise<SpaceMade> => space.act<SpaceMade>("/v1/spaces", { name: name.trim() }, [SPACES]);

/** The saver of a new space, reached through its own address. The key the server answers is never shown. */
export const openSpace = (address: string): { act: (path: string, body: unknown) => Promise<unknown>; keepFile: (sha256: string, bytes: Blob, stop: AbortSignal) => Promise<unknown> } => {
  const wire = new Wire(`/s/${address}`);
  return { act: (path, body) => wire.act(path, body), keepFile: (sha256, bytes, stop) => wire.keepFile(sha256, bytes, stop) };
};

/** The bytes that were kept while the build was planned, read back from the current space. */
export async function readKept(workspace: string, sha256: string): Promise<Blob> {
  return new Wire(`/s/${workspace}`).file(`/v1/files/${sha256}`);
}

export type StartAsk = {
  space: SpaceTalk;
  id: string;
  name: string;
  agent: string;
  instruction: string;
  picked: readonly PickedBuild[];
  onProgress?: (done: number, total: number) => void;
  stop?: AbortSignal;
};

/** Keeps every chosen file, writes the brief and the hidden folder of files, and makes the task for the chosen assistant. */
export async function startBuild({ space, id, name, agent, instruction, picked, onProgress, stop = new AbortController().signal }: StartAsk): Promise<BuildMeta> {
  const files: BuildFile[] = [];
  let done = 0;
  for (const one of picked) {
    const bytes = await one.file.arrayBuffer();
    const sha256 = await sha256Of(bytes);
    const text = /\.(md|markdown)$/i.test(one.path);
    await space.keepFile(sha256, new Blob([bytes]), stop);
    files.push({ path: one.path, size: bytes.byteLength, sha256, text, media: one.file.type || (text ? "text/markdown" : "application/octet-stream") });
    done += 1;
    onProgress?.(done, picked.length);
  }
  const meta: BuildMeta = { id, name: name.trim(), agent, instruction: instruction.trim(), files };
  const folder = Object.fromEntries(files.map((one) => [one.path, { sha256: one.sha256, size: one.size }]));
  await space.act("/v1/team/push", { artifacts: [{ key: sourcesKey(id), artifact: { _artifact: { title: `Files for the new space “${meta.name}”`, body: { folder } } } }] }, []);
  await space.act("/v1/do/page.save", { key: briefKey(id), title: `New space: ${meta.name}`, text: briefText(meta) }, []);
  const made = await space.act<Assigned>("/v1/do/task.assign", { tasks: [taskOf(meta)] }, []);
  if (!made.tasks[0]) throw new Error("the task for the assistant could not be found");
  return meta;
}

/** Makes a follow-up task for the same assistant, with the previous plan and the person's words. */
export async function askForChanges(space: Pick<Space, "act">, meta: BuildMeta, previous: number, feedback: string): Promise<string> {
  const task: NewTask = revisionTaskOf(meta, previous, feedback, letters(4));
  const made = await space.act<Assigned>("/v1/do/task.assign", { tasks: [task] }, []);
  return made.tasks[0] ?? "";
}

/** Moves the hidden plan and brief to the trash. Best effort: the build already happened or was let go.
 * The hidden folder of files cannot go through the trash: it is no text and it is no listed page. It stays hidden. */
export async function dropBuild(space: Pick<Space, "act">, pages: readonly { key: string; version: number }[]): Promise<void> {
  for (const { key, version } of pages) {
    if (!key.startsWith("space-builds/") || version <= 0) continue;
    try {
      await space.act("/v1/do/page.trash", { key, saw: version }, []);
    } catch {
      // A hidden page that is still there is no harm to the space; nothing of it is listed.
    }
  }
}

/** The plan page and the brief of a build, for the places that name them. */
export const buildPlanKey = planKey;
