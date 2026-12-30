import { useState } from "react";

import type { ShownView, ViewSetting } from "../../client/views.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Menu } from "../../design/menu.tsx";
import { pageAddress } from "../journal/index.tsx";
import { To } from "../link.tsx";
import { longDay, nameOf, sentence, withUnit } from "../words.ts";
import { OneLook } from "./looks.tsx";
import { numberWords, wordOf } from "./values.ts";
import "./views.css";

export type Turned = Readonly<Record<string, string | number | boolean>>;
export type ViewActs = { say?: (() => void) | undefined; open?: (() => void) | undefined; up?: (() => void) | undefined; down?: (() => void) | undefined; off?: (() => void) | undefined };
const ACTS = [
  [{ id: "say", name: "Say what to change", sign: "pen" }, { id: "open", name: "Open the view", sign: "open" }],
  [{ id: "up", name: "Move up", sign: "move" }, { id: "down", name: "Move down", sign: "move" }],
  [{ id: "off", name: "Take it off this page", sign: "close" }],
] as const;
type Own = {
  it: ShownView;
  /** Somebody turned something. Without it nothing here can be turned. */
  onTurn?: ((now: Turned) => void) | undefined;
  /** What one can do with the block. Only what is here stands in the menu. */
  acts?: ViewActs | undefined;
  /** Whoever may say yes looks at the version that waits. */
  onLook?: (() => void) | undefined;
  /** Asks for the same view with all its rows, which then comes as `rest`. */
  onMore?: (() => void) | undefined;
  rest?: ShownView | undefined;
  /** Its name stands above it already. */
  isAlone?: boolean;
  /** Look at the one for all, when this is the reader's own. */
  onAll?: (() => void) | undefined;
  /** Look at the reader's own, when this is the one for all. */
  onMine?: (() => void) | undefined;
  /** Keep the version that stands here only for oneself, when it is not mine yet. */
  onOnly?: (() => void) | undefined;
  /** Take the new one for all as one's own, or keep one's own. */
  onTake?: (() => void) | undefined;
  onKeep?: (() => void) | undefined;
  /** Its page shows "Yours" beside the title already. */
  hidesYours?: boolean | undefined;
  /** Whether it is a view of a past day, where scripts stay off unless the viewer trusted them for themselves. */
  past?: boolean | undefined;
};

/** A view where it stands on a page. Its name leads to its own page, and all else is what the page wants to show. */
export function View({ it, onTurn, acts = {}, onLook, onMore, rest, isAlone = false, onAll, onMine, onOnly, onTake, onKeep, hidesYours = false, past = false }: Own) {
  const [isTable, setTable] = useState(false);
  const name = it.view ? <To to={pageAddress(it.view.key)}>{it.title}</To> : it.title;
  const menu = ACTS.map((group) => ({ items: group.filter(({ id }) => acts[id]) })).filter(({ items }) => items.length);
  if (it.is_off && isAlone) return null;
  if (it.is_off) return <p className="v-off">{name}{it.yours && <small className="v-yours soft"> Yours</small>}</p>;
  const tables = it.tables ?? [];
  const showingTables = isTable && tables.length > 0;
  return (
    <section className={isAlone ? "view v-alone" : "view"} aria-label={it.title}>
      {(!isAlone || menu.length > 0 || (it.can_set?.length ?? 0) > 0 || it.yours || (it.has_mine && !it.yours) || onOnly) && <header>
        {!isAlone && <h3>{name}</h3>}
        {it.yours && !hidesYours && <small className="v-yours soft">Yours</small>}
        {it.yours && onAll && <Button kind="quiet" onClick={onAll}>Look at the one for all</Button>}
        {!it.yours && it.has_mine && onMine && <Button kind="quiet" onClick={onMine}>Look at mine</Button>}
        {!it.yours && onOnly && <Button kind="quiet" onClick={onOnly}>Only for me</Button>}
        {it.can_set?.map((one) => <Turn key={one.name} one={one} onTurn={onTurn && ((now) => onTurn({ [one.name]: now }))} />)}
        {menu.length > 0 && <Menu trigger={<SignButton sign="more" name={`What to do with ${it.title}`} />} groups={menu} onChoose={(id) => acts[id as keyof ViewActs]?.()} />}
      </header>}
      {it.waits && (
        <p className="v-waits">
          <span>{`${nameOf(it.waits.by)} changed it, and that waits for a yes.`}</span>
          {onLook && <Button kind="quiet" onClick={onLook}>Look at it</Button>}
        </p>
      )}
      {it.all_changed && (
        <p className="v-all-changed soft">
          {`The view for all changed on ${longDay(it.all_changed)}.`}
          {onTake && <Button kind="quiet" onClick={onTake}>Take it</Button>}
          {onKeep && <Button kind="quiet" onClick={onKeep}>Keep mine</Button>}
        </p>
      )}
      {tables.length > 0 && (
        <p className="v-table-switch">
          <Button kind="quiet" onClick={() => setTable(!showingTables)}>{showingTables ? "Show the page" : "Show as a table"}</Button>
        </p>
      )}
      {showingTables ? <TablesFallback it={it} rest={rest} onMore={onMore} /> : <Inside it={it} rest={rest} onMore={onMore} past={past} />}
    </section>
  );
}

