import { Fragment, useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";

import type { ChangedField, Column, Held, Kind, LeadsTo, OneProperty, Page, ValueWaits } from "../../client/shapes.ts";
import { Sign } from "../../design/signs.tsx";
import { Small } from "../../design/small.tsx";
import { apart, calledIn, columnOf, isDay, KIND, OneValue, OUTSIDE, said, whereTo } from "../folder/index.tsx";
import { NewProperty, type KindOfProperty } from "../frame/index.tsx";
import { folderAddress } from "../questions.ts";
import { copyName } from "../programs.ts";
import { useGoing, useTelling } from "../using.tsx";
import { comesFrom, lastPart, leftOut, nameInWords, nameOf, plainly, whyOf, withUnit } from "../words.ts";
import type { ItsKind } from "./kind.tsx";
import { freeName, KINDS, whyNoName } from "./naming.ts";
import { OfName } from "./of-name.tsx";
import { When } from "./parts.tsx";
import { endOf, Story } from "./value.tsx";

/** What a property holds, if nobody described it. */
export function guessed(name: string, held: Held, isChoice: boolean): Column {
  const [first] = [held].flat();
  const isLinks = Array.isArray(held) && held.length > 0 && held.every((one) => /^\[\[[^[\]]+\]\]$/.test(one));
  const kind = isLinks ? "page" : isChoice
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

export type Lead = { name: string; to: string; isOutside: boolean };
/** Where a value leads: to pages of this space, or out of the app. What is only half an address leads nowhere. */
export const leadsIn = (value: Held, links: Readonly<Record<string, LeadsTo>>): Lead[] =>
  [value].flat().flatMap((words): Lead[] => {
    if (typeof words !== "string") return [];
    if (OUTSIDE.test(words) && !/\s/.test(words)) return [{ name: words, to: words, isOutside: true }];
    const known = /^\[\[[^[\]]+\]\]$/.test(words) && Object.hasOwn(links, words) ? links[words] : undefined;
    const to = known && known.to !== null ? whereTo(known) : undefined;
    return known && to !== undefined ? [{ name: "title" in known ? known.title : words.slice(2, -2), to, isOutside: false }] : [];
  });

/** The words that a property was written under before, with its id. An older page still has them. */
export type Older = Readonly<Record<string, string>>;
export const olderIn = (properties: readonly { id: string; was?: string[]; removed?: boolean }[] = []): Older => Object.fromEntries(properties.filter(({ removed }) => !removed).flatMap(({ id, was = [] }) => was.map((word) => [word, id])));

export type Row = { column: Column; value: Held; changed?: ChangedField; own?: OneProperty };
/** The rows above the text, and what changed and has no row any more. */
export function rowsIn({ properties: { list }, fields = [], look, kind }: Page, columns: readonly Column[], older: Older = {}): { rows: Row[]; apart: ChangedField[] } {
  // They are drawn, and are no rows. All three can also be what the page is about, and only the server can tell.
  const drawn = Object.keys(look);
  // Which kind it is stands as a word below the title.
  const seen = list.filter(({ name }) => !drawn.includes(name) && !(kind?.own && name === "type"));
  // Two with one name are two rows, and nobody can say which of them changed.
  const hasRow = ({ name }: ChangedField) => seen.filter((one) => one.name === name).length === 1;
  const rows: Row[] = seen.map((own) => {
    const { name, held, choice, has, called } = own;
    const known = columnOf(columns, `field:${name}`) ?? columns.find(({ id }) => id === older[name]);
    // What its kind says of it counts more than what the values around it look like.
    const column: Column = has ? { ...known, name, id: has.id, called: called ?? has.name, kind: has.type, ...(has.choices && { choices: has.choices }), ...(has.unit && { unit: has.unit }) } : (known ?? guessed(name, held, !!choice));
    const changed = fields.find((one) => one.name === name && hasRow(one));
    return { column, value: held, own, ...(changed && { changed }) };
  });
  // The folder says that its pages have these too.
  // One that this person just made has only its name. The page can hear of its id before the folder does.
  const stands = (one: Column) => rows.some(({ column }) => column.id === one.id || (one.id === one.name && column.name === one.name));
  const missing = columns.filter((one) => !one.id.startsWith("field:") && !drawn.includes(one.name) && !stands(one));
  rows.push(...missing.map((column) => ({ column, value: null })));
  // Two that would look the same are called as they are written, if both stand on this page.
  const named = apart(rows.map(({ column }) => column));
  return { rows: rows.map((row, at) => ({ ...row, column: named[at]! })), apart: fields.filter((one) => !drawn.includes(one.name) && !hasRow(one)) };
}

/** The properties of the folder, with those that this person just made and the folder does not know yet. */
export const withNew = (columns: readonly Column[], made: readonly Column[]): Column[] => [...made.filter(({ name }) => !columns.some((one) => one.name === name && one.id !== `field:${name}`)), ...columns];

const whoDid = ({ by, folder }: ChangedField): string => (folder ? `the folder ${lastPart(folder)}` : nameOf(by.agent ?? by.person ?? "someone"));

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
  /** Gives a property another name on all pages of its place, and what people call that place. */
  renaming?: { place: string; onRename: (column: Column, name: string) => void } | undefined;
  /** The kind of the page, if it has one. */
  kind?: ItsKind | undefined;
  /** Takes a property off its kind, and so off all its pages. */
  onOffKind?: (column: Column) => void;
  me: string;
  /** Says yes or no to a value that waits. */
  onTake: (name: string, one: ValueWaits, yes: boolean) => Promise<void>;
  /** This person saw what others changed. */
  onSeen: () => void;
  /** Stands even when it has no row yet, so that its first property can be added where it is. */
  showEmpty?: boolean | undefined;
};

/** Whether a row only says the title again. The file and the table keep it. */
const isTitle = ({ value, changed, own }: Row, title: string): boolean => value === title && !changed && !own?.waits && !own?.fits && /^(name|title)$/i.test(own?.name ?? "");

/** What is known about the page, below its title. A press on a value changes it where it stands. */
export function Properties({ page, columns, older, adding, onAdding, onAdd, onTell, onPut, renaming, kind, onOffKind, me, onTake, onSeen, showEmpty }: Own) {
  const [fresh, setFresh] = useState<string>();
  const more = useRef<HTMLButtonElement>(null);
  const isLeft = useRef(false);
  // Whoever leaves a new property without making it is back where they began.
  useEffect(() => {
    if (!adding && isLeft.current) more.current?.focus();
    isLeft.current = false;
  }, [adding]);
  const [isAll, setAll] = useState(false);
  const { rows: all, apart } = rowsIn(page, columns, older);
  const rows = all.filter((row) => !isTitle(row, page.title));
  const { beside } = page.properties;
  const writes = page.writes && page.version === page.newest && !page.trashed;
  if (!rows.length && !beside.length && !apart.length && !adding && !showEmpty) return null;
  const isEmpty = ({ column, value, changed, own }: Row) => !own?.has?.says && column.name !== fresh && calledIn(column) !== fresh && (value === null || (Array.isArray(value) && !value.length)) && !changed;
  const empty = rows.filter(isEmpty);
  // Many empty ones say nothing, and take the room of the text.
  const isFolded = !isAll && empty.length > 1;
  const changed = rows.filter((row) => row.changed);
  const count = changed.length + apart.length;
  // One press is for all of them, so it stands once: at the end of the last line that changed.
  const seen = count > 0 && page.upto !== undefined && (
    <button type="button" className="as-seen" onClick={onSeen}>
      {count === 1 ? "Mark as seen" : "Mark all as seen"}
    </button>
  );
  return (
    <section className="props" aria-label="Properties">
      {(isFolded ? rows.filter((one) => !isEmpty(one)) : rows).map((row, at) => (
        <OneRow key={`${row.column.name} ${at}`} isFresh={row.column.name === fresh || calledIn(row.column) === fresh} kind={kind} onOffKind={onOffKind} page={page} me={me} row={row} leads={leadsIn(row.value, page.links)} writes={writes} seen={!apart.length && row === changed.at(-1) && seen} known={all.map(({ column }) => column).filter((one) => one !== row.column)} renaming={renaming} onPut={(was, now) => onPut(row.column, was, now)} onTake={onTake} onTell={onTell} onGone={() => more.current?.focus()} />
      ))}
      {apart.map((one, at) => (
        <div className="prop" key={one.name}>
          <span className="name">
            <Sign name="text" />
            <bdi>{nameInWords(one.name)}</bdi>
          </span>
          <span className="value">
            <bdi>{said(one.now, "words") || "Gone"}</bdi> <Was one={one} /> {at === apart.length - 1 && seen}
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
          first={freeName(adding, all.map(({ column }) => column))}
          why={(name) => whyNoName(name, all.map(({ column }) => column))}
          onTell={onTell}
          onEnd={() => {
            isLeft.current = true;
            onAdding(undefined);
          }}
          says={kind?.writes ? `For all ${kind.all}` : undefined}
          onAdd={async (name) => {
            // A name that was refused stays in its box.
            if (!(await onAdd(name, KINDS[adding]))) return;
            setFresh(name);
            onAdding(undefined);
          }}
        />
      )}
      {writes && !adding && (
        <NewProperty
          says={kind?.writes ? `For all ${kind.all}` : undefined}
          trigger={
            <button ref={more} type="button" className="more">
              <Sign name="plus" />
              Add a property
            </button>
          }
          onChoose={onAdding}
        />
      )}
    </section>
  );
}

const Was = ({ one, kind = "words" }: { one: ChangedField; kind?: Kind }) => (
  <span className="soft was">
    was <bdi>{said(one.was, kind) || "empty"}</bdi>, changed <When at={one.at} /> by {whoDid(one)}
  </span>
);

type RowOwn = Pick<Own, "kind" | "onOffKind" | "page" | "me" | "onTake" | "onTell" | "renaming"> & { known: readonly Column[]; seen: ReactNode; onGone: () => void; row: Row; leads: Lead[]; writes: boolean; isFresh: boolean; onPut: (was: Held, now: Held) => Promise<void> };
function OneRow({ page, me, row: { column, value, changed, own }, leads, writes, isFresh, seen, known, renaming, kind, onOffKind, onPut, onTake, onTell, onGone }: RowOwn) {
  const line = useRef<HTMLDivElement>(null);
  const telling = useTelling();
  const { link } = useGoing();
  const ofKind = kind?.has.find(({ id }) => id === column.id);
  /** Whether this person may change what it is, wherever that is said. */
  const changes = writes && (!ofKind || (kind!.writes && !ofKind.locked));
  // Whoever made it goes on with its value.
  useEffect(() => {
    if (isFresh) line.current?.querySelector<HTMLElement>("span button")?.focus();
  }, [isFresh]);
  const [isOpen, setOpen] = useState(false);
  const decides = page.may_approve === true && page.version === page.newest && !page.trashed;
  /** Nobody wrote it, so nobody types it, and what the page itself says of it does not count. */
  const isWorkedOut = !!own?.has?.says;
  const end = own && !isWorkedOut && endOf(own, column, me, decides);
  // Where all of a value leads somewhere, the value is the way. Else the menu of its name has it.
  const isLink = leads.length > 0 && leads.length === [value].flat().length;
  const ways = (isLink ? [] : leads).map(({ name, to, isOutside }) => ({ name, isOutside, ...(isOutside ? { href: to, onOpen: () => undefined } : link(to)) }));
  const [isNamed, setNamed] = useState(false);
  // What only this page has can go. What its place gives to all pages stays, and can be empty.
  const canGo = writes && own !== undefined && column.id.startsWith("field:") && (typeof value !== "object" || value === null || Array.isArray(value));
  const off = async () => {
    setNamed(false);
    try {
      await onPut(value, null);
      onGone();
      telling.say({ says: `${calledIn(column)} is off this page.`, undo: () => void onPut(null, value).catch((error: unknown) => onTell(whyOf(error))) });
    } catch (error) {
      onTell(whyOf(error));
    }
  };
  const links = isLink ? <Leads all={leads} /> : undefined;
  const drawn = isWorkedOut ? <WorkedOut own={own} /> : links && !writes ? links : <OneValue title={page.title} value={value} column={column} writes={writes} onPut={onPut} link={links} {...(column.unit && typeof value === "string" && { drawn: <bdi>{withUnit(said(value, column.kind), column.unit)}</bdi> })} />;
  const was = changed && !isWorkedOut && <Was one={changed} kind={column.kind} />;
  const name = calledIn(column);
  return (
    <div className="prop" ref={line}>
      <Small
        name={name}
        isOpen={isNamed}
        onOpen={setNamed}
        trigger={
          <button type="button">
            <Sign name={KIND[column.kind].sign} />
            <bdi>{name}</bdi>
          </button>
        }
      >
        <OfName
          name={name}
          known={known}
          forPrograms={column.name}
          ways={ways}
          place={renaming?.place ?? ""}
          ofKind={kind && ofKind && { name: kind.name, all: kind.all, sign: kind.sign, ...link(folderAddress(kind.key)) }}
          onRename={changes && renaming && own ? (now) => renaming.onRename(column, now) : undefined}
          onFrom={
            end
              ? () => {
                  setNamed(false);
                  setOpen(true);
                }
              : undefined
          }
          onOff={
            ofKind && changes && onOffKind
              ? () => {
                  setNamed(false);
                  onOffKind(column);
                }
              : canGo && value !== null
                ? () => void off()
                : undefined
          }
          onCopy={() => {
            setNamed(false);
            void copyName(column.name, telling);
          }}
          onTell={onTell}
          onEnd={() => setNamed(false)}
        />
      </Small>
      <span className={isWorkedOut ? "value worked" : "value"}>
        {value === null && !writes && !isWorkedOut ? <span className="soft">Empty</span> : drawn}
        {own?.fits && !isWorkedOut && <span className="soft fits">{plainly(own.fits)}</span>}
        {own && end ? (
          <Small
            name={`Where ${name} comes from`}
            isOpen={isOpen}
            onOpen={setOpen}
            trigger={
              <button type="button" className={own.waits ? "wrote waits" : "wrote"} aria-label={`Where ${name} comes from`}>
                {(!own.waits && was) || end}
              </button>
            }
          >
            <Story page={page.key} name={own.name} column={column} me={me} decides={decides} folder={page.from_file ? lastPart(page.from_file.folder) : undefined} onTake={(one, yes) => void onTake(own.name, one, yes).then(() => setOpen(false))} />
          </Small>
        ) : (
          was && <> {was}</>
        )}
        {seen}
      </span>
    </div>
  );
}

/** A value that is worked out, with where it comes from. An older version of a page has none, because it is worked out from what is there now. */
function WorkedOut({ own: { has, worked } }: { own: OneProperty }) {
  const value = worked && (worked.value === undefined ? <span className="soft">{worked.why}</span> : <bdi>{withUnit(worked.value, worked.unit)}</bdi>);
  return (
    <>
      {value} <span className="soft fits">{`${comesFrom({ says: has?.says })}.${leftOut(worked?.left_out)}${worked?.rounded ? " It is rounded." : ""}`}</span>
    </>
  );
}

/** Whoever only reads presses the value itself. */
function Leads({ all }: { all: readonly Lead[] }) {
  const { link } = useGoing();
  return (
    <span className="leads">
      {all.map(({ name, to, isOutside }, at) => {
        const { href, onOpen } = link(to);
        // The space stands between two of them, so that a line ends there and not within a name.
        return (
          <Fragment key={to}>
            {at > 0 && " "}
            <span>
              {isOutside ? (
                <a href={to} target="_blank" rel="noopener noreferrer">
                  {name}
                </a>
              ) : (
                <a href={href} onClick={onOpen}>
                  <bdi>{name}</bdi>
                </a>
              )}
              {at < all.length - 1 && ","}
            </span>
          </Fragment>
        );
      })}
    </span>
  );
}

/** The row of a property that has no name yet. Enter makes it, and Escape leaves it. */
function NewName({ kind, first, says, why, onAdd, onTell, onEnd }: { kind: KindOfProperty; first: string; says: string | undefined; why: (name: string) => string | undefined; onAdd: (name: string) => Promise<void>; onTell: (why: string) => void; onEnd: () => void }) {
  const box = useRef<HTMLInputElement>(null);
  const [name, setName] = useState(first);
  useEffect(() => box.current?.select(), []);
  const isBusy = useRef(false);
  const make = async () => {
    if (isBusy.current) return;
    const problem = why(name.trim());
    if (problem) {
      onTell(problem);
      return box.current?.focus();
    }
    isBusy.current = true;
    await onAdd(name.trim());
    isBusy.current = false;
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
        {says && <span className="soft">{says}</span>}
      </span>
    </div>
  );
}
