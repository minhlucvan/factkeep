import { useState } from "react";

import type { ShownView, ViewSetting } from "../../client/views.ts";
import { Button, SignButton } from "../../design/button.tsx";
import { Menu } from "../../design/menu.tsx";
import { To } from "../link.tsx";
import { nameOf, sentence, withUnit } from "../words.ts";
import { OneLook } from "./looks.tsx";
import { numberWords, wordOf } from "./values.ts";
import "./views.css";

export type Turned = Readonly<Record<string, string | number | boolean>>;
type Own = {
  it: ShownView;
  /** Somebody turned something. Without it nothing here can be turned. */
  onTurn?: ((now: Turned) => void) | undefined;
  /** What one can do with the block. */
  onChoose?: ((what: "say" | "open" | "off") => void) | undefined;
  /** Whoever may say yes looks at the version that waits. */
  onLook?: (() => void) | undefined;
};

/** A view where it stands on a page. Its name leads to its own page, and all else is what the page wants to show. */
export function View({ it, onTurn, onChoose, onLook }: Own) {
  const name = it.view ? <To to={`/${it.view.key}`}>{it.title}</To> : it.title;
  if (it.is_off) return <p className="v-off">{name}</p>;
  return (
    <section className="view" aria-label={it.title}>
      <header>
        <h3>{name}</h3>
        {it.can_set?.map((one) => <Turn key={one.name} one={one} onTurn={onTurn && ((now) => onTurn({ [one.name]: now }))} />)}
        {onChoose && (
          <Menu
            trigger={<SignButton sign="more" name={`What to do with ${it.title}`} />}
            groups={[{ items: [{ id: "say", name: "Say what to change", sign: "pen" }, { id: "open", name: "Open the view", sign: "open" }] }, { items: [{ id: "off", name: "Take it off this page", sign: "close" }] }]}
            onChoose={(id) => (id === "say" || id === "open" || id === "off") && onChoose(id)}
          />
        )}
      </header>
      <Inside it={it} />
      {it.waits && (
        <p className="v-waits">
          <span>{`${nameOf(it.waits.by)} changed it, and that waits for a yes.`}</span>
          {onLook && <Button kind="quiet" onClick={onLook}>Look at it</Button>}
        </p>
      )}
    </section>
  );
}

function Inside({ it: { problems = [], show = [] } }: { it: ShownView }) {
  if (problems.length) return problems.map((why) => <p key={why} className="soft">{sentence(why)}</p>);
  return show.map((one, at) => <OneLook key={at} it={one} />);
}

/** A view within another one: its name and what it shows, with nothing to turn. */
export function InView({ it }: { it: ShownView }) {
  return <View it={{ ...it, can_set: [] }} />;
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
