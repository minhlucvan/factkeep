import { useEffect, useState } from "react";

import type { Trash as Answer, TurnedPage } from "../../client/shapes.ts";
import { Menu } from "../../design/menu.tsx";
import { Sign } from "../../design/signs.tsx";
import { folderAddress, touchedBy, TRASH, trashAfter } from "../questions.ts";
import { useAnswer, useGoing, useSpace, useTelling } from "../using.tsx";
import { whyOf } from "../words.ts";
import { linesOf, PAGE } from "./lines.ts";

export { goesToo } from "./lines.ts";

/** One part of the trash: where it begins, and how many newer ones there are. */
type Part = { after?: string; before: number };
const NEWEST: Part = { before: 0 };

/** The trash at the side: how much is in it, and what can come back. */
export function Trash() {
  const space = useSpace();
  const { go, place } = useGoing();
  // An address can open it too. It is taken off, so that the way back does not open it again.
  const isAsked = place.query.get("show") === "trash";
  const [isOpen, setOpen] = useState(false);
  useEffect(() => {
    if (!isAsked) return;
    setOpen(true);
    go(place.path, "instead");
  }, [isAsked, go, place.path]);
  const { say, tell } = useTelling();
  const [part, setPart] = useState(NEWEST);
  const { value: newest } = useAnswer<Answer>(TRASH);
  const { value, why } = useAnswer<Answer>(trashAfter(part.after));
  const bringBack = async (key: string) => {
    const page = value?.pages.find((one) => one.key === key);
    if (!page) return;
    try {
      // The server refuses if someone else changed the page meanwhile, and says so.
      const { waits } = await space.act<TurnedPage>("/v1/do/page.restore", { key, saw: page.version }, [...touchedBy(key), trashAfter(part.after)]);
      if (waits) return say({ says: "A person put it into the trash, so it comes back when one says yes in Today." });
      go(page.opens ? folderAddress(key) : `/w/${key}`);
    } catch (error) {
      tell(whyOf(error));
    }
  };
  const choose = (id: string) => {
    if (id === "newest") setPart(NEWEST);
    else if (id === "older" && value?.next) setPart({ after: value.next, before: part.before + value.pages.length });
    else if (id.startsWith(PAGE)) void bringBack(id.slice(PAGE.length));
  };
  const groups = linesOf(value, { before: part.before, mayWrite: space.me.role !== "read", ...(why !== undefined && { why: whyOf(why) }) });
  const trigger = (
    <button type="button" className="nav">
      <Sign name="trash" />
      Trash{newest?.total ? ` (${newest.total.toLocaleString("en-GB")})` : ""}
    </button>
  );
  // A part that is not here yet has nothing for the keyboard, so the step is new only when it is.
  return <Menu trigger={trigger} groups={groups} step={value ? (part.after ?? "") : "waits"} onChoose={choose} isOpen={isOpen} onOpen={(isOpen) => {
        setOpen(isOpen);
        if (isOpen) setPart(NEWEST);
      }} />;
}
