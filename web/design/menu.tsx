import { Menu as Base } from "@base-ui/react/menu";
import { Fragment, useEffect, useRef, type MouseEvent, type ReactElement, type ReactNode } from "react";

import { Sign, type SignName } from "./signs.tsx";
import { Tile, type Color, type Look } from "./tile.tsx";

/** With `href` it is a link, which a person can open in another tab too. With `isStay` the menu stays open, and with
 * `isLeading` something else takes the keyboard when it closes. A `picture` stands in the place of the name, which is
 * still said, a `swatch` before it is a colour, and `look` is that of a page. `hint` is the key that does the same, and
 * `isBad` takes something away. */
export type MenuItem = { hint?: string; isBad?: boolean; href?: string; id: string; name: string; font?: "serif" | "mono"; sign?: SignName; says?: string; picture?: ReactElement; swatch?: Color; look?: Look; isChosen?: boolean; isOff?: boolean; isStay?: boolean; isLeading?: boolean };
/** Things that belong together, with a name above them if they need one. In a grid only their signs are seen, and all names
 * are said. */
export type MenuGroup = { name?: string; isGrid?: boolean; items: readonly MenuItem[] };

/** The place of the hand, or a thing that is not the trigger. */
export type MenuPlace = { x: number; y: number } | HTMLElement | null;
const placeOf = (at: MenuPlace) => (at === null || at instanceof HTMLElement ? at : { getBoundingClientRect: () => new DOMRect(at.x, at.y, 0, 0) });

/** What one can do here. `trigger` is the button that opens it, and it has the keyboard again when it closes. A new `step`
 * says that other things stand in it now, and the keyboard goes to the first of them. Something else can open it too, with
 * `isOpen`, and `back` is what has the keyboard again then. `at` is where it stands if that is not the trigger, such as
 * after a right click, `head` says above it whose menu it is, and `foot` is a quiet line at its end. */
export function Menu({ trigger, groups, step = "", isOpen: isShown, at: where, head, foot, back, onChoose, onOpen }: { trigger?: ReactElement; at?: MenuPlace | undefined; head?: ReactNode; foot?: ReactNode; groups: readonly MenuGroup[]; step?: string; onChoose: (id: string, event: MouseEvent) => void; onOpen?: (isOpen: boolean) => void; isOpen?: boolean; back?: () => HTMLElement | null | undefined }) {
  const popup = useRef<HTMLDivElement>(null);
  const before = useRef(step);
  const isLed = useRef(false);
  // The popup is known here after it is gone too.
  const keep = (it: HTMLDivElement | null) => {
    if (it) popup.current = it;
  };
  /** While it fades, a person may have gone on already, and then the keyboard stays with them. */
  const goesBack = () => {
    const at = document.activeElement;
    return !isLed.current && (!at || at === document.body || !!popup.current?.contains(at)) && (back?.() ?? true);
  };
  const choose = (item: MenuItem, event: MouseEvent) => {
    isLed.current = item.isLeading ?? false;
    onChoose(item.id, event);
  };
  /** The first thing is marked at once, also for the mouse, so that the arrows go on from there. */
  const begin = (isOpen: boolean) => {
    const it = popup.current;
    const at = document.activeElement;
    // Opened from somewhere else, it has no keyboard yet.
    if (isOpen && it && (at === it || (isShown && !it.contains(at)))) it.querySelector<HTMLElement>("[role=menuitem]")?.focus({ preventScroll: true });
  };
  useEffect(() => {
    if (before.current !== step) popup.current?.querySelector<HTMLElement>("[role=menuitem]")?.focus();
    before.current = step;
  }, [step]);
  return (
    <Base.Root {...(isShown !== undefined && { open: isShown })} onOpenChange={(isOpen) => {
        if (isOpen) isLed.current = false;
        onOpen?.(isOpen);
      }} onOpenChangeComplete={begin}>
      {trigger && <Base.Trigger render={trigger} />}
      <Base.Portal>
        <Base.Positioner sideOffset={4} {...(where && { anchor: placeOf(where) })} align="start" collisionPadding={8} collisionAvoidance={{ side: "flip", align: "shift" }} className="above">
          <Base.Popup ref={keep} className="menu" finalFocus={goesBack}>
            {head && (
              <>
                <div className="who">{head}</div>
                <hr />
              </>
            )}
            {groups.map((group, at) => (
              <Fragment key={group.name ?? at}>
                {at > 0 && !group.name && <Base.Separator render={<hr />} />}
                <Base.Group {...(group.isGrid && { render: <div className="grid" />, "aria-label": group.name })}>
                  {group.name && !group.isGrid && <Base.GroupLabel render={<h3 />}>{group.name}</Base.GroupLabel>}
                  {group.items.map((item) =>
                    item.href === undefined ? (
                      <Base.Item key={item.id} nativeButton render={<button type="button" />} disabled={item.isOff} {...(item.isBad && { className: "bad" })} closeOnClick={!item.isStay} label={item.name} onClick={(event) => choose(item, event)}>
                        <Inside item={item} isInGrid={group.isGrid} />
                      </Base.Item>
                    ) : (
                      <Base.LinkItem key={item.id} href={item.href} label={item.name} closeOnClick onClick={(event) => choose(item, event)}>
                        <Inside item={item} />
                      </Base.LinkItem>
                    ),
                  )}
                </Base.Group>
              </Fragment>
            ))}
            {foot && <p className="foot">{foot}</p>}
          </Base.Popup>
        </Base.Positioner>
      </Base.Portal>
    </Base.Root>
  );
}

function Inside({ item: { name, font, sign, says, picture, swatch, look, hint, isChosen }, isInGrid = false }: { item: MenuItem; isInGrid?: boolean }) {
  if (picture || isInGrid)
    return (
      <>
        {picture ? <span className="picture">{picture}</span> : sign && <Sign name={sign} />}
        <span className="unseen">{isChosen ? `${name}, chosen` : name}</span>
      </>
    );
  return (
    <>
      {swatch && <span className={`sw tone-${swatch}`} />}
      {look && <Tile look={look} />}
      {sign && <Sign name={sign} />}
      <span className={font && `font-${font}`}>
        {name}
        {says && <small>{says}</small>}
      </span>
      {hint && <kbd>{hint}</kbd>}
      {isChosen && (
        <>
          <span className="unseen">, chosen</span>
          <span className="on">
            <Sign name="check" />
          </span>
        </>
      )}
    </>
  );
}
