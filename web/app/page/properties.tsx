import { useEffect, useRef, useState, type KeyboardEvent } from "react";

import type { ChangedField, Column, Held, Kind, Page } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { calledIn, columnOf, isDay, KIND, OneValue, said } from "../folder/index.tsx";
import { NewProperty, type KindOfProperty } from "../frame/index.tsx";
import { nameOf, lastPart, nameInWords } from "../words.ts";
import { When } from "./parts.tsx";

/** The sign and the picture of the page, for a server that does not say which fields only tell how the page looks. */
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

/** The words that a property was written under before, with its id. An older page still has them. */
export type Older = Readonly<Record<string, string>>;
export const olderIn = (properties: readonly { id: string; was?: string[]; removed?: boolean }[] = []): Older => Object.fromEntries(properties.filter(({ removed }) => !removed).flatMap(({ id, was = [] }) => was.map((word) => [word, id])));

export type Row = { column: Column; value: Held; changed?: ChangedField };
/** The rows above the text, and what changed and has no row any more. */
export function rowsIn({ properties: { list }, fields = [], look }: Page, columns: readonly Column[], older: Older = {}): { rows: Row[]; apart: ChangedField[] } {
  // They are drawn, and are no rows. All three can also be what the page is about, and only the server can tell.
  const drawn = look ? Object.keys(look) : DRAWN;
  const seen = list.filter(({ name }) => !drawn.includes(name));
  // Two with one name are two rows, and nobody can say which of them changed.
  const hasRow = ({ name }: ChangedField) => seen.filter((one) => one.name === name).length === 1;
  const rows: Row[] = seen.map(({ name, held, choice }) => {
    const changed = fields.find((one) => one.name === name && hasRow(one));
    return { column: columnOf(columns, `field:${name}`) ?? columns.find(({ id }) => id === older[name]) ?? guessed(name, held, !!choice), value: held, ...(changed && { changed }) };
  });
  // The folder says that its pages have these too.
  const missing = columns.filter((one) => !one.id.startsWith("field:") && !drawn.includes(one.name) && !rows.some(({ column }) => column.id === one.id));
  rows.push(...missing.map((column) => ({ column, value: null })));
  return { rows, apart: fields.filter((one) => !drawn.includes(one.name) && !hasRow(one)) };
}

const whoDid = ({ by, folder }: ChangedField): string => (folder ? `the folder ${lastPart(folder)}` : nameOf(by.agent ?? by.person ?? "someone"));

/** What the server calls the kinds that a person chooses from. */
export const KINDS: Record<KindOfProperty, Kind> = { text: "words", number: "number", select: "choice", date: "date", person: "who", page: "page", check: "check" };
const NAMES: Record<KindOfProperty, string> = { text: "Text", number: "Number", select: "Choice", date: "Date", person: "Person", page: "Page", check: "Checkbox" };

/** Why nobody can use this name, or nothing. Two that differ only in capitals cannot be told apart. */
export function whyNoName(name: string, taken: readonly Column[]): string | undefined {
  if (!name) return "Give it a name first.";
  const word = name.toLowerCase();
  if (DRAWN.includes(word) || taken.some((one) => [one.name, calledIn(one)].some((other) => other.toLowerCase() === word))) return "This name is taken. Choose another one.";
  return undefined;
}
/** The name of its kind, and with a number if that is taken. */
export function freeName(kind: KindOfProperty, taken: readonly Column[]): string {
  const name = NAMES[kind];
  for (let turn = 1; ; turn++) {
    const next = turn === 1 ? name : `${name} ${turn}`;
    if (!whyNoName(next, taken)) return next;
  }
}

type Own = {
  /** What a new property holds, while a person gives it a name. */
  adding: KindOfProperty | undefined;
  onAdding: (kind: KindOfProperty | undefined) => void;
  /** Says whether it worked. */
  onAdd: (name: string, kind: Kind) => Promise<boolean>;
  onTell: (why: string) => void;
  page: Page;
  columns: readonly Column[];
  older: Older;
  onPut: (column: Column, was: Held, now: Held) => Promise<void>;
  /** This person saw what others changed. */
  onSeen: () => void;
};

