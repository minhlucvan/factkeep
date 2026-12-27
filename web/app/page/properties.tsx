import { useState } from "react";

import type { ChangedField, Column, Held, Page } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { calledIn, columnOf, isDay, KIND, OneValue, said } from "../folder/index.tsx";
import { nameOf, lastPart, nameInWords } from "../words.ts";
import { When } from "./parts.tsx";

/** The sign and the picture of the page. They are drawn, and are no rows. A colour can be a real property. */
const DRAWN = ["icon", "cover"];

/** What a property holds, if nobody described it. */
export function guessed(name: string, held: Held, isChoice: boolean): Column {
  const [first] = [held].flat();
  const kind = isChoice
    ? "choice"
    : typeof first !== "string"
      ? "words"
      : Array.isArray(held)
        ? "many"
        : first === "true" || first === "false"
          ? "check"
          : isDay(first)
            ? "date"
            : /^\[\[[^[\]]+\]\]$/.test(first)
              ? "page"
              : /^-?\d+([.,]\d+)?$/.test(first)
                ? "number"
                : "words";
  return { name, id: `field:${name}`, called: name, kind };
}

export type Row = { column: Column; value: Held; changed?: ChangedField };
/** The rows above the text, and what changed and has no row any more. */
export function rowsIn({ properties: { list }, fields = [] }: Page, columns: readonly Column[]): { rows: Row[]; apart: ChangedField[] } {
  const seen = list.filter(({ name }) => !DRAWN.includes(name));
  // Two with one name are two rows, and nobody can say which of them changed.
  const hasRow = ({ name }: ChangedField) => seen.filter((one) => one.name === name).length === 1;
  const rows = seen.map(({ name, held, choice }) => {
    const changed = fields.find((one) => one.name === name && hasRow(one));
    return { column: columnOf(columns, `field:${name}`) ?? guessed(name, held, !!choice), value: held, ...(changed && { changed }) };
  });
  return { rows, apart: fields.filter((one) => !DRAWN.includes(one.name) && !hasRow(one)) };
}

const whoDid = ({ by, folder }: ChangedField): string => (folder ? `the folder ${lastPart(folder)}` : nameOf(by.agent ?? by.person ?? "someone"));

type Own = {
  page: Page;
  columns: readonly Column[];
  onPut: (column: Column, was: Held, now: Held) => Promise<void>;
  /** This person saw what others changed. */
  onSeen: () => void;
};

/** What is known about the page, below its title. A press on a value changes it where it stands. */
export function Properties({ page, columns, onPut, onSeen }: Own) {
  const [isAll, setAll] = useState(false);
  const { rows, apart } = rowsIn(page, columns);
  const { beside } = page.properties;
  const writes = page.writes && page.version === page.newest && !page.trashed;
  if (!rows.length && !beside.length && !apart.length) return null;
  const isEmpty = ({ value, changed }: Row) => (value === null || (Array.isArray(value) && !value.length)) && !changed;
  const empty = rows.filter(isEmpty);
  // Many empty ones say nothing, and take the room of the text.
  const isFolded = !isAll && empty.length > 1;
  const count = rows.filter(({ changed }) => changed).length + apart.length;
  return (
    <section className="props" aria-label="Properties">
      {(isFolded ? rows.filter((one) => !isEmpty(one)) : rows).map((row, at) => (
        <OneRow key={`${row.column.name} ${at}`} title={page.title} row={row} writes={writes} onPut={(was, now) => onPut(row.column, was, now)} />
      ))}
      {apart.map((one) => (
        <div className="prop" key={one.name}>
          <span className="name">
            <Sign name="text" />
            <bdi>{nameInWords(one.name)}</bdi>
          </span>
          <span className="value">
            <bdi>{said(one.now, "words") || "Gone"}</bdi> <Was one={one} />
          </span>
        </div>
      ))}
      {beside.length > 0 && (
        <p className="soft small beside">
          Also written there: <bdi>{beside.join("\n")}</bdi>
        </p>
      )}
      {isFolded && (
        <button type="button" className="more" onClick={() => setAll(true)}>
          {`Show ${empty.length} empty ones`}
        </button>
      )}
      {count > 0 && page.upto !== undefined && (
        <button type="button" className="more" onClick={onSeen}>
          {count === 1 ? "Seen" : `Seen all ${count}`}
        </button>
      )}
    </section>
  );
}

const Was = ({ one }: { one: ChangedField }) => (
  <span className="soft">
    was <bdi>{said(one.was, "words") || "empty"}</bdi>, changed <When at={one.at} /> by {whoDid(one)}
  </span>
);

function OneRow({ title, row: { column, value, changed }, writes, onPut }: { title: string; row: Row; writes: boolean; onPut: (was: Held, now: Held) => Promise<void> }) {
  const drawn = <OneValue title={title} value={value} column={column} writes={writes} onPut={onPut} />;
  return (
    <div className="prop">
      <span className="name">
        <Sign name={KIND[column.kind].sign} />
        <bdi>{calledIn(column)}</bdi>
      </span>
      <span className="value">
        {value === null && !writes ? <span className="soft">Empty</span> : drawn}
        {changed && <> <Was one={changed} /></>}
      </span>
    </div>
  );
}
