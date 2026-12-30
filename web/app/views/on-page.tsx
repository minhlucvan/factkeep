import { useState } from "react";

import type { ShownView } from "../../client/views.ts";
import { Waiting } from "../frame/index.tsx";
import { pageAddress } from "../journal/index.tsx";
import { viewOf } from "../questions.ts";
import { useAnswer, useGoing } from "../using.tsx";
import { View, type Turned } from "./view.tsx";

type Own = {
  /** The key of the view. */
  view: string;
  /** The page on which it stands. */
  on: string;
  /** What that page sets. */
  set?: Turned | undefined;
  /** Takes it off the page, for whoever may write there. */
  onOff?: (() => void) | undefined;
};

/** A view that stands on a page. What somebody turns counts for them, and until they leave. */
export function ViewOnPage({ view, on, set = {}, onOff }: Own) {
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
  if (!it) return <Waiting why={why} />;
  return <View it={it} rest={rest} onTurn={(now) => setTurned({ ...turned, ...now })} onMore={() => setWhole(true)} acts={{ open: () => go(pageAddress(view)), off: onOff }} />;
}
