import { useState } from "react";

import type { ShownView } from "../../client/views.ts";
import { Refusal } from "../../client/wire.ts";
import { Waiting } from "../frame/index.tsx";
import { pageAddress } from "../journal/index.tsx";
import { TODAY, VIEWS, viewOf } from "../questions.ts";
import { useGoing, useSpace } from "../using.tsx";
import { GONE } from "../words.ts";
import { lastOf, useShown } from "./last.ts";
import { onlyForMe } from "./making.ts";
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
  const space = useSpace();
  const [turned, setTurned] = useState<Turned>({});
  const [isWhole, setWhole] = useState(false);
  const [isAll, setAll] = useState(false);
  const asked = { view, on, set: { ...set, ...turned }, ...(isAll && { for_all: true }) };
  const { value, why } = useShown(viewOf(asked));
  const { value: rest } = useShown(isWhole ? viewOf({ ...asked, whole: true }) : null);
  const [last, setLast] = useState<ShownView>();
  const next = lastOf(last, { value, why });
  if (next !== last) setLast(next);
  const it = value ?? (why === undefined ? next : undefined);
  // The file of the version shown, so that whoever may write can keep it only for themselves.
  const mayWrite = space.me.role !== "read";
  const canOnly = mayWrite && value?.has_mine !== true;
  const onlyQuestion = viewOf({ ...asked, file: true });
  const { value: onlyFile } = useShown(canOnly ? onlyQuestion : null);
  // The notice for a view of one's own asks for both files only when the view for all changed.
  const note = value?.all_changed;
  const { value: allFile } = useShown(note ? viewOf({ view, on, for_all: true, file: true }) : null);
  const { value: mineFile } = useShown(note ? viewOf({ view, on, set: { ...set, ...turned }, file: true }) : null);
  if (why instanceof Refusal && why.status === 404) return <p className="soft">{GONE}</p>;
  if (!it) return <Waiting why={why} />;
  const take = async (file: string | undefined) => {
    const saw = value?.view?.version;
    if (file === undefined || saw === undefined) return;
    await space.act("/v1/do/view.save", { view, saw, file, only_for_me: true }, [VIEWS, TODAY, viewOf(asked), viewOf({ view, on, set: { ...set, ...turned }, file: true }), viewOf({ view, on, for_all: true, file: true })]);
  };
  const keepMine = async (file: string | undefined) => {
    if (file === undefined) return;
    const { path, body } = onlyForMe(view, file);
    await space.act(path, body, [VIEWS, TODAY, viewOf(asked), onlyQuestion, viewOf({ view, on, set: { ...set, ...turned }, file: true }), viewOf({ view, on, for_all: true, file: true })]);
  };
  return (
    <View
      it={{ ...it, title: title || it.title }}
      isAlone={isAlone}
      rest={rest}
      onTurn={(now) => setTurned({ ...turned, ...now })}
      onMore={() => setWhole(true)}
      acts={{ ...acts, open: () => go(pageAddress(view)) }}
      onAll={it.yours ? () => setAll(true) : undefined}
      onMine={it.has_mine && !it.yours ? () => setAll(false) : undefined}
      onOnly={canOnly && onlyFile?.file !== undefined ? () => void keepMine(onlyFile?.file) : undefined}
      onTake={it.all_changed ? () => void take(allFile?.file) : undefined}
      onKeep={it.all_changed ? () => void take(mineFile?.file) : undefined}
    />
  );
}
