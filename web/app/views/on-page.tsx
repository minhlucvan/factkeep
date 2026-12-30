import { useState } from "react";

import type { ShownView } from "../../client/views.ts";
import { Refusal } from "../../client/wire.ts";
import { Waiting } from "../frame/index.tsx";
import { pageAddress } from "../journal/index.tsx";
import { viewOf } from "../questions.ts";
import { useAnswer, useGoing } from "../using.tsx";
import { GONE } from "../words.ts";
import { View, type Turned, type ViewActs } from "./view.tsx";

type Own = {
  /** The key of the view. */
  view: string;
  /** The page on which it stands. */
  on: string;
  /** The words of its link on that page. Without any, the view has its own name. */
  title?: string | undefined;
  /** What that page sets. */
  set?: Turned | undefined;
  /** What whoever may write there can do with it. */
  acts?: Omit<ViewActs, "open"> | undefined;
  /** Whether it needs no name, because the page is what it is about. */
  isAlone?: boolean;
};

/** A view that stands on a page. What somebody turns counts for them, and until they leave. */
export function ViewOnPage({ view, on, title, set = {}, acts, isAlone = false }: Own) {
  const { go } = useGoing();
  const [turned, setTurned] = useState<Turned>({});
  const [isWhole, setWhole] = useState(false);
  const asked = { view, on, set: { ...set, ...turned } };
  const { value, why } = useAnswer<ShownView>(viewOf(asked));
  const { value: rest } = useAnswer<ShownView>(isWhole ? viewOf({ ...asked, whole: true }) : null);
  // Until the next answer is there, the last one stays, or the page would jump at each turn.
  const [last, setLast] = useState<ShownView>();
  if (value && value !== last) setLast(value);
  const it = value ?? (why === undefined ? last : undefined);
  if (why instanceof Refusal && why.status === 404) return <p className="soft">{GONE}</p>;
  if (!it) return <Waiting why={why} />;
  return <View it={{ ...it, title: title || it.title }} isAlone={isAlone} rest={rest} onTurn={(now) => setTurned({ ...turned, ...now })} onMore={() => setWhole(true)} acts={{ ...acts, open: () => go(pageAddress(view)) }} />;
}
