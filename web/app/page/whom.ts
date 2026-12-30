import type { Members } from "../../client/shapes.ts";
import { MEMBERS } from "../questions.ts";
import { useAnswer, useSpace } from "../using.tsx";
import { isAgent } from "../words.ts";

/** The people whom one can name with `@`. */
export function useWhom(isOn = true): { people: string[] } {
  const { me } = useSpace();
  const { value } = useAnswer<Members>(isOn ? MEMBERS : null);
  return { people: (value?.members ?? []).filter(({ name, stands }) => !isAgent(name) && name !== me.name && stands !== "out").map(({ name }) => name) };
}
