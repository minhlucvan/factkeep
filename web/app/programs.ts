import type { Telling } from "./using.tsx";

/** How a program or an agent calls this page or property. It stands in its menu alone, and a press copies it. */
export const forPrograms = (name: string) => ({ id: "programs", name: "Name for programs", says: name });

export async function copyName(name: string, { say, tell }: Telling): Promise<void> {
  try {
    await navigator.clipboard.writeText(name);
    say({ says: `“${name}” is copied.` });
  } catch {
    tell(`The browser did not allow it. The name is ${name}`);
  }
}
