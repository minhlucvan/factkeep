import { useRef, useState, type MouseEvent, type ReactElement, type ReactNode } from "react";

import type { Column } from "../../client/shapes.ts";
import { Box } from "../../design/box.tsx";
import { Button, SignButton } from "../../design/button.tsx";
import { Dialog } from "../../design/dialog.tsx";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { LAYOUTS, type Ask, type Layout, type Test, type View } from "../../views/view.ts";
import { useGoing } from "../using.tsx";
import { addressOf, calledIn, columnOf, groupers, hidden, inWords, isOf, isQuiet, KIND, LAYOUT, needsNothing, offersOf, pillsOf, sorted, testInWords, testsOf, whyQuiet, withGroups, withLayout, withPills } from "./asked.ts";

type Own = {
  place: string;
  views: readonly View[];
  /** What everybody sees, and that with what this person changed. */
  saved: View;
  view: View;
  isChanged: boolean;
  columns: readonly Column[];
  /** Properties that no page fills and that this person wants to see. */
  asked: ReadonlySet<string>;
  writes: boolean;
  onView: (view: View) => void;
  onAsked: (asked: ReadonlySet<string>) => void;
  /** Whether this person can look at it in one more way, though nobody can keep a view here. */
  mayAdd?: boolean;
  onAdd: (layout: Layout) => void;
  onRename: (name: string) => Promise<boolean>;
  onRemove: () => void;
  /** Shows another view without a new address, for a list that stands in a text. */
  onTurn?: ((address: string) => void) | undefined;
  /** What stands last, such as "New". */
  children?: ReactNode;
};

const plain = (name: string): ReactElement => <button type="button">{name}</button>;
const asLayout = (id: string): Layout | undefined => LAYOUTS.find((one) => one === id);

/** The one row above the pages: the views, and what one can change about this one. */
export function Bar(own: Own) {
  const { place, views, saved, view, columns, asked, writes, mayAdd, onView, onAsked, onAdd, onTurn, children } = own;
  const { link } = useGoing();
  const wayTo = (one: View) => {
    const to = addressOf(place, views, one, one);
    const way = link(to, "beside");
    if (!onTurn) return way;
    const onOpen = (event: MouseEvent) => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return way.onOpen(event);
      event.preventDefault();
      onTurn(to);
    };
    return { href: way.href, onOpen };
  };
  const sort = view.sort?.[0];
  const sortsBy = (id: string | undefined) => sort !== undefined && (id === undefined ? sort.property === undefined : columnOf(columns, sort.property)?.id === id);
  const way = sort?.down ? "Largest first" : "Smallest first";
  const says = (id: string | undefined) => (sortsBy(id) ? { isChosen: true, says: way } : {});
  const isShown = (one: Column) => !view.hide?.some((id) => isOf(id, one)) && (!isQuiet(one) || asked.has(one.id));
  const show = (id: string) => {
    const column = columnOf(columns, id);
    if (!column) return;
    const isOn = !isShown(column);
    if (isQuiet(column)) onAsked(new Set(isOn ? [...asked, id] : [...asked].filter((one) => one !== id)));
    // Nobody has to hide what is not there.
    onView(hidden(view, column, !isOn && !isQuiet(column)));
  };
  return (
    <div className="vbar">
      <nav aria-label="Views">
        {views.map((one) =>
          one === saved ? (
            <ViewMenu key={one.id || one.name} {...own} />
          ) : (
            <a key={one.id || one.name} href={wayTo(one).href} onClick={wayTo(one).onOpen}>
              <Sign name={LAYOUT[one.layout].sign} />
              <bdi>{one.name}</bdi>
            </a>
          ),
        )}
        {(writes || mayAdd) && (
          <Menu
            trigger={<SignButton sign="plus" name="Add a view" />}
            groups={[{ name: "New view", items: LAYOUTS.map((one) => ({ id: one, ...LAYOUT[one] })) }]}
            onChoose={(id) => onAdd(asLayout(id) ?? "table")}
          />
        )}
      </nav>
      <div className="acts">
        <Filter view={view} columns={columns} onView={onView} />
        <Menu
          trigger={plain("Sort")}
          groups={[
            {
              name: "Sort by",
              items: [{ id: "title", name: "Name", sign: "text", isStay: true, ...says(undefined) }, ...columns.map((one) => ({ id: `by ${one.id}`, name: calledIn(one), sign: KIND[one.kind].sign, isStay: true, ...says(one.id) }))],
            },
          ]}
          onChoose={(id) => onView(sorted(view, id === "title" ? undefined : id.slice(3)))}
        />
        {view.layout === "list" && <Menu trigger={plain("Group")} groups={[groupsFor(view, columns)]} onChoose={(id) => onView(withGroups(view, id === "by" ? undefined : id.slice(3)))} />}
        <Menu
          trigger={plain("Properties")}
          groups={[{ name: "Shown in this view", items: columns.length ? columns.map((one) => ({ id: one.id, name: calledIn(one), sign: KIND[one.kind].sign, isStay: true, isChosen: isShown(one), ...(isQuiet(one) && { says: whyQuiet(one) }) })) : [{ id: "", name: "These pages have no properties", isOff: true }] }]}
          onChoose={show}
        />
        {children}
      </div>
    </div>
  );
}

