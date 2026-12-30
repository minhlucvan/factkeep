import { useMemo } from "react";

import type { Page } from "../../client/shapes.ts";
import { hasWords, partsOf, Text } from "../folder/index.tsx";
import { pageOf } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import type { Entry } from "./index.tsx";

/** What is in an entry of a list, without opening it. Nothing counts as read by it. */
export function Look({ entry: { key, name, element } }: { entry: Entry; onClose: () => void }) {
  const { value: page, why } = useAnswer<Page>(key ? pageOf(key) : null);
  const parts = useMemo(() => (page?.doc ? partsOf(page.doc, page.title) : []), [page]);
  const row = element.closest<HTMLElement>("li, tr");
  // The first line is the name already.
  const says = row?.innerText.split("\n").map((line) => line.trim()).filter((line) => line && line !== name) ?? [];
  return (
    <section id="look" aria-label={`Inside ${name}`} aria-live="polite">
      <h2>
        <bdi>{page?.title ?? name}</bdi>
      </h2>
      {says.length > 0 && <p className="soft">{says.join(" · ")}</p>}
      {page && hasWords(parts) ? <Text parts={parts} links={page.links} values={page.values} opensAll /> : (page || why !== undefined || (!key && !says.length)) && <p className="soft">There is no text in it.</p>}
    </section>
  );
}
