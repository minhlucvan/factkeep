import type { GrantView, Recipe, VaultEntry } from "../../client/shapes.ts";
import type { SignName } from "../../design/signs.tsx";
import type { Look, Tone } from "../../design/tile.tsx";

type Mark = { tone: Tone; sign: SignName; own?: string };

/** The known providers and services, with the colour and letter that a person sees. */
const KNOWN: Record<string, Mark> = {
  deepseek: { tone: "blue", sign: "key", own: "D" },
  anthropic: { tone: "orange", sign: "key", own: "A" },
  openai: { tone: "teal", sign: "key", own: "O" },
  openrouter: { tone: "grey", sign: "key", own: "R" },
  github: { tone: "grey", sign: "key", own: "G" },
  stripe: { tone: "green", sign: "key", own: "S" },
  slack: { tone: "pink", sign: "key", own: "L" },
  notion: { tone: "grey", sign: "key", own: "N" },
  postgres: { tone: "teal", sign: "key", own: "P" },
};

/** One of so many colours, always the same for the same name. */
const TONES: readonly Tone[] = ["grey", "orange", "yellow", "green", "teal", "blue", "pink"];
const steady = (words: string): Tone => {
  const sum = [...words].reduce((all, letter) => (all * 31 + (letter.codePointAt(0) ?? 0)) >>> 0, 7);
  return TONES[sum % TONES.length] as Tone;
};

const initial = (name: string): string => [...name.trim()][0]?.toLocaleUpperCase("en-GB") ?? "?";

/** The sign of a recipe, or of one that Factkeep does not know. */
export function recipeLook(recipe: Pick<Recipe, "key" | "name">): Look {
  const known = KNOWN[recipe.key];
  return known ? { ...known } : { sign: "key", tone: steady(recipe.name), own: initial(recipe.name) };
}

/** The sign of a vault entry: a provider or service uses its recipe’s sign, a secret has a lock and a value a text sign. */
export function entryLook(entry: Pick<VaultEntry, "key" | "name" | "kind" | "recipe">): Look {
  if (entry.kind === "secret") return { sign: "lock", tone: "grey" };
  if (entry.kind === "value") return { sign: "text", tone: "grey" };
  const known = entry.recipe ? KNOWN[entry.recipe] : undefined;
  return known ? { ...known } : { sign: "key", tone: steady(entry.name), own: initial(entry.name) };
}

/** The sign of one grant, by the kind of entry that it gives. */
export function grantLook(grant: Pick<GrantView, "kind">): Mark {
  if (grant.kind === "service") return { sign: "shield", tone: "green" };
  if (grant.kind === "secret") return { sign: "lock", tone: "grey" };
  return { sign: "text", tone: "grey" };
}

/** The sign of a program in a window, for the button that opens it with a profile. */
export const LAUNCH_LOOKS = {
  claude: { name: "Claude Code", sign: "prompt", tone: "orange" },
  codex: { name: "Codex", sign: "brackets", tone: "grey" },
} as const satisfies Record<"claude" | "codex", { name: string; sign: SignName; tone: Tone }>;