/** What makes the groups, or the days of a calendar. */
function groupsFor(view: View, columns: readonly Column[]): MenuGroup {
  const isDays = view.layout === "calendar";
  const chosen = columnOf(columns, view.by)?.id;
  const items = groupers(view.layout, columns).map((one) => ({ id: `by ${one.id}`, name: calledIn(one), sign: KIND[one.kind].sign, isChosen: one.id === chosen }));
  return { name: isDays ? "Day" : "Group by", items: isDays ? (items.length ? items : [{ id: "by", name: "No property holds days", isOff: true }]) : [{ id: "by", name: "No groups", isChosen: chosen === undefined }, ...items] };
}

/** The view that is shown. A press opens what one can change about it. */
function ViewMenu({ views, saved, view, columns, writes, onView, onRename, onRemove }: Own) {
  const button = useRef<HTMLButtonElement>(null);
  const [isNaming, setNaming] = useState(false);
  const groups: MenuGroup[] = [
    ...(writes ? [{ items: [{ id: "name", name: "Rename", sign: "text" as const }] }] : []),
    { name: "Show as", items: LAYOUTS.map((one) => ({ id: one, ...LAYOUT[one], isChosen: view.layout === one })) },
    groupsFor(view, columns),
    ...(writes && views.length > 1 ? [{ items: [{ id: "remove", name: "Remove this view", sign: "trash" as const }] }] : []),
  ];
  const choose = (id: string) => {
    const layout = asLayout(id);
    if (layout) onView(withLayout(view, layout, columns));
    else if (id === "name") setNaming(true);
    else if (id === "remove") onRemove();
    else onView(withGroups(view, id === "by" ? undefined : id.slice(3)));
  };
  return (
    <>
      <Menu
        trigger={
          <button ref={button} type="button" aria-current="true">
            <Sign name={LAYOUT[view.layout].sign} />
            <bdi>{saved.name}</bdi>
          </button>
        }
        groups={groups}
        onChoose={choose}
      />
      <Naming key={String(isNaming)} title="Rename this view" label="Name of the view" start={saved.name} act="Rename" back={button} isOpen={isNaming} onOpen={setNaming} onName={onRename} />
    </>
  );
}

type NamingOwn = {
  title: string;
  says?: string;
  label: string;
  start: string;
  act: string;
  back: React.RefObject<HTMLElement | null>;
  isOpen: boolean;
  onOpen: (isOpen: boolean) => void;
  /** Whether it is done. If not, what was typed stays. */
  onName: (name: string) => Promise<boolean> | boolean;
  type?: "date" | "text";
  isNumber?: boolean;
};

/** One line to write into, and a button. */
export function Naming({ title, says, label, start, act, back, isOpen, onOpen, onName, type = "text", isNumber = false }: NamingOwn) {
  const [words, setWords] = useState(start);
  const [isBusy, setBusy] = useState(false);
  const send = async () => {
    setBusy(true);
    const isDone = await onName(words.trim());
    setBusy(false);
    if (isDone) onOpen(false);
  };
  return (
    <Dialog name={title} {...(says && { says })} back={back} isOpen={isOpen} onOpen={onOpen}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          if (words.trim() && !isBusy) void send();
        }}
      >
        <Box name={label} type={type} inputMode={isNumber ? "decimal" : undefined} maxLength={100} autoComplete="off" value={words} onChange={(event) => setWords(event.target.value)} />
        <p className="folder-send">
          <Button kind="main" isSubmit disabled={!words.trim() || isBusy}>
            {act}
          </Button>
        </p>
      </form>
    </Dialog>
  );
}

