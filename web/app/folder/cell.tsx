import { createContext, useContext, useEffect, useId, useRef, useState, type KeyboardEvent } from "react";

import type { Column, Held, RowOf } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Label } from "../../design/label.tsx";
import { Menu } from "../../design/menu.tsx";
import { toneOf } from "../looks.ts";
import { useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { calledIn, held, isChoice, isDay, offersOf, said } from "./asked.ts";

export type Put = (row: RowOf, column: Column, was: Held, now: Held) => Promise<void>;

const isAsIs = (value: Held | undefined): value is { as_is: string } => typeof value === "object" && value !== null && !Array.isArray(value);

/** What the pages are called to which the values lead. */
export const LinkedContext = createContext<Readonly<Record<string, string>>>({});

/** A value as it stands on a page. Each choice has its own colour, unless it is to be plain words. */
export function Value({ value, kind, isPlain = false }: { value: Held | undefined; kind: Column["kind"]; isPlain?: boolean }) {
  const called = useContext(LinkedContext);
  if (kind === "date" || kind === "date_time") return <span className="folder-day">{said(value, kind)}</span>;
  if (isPlain || !isChoice(kind) || !value || isAsIs(value)) return <bdi>{said(value, kind, called)}</bdi>;
  return (
    <span className="several">
      {[value].flat().map((word) => (
        <Label key={word} tone={toneOf(word)}>
          <bdi>{word}</bdi>
        </Label>
      ))}
    </span>
  );
}

type CellOwn = { row: RowOf; column: Column; writes: boolean; onPut: Put; onEdit: (isOn: boolean) => void };

/** A value in a table. */
export function Cell({ row, column, writes, onPut, onEdit }: CellOwn) {
  return <OneValue title={row.title} value={held(row.fields, column.name) ?? null} column={column} writes={writes && row.opens} onPut={(was, now) => onPut(row, column, was, now)} onEdit={onEdit} />;
}

type Own = {
  /** What the page is called. */
  title: string;
  value: Held;
  column: Column;
  writes: boolean;
  onPut: (was: Held, now: Held) => Promise<void>;
  /** While someone writes, no news may take the box away. */
  onEdit?: (isOn: boolean) => void;
};

/** The value of a property, in a table or above a text. Whoever may write presses it and changes it where it stands. */
export function OneValue({ title, value, column, writes, onPut, onEdit }: Own) {
  const { tell } = useTelling();
  const called = useContext(LinkedContext);
  const [isWriting, setWriting] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const isBack = useRef(false);
  useEffect(() => {
    if (!isWriting && isBack.current) button.current?.focus({ preventScroll: true });
    isBack.current = false;
  }, [isWriting]);
  const drawn = <Value value={value} kind={column.kind} />;
  if (!writes || isAsIs(value)) return isAsIs(value) ? <span title="Change this in the text of the page">{drawn}</span> : drawn;

  const write = (isOn: boolean) => {
    setWriting(isOn);
    onEdit?.(isOn);
  };
  if (isWriting) {
    const end = (back: boolean) => {
      isBack.current = back;
      write(false);
    };
    return <Writing column={column} value={value} onSave={onPut} onEnd={end} />;
  }
  const set = (now: Held) => void onPut(value, now).catch((error: unknown) => tell(whyOf(error)));
  const name = `${calledIn(column)} of ${title}: ${said(value, column.kind, called) || "empty"}`;
  const isTick = column.kind === "check" && (value === null || value === "true" || value === "false");
  const cell = (
    <button ref={button} type="button" className="held" aria-label={name} onClick={isTick ? () => set(value === "true" ? "false" : "true") : () => write(true)}>
      {drawn}
    </button>
  );
  const offers = (column.kind === "choice" || column.kind === "status") && !Array.isArray(value) ? offersOf(column) : [];
  if (!offers.length) return cell;
  const choose = (id: string) => (id === "other" ? write(true) : set(id === "none" ? null : (offers[Number(id)]?.name ?? null)));
  return (
    <Menu
      trigger={
        <button ref={button} type="button" className="held" aria-label={name}>
          {drawn}
        </button>
      }
      groups={[
        { name: calledIn(column), items: offers.map((one, at) => ({ id: String(at), name: one.name, isChosen: one.name === value })) },
        {
          items: [
            { id: "other", name: "Something else…", sign: "text", isLeading: true },
            { id: "none", name: "Empty", sign: "close", isOff: value === null },
          ],
        },
      ]}
      onChoose={choose}
    />
  );
}

/** A box in the place of the value. Enter or leaving it saves, and Escape leaves it as it was. */
function Writing({ column, value, onSave, onEnd }: { column: Column; value: Held; onSave: (was: Held, now: Held) => Promise<void>; onEnd: (back: boolean) => void }) {
  const { tell } = useTelling();
  const id = useId();
  const isMany = Array.isArray(value) || column.kind === "many";
  const start = isMany ? [value ?? []].flat().join("\n") : ((value as string | null) ?? "");
  const [words, setWords] = useState(start);
  const [was, setWas] = useState(value);
  const isBusy = useRef(false);
  const box = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const isDate = column.kind === "date" && (value === null || (typeof value === "string" && isDay(value)));
  useEffect(() => {
    box.current?.focus();
    if (!isDate) box.current?.select();
  }, [isDate]);

  const save = async (back: boolean) => {
    if (isBusy.current) return;
    isBusy.current = true;
    if (words === start && was === value) return onEnd(back);
    const lines = words.split("\n").flatMap((line) => line.trim() || []);
    const now = isMany ? (lines.length ? lines : null) : words || null;
    try {
      await onSave(was, now);
      onEnd(back);
    } catch (error) {
      isBusy.current = false;
      // What was typed stays. Saving once more puts it over what the other person wrote, and now they know it.
      if (error instanceof Refusal && error.code === "both" && error.now !== undefined) {
        setWas(error.now);
        tell(`Someone else wrote “${said(error.now, column.kind) || "nothing"}” here. Save again to put yours in its place, or press Escape.`);
      } else tell(whyOf(error));
      box.current?.focus();
    }
  };
  const press = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      isBusy.current = true;
      onEnd(true);
    } else if (event.key === "Enter" && !event.nativeEvent.isComposing && (!isMany || event.metaKey || event.ctrlKey)) {
      event.preventDefault();
      void save(true);
    }
  };
  const own = { ref: box, className: "writing", value: words, autoComplete: "off", onKeyDown: press, onBlur: () => void save(false) };
  if (isMany) return <textarea {...own} aria-label={`${calledIn(column)}, one in each line`} rows={Math.max(2, words.split("\n").length)} onChange={(event) => setWords(event.target.value)} />;
  const offers = column.values ?? [];
  return (
    <>
      <input {...own} aria-label={calledIn(column)} type={isDate ? "date" : "text"} inputMode={column.kind === "number" ? "decimal" : undefined} list={offers.length ? id : undefined} onChange={(event) => setWords(event.target.value)} />
      {offers.length > 0 && (
        <datalist id={id}>
          {offers.map((one) => (
            <option key={one} value={one} />
          ))}
        </datalist>
      )}
    </>
  );
}
