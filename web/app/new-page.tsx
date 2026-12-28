import { useRef, useState } from "react";

import type { Followable, FollowableList, Places } from "../client/shapes.ts";
import type { Space } from "../client/space.ts";
import { Menu, type MenuGroup, type MenuItem } from "../design/menu.tsx";
import { Sign, type SignName } from "../design/signs.tsx";
import type { Look } from "../design/tile.tsx";
import { isApart } from "./frame/index.tsx";
import { lookOf } from "./looks.ts";
import { beginPage, KINDS, makePage, type KindOfPage } from "./page/index.tsx";
import { usePlace } from "./place.ts";
import { FOLLOWABLE, folderAddress, placeIn, placesIn } from "./questions.ts";
import { StartWork } from "./starting.tsx";
import { useAnswer, useGoing, useSpace, useTelling, useWatching } from "./using.tsx";
import { many, parents, placeName, whyOf } from "./words.ts";

/** The place at the top in which a new page lies: the one that is read. Everything that has a place of its own at the side
 * takes no page this way, and then the new one lies beside the first places. */
export function placeFor(here: string | null): string {
  const top = here?.split("/")[0] ?? "";
  return isApart(top) || top === "sys" ? "" : top;
}

/** Makes a page with these words as its title, where a new one lies for whoever reads `here`, and gives its address. */
export async function makeNamed(space: Pick<Space, "act">, here: string | null, title: string): Promise<string> {
  return folderAddress((await makePage(space, title, placeFor(here))).key);
}

const entry = (id: KindOfPage): MenuItem => {
  const { name, sign, says }: { name: string; sign: SignName; says?: string } = KINDS[id];
  return { id, name, sign, isLeading: true, ...(says && { says }) };
};

/** What can be made. Without a page that work can follow, none can start. */
export function entriesFor(name: string, hasWays: boolean): MenuGroup[] {
  const work: MenuItem = { id: "work", name: "Start work", says: "It follows a page of the handbook", sign: "list", isStay: true };
  return [
    { name, items: [entry("page"), ...(hasWays ? [work] : []), entry("collection"), entry("drive")] },
    { name: "From a template", items: [entry("decision"), entry("how"), entry("meeting")] },
  ];
}

/** "New page" at the side: an empty one, work that follows a page, or one that begins with something in it. */
export function NewPage() {
  const space = useSpace();
  const { tell } = useTelling();
  const { place, go } = useGoing();
  const below = placeFor(placeIn(place.path, place.query));
  const { one } = usePlace(below || null);
  const isWriting = space.me.role !== "read";
  const { value } = useAnswer<FollowableList>(isWriting ? FOLLOWABLE : null);
  const button = useRef<HTMLButtonElement>(null);
  const [step, setStep] = useState("");
  const [opens, setOpens] = useState("");
  const ways = value?.pages ?? [];
  const lookAt = useLooks(step === "work" ? ways : []);
  if (!isWriting) return null;
  const way = ways.find(({ page }) => page.key === opens);
  const groups: MenuGroup[] =
    step === "work"
      ? [{ name: "Which way of working?", items: ways.map(({ page: { key }, title, steps }) => ({ id: key, name: title, look: lookAt(key), says: many(steps, "step"), isLeading: true })) }]
      : entriesFor(below ? `New in ${one?.page?.title ?? placeName(below, one?.written)}` : "New page", ways.length > 0);
  const begin = async (kind: KindOfPage) => {
    try {
      const { key, why } = await beginPage(space, kind, below);
      go(folderAddress(key));
      if (why !== undefined) tell(whyOf(why));
    } catch (error) {
      tell(whyOf(error));
    }
  };
  const choose = (id: string) => {
    if (step === "work") setOpens(id);
    else if (id === "work") setStep(id);
    else void begin(id as KindOfPage);
  };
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
        onChoose={choose}
        onOpen={(isOpen) => isOpen && setStep("")}
      />
      {way && <StartWork key={opens} page={opens} title={way.title} at={() => button.current} isOpen onClose={() => setOpens("")} />}
    </>
  );
}

/** How these pages look at the side, which says it best. */
function useLooks(ways: readonly Followable[]): (key: string) => Look {
  const { answers } = useSpace();
  const listIn = (key: string) => placesIn(parents(key).at(-1) ?? "");
  useWatching([...new Set(ways.map(({ page }) => listIn(page.key)))].sort());
  return (key) => {
    const list = answers.read(listIn(key)).answer?.value as Places | undefined;
    return lookOf(key, list?.places.find((one) => one.key === key)?.page ?? {});
  };
}
