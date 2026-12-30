import { useContext, useEffect, useId, useRef, useState, type KeyboardEvent, type ReactNode } from "react";

import type { Column, Held, RowOf } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { Label } from "../../design/label.tsx";
import { Menu } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { isTurned } from "../apart.tsx";
import { LinkedContext } from "../linked.ts";
import { toneOf } from "../looks.ts";
import { useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { calledIn, held, isChoice, isDay, offersOf, said } from "./asked.ts";
import { Picking } from "./picking.tsx";
import { isPicked } from "./picks.ts";
import { leaving, toldBy, type Told } from "./saving.ts";

export type Put = (row: RowOf, column: Column, was: Held, now: Held) => Promise<void>;

const isAsIs = (value: Held | undefined): value is { as_is: string } => typeof value === "object" && value !== null && !Array.isArray(value);

/** Several values in one line, each with its name if it says too little alone. What is plain text becomes one piece, so that the
 * letters stand as close as in the design. */
export function Values({ all }: { all: readonly { value: Held | undefined; kind: Column["kind"]; name?: string | undefined }[] }) {
  const called = useContext(LinkedContext);
  const pieces: ReactNode[] = [];
  const add = (one: ReactNode) => {
    const last = pieces.at(-1);
    if (typeof one === "string" && typeof last === "string") pieces[pieces.length - 1] = last + one;
    else pieces.push(one);
  };
  for (const [at, { value, kind, name }] of all.entries()) {
    if (at > 0) add(" · ");
    // The end of a line parts no name from its value.
    if (name) add(`${name}\u00a0`);
    add(plain(value, kind, called) ?? <Value key={at} value={value} kind={kind} />);
  }
  return pieces;
}

/** The value as text, if text says all of it. */
function plain(value: Held | undefined, kind: Column["kind"], called: Readonly<Record<string, string>>): string | undefined {
  const words = said(value, kind, called);
  const isDrawn = (isChoice(kind) && value && !isAsIs(value)) || (kind === "check" && (value === "true" || value === "false"));
  if (isDrawn || isTurned(words)) return undefined;
  return kind === "date" || kind === "date_time" ? words.replaceAll(" ", "\u00a0") : words;
}

/** A value as it stands on a page. Each choice has its own colour. */
export function Value({ value, kind }: { value: Held | undefined; kind: Column["kind"] }) {
  const called = useContext(LinkedContext);
  const text = plain(value, kind, called);
  if (text !== undefined) return text;
  if (kind === "check" && (value === "true" || value === "false")) {
    return (
      <span className="tick">
        {/* Whoever may change it presses the cell around it. */}
        <input type="checkbox" checked={value === "true"} readOnly tabIndex={-1} aria-hidden="true" />
        <span className="unseen">{said(value, kind)}</span>
      </span>
    );
  }
  if (!isChoice(kind) || !value || isAsIs(value)) return <bdi>{said(value, kind, called)}</bdi>;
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
  const mayWrite = writes && row.opens && !column.worked_out;
  const value = <OneValue title={row.title} value={held(row.fields, column.name) ?? null} column={column} writes={mayWrite} onPut={(was, now) => onPut(row, column, was, now)} onEdit={onEdit} />;
  // What nobody writes here has no button, which brings its own room.
  return mayWrite ? value : <span className="told">{value}</span>;
}

type Own = {
  /** What the page is called. */
  title: string;
  value: Held;
  column: Column;
  writes: boolean;
  onPut: (was: Held, now: Held) => Promise<void>;
  /** What stands there in place of the plain value. */
  drawn?: ReactNode;
  /** The value leads somewhere: this is its link, and a pen beside it changes it. */
  link?: ReactNode;
  /** The page whose value this is, which is then not offered. */
  itself?: string;
  /** Whether there is never more than one. */
  isOne?: boolean;
  /** While someone writes, no news may take the box away. */
  onEdit?: (isOn: boolean) => void;
};

/** The value of a property, in a table or above a text. Whoever may write presses it and changes it where it stands. */
export function OneValue({ title, value, column, writes, onPut, onEdit, itself, isOne, drawn: own, link }: Own) {
  const telling = useTelling();
  const [told] = useState(() => toldBy(telling));
  const called = useContext(LinkedContext);
  const [isWriting, setWriting] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const isBack = useRef(false);
  useEffect(() => {
    if (!isWriting && isBack.current) button.current?.focus({ preventScroll: true });
    isBack.current = false;
  }, [isWriting]);
  const drawn = own ?? <Value value={value} kind={column.kind} />;
  if (!writes || isAsIs(value)) return isAsIs(value) ? <span title="Change this in the text of the page">{drawn}</span> : drawn;

  const write = (isOn: boolean) => {
    setWriting(isOn);
    onEdit?.(isOn);
  };
  const isOffered = isPicked(column);
  if (isWriting && !isOffered) {
    const end = (back: boolean) => {
      isBack.current = back;
      write(false);
    };
    return <Writing column={column} value={value} told={told} onSave={onPut} onEnd={end} />;
  }
  const set = (now: Held) => void onPut(value, now).then(told.over, (error: unknown) => told.tell(whyOf(error)));
  const name = `${calledIn(column)} of ${title}: ${said(value, column.kind, called) || "empty"}${column.unit && value ? ` ${column.unit}` : ""}`;
  const isTick = column.kind === "check" && (value === null || value === "true" || value === "false");
  // The list stands below the value, which stays where it is.
  const list = isOffered && isWriting && <Picking column={column} value={value} itself={itself} isOne={isOne ?? false} at={() => button.current} onSave={onPut} onClose={() => write(false)} />;
  const opens = isOffered ? ({ "aria-haspopup": "dialog", "aria-expanded": isWriting } as const) : {};
  const cell = (
    <button ref={button} type="button" className="held" aria-label={name} {...opens} onClick={isTick ? () => set(value === "true" ? "false" : "true") : () => write(true)}>
      {drawn}
    </button>
  );
  if (link)
    return (
      <>
        {link}
        <button ref={button} type="button" className="held change-it" aria-label={`Change ${calledIn(column)}`} {...opens} onClick={() => write(true)}>
          <Sign name="pen" />
        </button>
        {list}
      </>
    );
  if (isOffered)
    return (
      <>
        {cell}
        {list}
      </>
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
function Writing({ column, value, told, onSave, onEnd }: { column: Column; value: Held; told: Told; onSave: (was: Held, now: Held) => Promise<void>; onEnd: (back: boolean) => void }) {
  const id = useId();
  const isMany = Array.isArray(value) || column.kind === "many";
  const start = isMany ? [value ?? []].flat().join("\n") : ((value as string | null) ?? "");
  const [words, setWords] = useState(start);
  const [was, setWas] = useState(value);
  const [saving] = useState(() => leaving(told));
  const box = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const isDate = column.kind === "date" && (value === null || (typeof value === "string" && isDay(value)));
  useEffect(() => {
    box.current?.focus();
    if (!isDate) box.current?.select();
  }, [isDate]);

  const save = async (how: "asked" | "left") => {
    const back = how === "asked";
    if (words === start && was === value) {
      if (saving.leaves()) onEnd(back);
      return;
    }
    const lines = words.split("\n").flatMap((line) => line.trim() || []);
    const now = isMany ? (lines.length ? lines : null) : words || null;
    const send = async () => {
      try {
        await onSave(was, now);
      } catch (error) {
        if (!(error instanceof Refusal) || error.code !== "both" || error.now === undefined) throw error;
        // What was typed stays. Saving once more puts it over what the other person wrote, and now they know it.
        setWas(error.now);
        throw new Error(`Someone else wrote “${said(error.now, column.kind) || "nothing"}” here. Save again to put yours in its place, or press Escape.`);
      }
    };
    const done = await saving.save(words, how, send);
    if (done === "saved") onEnd(back);
    if (done === "refused") box.current?.focus();
  };
  const press = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      saving.leaves();
      onEnd(true);
    } else if (event.key === "Enter" && !event.nativeEvent.isComposing && (!isMany || event.metaKey || event.ctrlKey)) {
      event.preventDefault();
      void save("asked");
    }
  };
  const own = { ref: box, className: "writing", value: words, autoComplete: "off", onKeyDown: press, onBlur: () => void save("left") };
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
