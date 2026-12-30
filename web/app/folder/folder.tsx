import { useEffect, useRef, useState, type ReactNode } from "react";

import type { Called, ChangedCollection, Column, Held, PageAt, PageSteps, RowOf } from "../../client/shapes.ts";
import { idOf, naming } from "../../client/which.ts";
import { Button } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { FindHere } from "../../design/find-here.tsx";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import { Note } from "../../design/note.tsx";
import { withChange } from "../../views/groups.ts";
import type { Layout, View } from "../../views/view.ts";
import { Waiting } from "../frame/index.tsx";
import { keys } from "../keys.ts";
import { usePlace } from "../place.ts";
import { belowOf, calledOf, folderAddress, rowsOf, stepsOf } from "../questions.ts";
import { copyName, forPrograms } from "../programs.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { ago, many, nameOf, whyOf } from "../words.ts";
import { addressOf, apart, calledIn, columnOf, columnsIn, countOf, freeName, isBare, hidden, isOf, isQuiet, KIND, LAYOUT, linkedIn, partOf, readView, said, sorted, viewsOf, whereIs, withLayout, withRare, type Rows } from "./asked.ts";
import { Asked, Bar, Naming } from "./bar.tsx";
import { LinkedContext } from "../linked.ts";
import { useWorkIn, WorkContext } from "./work-in.ts";
import { NewRow } from "./new-row.tsx";
import { Pages, Unclear } from "./pages.tsx";
import { useRows } from "./rows.ts";
import { viewsHere } from "./shown.ts";
import { WorkBelow } from "./work-list.tsx";
import "./folder.css";

/** With so many pages one looks for a word instead of reading all of them. */
const MANY = 30;
/** Nobody waits for the answer to half a word. */
const PAUSE = 150;

/** A value that this person changed, until an answer has it. */
type Change = { id: string; field: string; now: Held; version: number };

/** A view as this person wants it for everybody, until the server has it. */
type Wanted = { id: string; at: number; view: View };

/** A list that stands in a text has its view for itself, and not in the address of the page. `turn` gets the address that says
 * the same. `kind` leaves only pages of one kind, and `adds` stands at the end of the row of views in place of "New". */
export type InText = { turn: (address: string) => void; kind?: string | null; adds?: ReactNode };
type BelowOwn = { place: string; title: string; query: URLSearchParams; inText?: InText };

/** What lies in a page. The page that lists work says of each how it stands, which no page has written on it. */
export function Below(own: BelowOwn) {
  const { one } = usePlace(own.place);
  // A place without a page has no steps, and the server would say so again and again.
  const isAsked = one?.page?.opens === true;
  const { value, why } = useAnswer<PageSteps>(isAsked ? stepsOf(own.place) : null);
  // Nobody sees the plain pages first and the work after them.
  if (isAsked && !value && why === undefined) return <Waiting why={undefined} />;
  return value?.is_list ? <WorkBelow {...own} /> : <PagesBelow {...own} />;
}

