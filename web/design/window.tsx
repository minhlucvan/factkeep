import { Dialog as Base } from "@base-ui/react/dialog";
import { useRef, type ReactNode, type RefObject } from "react";

import { SignButton } from "./button.tsx";
import { Sign, type SignName } from "./signs.tsx";

type Own<Id extends string> = {
  name: string;
  /** Its parts, below the name of what they belong to. */
  groups: readonly { name: string; items: readonly { id: Id; name: string; sign: SignName }[] }[];
  at: Id;
  onChoose: (id: Id) => void;
  isOpen: boolean;
  onOpen: (isOpen: boolean) => void;
  /** What has the keyboard again when it closes. */
  back?: RefObject<HTMLElement | null>;
  /** What stands at the top instead of the name of the part, such as its own heading with a scope. `null` leaves it out. */
  heading?: ReactNode;
  children: ReactNode;
};

/** A large window with parts, such as the settings. A small one with one thing in it is a `Dialog`. On a phone the parts
 * stand in one line above. */
export function Window<Id extends string>({ name, groups, at, onChoose, isOpen, onOpen, back, heading, children }: Own<Id>) {
  const now = groups.flatMap(({ items }) => items).find(({ id }) => id === at);
  const popup = useRef<HTMLDivElement>(null);
  return (
    <Base.Root open={isOpen} onOpenChange={onOpen}>
      <Base.Portal>
        <Base.Backdrop className="behind" />
        {/* The window itself has the keyboard first, so that nothing in it looks chosen by the keys. */}
        <Base.Popup ref={popup} className="window" initialFocus={popup} finalFocus={back}>
          <Base.Title className="unseen">{name}</Base.Title>
          <nav aria-label={`Parts of ${name.toLowerCase()}`}>
            {groups.map((group) => (
              <div key={group.name}>
                <h3>{group.name}</h3>
                {group.items.map(({ id, name, sign }) => (
                  <button key={id} type="button" className={id === at ? "nav on" : "nav"} aria-current={id === at ? "true" : undefined} onClick={() => onChoose(id)}>
                    <Sign name={sign} />
                    {name}
                  </button>
                ))}
              </div>
            ))}
          </nav>
          <section key={at} aria-label={now?.name}>
            {heading !== undefined ? heading : <h2>{now?.name}</h2>}
            {children}
          </section>
          <Base.Close render={<SignButton sign="close" name="Close" />} />
        </Base.Popup>
      </Base.Portal>
    </Base.Root>
  );
}
