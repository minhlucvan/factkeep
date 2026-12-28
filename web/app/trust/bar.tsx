import { useRef, useState } from "react";

import type { Policy } from "../../client/shapes.ts";
import { Menu } from "../../design/menu.tsx";
import { OneLine } from "../../design/one-line.tsx";
import { pageAddress } from "../journal/index.tsx";
import { makePage } from "../page/index.tsx";
import { TODAY, TRUST } from "../questions.ts";
import { useGoing, useSpace } from "../using.tsx";
import { nameOf, whyOf } from "../words.ts";
import { addressOf, choicesIn, SORTS, sortedBy, type Wanted } from "./words.ts";

/** So long a title may be. */
const MOST = 200;
const wordOf = (word: string): string => word || "Everyone";

/** What one can do with the policies, at the right above them. */
export function Bar({ all, wanted }: { all: readonly Policy[]; wanted: Wanted }) {
  const { me } = useSpace();
  const { go } = useGoing();
  const { words, people } = choicesIn(all);
  const { for: word, by, sort, ...rest } = wanted;
  const groups = [
    { name: "For", items: words.map((one) => ({ id: `for ${one}`, name: wordOf(one), isChosen: one === word })) },
    { name: "Approved by", items: people.map((one) => ({ id: `by ${one}`, name: nameOf(one), isChosen: one === by })) },
  ];
  const choose = (id: string) => {
    const at = id.indexOf(" ");
    const [name, value] = [id.slice(0, at) as "for" | "by", id.slice(at + 1)];
    // A second press takes it away.
    if (wanted[name] !== value) return go(addressOf({ ...wanted, [name]: value }));
    go(addressOf({ ...rest, ...(sort && { sort }), ...(name === "for" ? by !== undefined && { by } : word !== undefined && { for: word }) }));
  };
  return (
    <>
      {all.length > 0 && (
        <>
          <Menu
            trigger={
              <button type="button" className="sp">
                Filter
              </button>
            }
            groups={groups.filter(({ items }) => items.length > 0)}
            onChoose={choose}
          />
          <Menu
            trigger={<button type="button">Sort</button>}
            groups={[{ name: "Sort by", items: SORTS.map(({ id, name, sign }) => ({ id, name, sign, isStay: true, ...(sort?.id === id && { isChosen: true, says: sort.down ? "Largest first" : "Smallest first" }) })) }]}
            onChoose={(id) => {
              const own = SORTS.find((one) => one.id === id);
              if (own) go(addressOf(sortedBy(wanted, own.id)));
            }}
          />
        </>
      )}
      {me.role !== "read" && <NewPolicy isAlone={!all.length} />}
    </>
  );
}

/** Its name, and then its page to write on. It holds only after a yes, whoever makes it. */
function NewPolicy({ isAlone }: { isAlone: boolean }) {
  const space = useSpace();
  const { go } = useGoing();
  const button = useRef<HTMLButtonElement>(null);
  const [isOpen, setOpen] = useState(false);
  const make = async (title: string) => {
    try {
      go(pageAddress((await makePage(space, title, "policies", [TRUST, TODAY])).key));
    } catch (error) {
      throw new Error(whyOf(error));
    }
  };
  return (
    <>
      <button ref={button} type="button" className={isAlone ? "sp new" : "new"} aria-label="New policy" aria-haspopup="dialog" aria-expanded={isOpen} onClick={() => setOpen(true)}>
        New
      </button>
      <OneLine name="What is the policy about?" hint="A name" most={MOST} at={() => button.current} isOpen={isOpen} onClose={() => setOpen(false)} onSend={make} />
    </>
  );
}

/** What the table is narrowed to, and its order. A press takes it away. */
export function Chosen({ wanted }: { wanted: Wanted }) {
  const { go } = useGoing();
  const { for: word, by, sort, view } = wanted;
  const own = SORTS.find(({ id }) => id === sort?.id);
  const pills = [
    ...(word === undefined ? [] : [{ says: `for ${wordOf(word).replace("Everyone", "everyone")}`, only: "Only ", without: { view, ...(by !== undefined && { by }), ...(sort && { sort }) } }]),
    ...(by === undefined ? [] : [{ says: `approved by ${nameOf(by)}`, only: "Only ", without: { view, ...(word !== undefined && { for: word }), ...(sort && { sort }) } }]),
    ...(own && sort ? [{ says: `Sorted by ${own.name} ${sort.down ? "down" : "up"}`, only: "", without: { view, ...(word !== undefined && { for: word }), ...(by !== undefined && { by }) } }] : []),
  ];
  if (!pills.length) return null;
  return (
    <div className="fbar">
      {pills.map(({ says, only, without }) => (
        <button type="button" key={says} aria-label={`${only}${says}. Take this away`} onClick={() => go(addressOf(without))}>
          <bdi>{says}</bdi> ×
        </button>
      ))}
    </div>
  );
}