/** Its views, and the pages in one of them. It has no title and no frame of its own. */
function PagesBelow({ place, title, query, inText }: BelowOwn) {
  const space = useSpace();
  const going = useGoing();
  const go: typeof going.go = inText ? (to) => inText.turn(to) : going.go;
  const { say, tell } = useTelling();
  const [words, setWords] = useState("");
  const [looksFor, setLooksFor] = useState("");
  useEffect(() => {
    const timer = setTimeout(() => setLooksFor(words.trim()), PAUSE);
    return () => clearTimeout(timer);
  }, [words]);
  const [month, setMonth] = useState<string>();
  const [without, setWithout] = useState<string>();
  const [asked, setAsked] = useState<ReadonlySet<string>>(new Set());
  const [changes, setChanges] = useState<readonly Change[]>([]);
  /** While someone writes in a value, no news takes the box away. */
  const [held, setHeld] = useState<Rows>();
  /** What a change of this person made of the folder, until the answers have it. */
  const [ahead, setAhead] = useState<{ saw: number; views: readonly View[] }>();

  const kind = inText?.kind ?? undefined;
  const first = kind === undefined ? belowOf(place) : rowsOf({ in: place, kind });
  const start = useAnswer<Rows>(first);
  const base = start.value;
  const isAhead = ahead !== undefined && ahead.saw > (base?.saw ?? 0);
  const views = isAhead ? ahead.views : base ? viewsHere(viewsOf(base), !inText || (base.collection.views?.length ?? 0) > 0, base.view, base.columns) : [];
  const saw = isAhead ? ahead.saw : (base?.saw ?? undefined);
  const read = base ? readView(query, views) : undefined;
  const now = read && "view" in read ? read : undefined;
  const which = JSON.stringify(now?.view);
  const isWithout = now !== undefined && without === which;
  const isFirst = now !== undefined && !now.isChanged && !isAhead && now.saved === views[0];
  const limit = now && partOf(now.view);
  const isPlain = isFirst && !looksFor && !month && !isWithout && !limit;
  const ask = now && ((cursor?: string) => rowsOf({ in: place, ...(kind !== undefined && { kind }), ...(!isPlain && { view: now.view, ...(looksFor && { words: looksFor }), ...(month && { month }), ...(isWithout && { without: true }), ...(limit && { limit }) }), ...(cursor && { cursor }) }));
  const { value, why, isAsking, more, questions } = useRows(ask ?? null);

  const touched = [...new Set([belowOf(place), first, ...questions])];
  // Undo is pressed later than it was made, so it takes the folder as it is then.
  const here = now?.saved.id;
  const newest = useRef({ saw, views, touched, here });
  useEffect(() => {
    newest.current = { saw, views, touched, here };
  });
  // Nobody is taken back to a page that they left.
  useEffect(() => () => void (newest.current = { ...newest.current, here: undefined }), []);
  /** Changes what the folder is, for everybody. Gives the views after it, or nothing if it did not work. */
  const changeNow = async (what: unknown): Promise<readonly View[] | undefined> => {
    const { saw, views, touched } = newest.current;
    try {
      const done = await space.act<ChangedCollection<View>>("/v1/do/collection.change", { in: place, ...(saw !== undefined && { saw }), what }, touched);
      const all = done.collection?.views ?? views;
      if (done.saw !== undefined) setAhead({ saw: done.saw, views: all });
      newest.current = { ...newest.current, saw: done.saw ?? saw, views: all };
      return all;
    } catch (error) {
      tell(whyOf(error));
      return undefined;
    }
  };
  const sending = useRef<Promise<unknown>>(Promise.resolve());
  /** One change after the other, so that two quick ones of the same person are not taken for the work of two. */
  const inTurn = <Result,>(run: () => Promise<Result>): Promise<Result> => {
    const done = sending.current.then(run);
    sending.current = done;
    return done;
  };
  const change = (what: unknown) => inTurn(() => changeNow(what));
  const [keeping, setKeeping] = useState<Wanted>();
  /** The view that this person changed for everybody. As long as they look at it, it says so. */
  const [mine, setMine] = useState<Omit<Wanted, "view">>();
  const wanted = useRef<Wanted>(undefined);
  const want = (one: Wanted | undefined) => {
    wanted.current = one;
    setKeeping(one);
  };
  /** Keeps a view for everybody, one change after the other. Until the server has it, it stands in the address. */
  const keepView = async (mine: Wanted) => {
    const { id, view } = mine;
    // Someone went on meanwhile, and the later change has this one in it.
    if (wanted.current !== mine && wanted.current?.id === id) return;
    const { views } = newest.current;
    const which = whereIs(mine, views);
    const all = await changeNow({ views: views.map((one, nth) => (nth === which ? { ...view, id: one.id, name: one.name } : one)) });
    const kept = (all ?? newest.current.views)[which];
    const next = wanted.current;
    if (next === mine) want(undefined);
    // Whoever looks at something else by now stays there.
    // The first view of a page gets its id only now, and this person may be at it under the new one already.
    const now = newest.current.here;
    if (kept && now !== undefined && (now === id || now === kept.id)) go(addressOf(place, all ?? newest.current.views, kept, next !== mine && (next?.id === id || next?.id === kept.id) ? { ...next.view, id: kept.id, name: kept.name } : kept), "instead");
  };
  const work = useWorkIn(place, value !== undefined && value.all > 0);
  const { value: linked } = useAnswer<Called>(calledOf(value ? linkedIn(value) : []));
  if (!base) return <Waiting why={start.why} />;
  if (isBare(base) && !isAhead && !inText) return null;
  if (!now) {
    return (
      <Note action={<Button onClick={() => go(folderAddress(place), "instead")}>Show the first view</Button>}>
        {read && "problem" in read ? read.problem : "This view cannot be read."}
      </Note>
    );
  }
  const { view, saved, isChanged } = now;
  const { columns: all, writes } = value ?? base;
  const every = withRare(all, (value ?? base).groups);
  // What hardly anyone wants stands last in each menu.
  const columns = every.toSorted((one, two) => Number(isQuiet(one)) - Number(isQuiet(two)));
  const isKeeping = keeping !== undefined && views[whereIs(keeping, views)] === saved;
  const turn = (next: View) => {
    go(addressOf(place, views, saved, next), "instead");
    // Whoever may not write here changes it for themself. So does whoever came with a link to a changed view: what someone
    // else wrote into an address is not kept for everybody by a press on something else.
    if (!writes || (isChanged && !isKeeping)) return;
    const mine = { id: saved.id, at: views.indexOf(saved), view: next };
    want(mine);
    setMine(mine);
    void inTurn(() => keepView(mine));
  };

  /** Changes the views as they are when it is the turn of this change. */
  const keep = (after: (now: readonly View[]) => readonly View[]) => inTurn(() => changeNow({ views: after(newest.current.views) }));
  const show = (all: readonly View[], one: View | undefined) => one && go(addressOf(place, all, one, one), "instead");
  const add = async (layout: Layout) => {
    // It begins as what the person sees now.
    const { by: _, ...rest } = view;
    const made = withLayout({ ...(layout === view.layout ? view : rest), id: "", name: freeName(LAYOUT[layout].name, views.map(({ name }) => name)) }, layout, columns);
    const all = await keep((now) => [...now, made]);
    if (all) show(all, all.at(-1));
  };
  const rename = async (name: string) => (await keep((now) => now.map((one) => (one.id === saved.id ? { ...one, name } : one)))) !== undefined;
  const remove = async () => {
    const at = views.indexOf(saved);
    const all = await keep((now) => now.filter((one) => one.id !== saved.id));
    if (!all) return;
    show(all, all[0]);
    say({ says: `“${saved.name}” is removed for everybody.`, undo: () => void bringBack(at) });
  };
  // It stands at its place again, whatever happened to the others meanwhile. The server gives it another id.
  const bringBack = (at: number) => keep((now) => now.toSpliced(at, 0, { ...saved, id: "" }));

  const put = async (row: RowOf, column: Column, was: Held, next: Held) => {
    const mine: Change = { id: idOf(row), field: column.name, now: next, version: Infinity };
    setChanges((all) => [...all, mine]);
    try {
      const { version } = await keys.changed({ is: "set", name: column.name, called: calledIn(column), held: next, words: said(next, column.kind) }, space.act<PageAt>("/v1/do/page.set", { ...naming(row), in: place, name: column.name, was, now: next }, touched));
      setChanges((all) => all.map((one) => (one === mine ? { ...mine, version } : one)));
    } catch (error) {
      setChanges((all) => all.filter((one) => one !== mine));
      throw error;
    }
  };
  const shown = held ?? value;
  const found = shown && withChanges(shown, changes);
  const rows = found && { ...found, columns: withRare(apart(found.columns), found.groups) };
  const heading = (column: Column, inside: ReactNode) => <Heading column={column} view={view} columns={columns} writes={writes} inside={inside} onView={turn} onChange={async (what) => (await change(what)) !== undefined} />;
  const seen = rows ? columnsIn(rows.columns, view, asked) : [];
  const own = rows && { title, place, rows, columns: seen, more, isAsking, onPut: put, onEdit: (isOn: boolean) => setHeld(isOn ? value : undefined), heading, onMonth: setMonth };
  const whole = rows?.all ?? 0;
  const total = rows ? countOf(rows) : null;
  const none = view.layout === "table" && rows && total ? rows.columns.filter((one) => one.empty && !asked.has(one.id) && !view.hide?.some((id) => isOf(id, one))) : [];
  const isLong = base.all > MANY && view.layout !== "calendar";
  const isNew = writes && !inText?.adds;
  return (
    <section className="coll" aria-label={`Pages in ${title}`}>
      <Bar place={place} views={views} saved={saved} view={view} isChanged={isChanged} columns={columns} asked={asked} writes={writes} onView={turn} onAsked={setAsked} onAdd={(layout) => void add(layout)} onRename={rename} onRemove={() => void remove()} onTurn={inText?.turn}>
        {isLong && <FindHere name={`Search in ${title}`} words={words} onWords={setWords} />}
        {inText?.adds}
        {isNew && <NewRow place={place} isIn={inText !== undefined} />}
      </Bar>
      <Asked view={view} isChanged={isChanged && !isKeeping} isKept={mine !== undefined && views[whereIs(mine, views)] === saved} columns={columns} onView={turn} onBack={() => show(views, saved)} />
      <div className={total !== null && total < whole ? "lfind" : "unseen"}>
        <p className="soft" role="status">
          {total === null ? "" : total < whole ? `${total.toLocaleString("en-GB")} of ${many(whole, "page")}` : many(whole, "page")}
        </p>
      </div>
      {isWithout && <p className="soft small folder-says">Without what is gone. This is not what the view asks for.</p>}
      {rows?.problem && <Note>{rows.problem}</Note>}
      {!rows || !own ? (
        <Waiting why={why} />
      ) : rows.gone?.length ? (
        <Note action={<Button onClick={() => setWithout(which)}>Show the pages without it</Button>}>
          {rows.gone.map(({ message, by, at }) => (
            <span key={message} className="folder-gone">
              <bdi>{message}</bdi>
              {(by?.person || by?.agent) && at && ` ${nameOf(by.agent ?? by.person ?? "")} did that ${ago(Date.parse(at), Date.now())}.`}
            </span>
          ))}
        </Note>
      ) : (
        <LinkedContext value={linked?.names ?? {}}>
          <WorkContext value={work}>
            <Pages {...own} />
            {rows.next && (
              <p className="soft">
                {`These are the first ${rows.groups.length} of ${rows.many.toLocaleString("en-GB")} groups.`}{" "}
                <Button kind="quiet" disabled={isAsking} onClick={() => more("groups")}>
                  Show more groups
                </Button>
              </p>
            )}
            <Unclear {...own} />
            {total === 0 && view.layout !== "calendar" && <p className="soft folder-says">{looksFor ? "Nothing found." : whole ? "No page fits. Take a condition away." : "Nothing here yet."}</p>}
            {isNew && <NewRow place={place} isBelow />}
            {none.length > 0 && (
              <p className="soft small folder-says">
                {`${many(none.length, "property is", "properties are")} empty on every page. `}
                <Button kind="quiet" onClick={() => setAsked(new Set([...asked, ...none.map(({ id }) => id)]))}>
                  Show {none.map(calledIn).join(", ")}
                </Button>
              </p>
            )}
            {(rows.unreadable?.length ?? 0) > 0 && <p className="soft small folder-says">{`${many(rows.unreadable?.length ?? 0, "page")} cannot be read.`}</p>}
          </WorkContext>
        </LinkedContext>
      )}
    </section>
  );
}