/** Each read of a view in HTML as a table. It is always there for whoever cannot use the page. */
export function TablesFallback({ it, rest, onMore }: Pick<Own, "it" | "rest" | "onMore">) {
  return (
    <div className="v-tables">
      {(it.tables ?? []).map((one, at) => <OneLook key={at} it={one} rest={rest?.tables?.[at]} onMore={onMore} />)}
    </div>
  );
}

function Inside({ it: { problems = [], show = [], view }, rest, onMore, past = false }: Pick<Own, "it" | "rest" | "onMore" | "past">) {
  if (problems.length) return problems.map((why) => <p key={why} className="soft">{sentence(why)}</p>);
  return show.map((one, at) => <OneLook key={at} it={one} rest={rest?.show?.[at]} onMore={onMore} view={view} past={past} />);
}

/** A view within another one: its name and what it shows, with nothing to turn. That a version of it waits stands
 * on its own page. */
export function InView({ it, rest, onMore }: Pick<Own, "it" | "rest" | "onMore">) {
  return <View it={{ ...it, can_set: [], waits: undefined }} rest={rest} onMore={onMore} />;
}

const nowOf = ({ type, unit, now }: ViewSetting): string => (now === undefined ? "any" : withUnit(type === "number" ? numberWords(String(now)) : wordOf(String(now), type), unit));

/** What a person can turn stands as words, such as "Below 100 g". Pressed, it is a small box or a list. */
function Turn({ one, onTurn }: { one: ViewSetting; onTurn: ((now: string | number | boolean) => void) | undefined }) {
  const [isOpen, setOpen] = useState(false);
  const words = <>{one.label} <b>{nowOf(one)}</b></>;
  if (!onTurn) return <span className="v-turn soft">{words}</span>;
  if (one.type === "check") return <button type="button" className="v-turn soft" aria-pressed={one.now === true} onClick={() => onTurn(one.now !== true)}>{words}</button>;
  if (one.choices?.length) return <Menu trigger={<button type="button" className="v-turn soft">{words}</button>} groups={[{ items: one.choices.map((name) => ({ id: name, name, isChosen: name === one.now })) }]} onChoose={onTurn} />;
  if (!isOpen) return <button type="button" className="v-turn soft" onClick={() => setOpen(true)}>{words}</button>;
  const done = (written: string) => {
    setOpen(false);
    const number = Number(written);
    if (written.trim() === "" || (one.type === "number" && !Number.isFinite(number))) return;
    const now = one.type === "number" ? number : written;
    if (now !== one.now) onTurn(now);
  };
  return (
    <label className="v-turn soft">
      {one.label}{" "}
      <input autoFocus type={one.type === "date" ? "date" : "text"} inputMode={one.type === "number" ? "decimal" : undefined} defaultValue={one.now === undefined ? "" : String(one.now)} onBlur={({ target }) => done(target.value)} onKeyDown={({ key, currentTarget }) => { if (key === "Enter") done(currentTarget.value); if (key === "Escape") setOpen(false); }} />
      {one.unit && ` ${one.unit}`}
    </label>
  );
}