/** "Show only pages where", then the property, and then what it shall be. */
function Filter({ view, columns, onView }: Pick<Own, "view" | "columns" | "onView">) {
  const button = useRef<HTMLButtonElement>(null);
  const [step, setStep] = useState("");
  const [writes, setWrites] = useState<{ property: string; test: Test }>();
  const column = columnOf(columns, step || undefined);
  const add = (ask: Ask) => onView(withPills(view, [...pillsOf(view.only), ask]));
  const offers = column ? offersOf(column) : [];
  const isFew = column !== undefined && offers.length > 0 && testsOf(column.kind)[0] === "is" && column.kind !== "number" && column.kind !== "date" && column.kind !== "date_time";
  const tests = column ? testsOf(column.kind) : [];
  const groups: MenuGroup[] = !column
    ? [{ name: "Show only pages where", items: columns.length ? columns.map((one) => ({ id: one.id, name: calledIn(one), sign: KIND[one.kind].sign, isStay: true })) : [{ id: "", name: "These pages have no properties", isOff: true }] }]
    : isFew
      ? [
          { name: `${calledIn(column)} is`, items: offers.map(({ name }, at) => ({ id: `is ${at}`, name })) },
          { name: `${calledIn(column)} is not`, items: offers.map(({ name }, at) => ({ id: `is_not ${at}`, name })) },
          { items: tests.filter(needsNothing).map((test) => ({ id: test, name: testInWords(test, column.kind) })) },
        ]
      : [{ name: calledIn(column), items: tests.map((test) => ({ id: test, name: `${testInWords(test, column.kind)}${needsNothing(test) ? "" : "…"}` })) }];
  const choose = (id: string) => {
    if (!column) return setStep(id);
    const [test, at] = id.split(" ") as [Test, string | undefined];
    const offer = at === undefined ? undefined : offers[Number(at)];
    if (offer) add({ property: column.id, test, ...offer.ask });
    else if (needsNothing(test)) add({ property: column.id, test });
    else setWrites({ property: column.id, test });
  };
  const asked = columnOf(columns, writes?.property);
  const isDate = asked?.kind === "date" || asked?.kind === "date_time";
  return (
    <>
      <Menu
        trigger={
          <button ref={button} type="button" className="sp">
            Filter
          </button>
        }
        step={step}
        groups={groups}
        onChoose={choose}
        onOpen={(isOpen) => isOpen && setStep("")}
      />
      <Naming
        key={`${writes?.property} ${writes?.test}`}
        title="Show only pages where"
        label={asked && writes ? `${calledIn(asked)} ${testInWords(writes.test, asked.kind)}` : ""}
        start=""
        act="Show"
        type={isDate ? "date" : "text"}
        isNumber={asked?.kind === "number"}
        back={button}
        isOpen={writes !== undefined}
        onOpen={(isOpen) => !isOpen && setWrites(undefined)}
        onName={(value) => {
          if (writes) add({ ...writes, value });
          return true;
        }}
      />
    </>
  );
}

/** What the view asks for and how it sorts. A press takes it away. After a change it says who sees the view so: `isChanged` is
 * for this person alone, and `isKept` for everybody. */
export function Asked({ view, isChanged, isKept = false, columns, onView, onBack }: Pick<Own, "view" | "isChanged" | "columns" | "onView"> & { isKept?: boolean; onBack: () => void }) {
  const pills = pillsOf(view.only);
  const sort = view.sort ?? [];
  if (!pills.length && !sort.length && !isChanged && !isKept) return null;
  const without = (at: number) => {
    const { sort: _, ...rest } = view;
    const left = sort.filter((_one, one) => one !== at);
    onView(left.length ? { ...rest, sort: left } : rest);
  };
  return (
    <div className="fbar">
      {pills.map((one, at) => {
        const words = inWords(one, columns);
        return (
          <button type="button" key={`${at} ${words}`} aria-label={`Only where ${words}. Take this away`} onClick={() => onView(withPills(view, pills.filter((other) => other !== one)))}>
            <bdi>{words}</bdi> ×
          </button>
        );
      })}
      {sort.map(({ property, down }, at) => {
        const column = columnOf(columns, property);
        const words = `Sorted by ${column ? calledIn(column) : (property ?? "Name")} ${down ? "down" : "up"}`;
        return (
          <button type="button" key={words} aria-label={`${words}, ${down ? "largest" : "smallest"} first. Take this away`} onClick={() => without(at)}>
            <bdi>{words}</bdi> ×
          </button>
        );
      })}
      {isKept && !isChanged && (
        <p className="soft" aria-live="polite">
          Everybody sees this view so.
        </p>
      )}
      {isChanged && (
        <p>
          <span className="soft">Only you see this view.</span>
          <Button kind="quiet" onClick={onBack}>
            Undo the changes
          </Button>
        </p>
      )}
    </div>
  );
}