function withChanges(rows: Rows, changes: readonly Change[]): Rows {
  const by = columnOf(rows.columns, rows.view.by)?.name;
  let { groups } = rows;
  for (const { id, field, now, version } of changes) {
    const isIt = (row: RowOf) => idOf(row) === id && row.version < version;
    groups = withChange(groups, by, isIt, field, now) as Rows["groups"];
  }
  return { ...rows, groups };
}

type HeadingOwn = { column: Column; view: View; columns: readonly Column[]; writes: boolean; inside: ReactNode; onView: (view: View) => void; onChange: (what: unknown) => Promise<boolean> };

/** The name above a column. A press opens what one can do with the property. */
function Heading({ column, view, columns, writes, inside, onView, onChange }: HeadingOwn) {
  const telling = useTelling();
  const { say } = telling;
  const button = useRef<HTMLButtonElement>(null);
  const [step, setStep] = useState("");
  const [opens, setOpens] = useState<"name" | "remove">();
  const property = column.id;
  const shown = columnsIn(columns, view, new Set(columns.map(({ id }) => id)));
  const at = shown.indexOf(column);
  const place = (by: number) => {
    const ids = shown.map(({ id }) => id).filter((id) => id !== property);
    onView({ ...view, order: ids.toSpliced(at + by, 0, property) });
  };
  const groups: MenuGroup[] =
    step === "type"
      ? [{ name: `What ${calledIn(column)} holds`, items: Object.entries(KIND).map(([id, { name, sign }]) => ({ id: `type ${id}`, name, sign, isChosen: id === column.kind })) }]
      : [
          ...(writes
            ? [
                {
                  items: [
                    { id: "name", name: "Rename", sign: "text" as const },
                    { id: "type", name: "Change what it holds", sign: KIND[column.kind].sign, says: KIND[column.kind].name, isStay: true },
                  ],
                },
              ]
            : []),
          {
            items: [
              { id: "up", name: "Sort, smallest first" },
              { id: "down", name: "Sort, largest first" },
              { id: "left", name: "Move left", isOff: at <= 0 },
              { id: "right", name: "Move right", isOff: at >= shown.length - 1 },
              { id: "hide", name: "Hide in this view" },
              forPrograms(column.name),
            ],
          },
          ...(writes ? [{ items: [{ id: "remove", name: "Remove", sign: "trash" as const }] }] : []),
        ];
  const choose = async (id: string) => {
    if (id === "type") setStep(id);
    else if (id === "programs") void copyName(column.name, telling);
    else if (id === "name" || id === "remove") setOpens(id);
    else if (id === "up" || id === "down") onView(sorted(view, property, id === "down"));
    else if (id === "left" || id === "right") place(id === "left" ? -1 : 1);
    else if (id === "hide") onView(hidden(view, column, true));
    else if (await onChange({ type: { property, type: id.slice(5) } })) {
      const before = column.kind;
      say({ says: `${calledIn(column)} holds ${KIND[id.slice(5) as Column["kind"]].name.toLowerCase()} now.`, undo: () => void onChange({ type: { property, type: before } }) });
    }
  };
  return (
    <>
      <Menu
        trigger={
          <button ref={button} type="button">
            {inside}
          </button>
        }
        step={step}
        groups={groups}
        onChoose={(id) => void choose(id)}
        onOpen={(isOpen) => isOpen && setStep("")}
      />
      <Naming key={String(opens)} title="Rename this property" says="The pages keep the word that stands in them." label="Name of the property" start={calledIn(column)} act="Rename" back={button} isOpen={opens === "name"} onOpen={() => setOpens(undefined)} onName={(name) => onChange({ rename: { property, name } })} />
      <Dialog name={`Remove ${calledIn(column)}?`} says="It is no longer shown here, for everybody. The pages keep their values." back={button} isOpen={opens === "remove"} onOpen={() => setOpens(undefined)}>
        <Button
          kind="main"
          onClick={() => {
            setOpens(undefined);
            void onChange({ remove: { property } });
          }}
        >
          Remove it
        </Button>
      </Dialog>
    </>
  );
}