/** What is known about the page, below its title. A press on a value changes it where it stands. */
export function Properties({ page, columns, older, adding, onAdding, onAdd, onTell, onPut, onSeen }: Own) {
  const [fresh, setFresh] = useState<string>();
  const more = useRef<HTMLButtonElement>(null);
  const isLeft = useRef(false);
  // Whoever leaves a new property without making it is back where they began.
  useEffect(() => {
    if (!adding && isLeft.current) more.current?.focus();
    isLeft.current = false;
  }, [adding]);
  const [isAll, setAll] = useState(false);
  const { rows, apart } = rowsIn(page, columns, older);
  const { beside } = page.properties;
  const writes = page.writes && page.version === page.newest && !page.trashed;
  if (!rows.length && !beside.length && !apart.length && !adding) return null;
  const isEmpty = ({ column, value, changed }: Row) => column.name !== fresh && (value === null || (Array.isArray(value) && !value.length)) && !changed;
  const empty = rows.filter(isEmpty);
  // Many empty ones say nothing, and take the room of the text.
  const isFolded = !isAll && empty.length > 1;
  const count = rows.filter(({ changed }) => changed).length + apart.length;
  return (
    <section className="props" aria-label="Properties">
      {(isFolded ? rows.filter((one) => !isEmpty(one)) : rows).map((row, at) => (
        <OneRow key={`${row.column.name} ${at}`} isFresh={row.column.name === fresh} title={page.title} row={row} writes={writes} onPut={(was, now) => onPut(row.column, was, now)} />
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
      {adding && (
        <NewName
          key={adding}
          kind={adding}
          first={freeName(adding, rows.map(({ column }) => column))}
          why={(name) => whyNoName(name, rows.map(({ column }) => column))}
          onTell={onTell}
          onEnd={() => {
            isLeft.current = true;
            onAdding(undefined);
          }}
          onAdd={async (name) => {
            if (await onAdd(name, KINDS[adding])) {
              setFresh(name);
              onAdding(undefined);
              return true;
            }
            return false;
          }}
        />
      )}
      {writes && !adding && (
        <NewProperty
          trigger={
            <button ref={more} type="button" className="more">
              + Add a property
            </button>
          }
          onChoose={onAdding}
        />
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

function OneRow({ title, row: { column, value, changed }, writes, isFresh, onPut }: { title: string; row: Row; writes: boolean; isFresh: boolean; onPut: (was: Held, now: Held) => Promise<void> }) {
  const line = useRef<HTMLDivElement>(null);
  // Whoever made it goes on with its value.
  useEffect(() => {
    if (isFresh) line.current?.querySelector<HTMLElement>("button")?.focus();
  }, [isFresh]);
  const drawn = <OneValue title={title} value={value} column={column} writes={writes} onPut={onPut} />;
  return (
    <div className="prop" ref={line}>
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

/** The row of a property that has no name yet. Enter makes it, and Escape leaves it. */
function NewName({ kind, first, why, onAdd, onTell, onEnd }: { kind: KindOfProperty; first: string; why: (name: string) => string | undefined; onAdd: (name: string) => Promise<boolean>; onTell: (why: string) => void; onEnd: () => void }) {
  const box = useRef<HTMLInputElement>(null);
  const [name, setName] = useState(first);
  const isSending = useRef(false);
  useEffect(() => box.current?.select(), []);
  const make = async () => {
    if (isSending.current) return;
    const problem = why(name.trim());
    if (problem) {
      onTell(problem);
      return box.current?.focus();
    }
    isSending.current = true;
    if (!(await onAdd(name.trim()))) {
      isSending.current = false;
      box.current?.focus();
    }
  };
  const press = (event: KeyboardEvent) => {
    // The letter is not finished yet, in a language that is written in several steps.
    if (event.nativeEvent.isComposing) return;
    if (event.key === "Escape") onEnd();
    if (event.key === "Enter") {
      event.preventDefault();
      void make();
    }
  };
  return (
    <div className="prop">
      <span className="name">
        <Sign name={KIND[KINDS[kind]].sign} />
        <input ref={box} className="writing" aria-label="Name of the new property" maxLength={100} value={name} onChange={(event) => setName(event.target.value)} onKeyDown={press} />
      </span>
      <span className="value">
        <button type="button" className="line" onClick={() => void make()}>
          Add
        </button>
      </span>
    </div>
  );
}
