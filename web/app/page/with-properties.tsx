import { useMemo, useState } from "react";

import type { Called, ChangedCollection, Column, Held, Kind, Page as PageShown, PageAt, ValueWaits } from "../../client/shapes.ts";
import { calledIn, LinkedContext, linkedIn, said, type Rows } from "../folder/index.tsx";
import type { KindOfProperty } from "../frame/index.tsx";
import { belowOf, calledOf, rowsOf, valueOf } from "../questions.ts";
import { useAnswer, useSpace, useTelling } from "../using.tsx";
import { nameInWords, parents, placeName, whyOf } from "../words.ts";
import type { Does } from "./doing.ts";
import { olderIn, Properties, withNew } from "./properties.tsx";

/** The properties, with what the folder around the page says of them. */
export function WithProperties({ page, way, adding, onAdding, touched, does }: { page: PageShown; way: readonly { name: string }[]; adding: KindOfProperty | undefined; onAdding: (kind: KindOfProperty | undefined) => void; touched: readonly string[]; does: Does }) {
  const space = useSpace();
  const { key } = page;
  const place = parents(key).at(-1);
  const { value: around } = useAnswer<Rows>(place ? rowsOf({ in: place, limit: 1 }) : null);
  /** Those that this person made here. The folder knows one as soon as a page has a value for it. */
  const [made, setMade] = useState<readonly Column[]>([]);
  const columns = useMemo(() => withNew(around?.columns ?? [], made), [around, made]);
  const linked = linkedIn({ groups: [{ rows: [{ fields: Object.fromEntries(page.properties.list.map(({ name, held }) => [name, held])) }] }], columns } as unknown as Rows);
  const { value: called } = useAnswer<Called>(calledOf(linked));
  const { tell, say } = useTelling();
  const put = async (column: Column, was: Held, now: Held) => {
    await space.act<PageAt>("/v1/do/page.set", { key, ...(place && { in: place }), name: column.name, was, now }, touched);
    if (!place || !around || !made.includes(column)) return;
    // The server describes no property that no page has, so its kind comes behind its first value. The value stands,
    // also if this does not work.
    const what = { type: { property: `field:${column.name}`, type: column.kind } };
    try {
      await space.act<ChangedCollection>("/v1/do/collection.change", { in: place, ...(around.saw !== null && { saw: around.saw }), what }, [rowsOf({ in: place, limit: 1 }), belowOf(place)]);
    } catch (error) {
      tell(whyOf(error));
    }
  };
  /** The place keeps the name, so all its pages have it. No page is written anew. */
  const rename = async (column: Column, name: string, before = calledIn(column), saw = around?.saw ?? null) => {
    const done = await does<ChangedCollection>("/v1/do/collection.change", { in: place, ...(saw !== null && { saw }), what: { rename: { property: column.id, name } } }, [rowsOf({ in: place!, limit: 1 }), belowOf(place!)]);
    if (done) say({ says: `${before} is called ${name} now.`, undo: () => void rename(column, before, name, done.saw ?? null) });
  };
  const take = async (name: string, { what, version, held }: ValueWaits, yes: boolean) => {
    const before = page.properties.list.find((one) => one.name === name)?.held ?? null;
    if (!(await does("/v1/do/value.take", { key, saw: page.version, name, what, version, yes }, [valueOf(key, name)]))) return;
    const words = said(held, "words") || "nothing";
    if (!yes) return say({ says: `You said no to ${words}.` });
    say({ says: `${nameInWords(name)} is ${words} now.`, undo: () => void does("/v1/do/page.set", { key, ...(place && { in: place }), name, was: held, now: before }, [valueOf(key, name)]) });
  };
  /** It is on this page until it has a value, and then the folder has it. */
  const add = (name: string, kind: Kind) => setMade([...made, { name, id: name, called: name, kind }]);
  return (
    <LinkedContext value={called?.names ?? {}}>
      <Properties page={page} columns={columns} older={olderIn(around?.collection.properties as { id: string; was?: string[] }[] | undefined)} adding={adding} onAdding={onAdding} onAdd={add} onTell={tell} onPut={put} renaming={place && around ? { place: way.at(-1)?.name ?? placeName(place), onRename: (column, name) => void rename(column, name) } : undefined} me={space.me.name} onTake={take} onSeen={() => void does("/api/page/seen", { key, upto: page.upto })} />
    </LinkedContext>
  );
}
