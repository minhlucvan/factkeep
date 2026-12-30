import { useCallback, useRef, useState, useSyncExternalStore, type KeyboardEvent, type MouseEvent, type ReactElement, type Ref } from "react";

import type { Favourites, Versions as History } from "../../client/shapes.ts";
import { Refusal } from "../../client/wire.ts";
import { SignButton } from "../../design/button.tsx";
import { Menu, type MenuGroup } from "../../design/menu.tsx";
import { copyName } from "../programs.ts";
import { FAVOURITES, versionsOf } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { ago, nameOf, wholeTime, whyOf } from "../words.ts";
import { toldOf } from "./told.ts";
import { Waiting } from "./waiting.tsx";

const SAVED = { all: "Saved", "on its way": "Saving…", "not all": "" } as const;
/** It says "Saved" only as long as that is so. */
export function Saved() {
  const space = useSpace();
  const now = useSyncExternalStore(
    useCallback((tell: () => void) => space.watchSaved(tell), [space]),
    () => space.saved,
    () => space.saved,
  );
  return <span id="saved">{SAVED[now]}</span>;
}

/** Keeps this page at hand at the side, for this person alone. `none` is what a person reads if there is no such page. */
export function Star({ place, none }: { place: string; none?: string }) {
  const space = useSpace();
  const { tell } = useTelling();
  const { value, why } = useAnswer<Favourites>(FAVOURITES);
  const [isSending, setSending] = useState(false);
  const isKept = value?.favourites.some(({ key }) => key === place) ?? false;
  const turn = async () => {
    // It stays a button that can be reached, so the keyboard does not get lost.
    if (!value || isSending) return;
    setSending(true);
    try {
      await space.act("/v1/do/favourite.keep", { key: place, keep: !isKept }, [FAVOURITES]);
    } catch (error) {
      tell(none && isMissing(error) ? none : whyOf(error));
    }
    setSending(false);
  };
  // Only a person has pages at hand.
  if (!value && why) return <span className="ib" />;
  return <SignButton sign="star" name="Favourite" aria-pressed={isKept} aria-disabled={!value} onClick={() => void turn()} />;
}

const isMissing = (error: unknown): boolean => error instanceof Refusal && error.status === 404;

type Past = {
  place: string;
  /** Where one version can be read. */
  addressOf: (version: number) => string;
  /** The one that is on the screen. */
  now?: number;
  /** Stands there as long as there is no such page. */
  none?: string;
  /** What the newest one is called above what happened. */
  newest?: string;
};

