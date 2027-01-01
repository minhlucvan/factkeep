/** What Create a space does when it starts with AI: make the space first, keep the files in it, and prepare its onboarding task. */
import type { JobShown } from "../../client/jobs.ts";
import type { SpaceMade } from "../../client/shapes.ts";
import type { Space } from "../../client/space.ts";
import { Wire } from "../../client/wire.ts";
import { SPACES } from "../questions.ts";
import { forAdmin, onboardingJob, onboardingText, sha256Of, sourcesKey, type Saver } from "./space.ts";

export type SpaceTalk = Pick<Space, "act" | "keepFile">;
export type PickedBuild = { path: string; file: File };

export const makeSpace = (space: Pick<Space, "act">, name: string): Promise<SpaceMade> => space.act<SpaceMade>("/v1/spaces", { name: name.trim() }, [SPACES]);

/** The space that was just made, reached through its own address. The one-time key is never shown. */
export const openSpace = (address: string): Saver => {
  const wire = new Wire(`/s/${address}`);
  return { act: (path, body) => wire.act(path, body), keepFile: (sha256, bytes, stop) => wire.keepFile(sha256, bytes, stop) };
};

export type OnboardingAsk = {
  /** Makes the new space. */
  makeSpace: (name: string) => Promise<SpaceMade>;
  /** Opens that space for the writes that follow. */
  open: (address: string) => Saver;
  onProgress?: (done: number, total: number) => void;
  stop?: AbortSignal;
};

export type Onboarding = { id: string; name: string; instruction: string; picked: readonly PickedBuild[] };
export type Onboarded = { made: SpaceMade; page: string };

/**
 * Makes the space first, then keeps the files in a hidden folder of it and makes a real task of its own, plan first,
 * for the space's admin. The task is not handed over: the person reads it and presses Hand over in the app.
 */
export async function prepareOnboarding(io: OnboardingAsk, { id, name, instruction, picked }: Onboarding): Promise<Onboarded> {
  const cleanName = name.trim();
  const made = await io.makeSpace(cleanName);
  const saver = io.open(made.address);
  const stop = io.stop ?? new AbortController().signal;
  const files: { path: string; size: number; sha256: string }[] = [];
  let done = 0;
  for (const one of picked) {
    const bytes = await one.file.arrayBuffer();
    const sha256 = await sha256Of(bytes);
    await saver.keepFile(sha256, new Blob([bytes]), stop);
    files.push({ path: one.path, size: bytes.byteLength, sha256 });
    done += 1;
    io.onProgress?.(done, picked.length);
  }
  const folder = Object.fromEntries(files.map((one) => [one.path, { sha256: one.sha256, size: one.size }]));
  await saver.act("/v1/team/push", {
    artifacts: [{ key: sourcesKey(id), artifact: { _artifact: { title: `Files for ${cleanName}`, body: { folder } } } }],
  });
  const text = onboardingText({ name: cleanName, instruction, files: files.map(({ path, size }) => ({ path, size })) });
  const job = (await saver.act("/v1/do/job.begin", onboardingJob(id, text))) as JobShown;
  const page = job.page?.key;
  if (!page) throw new Error("the onboarding task was made without a page of its own");
  try {
    await saver.act("/v1/do/task.change", forAdmin(job.task, job.version));
  } catch {
    // Admin is the only assistant of a fresh space, so the task still finds it; the hand-over counts.
  }
  return { made, page };
}
