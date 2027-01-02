//! The properties of a canvas page: the same rows a page has under its title, kept in the canvas artifact.

import { useMemo, useState } from "react";

import type { Page as PageShown } from "../../client/shapes.ts";
import type { KindOfProperty } from "../frame/index.tsx";
import { useDoes } from "../page/doing.ts";
import { WithProperties } from "../page/with-properties.tsx";
import { pageOf, reviewOf, touchedBy } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import "../page/page.css";

/** What a person knows of this canvas page, below its title. A canvas has no page of text, so the server reads its
 * properties from the front matter it keeps in the canvas body; adding and changing a value is the ordinary page.set. */
export function CanvasProperties({ name, version, way }: { name: string; version: number; way: readonly { name: string }[] }) {
    const { value: page } = useAnswer<PageShown>(pageOf(name, version));
    const [adding, setAdding] = useState<KindOfProperty>();
    const touched = useMemo(() => [...touchedBy(name), reviewOf(name), reviewOf(name, version)], [name, version]);
    const does = useDoes(touched, name);
    if (!page) return null;
    return <WithProperties page={page} way={way} adding={adding} onAdding={setAdding} touched={touched} does={does} showEmpty />;
}
