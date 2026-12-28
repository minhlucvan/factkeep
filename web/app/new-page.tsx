import { useRef, useState } from "react";

import type { FollowableList } from "../client/shapes.ts";
import { Menu, type MenuGroup } from "../design/menu.tsx";
import { OneLine } from "../design/one-line.tsx";
import { Sign } from "../design/signs.tsx";
import { isApart } from "./frame/index.tsx";
import { lookOf } from "./looks.ts";
import { makePage } from "./page/index.tsx";
import { usePlace } from "./place.ts";
import { FOLLOWABLE, folderAddress, placeIn } from "./questions.ts";
import { StartWork } from "./starting.tsx";
import { useAnswer, useGoing, useSpace } from "./using.tsx";
import { many, placeName, whyOf } from "./words.ts";

/** So long the title of a page may be here. */
const MOST = 200;

/** The place at the top in which a new page lies: the one that is read. Everything that has a place of its own at the side
 * takes no page this way, and then the new one lies beside the first places. */
export function placeFor(here: string | null): string {
  const top = here?.split("/")[0] ?? "";
  return isApart(top) || top === "sys" ? "" : top;
}

/** "New page" at the side: an empty one, or work that follows a page. */
export function NewPage() {
  const space = useSpace();
  const { place, go } = useGoing();
  const below = placeFor(placeIn(place.path, place.query));
  const { one } = usePlace(below || null);
  const isWriting = space.me.role !== "read";
  const { value } = useAnswer<FollowableList>(isWriting ? FOLLOWABLE : null);
  const button = useRef<HTMLButtonElement>(null);
  const [step, setStep] = useState("");
  const [opens, setOpens] = useState("");
  if (!isWriting) return null;
  const ways = value?.pages ?? [];
  const way = ways.find(({ page }) => page.key === opens);
  const groups: MenuGroup[] =
    step === "work"
      ? [{ name: "Which way of working?", items: ways.map(({ page: { key }, title, steps }) => ({ id: key, name: title, look: lookOf(key, {}), says: many(steps, "step"), isLeading: true })) }]
      : [
          {
            name: below ? `New in ${one?.page?.title ?? placeName(below, one?.written)}` : "New page",
            items: [{ id: "page", name: "Empty page", sign: "doc", isLeading: true }, ...(ways.length ? [{ id: "work", name: "Start work", says: "It follows a page of the handbook", sign: "list" as const, isStay: true }] : [])],
          },
        ];
  const make = async (title: string) => {
    try {
      const { key } = await makePage(space, title, below);
      go(folderAddress(key));
      setOpens("");
    } catch (error) {
      throw new Error(whyOf(error));
    }
  };
  const own = { at: () => button.current, onClose: () => setOpens("") };
  return (
    <>
      <Menu
        trigger={
          <button ref={button} type="button" className="nav">
            <Sign name="plus" />
            New page
          </button>
        }
        step={step}
        groups={groups}
        onChoose={(id) => (id === "work" ? setStep(id) : setOpens(id === "page" && step === "" ? EMPTY : id))}
        onOpen={(isOpen) => isOpen && setStep("")}
      />
      <OneLine {...own} name="What is the page called?" hint="A name" most={MOST} isOpen={opens === EMPTY} onSend={make} />
      {way && <StartWork {...own} key={opens} page={opens} title={way.title} isOpen />}
    </>
  );
}

/** No page has this key. */
const EMPTY = " ";
