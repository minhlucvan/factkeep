import type { Space } from "../client/space.ts";
import { belowOf, pageOf, placeIn, placesIn } from "./questions.ts";

/** So long a pointer or the keyboard rests on a link before its page is asked for. Whoever only passes is faster. */
const RESTS = 60;

/** What a page needs before it can be drawn. An answer says nothing about somebody having looked at it. */
export function questionsAhead(to: string, origin: string, before: string): string[] {
  const at = URL.parse(to);
  if (at?.origin !== origin || !at.pathname.startsWith(`${before}/`) || at.search) return [];
  const place = placeIn(at.pathname.slice(before.length), at.searchParams);
  return place ? [placesIn(place.split("/").slice(0, -1).join("/")), pageOf(place), belowOf(place)] : [];
}

/** Tells of a link once somebody rests on it. */
export class Resting {
  #at: string | undefined;
  #timer: ReturnType<typeof setTimeout> | undefined;
  readonly #tell: (to: string) => void;

  constructor(tell: (to: string) => void) {
    this.#tell = tell;
  }

  on(to: string | undefined): void {
    if (to === this.#at) return;
    clearTimeout(this.#timer);
    this.#at = to;
    if (to) this.#timer = setTimeout(() => this.#tell(to), RESTS);
  }
}

/** Asks for a page as soon as somebody rests on a link to it, so that it is there with the click. What it gives ends that. */
export function asksAhead(space: Space, before: string): () => void {
  const resting = new Resting((to) => questionsAhead(to, location.origin, before).forEach((question) => space.answers.ahead(question)));
  const look = ({ target }: Event) => resting.on(target instanceof Element ? target.closest("a")?.href : undefined);
  for (const name of ["pointerover", "focusin"]) document.addEventListener(name, look, { passive: true });
  return () => {
    resting.on(undefined);
    for (const name of ["pointerover", "focusin"]) document.removeEventListener(name, look);
  };
}