/** Who changed this page, and when, beside the page. */
export function Versions(own: Past) {
  const [isOpen, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const close = () => {
    setOpen(false);
    button.current?.focus();
  };
  const onKeyDown = (event: KeyboardEvent) => {
    if (!isOpen || event.key !== "Escape") return;
    event.preventDefault();
    close();
  };
  return (
    <>
      <SignButton ref={button} sign="clock" name="Versions" aria-expanded={isOpen} onKeyDown={onKeyDown} onClick={() => setOpen(!isOpen)} />
      {isOpen && (
        <aside id="hist" aria-labelledby="versions" onKeyDown={onKeyDown}>
          <h2>
            <span id="versions">Versions</span>
            <SignButton sign="close" name="Close" onClick={close} />
          </h2>
          <VersionLines {...own} />
          <p className="soft">Nothing is overwritten. Bringing a version back adds a new one.</p>
        </aside>
      )}
    </>
  );
}

export function VersionLines({ place, addressOf, now, none, newest }: Past) {
  const { value, why } = useAnswer<History>(versionsOf(place));
  if (!value) return none && isMissing(why) ? <p className="soft">{none}</p> : <Waiting why={why} />;
  return value.versions.map((one, at) => <OneVersion key={one.version} one={one} to={addressOf(one.version)} isHere={one.version === now} title={at === 0 ? newest : undefined} />);
}

/** What happened in one version, which leads to it. At its end is the name that programs have for an agent. */
export function OneVersion({ one, to, isHere, title }: { one: History["versions"][number]; to: string; isHere: boolean; title?: string | undefined }) {
  const { link } = useGoing();
  const telling = useTelling();
  const { what, folder, beside, agent } = toldOf(one);
  const { href, onOpen } = link(to);
  const at = Date.parse(one.at);
  return (
    <div className="v-line">
      <a className="v" href={href} aria-current={isHere || undefined} onClick={onOpen}>
        {title && <b>{title}</b>}
        {what}
        {folder !== undefined && (
          <>
            {" "}
            <bdi>{folder}</bdi>
          </>
        )}
        <small>
          {beside && `${beside}, `}
          <time dateTime={one.at} title={wholeTime(at)}>
            {ago(at, Date.now())}
          </time>
        </small>
      </a>
      {agent && <SignButton sign="copy" name={`Name for programs of ${nameOf(agent)}: ${agent}`} onClick={() => void copyName(agent, telling)} />}
    </div>
  );
}

/** How a page looks for everybody. It is no part of its text. */
export type PageLook = { font?: "serif" | "mono"; isWide?: boolean; isSmall?: boolean; isLocked?: boolean };

type Dots = {
  /** Nothing about the look stands there without these two. */
  look?: PageLook;
  onLook?: (look: PageLook) => void;
  more?: MenuGroup["items"];
  onMore?: (id: string, event: MouseEvent) => void;
  /** Stands above `more`, such as why nothing can be done. */
  says?: string;
  /** The page of a row at the side. Without it the menu is that of the page in sight. */
  of?: string;
  onOpen?: (isOpen: boolean) => void;
  /** The button itself, for whoever opens something else at it. */
  button?: Ref<HTMLButtonElement>;
};

/** "···": how the page looks, and below it `more` of what one can do with this page. */
export function PageMenu({ look = {}, onLook, more = [], onMore, says, of, onOpen, button }: Dots) {
  const changes: Record<string, PageLook> = {
    sans: { font: undefined },
    serif: { font: "serif" },
    mono: { font: "mono" },
    wide: { isWide: !look.isWide },
    small: { isSmall: !look.isSmall },
    lock: { isLocked: !look.isLocked },
  };
  const looks: MenuGroup[] = [
    {
      name: "Font",
      items: [
        { id: "sans", name: "Sans", isChosen: !look.font },
        { id: "serif", name: "Serif", font: "serif", isChosen: look.font === "serif" },
        { id: "mono", name: "Mono", font: "mono", isChosen: look.font === "mono" },
      ],
    },
    {
      items: [
        { id: "wide", name: "Full width", isChosen: look.isWide },
        { id: "small", name: "Small text", isChosen: look.isSmall },
        { id: "lock", name: "Lock the page", says: "Nobody edits it by accident", isChosen: look.isLocked },
      ],
    },
  ];
  const below: MenuGroup = { ...(says && { name: says }), items: more };
  const groups = onLook ? [...looks, below] : [below];
  const choose = (id: string, event: MouseEvent) => (changes[id] ? onLook?.({ ...look, ...changes[id] }) : onMore?.(id, event));
  return <Menu trigger={<SignButton {...(button && { ref: button })} sign="more" name={of ? `More for ${of}` : "More"} isInRow={of !== undefined} />} groups={groups} onChoose={choose} {...(onOpen && { onOpen })} />;
}

const KINDS = [
  { id: "text", name: "Text", sign: "text" },
  { id: "number", name: "Number", sign: "number" },
  { id: "select", name: "Choice", sign: "choice" },
  { id: "date", name: "Date", sign: "calendar" },
  { id: "person", name: "Person", sign: "person" },
  { id: "page", name: "Link to a page", sign: "link" },
  { id: "check", name: "Checkbox", sign: "tick" },
] as const;
export type KindOfProperty = (typeof KINDS)[number]["id"];

/** What a person can put above the title. */
export function Adds({ onCover, says, onProperty }: { onCover?: () => void; says?: string | undefined; onProperty: (kind: KindOfProperty) => void }) {
  return (
    <>
      {onCover && (
        <button type="button" onClick={onCover}>
          Add a cover
        </button>
      )}
      <NewProperty says={says} trigger={<button type="button">Add a property</button>} onChoose={onProperty} />
    </>
  );
}

/** Asks what a new property holds. The keyboard goes on to its name. `says` is which pages get it. */
export const NewProperty = ({ trigger, says = "For this page", onChoose }: { trigger: ReactElement; says?: string | undefined; onChoose: (kind: KindOfProperty) => void }) => (
  <Menu trigger={trigger} groups={[{ name: says, items: KINDS.map((one) => ({ ...one, isLeading: true })) }]} onChoose={(id) => onChoose(id as KindOfProperty)} />
);
